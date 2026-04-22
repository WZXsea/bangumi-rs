use std::{collections::HashSet, path::Path, sync::Arc};

use actix_web::{
    HttpRequest, HttpResponse, get, post,
    web::{self, Json},
};
use anyhow::Context;
use dict::DictCode;
use downloader::AccessType;
use model::sea_orm_active_enums::{BgmKind, State, SubscribeStatus};
use parser::{Language, VideoResolution};
use sea_orm::{Condition, prelude::Expr};
use tracing::instrument;

use crate::{
    config::Config,
    model::{
        AddBangumiParams, BangumiListResp, CalendarQuery, DownloadTask, DownloadedFile,
        DownloaderInfo, FileType, Metrics, MikanSearchResultItem, ProcessMetrics,
        QueryBangumiParams, QueryDownloadTask, TMDBMetadata, TMDBSeason, UpdateMDBParams,
        VersionInfo, DeleteTorrentTaskParams, BatchDeleteTorrentTaskParams,
    },
};
use crate::{
    error::ServerError,
    model::{Bangumi, Episode, Resp, SubscribeParams, Torrent},
    router::ASSETS_MOUNT_PATH,
    server::AppState,
};

#[get("/api/calendar/season")]
pub async fn current_calendar_season(
    state: web::Data<Arc<AppState>>,
) -> Result<Json<Resp<String>>, ServerError> {
    let calendar_season = state
        .dict
        .get_value(DictCode::CurrentSeasonSchedule)
        .await?
        .unwrap_or_default();

    Ok(Json(Resp::ok(calendar_season)))
}

#[instrument(skip(state))]
#[get("/api/calendar")]
pub async fn calendar(
    state: web::Data<Arc<AppState>>,
    query: web::Query<CalendarQuery>,
    user: crate::auth::AuthedUser,
) -> Result<Json<Resp<Vec<Bangumi>>>, ServerError> {
    use model::bangumi::Column as BangumiColumn;
    use model::bangumi::Entity as Bangumis;
    use model::subscriptions::Column as SubscriptionColumn;
    use model::subscriptions::Entity as Subscriptions;
    use sea_orm::{ColumnTrait, EntityTrait, JoinType, QueryFilter, QueryOrder, QuerySelect};

    let calendar_season = match query.season.as_ref() {
        Some(season) if !season.is_empty() => season.clone(),
        _ => state
            .dict
            .get_value(DictCode::CurrentSeasonSchedule)
            .await?
            .unwrap_or_default(),
    };

    let bangumis = Bangumis::find()
        .select_only()
        // Bangumi 字段
        .column(BangumiColumn::Id)
        .column(BangumiColumn::Name)
        .column(BangumiColumn::Description)
        .column(BangumiColumn::BangumiTvId)
        .column(BangumiColumn::TmdbId)
        .column(BangumiColumn::MikanId)
        .column(BangumiColumn::PosterImageUrl)
        .column(BangumiColumn::AirDate)
        .column(BangumiColumn::AirWeek)
        .column(BangumiColumn::Rating)
        .column(BangumiColumn::EpCount)
        .column(BangumiColumn::CreatedAt)
        .column(BangumiColumn::UpdatedAt)
        .column(BangumiColumn::BackdropImageUrl)
        .column(BangumiColumn::SeasonNumber)
        .column(BangumiColumn::Genres)
        .column(BangumiColumn::Keywords)
        .column(BangumiColumn::OriginalName)
        .column(BangumiColumn::Tagline)
        .column(BangumiColumn::Studio)
        .column(BangumiColumn::Status)
        .column(BangumiColumn::Popularity)
        .column(BangumiColumn::Cast)
        // Subscription 字段
        .column(SubscriptionColumn::SubscribeStatus)
        .column(SubscriptionColumn::StartEpisodeNumber)
        .column(SubscriptionColumn::ResolutionFilter)
        .column(SubscriptionColumn::LanguageFilter)
        .column(SubscriptionColumn::ReleaseGroupFilter)
        .column(SubscriptionColumn::EnforceTorrentReleaseAfterBroadcast)
        .column(SubscriptionColumn::PreferredDownloader)
        .column(SubscriptionColumn::AllowFallback)
        // 联表查询
        .join_rev(
            JoinType::LeftJoin,
            Subscriptions::belongs_to(Bangumis)
                .from(SubscriptionColumn::BangumiId)
                .to(BangumiColumn::Id)
                .on_condition(move |left, _right| {
                    Condition::all()
                        .add(Expr::col((left, SubscriptionColumn::UserId)).eq(user.id))
                })
                .into(),
        )
        // 时间范围过滤
        .filter(BangumiColumn::CalendarSeason.eq(calendar_season))
        .order_by_asc(BangumiColumn::AirDate)
        .into_model::<Bangumi>()
        .all(state.db.conn())
        .await?;

    // 处理图片路径
    let bangumis = bangumis
        .into_iter()
        .map(|mut bangumi| {
            if let Some(image) = &mut bangumi.poster_image_url {
                *image = format!("{}/{}", ASSETS_MOUNT_PATH, image);
            }
            if let Some(image) = &mut bangumi.backdrop_image_url {
                *image = format!("{}/{}", ASSETS_MOUNT_PATH, image);
            }
            bangumi
        })
        .collect();

    Ok(Json(Resp::ok(bangumis)))
}

