use async_trait::async_trait;
use std::collections::HashMap;
use std::path::PathBuf;
use crate::errors::Result;
use crate::{DownloadInfo, FileInfo, RemoteTaskStatus, ThirdPartyDownloader, Tid, resource::Resource};
use model::sea_orm_active_enums::ResourceType;
use crate::config::GenericConfig;

/// NoopDownloader 
/// 用于在未配置任何真实下载器时支撑后端启动。
/// 它允许系统进入“仅订阅模式”，并对下载操作返回明确的未配置提示。
pub struct NoopDownloader {
    config: GenericConfig,
}

impl NoopDownloader {
    pub fn new() -> Self {
        let mut config = GenericConfig::default();
        config.priority = 0; // 最低优先级
        Self { config }
    }
}

#[async_trait]
impl ThirdPartyDownloader for NoopDownloader {
    fn name(&self) -> &'static str {
        "subscription_only"
    }

    async fn add_task(
        &self,
        _user_id: Option<i32>,
        _resource: Resource,
        _dir: PathBuf,
    ) -> Result<(Option<Tid>, Option<String>)> {
        // 返回成功但带有“未配置”提示，防止系统崩溃
        Ok((None, Some("当前处于仅订阅模式，请在设置中配置下载器以启用下载功能".to_string())))
    }

    async fn list_tasks(
        &self,
        _user_id: Option<i32>,
        _tid: &[Tid],
    ) -> Result<HashMap<Tid, RemoteTaskStatus>> {
        Ok(HashMap::new())
    }

    async fn list_files(
        &self,
        _user_id: Option<i32>,
        _tid: &Tid,
        _result: Option<String>,
    ) -> Result<Vec<FileInfo>> {
        Ok(vec![])
    }

    async fn dl_file(&self, _user_id: Option<i32>, _file_id: &str, _ua: &str) -> Result<DownloadInfo> {
        Err(crate::errors::Error::TaskNotFound("未配置下载器，无法获取下载链接".into()))
    }

    async fn cancel_task(&self, _user_id: Option<i32>, _tid: &Tid) -> Result<()> {
        Ok(())
    }

    async fn remove_task(
        &self,
        _user_id: Option<i32>,
        _tid: &Tid,
        _result: Option<String>,
        _remove_files: bool,
    ) -> Result<()> {
        Ok(())
    }

    async fn pause_task(&self, _user_id: Option<i32>, _tid: &Tid) -> Result<()> {
        Ok(())
    }

    async fn resume_task(&self, _user_id: Option<i32>, _tid: &Tid) -> Result<()> {
        Ok(())
    }

    fn supports_resource_type(&self, _resource_type: ResourceType) -> bool {
        false
    }

    fn recommended_resource_type(&self) -> ResourceType {
        ResourceType::TorrentURL
    }

    fn config(&self) -> &GenericConfig {
        &self.config
    }
}
