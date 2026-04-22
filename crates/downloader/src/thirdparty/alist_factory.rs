use crate::errors::{Error, Result};
use crate::{
    AccessType, DownloadInfo, FileInfo, RemoteTaskStatus, ThirdPartyDownloader, Tid, config,
    context::TorrentContext, resource::Resource,
};
use anyhow::Context;
use async_trait::async_trait;
use lru::LruCache;
use model::sea_orm_active_enums::{DownloadStatus, ResourceType};
use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    num::NonZero,
    path::PathBuf,
    sync::{Arc, Mutex},
    sync::RwLock,
};
use tracing::{info, debug};

#[derive(Clone)]
pub struct Config {
    pub generic: config::GenericConfig,
    pub file_list_cache_size: usize,
    pub url: String,
    pub username: String,
    pub password: String,
    pub public_url: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            generic: config::GenericConfig {
                max_retry_count: 1,
                retry_min_interval: chrono::Duration::seconds(30),
                retry_max_interval: chrono::Duration::minutes(60),
                download_timeout: chrono::Duration::hours(1),
                delete_task_on_completion: false,
                priority: 0,
                download_dir: PathBuf::from("/downloads"),
            },
            file_list_cache_size: 16,
            url: "http://127.0.0.1:5244".to_string(),
            username: "admin".to_string(),
            password: "123456".to_string(),
            public_url: None,
        }
    }
}

pub async fn create_downloader(
    store: Arc<Box<dyn crate::Store>>,
    config: config::GenericConfig,
    tool: alist::Tools,
    public_url: Option<String>,
) -> Result<impl ThirdPartyDownloader> {
    let config = Config {
        generic: config,
        file_list_cache_size: 16,
        url: String::new(), // 已弃用，改用数据库
        username: String::new(),
        password: String::new(),
        public_url,
    };

    Ok(match tool {
        alist::Tools::Qbittorrent => AlistDownloaderImpl::new(
            store,
            config,
            tool,
            ResourceType::TorrentURL,
            vec![ResourceType::TorrentURL, ResourceType::Magnet],
        ),
        alist::Tools::Transmission => AlistDownloaderImpl::new(
            store.clone(),
            config.clone(),
            tool,
            ResourceType::TorrentURL,
            vec![ResourceType::TorrentURL, ResourceType::Magnet],
        ),
        alist::Tools::Pan115 | alist::Tools::PikPak => AlistDownloaderImpl::new(
            store.clone(),
            config.clone(),
            tool,
            ResourceType::Magnet,
            vec![ResourceType::Magnet],
        ),
    })
}

#[derive(Clone)]
pub struct AlistDownloaderImpl {
    store: Arc<Box<dyn crate::Store>>,
    config: Config,
    client_cache: Arc<RwLock<HashMap<i32, alist::AListClient>>>,
    file_cache: Arc<Mutex<LruCache<String, String>>>,
    tool: alist::Tools,
    recommended_resource_type: ResourceType,
    supports_resource_type: Vec<ResourceType>,
}

impl AlistDownloaderImpl {
    pub fn new(
        store: Arc<Box<dyn crate::Store>>,
        config: Config,
        tool: alist::Tools,
        recommended_resource_type: ResourceType,
        supports_resource_type: Vec<ResourceType>,
    ) -> Self {
        let cache = LruCache::new(NonZero::new(config.file_list_cache_size).unwrap());
        Self {
            store,
            config,
            client_cache: Arc::new(RwLock::new(HashMap::new())),
            file_cache: Arc::new(Mutex::new(cache)),
            tool,
            recommended_resource_type,
            supports_resource_type,
        }
    }