#[instrument(skip(state), fields(id = %id))]
#[get("/api/bangumi/{id}")]
pub async fn get_bangumi_by_id(
    state: web::Data<Arc<AppState>>,
    id: web::Path<i32>,
    user: crate::auth::AuthedUser,
) -> Result<Json<Resp<Bangumi>>, ServerError> {
    use model::bangumi::Column as BangumiColumn;
    use model::bangumi::Entity as Bangumis;
    use model::subscriptions::Column as SubscriptionColumn;
    use model::subscriptions::Entity as Subscriptions;
    use sea_orm::{ColumnTrait, EntityTrait, JoinType, QueryFilter, QueryOrder, QuerySelect};

    let bangumi = Bangumis::find()
        .select_only()
        // Bangumi 字段
        .column(BangumiColumn::Id)
        .column(BangumiColumn::Name)
        .column(BangumiColumn::Description)
        .column(BangumiColumn::BangumiTvId)
        .column(BangumiColumn::TmdbId)
        .column(BangumiColumn::MikanId)
        .column(BangumiColumn::PosterImageUrl)
        .column(BangumiColumn::AirDate)
        .column(BangumiColumn::AirWeek)
        .column(BangumiColumn::Rating)
        .column(BangumiColumn::EpCount)
        .column(BangumiColumn::CreatedAt)
        .column(BangumiColumn::UpdatedAt)
        .column(BangumiColumn::BackdropImageUrl)
        .column(BangumiColumn::SeasonNumber)
        .column(BangumiColumn::Genres)
        .column(BangumiColumn::Keywords)
        .column(BangumiColumn::OriginalName)
        .column(BangumiColumn::Tagline)
        .column(BangumiColumn::Studio)
        .column(BangumiColumn::Status)
        .column(BangumiColumn::Popularity)
        .column(BangumiColumn::Cast)
        // Subscription 字段
        .column(SubscriptionColumn::SubscribeStatus)
        .column(SubscriptionColumn::StartEpisodeNumber)
        .column(SubscriptionColumn::ResolutionFilter)
        .column(SubscriptionColumn::LanguageFilter)
        .column(SubscriptionColumn::ReleaseGroupFilter)
        .column(SubscriptionColumn::EnforceTorrentReleaseAfterBroadcast)
        .column(SubscriptionColumn::PreferredDownloader)
        .column(SubscriptionColumn::AllowFallback)
        // 联表查询
        .join_rev(
            JoinType::LeftJoin,
            Subscriptions::belongs_to(Bangumis)
                .from(SubscriptionColumn::BangumiId)
                .to(BangumiColumn::Id)
                .on_condition(move |left, _right| {
                    Condition::all()
                        .add(Expr::col((left, SubscriptionColumn::UserId)).eq(user.id))
                })
                .into(),
        )
        .filter(BangumiColumn::Id.eq(id.into_inner()))
        .order_by_asc(BangumiColumn::AirDate)
        .into_model::<Bangumi>()
        .one(state.db.conn())
        .await?;

    match bangumi {
        Some(mut bgm) => {
            if let Some(image) = &mut bgm.poster_image_url {
                *image = format!("{}/{}", ASSETS_MOUNT_PATH, image);
            }
            if let Some(image) = &mut bgm.backdrop_image_url {
                *image = format!("{}/{}", ASSETS_MOUNT_PATH, image);
            }
            Ok(Json(Resp::ok(bgm)))
        }
        None => Err(ServerError::BangumiNotFound),
    }
}

#[instrument(skip(state), fields(id = %id))]
#[get("/api/bangumi/{id}/episodes")]
pub async fn get_bangumi_episodes_by_id(
    state: web::Data<Arc<AppState>>,
    id: web::Path<i32>,
    user: crate::auth::AuthedUser,
) -> Result<Json<Resp<Vec<Episode>>>, ServerError> {
    use model::episode_download_tasks::Column as TaskColumn;
    use model::episode_download_tasks::Entity as Tasks;
    use model::episodes::Column as EpisodeColumn;
    use model::episodes::Entity as Episodes;
    use sea_orm::{ColumnTrait, EntityTrait, JoinType, QueryFilter, QueryOrder, QuerySelect};

    let bangumi_id = id.into_inner();
    let episodes = Episodes::find()
        .select_only()
        // Episodes 字段
        .column(EpisodeColumn::Id)
        .column(EpisodeColumn::BangumiId)
        .column(EpisodeColumn::Number)
        .column(EpisodeColumn::SortNumber)
        .column(EpisodeColumn::Name)
        .column(EpisodeColumn::ImageUrl)
        .column(EpisodeColumn::Description)
        .column(EpisodeColumn::AirDate)
        .column(EpisodeColumn::DurationSeconds)
        .column(EpisodeColumn::Kind)
        .column(EpisodeColumn::CreatedAt)
        .column(EpisodeColumn::UpdatedAt)
        // Tasks 字段
        .column_as(TaskColumn::State, "download_state")
        .column(TaskColumn::RefTorrentInfoHash)
        .column_as(TaskColumn::CreatedAt, "task_created_at")
        .column_as(TaskColumn::UpdatedAt, "task_updated_at")
        // 联表查询
        .join_rev(
            JoinType::LeftJoin,
            Tasks::belongs_to(Episodes) // Define the relationship
                .from(TaskColumn::BangumiId) // from Task table
                .to(EpisodeColumn::BangumiId) // to Episode table
                .on_condition(move |left_table, right_table| {
                    let left = left_table.clone();
                    Condition::all().add(
                        Expr::col((left, TaskColumn::EpisodeNumber))
                            .eq(Expr::col((right_table, EpisodeColumn::Number))),
                    )
                    .add(Expr::col((left_table, TaskColumn::UserId)).eq(user.id))
                })
                .into(),
        )
        .filter(EpisodeColumn::BangumiId.eq(bangumi_id))
        .order_by_asc(EpisodeColumn::Number)
        .into_model::<Episode>()
        .all(state.db.conn())
        .await?;

    Ok(Json(Resp::ok(episodes)))
}

