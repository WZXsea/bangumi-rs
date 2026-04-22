use std::{collections::HashMap, path::PathBuf, sync::Arc, time::Duration};

use crate::{
    DownloadInfo, Downloader, DownloaderInfo, FileInfo, RemoteTaskStatus, Store,
    ThirdPartyDownloader, Tid,
    config::Config,
    dlrs::{Dlrs, assigned_dlr},
    errors::{Error, Result},
    metrics,
    resource::Resource,
    stm::{Context, Event, TaskDL},
};
use async_trait::async_trait;
use chrono::Local;
use model::{
    sea_orm_active_enums::{DownloadStatus, ResourceType},
    torrent_download_tasks::Model,
};
use statig::awaitable::InitializedStateMachine;
use tokio::sync::{broadcast, mpsc, oneshot, RwLock};
use tracing::{debug, error, info, warn};

pub type Tx = (i32, String, Event);

#[derive(Clone)]
pub struct Actor {
    tx: mpsc::UnboundedSender<Tx>,
    store: Arc<Box<dyn Store>>,
    dlrs: Vec<Arc<Box<dyn ThirdPartyDownloader>>>,
    dynamic_dlrs: Arc<RwLock<HashMap<(i32, String), Arc<Box<dyn ThirdPartyDownloader>>>>>,
    notify_tx: broadcast::Sender<crate::Event>,
    config: Config,
}

impl Actor {
    pub fn new(
        store: Box<dyn Store>,
        config: Config,
        dlrs: Vec<Arc<Box<dyn ThirdPartyDownloader>>>,
    ) -> Result<Self> {
        let (notify_tx, _) = broadcast::channel(config.event_queue_size);
        Ok(Self {
            tx: mpsc::unbounded_channel().0,
            store: Arc::new(store),
            config,
            notify_tx,
            dlrs,
            dynamic_dlrs: Arc::new(RwLock::new(HashMap::new())),
        })
    }

    pub async fn spawn(&mut self) -> Result<()> {
        let (tx, rx) = mpsc::unbounded_channel();
        self.tx = tx;

        {
            let actor = self.clone();
            tokio::spawn(async move {
                actor.run_loop(rx).await;
            });
        }

        self.recover().await?;

        {
            let actor = self.clone();
            tokio::spawn(async move {
                let mut ticker = actor.config.retry_tick();
                loop {
                    ticker.tick().await;

                    actor
                        .auto_retry()
                        .await
                        .inspect_err(|e| {
                            error!("处理重试队列失败: {}", e);
                        })
                        .ok();
                }
            });
        }

        {
            let actor = self.clone();
            tokio::spawn(async move {
                let mut ticker = actor.config.sync_tick();
                loop {
                    ticker.tick().await;
                    actor.sync_all().await;
                }
            });
        }

        Ok(())
    }

    pub async fn run_loop(&self, mut tx_rx: mpsc::UnboundedReceiver<Tx>) {
        let noop = crate::thirdparty::noop_impl::NoopDownloader::new();
        let best_dlr = match self.static_dlrs().best() {
            Ok(d) => d,
            Err(_) => {
                warn!("未检测到有效的静态下载器，系统已切换至“仅订阅模式”运行。启动后请在设置中配置下载器以解除限制。");
                &noop
            }
        };
        let mut ctx = Context::uninit(best_dlr);
        let mut stm = TaskDL::new(&**self.store, &self.dlrs, &mut ctx, &self.notify_tx).await;
        let dlrs = Dlrs::from(&self.dlrs);

        while let Some(tx) = tx_rx.recv().await {
            if let Event::Shutdown(tx) = tx.2 {
                let _ = tx.send(());
                break;
            }

            self.execute(&mut stm, tx, &dlrs)
                .await
                .inspect_err(|e| {
                    error!("处理事件失败: {}", e);
                })
                .ok();
        }
    }