    async fn get_client(&self, user_id: Option<i32>) -> Result<alist::AListClient> {
        let user_id = user_id.ok_or_else(|| Error::AccessDenied("未提供用户 ID，无法获取下载器配置".into()))?;

        // 尝试从缓存中获取
        {
            let cache = self.client_cache.read().unwrap();
            if let Some(client) = cache.get(&user_id) {
                return Ok(client.clone());
            }
        }

        // 缓存中没有，从数据库读取
        debug!("尝试从数据库为用户 {} 加载 Alist 配置", user_id);
        let settings = self.store.get_user_settings(user_id).await?
            .ok_or_else(|| Error::AccessDenied(format!("未找到用户 {} 的下载配置", user_id)))?;

        let url = settings.alist_url.ok_or_else(|| Error::AccessDenied("未配置 Alist 地址".into()))?;
        let username = settings.alist_username.ok_or_else(|| Error::AccessDenied("未配置 Alist 用户名".into()))?;
        let password = settings.alist_password.ok_or_else(|| Error::AccessDenied("未配置 Alist 密码".into()))?;

        let mut client = alist::AListClient::new(url, username, password);
        client.login().await?;

        // 存入缓存
        {
            let mut cache = self.client_cache.write().unwrap();
            cache.insert(user_id, client.clone());
        }

        Ok(client)
    }
}