#[instrument(skip(state), fields(id = %id))]
#[post("/api/bangumi/{id}/subscribe")]
pub async fn subscribe_bangumi(
    state: web::Data<Arc<AppState>>,
    id: web::Path<i32>,
    params: Json<SubscribeParams>,
    user: crate::auth::AuthedUser,
) -> Result<Json<Resp<()>>, ServerError> {
    match params.status {
        SubscribeStatus::Subscribed => {
            // 将分辨率字符串转换为VideoResolution枚举列表
            let resolution_filter = params.resolution_filter.as_ref().map(|filter| {
                filter
                    .split(',')
                    .filter_map(|res| {
                        if !res.is_empty() {
                            Some(VideoResolution::from(res.trim()))
                        } else {
                            None
                        }
                    })
                    .collect::<Vec<_>>()
            });

            // 将语言字符串转换为Language枚举列表
            let language_filter = params.language_filter.as_ref().map(|filter| {
                filter
                    .split(',')
                    .filter_map(|lang| {
                        if !lang.is_empty() {
                            Some(Language::from(lang.trim()))
                        } else {
                            None
                        }
                    })
                    .collect::<Vec<_>>()
            });

            state
                .scheduler
                .subscribe(
                    user.id,
                    id.into_inner(),
                    params.start_episode_number,
                    resolution_filter,
                    language_filter,
                    params.release_group_filter.clone(),
                    params.collector_interval,
                    params.metadata_interval,
                    params.enforce_torrent_release_after_broadcast,
                    params.preferred_downloader.clone(),
                    params.allow_fallback,
                )
                .await?;
        }
        SubscribeStatus::None => {
            state.scheduler.unsubscribe(user.id, id.into_inner()).await?;
        }
        _ => {}
    }
    Ok(Json(Resp::ok(())))
}

#[instrument(skip(state), fields(id = %id))]
#[get("/api/bangumi/{id}/delete_download_tasks")]
pub async fn delete_bangumi_download_tasks(
    state: web::Data<Arc<AppState>>,
    id: web::Path<i32>,
    user: crate::auth::AuthedUser,
) -> Result<Json<Resp<()>>, ServerError> {
    let bangumi_id = id.into_inner();
    // 先取消订阅
    state.scheduler.unsubscribe(user.id, bangumi_id).await?;
    state.db.delete_bangumi_download_tasks(user.id, bangumi_id).await?;
    Ok(Json(Resp::ok(())))
}

#[post("/api/download/task/delete")]
pub async fn delete_torrent_task(
    state: web::Data<Arc<AppState>>,
    params: web::Json<DeleteTorrentTaskParams>,
    user: crate::auth::AuthedUser,
) -> Result<Json<Resp<()>>, ServerError> {
    state
        .scheduler
        .get_downloader()
        .remove_task(user.id, &params.info_hash, true)
        .await?;
    Ok(Json(Resp::ok(())))
}

#[post("/api/download/task/batch_delete")]
pub async fn batch_delete_torrent_tasks(
    state: web::Data<Arc<AppState>>,
    params: web::Json<BatchDeleteTorrentTaskParams>,
    user: crate::auth::AuthedUser,
) -> Result<Json<Resp<()>>, ServerError> {
    tracing::info!("执行批量删除任务: 用户ID={}, 数量={}", user.id, params.info_hashes.len());
    let mut success_count = 0;
    let mut fail_count = 0;

    for info_hash in &params.info_hashes {
        if let Err(e) = state.scheduler.get_downloader().remove_task(user.id, info_hash, true).await {
            tracing::warn!("批量删除过程中任务 {} 清理失败: {}，跳过并继续", info_hash, e);
            fail_count += 1;
        } else {
            success_count += 1;
        }
    }

    tracing::info!("批量删除任务完成: 成功={}, 失败={}", success_count, fail_count);
    
    Ok(Json(Resp::ok(())))
}