    async fn execute(
        &self,
        stm: &mut InitializedStateMachine<TaskDL<'_>>,
        tx: Tx,
        _dlrs: &Dlrs<'_>,
    ) -> Result<()> {
        let (user_id, info_hash, mut event) = tx;

        let mut init = true;
        loop {
            let task = self
                .store
                .list_by_hashes(user_id, &[info_hash.clone()])
                .await?
                .first()
                .cloned()
                .ok_or(Error::TaskNotFound(info_hash.clone()))?;

            let tdl = match self.get_dlr(user_id, &task.downloader).await {
                Ok(dlr) => dlr,
                Err(e) => {
                    // 如果是移除操作，即使找不到配置好的下载器，也应当允许从数据库强行删除，防止产生僵尸记录
                    if let Event::Remove(_) = event {
                        warn!("获取下载器失败: {}，但由于是删除操作，系统将强行清理数据库中的记录: {}", e, info_hash);
                        let _ = self.store.delete(user_id, &info_hash).await;
                        return Ok(());
                    }
                    return Err(e);
                }
            };

            let mut ctx = Context {
                user_id: task.user_id,
                tid: Tid::from(task.tid()),
                info_hash: &task.info_hash,
                task: Some(&task),
                tdl: tdl.as_ref().as_ref(),
                next_event: None,
            };

            // 这里是为了复用状态机，避免状态机在处理事件时，状态发生变化
            // 所以需要先初始化状态机
            if init {
                stm.handle_with_context(&Event::Init(task.download_status.clone()), &mut ctx)
                    .await;
                init = false;
            }

            stm.handle_with_context(&event, &mut ctx).await;

            if let Some(next) = ctx.next_event {
                event = next;
            } else {
                break;
            }
        }

        Ok(())
    }

    async fn recover(&self) -> Result<()> {
        info!("正在启动任务自动恢复程序...");
        let pending = self
            .store
            .list_by_status(&[DownloadStatus::Pending])
            .await?;

        info!("发现 {} 个待处理任务，正在尝试重放事件...", pending.len());
        for task in pending {
            let resource_res = self
                .store
                .load_resource(task.user_id, &task.info_hash)
                .await;

            let resource = match resource_res {
                Ok(Some(r)) => r,
                Ok(None) => {
                    warn!("任务恢复跳过：数据库中找不到 Hash 为 {} 的资源记录", task.info_hash);
                    continue;
                }
                Err(e) => {
                    error!("加载任务资源失败 (Hash: {}): {}", task.info_hash, e);
                    continue;
                }
            };

            info!("成功恢复任务: {} 到待处理队列", task.info_hash);
            self.tx
                .send((task.user_id, task.info_hash.clone(), Event::Start(resource)))
                .inspect_err(|e| {
                    error!("恢复任务到队列失败: {} - {}", task.info_hash, e);
                })
                .ok();
        }
        Ok(())
    }

    async fn auto_retry(&self) -> Result<()> {
        let now = Local::now().naive_utc();

        let tasks = self
            .store
            .list_by_status(&[DownloadStatus::Retrying])
            .await?;

        if tasks.is_empty() {
            return Ok(());
        }
        for task in tasks.iter() {
            if now < task.next_retry_at {
                continue;
            }
            self.retry(task.user_id, &task.info_hash).await?;
        }
        Ok(())
    }

    pub async fn shutdown(&self) -> Result<()> {
        let (tx, rx) = oneshot::channel();
        self.tx.send((0, String::new(), Event::Shutdown(tx)))?;
        let _ = tokio::time::timeout(Duration::from_secs(60), rx)
            .await
            .map_err(|_| Error::ShutdownTimeout)?;
        Ok(())
    }

    fn dlrs_info(&self) -> Vec<DownloaderInfo> {
        self.static_dlrs().info()
    }

