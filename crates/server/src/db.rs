use crate::model::DownloadTask;
use anyhow::Result;
use model::{
    bangumi, episode_download_tasks, sea_orm_active_enums::DownloadStatus, subscriptions,
    torrent_download_tasks, torrents,
};
use sea_orm::{
    ColumnTrait, ConnectOptions, ConnectionTrait, Database, DatabaseConnection, EntityTrait, QueryFilter,
    QuerySelect,
};
use std::{sync::Arc, time::Duration};
use url::Url;
#[derive(Clone)]
pub struct Db {
    conn: Arc<DatabaseConnection>,
}

impl Db {
    /// 创建新的数据库连接
    pub async fn new(database_url: &str, max_conn: u32, min_conn: u32) -> Result<Self> {
        let conn = match Self::connect(database_url, max_conn, min_conn).await {
            Ok(conn) => conn,
            Err(err) if Self::is_unknown_database_error(&err) && Self::is_mysql_url(database_url) => {
                tracing::warn!("数据库不存在，尝试自动创建: {}", Self::database_name(database_url).unwrap_or_default());
                Self::ensure_database_exists(database_url).await?;
                Self::connect(database_url, max_conn, min_conn).await?
            }
            Err(err) => return Err(err),
        };

        // 开启 WAL 模式以支持并发读写
        if database_url.starts_with("sqlite") {
            conn.execute_unprepared("PRAGMA journal_mode=WAL;").await?;
            conn.execute_unprepared("PRAGMA synchronous=NORMAL;").await?;
        }

        Ok(Self {
            conn: Arc::new(conn),
        })
    }

    async fn connect(database_url: &str, max_conn: u32, min_conn: u32) -> Result<DatabaseConnection> {
        // 为 SQLite 增加 busy_timeout，防止写锁冲突
        let url = if database_url.starts_with("sqlite") {
            if database_url.contains('?') {
                format!("{}&busy_timeout=5000", database_url)
            } else {
                format!("{}?busy_timeout=5000", database_url)
            }
        } else {
            database_url.to_string()
        };
 
        let mut opt = ConnectOptions::new(url);
        opt.max_connections(max_conn)
            .min_connections(min_conn)
            .connect_timeout(Duration::from_secs(5))
            .acquire_timeout(Duration::from_secs(5))
            // 设置 SQL 语句日志级别
            .sqlx_logging(true)
            .sqlx_logging_level(tracing::log::LevelFilter::Debug);

        Ok(Database::connect(opt).await?)
    }

    pub async fn from_env() -> Result<Self> {
        let database_url = std::env::var("DATABASE_URL")?;
        Self::new(&database_url, 5, 1).await
    }

    async fn ensure_database_exists(database_url: &str) -> Result<()> {
        let parsed = Url::parse(database_url)?;
        let database_name = Self::database_name(database_url)
            .ok_or_else(|| anyhow::anyhow!("数据库 URL 中没有数据库名"))?;
        let mut server_url = parsed;
        server_url.set_path("");

        let conn = Self::connect(server_url.as_str(), 1, 1).await?;
        let escaped_db_name = database_name.replace('`', "``");
        let create_sql = format!(
            "CREATE DATABASE IF NOT EXISTS `{}` CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;",
            escaped_db_name
        );
        conn.execute_unprepared(create_sql.as_str()).await?;
        Ok(())
    }

    fn database_name(database_url: &str) -> Option<String> {
        let parsed = Url::parse(database_url).ok()?;
        let name = parsed.path().trim_start_matches('/');
        if name.is_empty() {
            None
        } else {
            Some(name.to_owned())
        }
    }

    fn is_mysql_url(database_url: &str) -> bool {
        database_url.starts_with("mysql://") || database_url.starts_with("mysqls://")
    }

    fn is_unknown_database_error(err: &anyhow::Error) -> bool {
        let msg = err.to_string();
        msg.contains("Unknown database") || msg.contains("1049")
    }

    /// 获取数据库连接
    pub fn conn_pool(&self) -> Arc<DatabaseConnection> {
        self.conn.clone()
    }

    pub fn conn(&self) -> &DatabaseConnection {
        self.conn.as_ref()
    }
}

impl Db {
    pub async fn delete_bangumi_download_tasks(&self, user_id: i32, bangumi_id: i32) -> Result<()> {
        let db = self.conn();
        episode_download_tasks::Entity::delete_many()
            .filter(episode_download_tasks::Column::BangumiId.eq(bangumi_id))
            .filter(episode_download_tasks::Column::UserId.eq(user_id))
            .exec(db)
            .await?;

        // 虽然有些任务可能还没开始下载，但我们也尝试根据 bangumi_id 关联的种子删除记录
        let info_hashes = torrents::Entity::find()
            .select_only()
            .column(torrents::Column::InfoHash)
            .filter(torrents::Column::BangumiId.eq(bangumi_id))
            .into_tuple::<String>()
            .all(db)
            .await?;

        if !info_hashes.is_empty() {
             torrent_download_tasks::Entity::delete_many()
                .filter(torrent_download_tasks::Column::InfoHash.is_in(info_hashes))
                .filter(torrent_download_tasks::Column::UserId.eq(user_id))
                .exec(db)
                .await?;
        }

        Ok(())
    }