#[instrument(skip(state), fields(id = %id))]
#[get("/api/bangumi/{id}/torrents")]
pub async fn get_bangumi_torrents_by_id(
    state: web::Data<Arc<AppState>>,
    id: web::Path<i32>,
    user: crate::auth::AuthedUser,
) -> Result<Json<Resp<Vec<Torrent>>>, ServerError> {
    use model::bangumi::Column as BangumiColumn;
    use model::bangumi::Entity as Bangumis;
    use model::file_name_parse_record::Column as ParseColumn;
    use model::file_name_parse_record::Entity as ParseRecord;
    use model::torrent_download_tasks::Column as TaskColumn;
    use model::torrent_download_tasks::Entity as Tasks;
    use model::torrents::Column as TorrentColumn;
    use model::torrents::Entity as Torrents;
    use sea_orm::{ColumnTrait, EntityTrait, JoinType, QueryFilter, QueryOrder, QuerySelect, Condition};

    // 1. 获取番剧的所有剧集信息，找到最小剧集编号
    let bangumi_id = id.into_inner();
    let bangumi = Bangumis::find()
        .filter(BangumiColumn::Id.eq(bangumi_id))
        .one(state.db.conn())
        .await?
        .ok_or(ServerError::BangumiNotFound)?;

    let min_ep = bangumi.ep_start_number;

    // 2. 获取种子信息及其解析结果
    let mut torrents = Torrents::find()
        .select_only()
        .column(TorrentColumn::InfoHash)
        .column(TorrentColumn::Title)
        .column(TorrentColumn::Size)
        .column(TorrentColumn::Magnet)
        .column(TorrentColumn::PubDate)
        // 文件名解析信息
        .column(ParseColumn::ReleaseGroup)
        .column(ParseColumn::SeasonNumber)
        .column(ParseColumn::EpisodeNumber)
        .column(ParseColumn::Language)
        .column(ParseColumn::VideoResolution)
        .column(ParseColumn::ParserStatus)
        // 下载任务信息
        .column(TaskColumn::DownloadStatus)
        .column(TaskColumn::Downloader)
        .column_as(TaskColumn::CreatedAt, "task_created_at")
        // Joins
        .join_rev(
            JoinType::LeftJoin,
            ParseRecord::belongs_to(Torrents)
                .from(ParseColumn::FileName)
                .to(TorrentColumn::Title)
                .into(),
        )
        .join_rev(
            JoinType::LeftJoin,
            Tasks::belongs_to(Torrents)
                .from(TaskColumn::InfoHash)
                .to(TorrentColumn::InfoHash)
                .on_condition(move |left, _right| {
                    Condition::all()
                        .add(Expr::col((left, TaskColumn::UserId)).eq(user.id))
                })
                .into(),
        )
        .filter(TorrentColumn::BangumiId.eq(bangumi_id))
        .order_by_desc(TorrentColumn::PubDate)
        .into_model::<Torrent>()
        .all(state.db.conn())
        .await?;

    // 3. 处理剧集编号映射和过滤非法种子
    torrents.retain_mut(|torrent| {
        if let Some(ep) = torrent.episode_number {
            // 剧集修复:
            // 例如: 某些番剧第二季可能从第13集开始,但种子标记为第1集
            // ep_start_number = 13, ep = 1 时:
            // actual_ep = 1 + 13 - 1 = 13,修正为实际的第13集
            // let actual_ep = ep;
            if min_ep > 1 && ep < min_ep {
                let actual_ep = min_ep + ep - 1;
                torrent.episode_number = Some(actual_ep);
            }
        }
        true
    });

    Ok(Json(Resp::ok(torrents)))
}

#[instrument(skip(state), fields(id = %params.0))]
#[get("/api/bangumi/{id}/refresh/{force}")]
pub async fn refresh_bangumi(
    state: web::Data<Arc<AppState>>,
    params: web::Path<(i32, bool)>,
    _user: crate::auth::AuthedUser,
) -> Result<Json<Resp<()>>, ServerError> {
    let (id, force) = params.into_inner();
    state.metadata.request_refresh_metadata(id, force)?;
    // We do not pass user.id to trigger_collection because collection is global
    state.scheduler.trigger_collection(id).await?;
    Ok(Json(Resp::ok(())))
}

#[get("/api/bangumi/{id}/release_groups")]
pub async fn get_bangumi_release_groups(
    state: web::Data<Arc<AppState>>,
    id: web::Path<i32>,
    _user: crate::auth::AuthedUser,
) -> Result<Json<Resp<HashSet<String>>>, ServerError> {
    let bangumi_id = id.into_inner();
    let parse_results = state
        .scheduler
        .collect_torrents_and_parse(bangumi_id)
        .await?;
    let release_groups = parse_results
        .into_iter()
        .filter_map(|result| result.release_group)
        .collect::<HashSet<_>>();
    Ok(Json(Resp::ok(release_groups)))
}

#[get("/api/bangumi/{id}/{episode_number}/downloaded_files")]
pub async fn list_download_files(
    state: web::Data<Arc<AppState>>,
    path: web::Path<(i32, i32)>,
    user: crate::auth::AuthedUser,
) -> Result<Json<Resp<Vec<DownloadedFile>>>, ServerError> {
    use model::episode_download_tasks::Column as TaskColumn;
    use model::episode_download_tasks::Entity as EpisodeDownloadTasks;
    use sea_orm::ColumnTrait;
    use sea_orm::EntityTrait;
    use sea_orm::QueryFilter;
    let (id, episode_number) = path.into_inner();

    let task = EpisodeDownloadTasks::find()
        .filter(TaskColumn::UserId.eq(user.id))
        .filter(TaskColumn::BangumiId.eq(id))
        .filter(TaskColumn::EpisodeNumber.eq(episode_number))
        .filter(TaskColumn::State.eq(State::Downloaded))
        .one(state.db.conn())
        .await?
        .ok_or_else(|| ServerError::Internal(anyhow::anyhow!("剧集未下载")))?;

    // 获取种子信息
    let info_hash = task
        .ref_torrent_info_hash
        .ok_or_else(|| ServerError::Internal(anyhow::anyhow!("种子未找到")))?;

    let files = state
        .scheduler
        .get_downloader()
        .list_files(user.id, &info_hash)
        .await?;

    let mut downloaded_files = Vec::new();
    for file in files {
        if file.is_dir {
            continue;
        }

        // 保存需要使用的值，避免部分移动问题
        let file_name = file.file_name.clone();
        let file_size = file.file_size;

        // 根据文件扩展名判断文件类型
        let file_type = determine_file_type(&file_name);
        if file_type == FileType::Unknown {
            continue;
        }

        downloaded_files.push(DownloadedFile {
            file_id: file.file_id,
            file_name,
            file_size,
            file_type,
        });
    }

    Ok(Json(Resp::ok(downloaded_files)))
}

