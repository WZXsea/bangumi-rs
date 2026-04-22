use anyhow::Result;
use server::config::{Config, Writer};
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<(Config, Box<dyn Writer>)> {
    let config = toml::from_str::<Config>(std::fs::read_to_string(path.as_ref())?.as_str())?;
    let writer = Box::new(ConfigWriter::new(path.as_ref().to_path_buf()));
    Ok((config, writer))
}

#[derive(Clone)]
pub struct ConfigWriter {
    path: PathBuf,
}

impl ConfigWriter {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl Writer for ConfigWriter {
    fn write(&self, config: &Config) -> Result<()> {
        let config_str = toml::to_string(config)?;
        
        // 使用 OpenOptions 以 Truncate 模式打开原文件，直接覆盖写入
        // 这在 Docker 单文件挂载环境下是唯一稳健的方案，避免了 rename 导致的 EBUSY 错误
        use std::fs::OpenOptions;
        let mut file = OpenOptions::new()
            .write(true)
            .truncate(true)
            .create(true)
            .open(&self.path)?;
            
        file.write_all(config_str.as_bytes())?;
        file.sync_all()?;
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_validate() {
        let (config, _) = load_from_file("../../config.example.toml").unwrap();
        config.validate().unwrap();
    }
}