    pub async fn delete_torrent_task(&self, user_id: i32, info_hash: &str) -> Result<()> {
        let db = self.conn();
        torrent_download_tasks::Entity::delete_many()
            .filter(torrent_download_tasks::Column::UserId.eq(user_id))
            .filter(torrent_download_tasks::Column::InfoHash.eq(info_hash))
            .exec(db)
            .await?;
        Ok(())
    }

    pub async fn get_bangumi_by_mikan_id(&self, mikan_id: i32) -> Result<Option<bangumi::Model>> {
        let db = self.conn();
        let bangumi = bangumi::Entity::find()
            .filter(bangumi::Column::MikanId.eq(mikan_id))
            .one(db)
            .await?;
        Ok(bangumi)
    }

    pub async fn get_subscription_by_bangumi_id(
        &self,
        bangumi_id: i32,
    ) -> Result<Option<subscriptions::Model>> {
        let db = self.conn();
        let subscription = subscriptions::Entity::find()
            .filter(subscriptions::Column::BangumiId.eq(bangumi_id))
            .one(db)
            .await?;
        Ok(subscription)
    }

    pub async fn query_downloads_info(
        &self,
        user_id: i32,
        offset: u64,
        limit: u64,
        status: Option<DownloadStatus>,
    ) -> Result<Vec<DownloadTask>> {
        let db = self.conn();
        use model::bangumi::Column as BangumiColumn;
        use model::bangumi::Entity as Bangumis;
        use model::episode_download_tasks::Column as EpisodeTaskColumn;
        use model::episode_download_tasks::Entity as EpisodeTasks;
        use model::torrent_download_tasks::Column as TorrentTaskColumn;
        use model::torrent_download_tasks::Entity as TorrentTasks;
        use model::torrents::Column as TorrentColumn;
        use model::torrents::Entity as Torrents;
        use sea_orm::{ColumnTrait, EntityTrait, JoinType, QueryFilter, QueryOrder, QuerySelect};

        // 1. 从 torrent_download_tasks 开始查询，确保能使用 status_idx
        let mut query = TorrentTasks::find()
            .select_only()
            // 只选择需要的字段，减少数据传输
            .columns([
                TorrentTaskColumn::InfoHash,
                TorrentTaskColumn::DownloadStatus,
                TorrentTaskColumn::Downloader,
                TorrentTaskColumn::CreatedAt,
                TorrentTaskColumn::UpdatedAt,
                TorrentTaskColumn::ErrMsg,
                TorrentTaskColumn::RetryCount,
                TorrentTaskColumn::Progress,
            ]);

        // 2. 添加状态和用户筛选，利用索引
        query = query.filter(TorrentTaskColumn::UserId.eq(user_id));
        if let Some(status) = status {
            query = query.filter(TorrentTaskColumn::DownloadStatus.eq(status));
        }

        // 3. 使用索引的第二个字段排序
        query = query.order_by_desc(TorrentTaskColumn::UpdatedAt);

        // 4. 优化连接顺序，使用正确的连接条件
        let tasks = query
            // 首先连接 episode_download_tasks，使用 ref_torrent_info_hash_idx
            .join(
                JoinType::InnerJoin,
                TorrentTasks::belongs_to(EpisodeTasks)
                    .from(TorrentTaskColumn::InfoHash)
                    .to(EpisodeTaskColumn::RefTorrentInfoHash)
                    .into(),
            )
            // 然后连接 torrents，使用主键
            .join(
                JoinType::InnerJoin,
                TorrentTasks::belongs_to(Torrents)
                    .from(TorrentTaskColumn::InfoHash)
                    .to(TorrentColumn::InfoHash)
                    .into(),
            )
            // 最后连接 bangumi，使用主键
            .join(
                JoinType::InnerJoin,
                EpisodeTasks::belongs_to(Bangumis)
                    .from(EpisodeTaskColumn::BangumiId)
                    .to(BangumiColumn::Id)
                    .into(),
            )
            // 添加需要的其他字段
            .column(BangumiColumn::Name)
            .column_as(BangumiColumn::Id, "bangumi_id")
            .column(EpisodeTaskColumn::EpisodeNumber)
            .column_as(TorrentColumn::Title, "file_name")
            .column_as(TorrentColumn::Size, "file_size")
            // 分页
            .offset(offset)
            .limit(limit)
            .into_model::<DownloadTask>()
            .all(db)
            .await?;

        Ok(tasks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[tokio::test]
    #[ignore]
    async fn test_query_downloads_info() -> Result<()> {
        dotenv::dotenv().ok();
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::DEBUG)
            .with_target(true)
            .init();
        let db = Db::from_env().await?;
        let downloads = db
            .query_downloads_info(0, 10, Some(DownloadStatus::Completed))
            .await?;
        println!("{:?}", downloads);
        Ok(())
    }
}