// 根据文件扩展名判断文件类型
fn determine_file_type(file_name: &str) -> FileType {
    let extension = std::path::Path::new(file_name)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_lowercase());

    match extension {
        Some(ext) if VIDEO_EXTENSIONS.contains(&ext.as_str()) => FileType::Video,
        Some(ext) if SUBTITLE_EXTENSIONS.contains(&ext.as_str()) => FileType::Subtitle,
        _ => FileType::Unknown,
    }
}

// 常见的视频和字幕文件扩展名
const VIDEO_EXTENSIONS: &[&str] = &[
    "mp4", "mkv", "avi", "mov", "flv", "wmv", "webm", "ts", "m2ts",
];
const SUBTITLE_EXTENSIONS: &[&str] = &["srt", "ass", "ssa", "vtt", "sub"];

#[get("/api/bangumi/{file_id}/online_watch/{file_name}")]
pub async fn online_watch(
    req: HttpRequest,
    state: web::Data<Arc<AppState>>,
    path: web::Path<(String, String)>,
    user: crate::auth::AuthedUser,
) -> Result<HttpResponse, ServerError> {
    let (file_id, _file_name) = path.into_inner();

    // 获取 User-Agent，如果没有则使用默认值
    let user_agent = req
        .headers()
        .get("User-Agent")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("Unknown Browser");

    // 获取下载信息
    let download_info = state
        .scheduler
        .get_downloader()
        .download_file(user.id, &file_id, user_agent)
        .await?;

    let location = match download_info.access_type {
        AccessType::Redirect => download_info.url,
        AccessType::Forward => Path::new("/api/fs/")
            .join(download_info.url)
            .to_string_lossy()
            .to_string(),
    };

    tracing::info!("在线播放成功: {}", location);

    // 构建响应
    Ok(HttpResponse::Found()
        .content_type("text/html; charset=utf-8")
        .append_header(("Referrer-Policy", "no-referrer"))
        .append_header((
            "Cache-Control",
            "max-age=0, no-cache, no-store, must-revalidate",
        ))
        .append_header(("Location", location.clone()))
        .body(format!(r#"<a href="{url}">Found</a>"#, url = location)))
}

#[get("/api/bangumi/{bangumi_id}/{episode_number}/manual_select_torrent/{info_hash}")]
pub async fn manual_select_torrent(
    state: web::Data<Arc<AppState>>,
    path: web::Path<(i32, i32, String)>,
    user: crate::auth::AuthedUser,
) -> Result<Json<Resp<()>>, ServerError> {
    let (bangumi_id, episode_number, info_hash) = path.into_inner();
    state
        .scheduler
        .manual_select_episode_torrent(user.id, bangumi_id, episode_number, &info_hash)
        .await?;
    Ok(Json(Resp::ok(())))
}

#[get("/api/downloads/{bangumi_id}/{episode_number}/retry")]
pub async fn retry_download_task(
    state: web::Data<Arc<AppState>>,
    path: web::Path<(i32, i32)>,
    user: crate::auth::AuthedUser,
) -> Result<Json<Resp<()>>, ServerError> {
    let (bangumi_id, episode_number) = path.into_inner();
    state
        .scheduler
        .retry_task(user.id, bangumi_id, episode_number)
        .await?;
    Ok(Json(Resp::ok(())))
}

#[post("/api/downloads")]
pub async fn list_download_tasks(
    state: web::Data<Arc<AppState>>,
    params: Json<QueryDownloadTask>,
    user: crate::auth::AuthedUser,
) -> Result<Json<Resp<Vec<DownloadTask>>>, ServerError> {
    let downloads = state
        .db
        .query_downloads_info(user.id, params.offset, params.limit, params.status.clone())
        .await?;

    Ok(Json(Resp::ok(downloads)))
}

#[get("/api/calendar/refresh/{force}")]
pub async fn refresh_calendar(
    state: web::Data<Arc<AppState>>,
    query: web::Query<CalendarQuery>,
    force: web::Path<bool>,
) -> Result<Json<Resp<()>>, ServerError> {
    let force = force.into_inner();
    let season = query.season.as_ref().filter(|s| !s.is_empty()).cloned();
    state.metadata.request_refresh_calendar(season, force)?;
    Ok(Json(Resp::ok(())))
}

#[get("/health")]
pub async fn health() -> Result<Json<Resp<()>>, ServerError> {
    Ok(Json(Resp::ok(())))
}

#[post("/api/bangumi/{bangumi_id}/mdb/update")]
pub async fn update_bangumi_mdb(
    state: web::Data<Arc<AppState>>,
    params: Json<UpdateMDBParams>,
) -> Result<Json<Resp<()>>, ServerError> {
    state
        .metadata
        .update_bangumi_mdb(
            params.bangumi_id,
            params.tmdb_id,
            params.mikan_id,
            params.bangumi_tv_id,
            params.season_number,
            params.kind.clone(),
        )
        .await?;
    Ok(Json(Resp::ok(())))
}

#[get("/api/mikan/search/{name}")]
pub async fn seach_bangumi_at_mikan(
    state: web::Data<Arc<AppState>>,
    name: web::Path<String>,
) -> Result<Json<Resp<Vec<MikanSearchResultItem>>>, ServerError> {
    let name = name.into_inner();
    let result = state
        .metadata
        .fetcher()
        .search_bangumi_at_mikan(&name)
        .await?;
    let items = result
        .into_iter()
        .map(|item| MikanSearchResultItem {
            id: item.id,
            title: item.title,
            image_url: item.image_url,
            bangumi_tv_id: item.bangumi_tv_id,
        })
        .collect();
    Ok(Json(Resp::ok(items)))
}

#[post("/api/bangumi/add")]
pub async fn add_bangumi(
    state: web::Data<Arc<AppState>>,
    params: Json<AddBangumiParams>,
) -> Result<Json<Resp<i32>>, ServerError> {
    let params = params.into_inner();
    state
        .metadata
        .request_add_bangumi(
            params.title,
            params.mikan_id,
            params.bgm_tv_id,
            params.tmdb_id,
        )
        .await?;
    let bangumi = state
        .db
        .get_bangumi_by_mikan_id(params.mikan_id)
        .await?
        .context("番剧添加失败，找不到")?;
    state.metadata.request_refresh_metadata(bangumi.id, true)?;
    Ok(Json(Resp::ok(bangumi.id)))
}

#[get("/api/tmdb/search/{name}")]
pub async fn seach_bangumi_at_tmdb(
    state: web::Data<Arc<AppState>>,
    name: web::Path<String>,
) -> Result<Json<Resp<Vec<TMDBMetadata>>>, ServerError> {
    let name = name.into_inner();
    let tv_shows = state
        .metadata
        .fetcher()
        .seach_bangumi_at_tmdb(&name)
        .await?;
    let mut metadatas = Vec::new();
    for tv_show in tv_shows {
        let mut metadata = TMDBMetadata {
            id: tv_show.inner.id,
            name: tv_show.inner.name,
            poster_image_url: tv_show
                .inner
                .poster_path
                .map(|path| format!("/api/tmdb/image/{}", path.trim_start_matches('/'))),
            air_date: tv_show.inner.first_air_date,
            description: tv_show.inner.overview,
            kind: BgmKind::Anime,
            seasons: Vec::new(),
        };
        for season in tv_show.seasons {
            metadata.seasons.push(TMDBSeason {
                number: season.inner.season_number,
                name: season.inner.name,
                air_date: season.inner.air_date,
                ep_count: season.episode_count,
            });
        }
        metadatas.push(metadata);
    }

    let movies = state.metadata.fetcher().seach_movie_at_tmdb(&name).await?;
    for movie in movies {
        let metadata = TMDBMetadata {
            id: movie.inner.id,
            name: movie.inner.title,
            poster_image_url: movie
                .inner
                .poster_path
                .map(|path| format!("/api/tmdb/image/{}", path.trim_start_matches('/'))),
            air_date: movie.inner.release_date,
            description: Some(movie.inner.overview),
            kind: BgmKind::Movie,
            seasons: Vec::new(),
        };
        metadatas.push(metadata);
    }
    Ok(Json(Resp::ok(metadatas)))
}

#[get("/api/tmdb/image/{path}")]
pub async fn tmdb_image_proxy(
    state: web::Data<Arc<AppState>>,
    path: web::Path<String>,
) -> Result<HttpResponse, ServerError> {
    let path = path.into_inner();
    let response = state
        .metadata
        .fetcher()
        .download_image_from_tmdb_as_response(&path)
        .await?;
    let bytes = response.bytes().await?;
    Ok(HttpResponse::Ok()
        .content_type("image/jpeg")
        .append_header(("Cache-Control", "public, max-age=86400")) // 1天缓存
        .body(bytes))
}

#[get("/api/metrics")]
pub async fn metrics(state: web::Data<Arc<AppState>>) -> Result<Json<Resp<Metrics>>, ServerError> {
    let scheduler_metrics = state.scheduler.metrics().await;
    let downloader_metrics = state.scheduler.get_downloader().metrics().await;

    let mut sys = sysinfo::System::new();
    let pid = sysinfo::Pid::from(std::process::id() as usize);

    sys.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::Some(&[pid]),
        true,
        sysinfo::ProcessRefreshKind::nothing().with_memory(),
    );

    let process = if let Some(process) = sys.process(pid) {
        ProcessMetrics {
            used: process.memory(),
            run_time_sec: process.run_time(),
        }
    } else {
        ProcessMetrics {
            used: 0,
            run_time_sec: 0,
        }
    };
    let metadata_metrics = state.metadata.metrics().await;

    Ok(Json(Resp::ok(Metrics {
        scheduler: scheduler_metrics,
        downloader: downloader_metrics,
        process,
        metadata: metadata_metrics,
    })))
}

#[get("/api/config")]
pub async fn get_config(
    state: web::Data<Arc<AppState>>,
) -> Result<Json<Resp<Config>>, ServerError> {
    let config = state.config.read().unwrap();
    Ok(Json(Resp::ok(config.clone())))
}

#[post("/api/config")]
pub async fn update_config(
    state: web::Data<Arc<AppState>>,
    body: Json<Config>,
) -> Result<Json<Resp<()>>, ServerError> {
    let mut config = state.config.write().unwrap();
    let new_config = body.into_inner();
    match new_config.validate() {
        Ok(_) => {
            *config = new_config;
            state.config_writer.write(&config)?;
        }
        Err(e) => return Err(ServerError::Internal(e)),
    }
    Ok(Json(Resp::ok(())))
}

#[instrument(skip(state))]
#[post("/api/bangumi/list")]
pub async fn list_bangumi(
    state: web::Data<Arc<AppState>>,
    params: Json<QueryBangumiParams>,
    user: crate::auth::AuthedUser,
) -> Result<Json<Resp<BangumiListResp>>, ServerError> {
    use model::bangumi::Column as BangumiColumn;
    use model::bangumi::Entity as Bangumis;
    use model::subscriptions::Column as SubscriptionColumn;
    use model::subscriptions::Entity as Subscriptions;
    use sea_orm::PaginatorTrait;
    use sea_orm::{
        ColumnTrait, Condition, EntityTrait, JoinType, QueryFilter, QueryOrder, QuerySelect,
    };

    // 构建查询条件
    let mut condition = Condition::all();

    // 添加名称过滤条件
    if let Some(name) = &params.name {
        condition = condition.add(BangumiColumn::Name.like(format!("%{}%", name)));
    } else {
        // 添加订阅状态过滤条件
        if let Some(status) = &params.status {
            condition = condition.add(SubscriptionColumn::SubscribeStatus.eq(status.clone()));
        }

        // 添加季度过滤条件
        if let Some(season) = &params.calendar_season {
            condition = condition.add(BangumiColumn::CalendarSeason.eq(season.clone()));
        }

        // 添加流派过滤条件 (基于 JSON 字符串的模糊匹配)
        if let Some(genres) = &params.genres {
            for genre in genres {
                condition = condition.add(BangumiColumn::Genres.like(format!("%\"{}\"%", genre)));
            }
        }

        // 添加关键词过滤条件
        if let Some(keywords) = &params.keywords {
            for keyword in keywords {
                condition = condition.add(BangumiColumn::Keywords.like(format!("%\"{}\"%", keyword)));
            }
        }
    }

    // 查询总条数
    let total = Bangumis::find()
        .join_rev(
            JoinType::LeftJoin,
            Subscriptions::belongs_to(Bangumis)
                .from(SubscriptionColumn::BangumiId)
                .to(BangumiColumn::Id)
                .on_condition(move |left, _right| {
                    Condition::all()
                        .add(Expr::col((left, SubscriptionColumn::UserId)).eq(user.id))
                })
                .into(),
        )
        .filter(condition.clone())
        .count(state.db.conn())
        .await?;

    // 查询分页数据
    let bangumis = Bangumis::find()
        .select_only()
        // Bangumi 字段
        .column(BangumiColumn::Id)
        .column(BangumiColumn::Name)
        .column(BangumiColumn::Description)
        .column(BangumiColumn::BangumiTvId)
        .column(BangumiColumn::TmdbId)
        .column(BangumiColumn::MikanId)
        .column(BangumiColumn::PosterImageUrl)
        .column(BangumiColumn::AirDate)
        .column(BangumiColumn::AirWeek)
        .column(BangumiColumn::Rating)
        .column(BangumiColumn::EpCount)
        .column(BangumiColumn::CreatedAt)
        .column(BangumiColumn::UpdatedAt)
        .column(BangumiColumn::BackdropImageUrl)
        .column(BangumiColumn::SeasonNumber)
        .column(BangumiColumn::Genres)
        .column(BangumiColumn::Keywords)
        .column(BangumiColumn::OriginalName)
        .column(BangumiColumn::Tagline)
        .column(BangumiColumn::Studio)
        .column(BangumiColumn::Status)
        .column(BangumiColumn::Popularity)
        .column(BangumiColumn::Cast)
        // Subscription 字段
        .column(SubscriptionColumn::SubscribeStatus)
        .column(SubscriptionColumn::StartEpisodeNumber)
        .column(SubscriptionColumn::ResolutionFilter)
        .column(SubscriptionColumn::LanguageFilter)
        .column(SubscriptionColumn::ReleaseGroupFilter)
        .column(SubscriptionColumn::EnforceTorrentReleaseAfterBroadcast)
        .column(SubscriptionColumn::PreferredDownloader)
        .column(SubscriptionColumn::AllowFallback)
        // 联表查询
        .join_rev(
            JoinType::LeftJoin,
            Subscriptions::belongs_to(Bangumis)
                .from(SubscriptionColumn::BangumiId)
                .to(BangumiColumn::Id)
                .on_condition(move |left, _right| {
                    Condition::all()
                        .add(Expr::col((left, SubscriptionColumn::UserId)).eq(user.id))
                })
                .into(),
        )
        // 应用过滤条件
        .filter(condition)
        // 分页
        .offset(params.offset)
        .limit(params.limit)
        // 排序
        .order_by_desc(BangumiColumn::AirDate)
        .into_model::<Bangumi>()
        .all(state.db.conn())
        .await?;

    // 处理图片路径
    let bangumis = bangumis
        .into_iter()
        .map(|mut bangumi| {
            if let Some(image) = &mut bangumi.poster_image_url {
                *image = format!("{}/{}", ASSETS_MOUNT_PATH, image);
            }
            if let Some(image) = &mut bangumi.backdrop_image_url {
                *image = format!("{}/{}", ASSETS_MOUNT_PATH, image);
            }
            bangumi
        })
        .collect();

    Ok(Json(Resp::ok(BangumiListResp {
        list: bangumis,
        total,
    })))
}

#[get("/api/version")]
pub async fn get_version() -> Result<Json<Resp<VersionInfo>>, ServerError> {
    let version = VersionInfo {
        rustc_version: crate::built_info::RUSTC_VERSION,
        git_version: crate::built_info::GIT_VERSION,
        git_commit_hash: crate::built_info::GIT_COMMIT_HASH,
        build_time: crate::built_info::BUILT_TIME_UTC,
    };
    Ok(Json(Resp::ok(version)))
}

#[get("/api/downloaders")]
pub async fn list_downloaders(
    state: web::Data<Arc<AppState>>,
    _user: crate::auth::AuthedUser,
) -> Result<Json<Resp<Vec<DownloaderInfo>>>, ServerError> {
    let downloaders = state
        .scheduler
        .get_downloader()
        .dlrs()
        .into_iter()
        .map(|d| DownloaderInfo {
            name: d.name,
            priority: d.priority,
        })
        .collect();
    Ok(Json(Resp::ok(downloaders)))
}

#[get("/api/user/settings")]
pub async fn get_user_settings(
    state: web::Data<Arc<AppState>>,
    user: crate::auth::AuthedUser,
) -> Result<Json<Resp<crate::model::UserSettingsDto>>, ServerError> {
    use model::user_settings::Entity as UserSettings;
    use model::user_settings::Column as UserSettingsColumn;
    use sea_orm::{EntityTrait, QueryFilter, ColumnTrait};

    let settings = UserSettings::find()
        .filter(UserSettingsColumn::UserId.eq(user.id))
        .one(state.db.conn())
        .await?;

    let dto = if let Some(s) = settings {
        crate::model::UserSettingsDto {
            alist_url: s.alist_url,
            alist_username: s.alist_username,
            alist_password: s.alist_password,
            alist_download_dir: s.alist_download_dir,
            alist_public_url: s.alist_public_url,
            theme_mode: s.theme_mode,
            primary_color: s.primary_color,
        }
    } else {
        crate::model::UserSettingsDto {
            alist_url: None,
            alist_username: None,
            alist_password: None,
            alist_download_dir: None,
            alist_public_url: None,
            theme_mode: None,
            primary_color: None,
        }
    };
    Ok(Json(Resp::ok(dto)))
}

#[post("/api/user/settings")]
pub async fn update_user_settings(
    state: web::Data<Arc<AppState>>,
    user: crate::auth::AuthedUser,
    params: Json<crate::model::UserSettingsDto>,
) -> Result<Json<Resp<()>>, ServerError> {
    use model::user_settings::Entity as UserSettings;
    use model::user_settings::Column as UserSettingsColumn;
    use sea_orm::{ActiveModelTrait, Set, EntityTrait, QueryFilter, ColumnTrait};

    let settings = UserSettings::find()
        .filter(UserSettingsColumn::UserId.eq(user.id))
        .one(state.db.conn())
        .await?;

    let now = chrono::Local::now().naive_utc();
    if let Some(s) = settings {
        let mut active_model: model::user_settings::ActiveModel = s.into();
        active_model.alist_url = Set(params.alist_url.clone());
        active_model.alist_username = Set(params.alist_username.clone());
        active_model.alist_password = Set(params.alist_password.clone());
        active_model.alist_download_dir = Set(params.alist_download_dir.clone());
        active_model.alist_public_url = Set(params.alist_public_url.clone());
        active_model.theme_mode = Set(params.theme_mode.clone());
        active_model.primary_color = Set(params.primary_color.clone());
        active_model.updated_at = Set(now);
        active_model.update(state.db.conn()).await?;
    } else {
        let mut active_model = model::user_settings::ActiveModel {
            user_id: Set(user.id),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        };

        if let Some(ref val) = params.alist_url { active_model.alist_url = Set(Some(val.clone())); }
        if let Some(ref val) = params.alist_username { active_model.alist_username = Set(Some(val.clone())); }
        if let Some(ref val) = params.alist_password { active_model.alist_password = Set(Some(val.clone())); }
        if let Some(ref val) = params.alist_download_dir { active_model.alist_download_dir = Set(Some(val.clone())); }
        if let Some(ref val) = params.alist_public_url { active_model.alist_public_url = Set(Some(val.clone())); }
        if let Some(ref val) = params.theme_mode { active_model.theme_mode = Set(Some(val.clone())); }
        if let Some(ref val) = params.primary_color { active_model.primary_color = Set(Some(val.clone())); }

        active_model.insert(state.db.conn()).await?;
    }
    
    // 清除下载器缓存，以便下一次获取时能重新加载最新的凭据
    state.scheduler.get_downloader().clear_cache(user.id).await;

    Ok(Json(Resp::ok(())))
}