    fn static_dlrs(&self) -> Dlrs<'_> {
        Dlrs::from(&self.dlrs)
    }

    async fn get_dlr(&self, user_id: i32, raw_dlr_name: &str) -> Result<Arc<Box<dyn ThirdPartyDownloader>>> {
        let dlr_name = if raw_dlr_name.starts_with("alist_") {
            raw_dlr_name.replacen("_", ":", 1)
        } else {
            raw_dlr_name.to_string()
        };
        let name = assigned_dlr(&dlr_name);
        let cache_key = (user_id, name.to_string());

        // 1. First Priority: Check dynamic cache for per-user instance
        {
            let cache = self.dynamic_dlrs.read().await;
            if let Some(dlr) = cache.get(&cache_key) {
                return Ok(dlr.clone());
            }
        }

        // 2. Second Priority: Instantiate from Database if it's a personal-overridable type (AList)
        if dlr_name.starts_with("alist:") {
            let settings = self.store.get_user_settings(user_id).await?
                .ok_or_else(|| Error::TaskNotFound("该用户未进行任何账号配置".into()))?;

            let tool = match name {
                "alist:qbittorrent" => alist::Tools::Qbittorrent,
                "alist:transmission" => alist::Tools::Transmission,
                "alist:115" => alist::Tools::Pan115,
                "alist:pikpak" => alist::Tools::PikPak,
                _ => return Err(Error::DownloaderNotFound(dlr_name.to_string())),
            };
            
            let mut dlr_config = crate::config::GenericConfig::default();
            if let Some(download_dir) = settings.alist_download_dir {
                dlr_config.download_dir = PathBuf::from(download_dir);
            }

            let dlr = crate::thirdparty::alist_factory::create_downloader(
                self.store.clone(),
                dlr_config,
                tool,
                settings.alist_public_url,
            ).await?;

            let dlr: Arc<Box<dyn ThirdPartyDownloader>> = Arc::new(Box::new(dlr));
            {
                let mut cache = self.dynamic_dlrs.write().await;
                cache.insert(cache_key, dlr.clone());
            }
            return Ok(dlr);
        }

        // 3. Last Priority (Fallback): Only for non-AList system downloaders
        if let Some(dlr) = self.dlrs.iter().find(|d| d.name() == name) {
            return Ok(dlr.clone());
        }

        Err(Error::DownloaderNotFound(dlr_name.to_string()))
    }
}

/// 同步所有下载器任务状态
impl Actor {
    pub async fn sync_all(&self) {
        let tstats = [
            DownloadStatus::Downloading,
            DownloadStatus::Pending,
            DownloadStatus::Paused,
        ];

        let tasks = match self.store.list_by_status(&tstats).await {
            Ok(tasks) => tasks,
            Err(e) => {
                error!("无法获取需要同步的任务状态: {}", e);
                return;
            }
        };

        if tasks.is_empty() {
            return;
        }

        info!("需要同步状态的任务数量: {}", tasks.len());

        // 根据下载器分组
        let mut dlr_with_tasks = HashMap::new();
        for task in tasks.iter() {
            let dlr = assigned_dlr(&task.downloader);
            dlr_with_tasks
                .entry((task.user_id, dlr))
                .or_insert_with(Vec::new)
                .push(task);
        }

        // 同步每个下载器
        for ((user_id, dlr), tasks) in dlr_with_tasks.iter() {
            self.sync_single(*user_id, dlr, tasks)
                .await
                .inspect_err(|e| {
                    error!("同步下载器:({}) 任务状态失败: {}", dlr, e);
                })
                .ok();
        }
    }

    async fn sync_single(&self, user_id: i32, dlr_name: &str, ltasks: &[&Model]) -> Result<()> {
        let dlr = self.get_dlr(user_id, dlr_name).await?;
        if ltasks.is_empty() {
            return Ok(());
        }

        let tids: Vec<Tid> = ltasks.iter().map(|t| Tid::from(t.tid())).collect();
        let rtasks = dlr.list_tasks(Some(user_id), &tids).await?;

        for ltask in ltasks {
            let ih = ltask.info_hash.clone();
            let tid = Tid::from(ltask.tid());

            self.sync_task(dlr.as_ref().as_ref(), ltask, &rtasks, &tid, &ih)?;
        }

        debug!("同步远程任务状态完成");
        Ok(())
    }