#[async_trait]
impl ThirdPartyDownloader for AlistDownloaderImpl {
    fn name(&self) -> &'static str {
        match self.tool {
            alist::Tools::Qbittorrent => "alist:qbittorrent",
            alist::Tools::Transmission => "alist:transmission",
            alist::Tools::Pan115 => "alist:115",
            alist::Tools::PikPak => "alist:pikpak",
        }
    }

    async fn add_task(
        &self,
        user_id: Option<i32>,
        resource: Resource,
        dir: PathBuf,
    ) -> Result<(Option<Tid>, Option<String>)> {
        let client = self.get_client(user_id).await?;
        let url = match resource {
            Resource::TorrentURL(url, _) => url,
            Resource::MagnetInfoHash(_) | Resource::MagnetLink(_, _) => {
                resource.magnet().unwrap_or_default()
            }
            _ => {
                return Err(Error::UnsupportedResourceType(resource.get_type()));
            }
        };

        let download_dir_str = self.config.generic.download_dir.to_string_lossy();
        let path = if dir.starts_with(&*download_dir_str) {
            PathBuf::from(dir)
        } else {
            self.config.generic.download_dir.join(dir)
        };

        let request = alist::AddOfflineDownloadTaskRequest {
            urls: vec![url.to_string()],
            path: path.to_string_lossy().to_string(),
            tool: self.tool,
            delete_policy: alist::DeletePolicy::DeleteNever,
        };
        let result = client.add_offline_download_task(request).await?;
        if result.tasks.is_empty() {
            return Err(anyhow::anyhow!("添加任务失败, 没有返回任何结果").into());
        }

        let ctx = TorrentContext {
            dir: path.to_string_lossy().to_string(),
            files: vec![],
        };
        Ok((
            Some(Tid::from(result.tasks.first().unwrap().id.clone())),
            Some(ctx.try_into()?),
        ))
    }

    async fn list_tasks(&self, user_id: Option<i32>, tids: &[Tid]) -> Result<HashMap<Tid, RemoteTaskStatus>> {
        let client = self.get_client(user_id).await?;
        let mut tasks = HashMap::new();
        for tid in tids {
            let task = client
                .get_task_info(alist::TaskType::OfflineDownload, tid.as_str())
                .await?
                .with_context(|| "获取任务信息失败")?;
            let progress = task.progress as f64;
            let (status, err_msg) = map_task_status(task);
            tasks.insert(
                tid.clone(),
                RemoteTaskStatus {
                    status,
                    err_msg,
                    result: None,
                    progress,
                },
            );
        }
        Ok(tasks)
    }

    async fn cancel_task(&self, user_id: Option<i32>, tid: &Tid) -> Result<()> {
        let client = self.get_client(user_id).await?;
        client
            .cancel_task(alist::TaskType::OfflineDownload, tid.as_str())
            .await?;
        client
            .delete_task(alist::TaskType::OfflineDownload, tid.as_str())
            .await?;
        Ok(())
    }

    async fn remove_task(
        &self,
        user_id: Option<i32>,
        tid: &Tid,
        result: Option<String>,
        remove_files: bool,
    ) -> Result<()> {
        let client = self.get_client(user_id).await?;
        if remove_files {
            if let Some(result) = result {
                if let Ok(ctx) = TorrentContext::try_from(result) {
                    info!("清理 Alist 物理路径: {}", ctx.dir);
                    if let Err(e) = client.remove_path(&ctx.dir).await {
                        tracing::error!("清理 Alist 文件失败 (路径: {}): {}", ctx.dir, e);
                    }
                }
            }
        }

        client
            .delete_task(alist::TaskType::OfflineDownload, tid.as_str())
            .await?;
        Ok(())
    }

    async fn pause_task(&self, _user_id: Option<i32>, _tid: &Tid) -> Result<()> {
        info!("alist 不支持暂停任务");
        Ok(())
    }

    async fn resume_task(&self, _user_id: Option<i32>, _tid: &Tid) -> Result<()> {
        info!("alist 不支持恢复任务");
        Ok(())
    }

    async fn list_files(&self, user_id: Option<i32>, tid: &Tid, result: Option<String>) -> Result<Vec<FileInfo>> {
        let client = self.get_client(user_id).await?;
        let ctx = result.context(Error::NoDownloadResult(tid.to_string()))?;
        let ctx = TorrentContext::try_from(ctx)?;
        
        // 规范化路径，防止重复的前缀拼接
        let download_dir_str = self.config.generic.download_dir.to_string_lossy().trim_end_matches('/').to_string();
        let list_path = if ctx.dir.starts_with(&download_dir_str) {
            ctx.dir.clone()
        } else {
            self.config.generic.download_dir.join(&ctx.dir).to_string_lossy().to_string()
        };

        let files = client
            .list_recursive_files(&list_path, None::<String>, false, Some(10))
            .await?;
        let files = files
            .files
            .iter()
            .filter(|file| !file.file.is_dir)
            .map(|file| {
                let mut hasher = DefaultHasher::new();
                file.full_path.hash(&mut hasher);
                let file_id = hasher.finish().to_string();
                let fi = FileInfo {
                    file_id: file_id.clone(),
                    file_name: file.file.name.clone(),
                    file_size: file.file.size as usize,
                    is_dir: false,
                };

                {
                    let mut file_cache = self.file_cache.lock().unwrap();
                    file_cache.put(file_id.clone(), file.full_path.clone());
                }
                fi
            })
            .collect();
        Ok(files)
    }

    async fn dl_file(&self, user_id: Option<i32>, file_id: &str, _ua: &str) -> Result<DownloadInfo> {
        let file_path = {
            let mut file_cache = self.file_cache.lock().unwrap();
            file_cache.get(file_id).cloned()
        };

        if let Some(file_path) = file_path {
            let client = self.get_client(user_id).await?;
            let file = client
                .get_file(&file_path, None::<String>)
                .await?
                .ok_or(Error::FileNotFound(file_path))?;
            let mut url = file.raw_url.clone();
            
            // 如果配置了公网访问地址，尝试替换 AList 返回的内网 IP 地址
            if let Some(public_url) = &self.config.public_url {
                let public_url = public_url.trim_end_matches('/');
                // AList 的路径通常以 /p/ (预览) 或 /d/ (下载) 开头
                if let Some(pos) = url.find("/p/") {
                    url = format!("{}{}", public_url, &url[pos..]);
                } else if let Some(pos) = url.find("/d/") {
                    url = format!("{}{}", public_url, &url[pos..]);
                }
            }

            let download_info = DownloadInfo {
                url,
                access_type: AccessType::Redirect,
            };

            Ok(download_info)
        } else {
            return Err(Error::FileNotFound(file_path.unwrap_or_default()));
        }
    }

    fn supports_resource_type(&self, resource_type: ResourceType) -> bool {
        self.supports_resource_type.contains(&resource_type)
    }

    fn recommended_resource_type(&self) -> ResourceType {
        self.recommended_resource_type.clone()
    }

    fn config(&self) -> &config::GenericConfig {
        &self.config.generic
    }
}

fn map_task_status(task: alist::TaskInfo) -> (DownloadStatus, Option<String>) {
    match task.state {
        alist::TaskState::Errored | alist::TaskState::Failed | alist::TaskState::Failing => (
            DownloadStatus::Failed,
            Some(format!("下载失败: {}", task.error.unwrap_or_default())),
        ),
        alist::TaskState::Succeeded => (DownloadStatus::Completed, None),
        alist::TaskState::Canceling | alist::TaskState::Canceled => {
            (DownloadStatus::Cancelled, None)
        }
        _ => (DownloadStatus::Downloading, None),
    }
}