    fn sync_task(
        &self,
        dlr: &dyn ThirdPartyDownloader,
        ltask: &Model,
        rtasks: &HashMap<Tid, RemoteTaskStatus>,
        tid: &Tid,
        ih: &str,
    ) -> Result<()> {
        let (st, err_msg, res, progress) = self.detect_task_status(ltask, rtasks, tid, ih);

        if st != ltask.download_status {
            self.handle_status_change(ltask.user_id, ih, &ltask.download_status, &st, err_msg, res, progress)?;
        } else if progress != ltask.progress && matches!(st, DownloadStatus::Downloading | DownloadStatus::Pending) {
             self.tx.send((ltask.user_id, ih.to_string(), Event::Synced(st, progress)))?;
        }

        self.chk_task_timeout(dlr, ltask, ih)
    }

    fn detect_task_status(
        &self,
        ltask: &Model,
        rtasks: &HashMap<Tid, RemoteTaskStatus>,
        tid: &Tid,
        ih: &str,
    ) -> (DownloadStatus, Option<String>, Option<String>, f64) {
        if let Some(rtask) = rtasks.get(tid) {
            debug!("发现远程任务: info_hash={}", ih);
            (
                rtask.status.clone(),
                rtask.err_msg.clone(),
                rtask.result.clone(),
                rtask.progress,
            )
        } else if ltask.download_status == DownloadStatus::Pending {
            // 本地任务还没被处理，可能在队列中排队
            (DownloadStatus::Pending, None, None, 0.0)
        } else {
            // 这里的场景是，本地任务已经被处理，但远程任务不存在
            warn!("任务在下载器中不存在: {}", ih);
            (
                DownloadStatus::Failed,
                Some("任务在下载器中不存在".to_string()),
                None,
                0.0,
            )
        }
    }

    fn handle_status_change(
        &self,
        user_id: i32,
        ih: &str,
        old_st: &DownloadStatus,
        new_st: &DownloadStatus,
        err_msg: Option<String>,
        res: Option<String>,
        progress: f64,
    ) -> Result<()> {
        match new_st {
            DownloadStatus::Completed => {
                self.tx.send((user_id, ih.to_string(), Event::Completed(res)))?;
            }
            DownloadStatus::Cancelled => {
                self.tx.send((user_id, ih.to_string(), Event::Cancel))?;
            }
            DownloadStatus::Failed => {
                let err = err_msg.unwrap_or_default();
                self.tx
                    .send((user_id, ih.to_string(), Event::Failed(ih.to_string(), err)))?;
            }
            DownloadStatus::Paused | DownloadStatus::Downloading => {
                info!("远程任务被手动暂停或恢复: info_hash={}", ih);
                self.tx
                    .send((user_id, ih.to_string(), Event::Synced(new_st.clone(), progress)))?;
            }
            _ => {
                warn!(
                    "未处理的任务状态: info_hash={}, local_status={:?}, remote_status={:?}, err_msg={:?}",
                    ih, old_st, new_st, err_msg
                );
            }
        }

        Ok(())
    }

    fn chk_task_timeout(
        &self,
        dlr: &dyn ThirdPartyDownloader,
        task: &Model,
        ih: &str,
    ) -> Result<()> {
        if !matches!(
            task.download_status,
            DownloadStatus::Pending | DownloadStatus::Downloading | DownloadStatus::Paused
        ) {
            return Ok(());
        }

        let now = Local::now().naive_utc();
        let elapse = now - task.updated_at;

        if elapse > dlr.config().download_timeout {
            self.tx.send((
                task.user_id,
                ih.to_string(),
                Event::Failed(ih.to_string(), "下载超时".to_string()),
            ))?;
        }

        Ok(())
    }
}

#[async_trait]
impl Downloader for Actor {
    async fn add_task(
        &self,
        user_id: i32,
        resource: Resource,
        dir: PathBuf,
        dlr_name: Option<String>,
        allow_fallback: bool,
    ) -> Result<()> {
        let info_hash = resource.info_hash();

        let dlr_name_str = if let Some(name) = dlr_name {
            name
        } else {
            self.static_dlrs().best()?.name().to_string()
        };

        self.store
            .create(user_id, &resource, dir, dlr_name_str, allow_fallback)
            .await?;

        self.tx
            .send((user_id, info_hash.to_owned(), Event::Start(resource)))?;

        Ok(())
    }

    async fn list_tasks(&self, user_id: i32, info_hashes: &[String]) -> Result<Vec<Model>> {
        let tasks = self.store.list_by_hashes(user_id, info_hashes).await?;
        Ok(tasks)
    }

    async fn cancel_task(&self, user_id: i32, info_hash: &str) -> Result<()> {
        self.tx.send((user_id, info_hash.to_string(), Event::Cancel))?;
        Ok(())
    }

    async fn metrics(&self) -> metrics::Metrics {
        let tasks = self
            .store
            .list_by_status(&[
                DownloadStatus::Downloading,
                DownloadStatus::Pending,
                DownloadStatus::Retrying,
            ])
            .await;
        if let Ok(tasks) = tasks {
            metrics::Metrics {
                num_of_tasks: tasks.len(),
            }
        } else {
            metrics::Metrics { num_of_tasks: 0 }
        }
    }

    async fn subscribe(&self) -> broadcast::Receiver<crate::Event> {
        self.notify_tx.subscribe()
    }

    async fn retry(&self, user_id: i32, info_hash: &str) -> Result<()> {
        self.tx.send((user_id, info_hash.to_string(), Event::Retry))?;
        Ok(())
    }

    async fn remove_task(&self, user_id: i32, info_hash: &str, remove_files: bool) -> Result<()> {
        self.tx
            .send((user_id, info_hash.to_string(), Event::Remove(remove_files)))?;
        Ok(())
    }

    async fn list_files(&self, user_id: i32, info_hash: &str) -> Result<Vec<FileInfo>> {
        debug!("列出文件: info_hash={}", info_hash);

        let task = self
            .store
            .list_by_hashes(user_id, &[info_hash.to_string()])
            .await?
            .first()
            .cloned()
            .ok_or_else(|| Error::TaskNotFound(info_hash.to_string()))?;

        let tid = Tid::from(task.tid());
        let dlr = self.get_dlr(user_id, &task.downloader).await?;
        let mut result = dlr.list_files(Some(user_id), &tid, task.context.clone()).await?;

        for file in result.iter_mut() {
            file.file_id = format!("{}-{}", dlr.name(), file.file_id);
        }

        Ok(result)
    }

    async fn download_file(&self, user_id: i32, file_id: &str, ua: &str) -> Result<DownloadInfo> {
        debug!("下载文件: file_id={}, ua={}", file_id, ua);

        let (dlr_name, file_id) = file_id
            .split_once('-')
            .ok_or_else(|| Error::InvalidFileId(file_id.to_string()))?;

        let dlr = self.get_dlr(user_id, dlr_name).await?;
        let result = dlr.dl_file(Some(user_id), file_id, ua).await;

        if let Err(ref e) = result {
            warn!("下载文件失败: file_id={}, 错误: {}", file_id, e);
        } else {
            debug!("下载文件成功: file_id={}", file_id);
        }

        result
    }

    async fn pause_task(&self, user_id: i32, info_hash: &str) -> Result<()> {
        self.tx.send((user_id, info_hash.to_string(), Event::Pause))?;
        Ok(())
    }

    async fn resume_task(&self, user_id: i32, info_hash: &str) -> Result<()> {
        self.tx.send((user_id, info_hash.to_string(), Event::Resume))?;
        Ok(())
    }

    async fn clear_cache(&self, user_id: i32) {
        let mut cache = self.dynamic_dlrs.write().await;
        cache.retain(|k, _| k.0 != user_id);
    }

    fn supports_resource_type(&self, resource_type: ResourceType) -> bool {
        for dlr in self.dlrs.iter() {
            if dlr.supports_resource_type(resource_type.clone()) {
                return true;
            }
        }
        false
    }

    fn recommended_resource_type(&self) -> ResourceType {
        self.static_dlrs()
            .best()
            .map(|d| d.recommended_resource_type())
            .unwrap_or(ResourceType::TorrentURL)
    }

    fn dlrs(&self) -> Vec<DownloaderInfo> {
        self.dlrs_info()
    }

    fn take_dlr(&self, dlr: &str) -> Option<&dyn ThirdPartyDownloader> {
        self.static_dlrs().take(dlr)
    }
}
