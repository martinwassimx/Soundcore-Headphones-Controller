use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
    thread,
};

use anyhow::Context;
use openscq30_i18n_macros::Translate;
use serde::{Deserialize, Serialize};
use strum::VariantArray;
use tokio::sync::oneshot;

pub struct Config {
    path: PathBuf,
    inner: ConfigInner,
    write_lock: Arc<Mutex<()>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigInner {
    pub preferred_language: Option<String>,
    pub theme: AppTheme,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize, Translate, VariantArray,
)]
#[serde(rename_all = "kebab-case")]
pub enum AppTheme {
    #[default]
    #[translate("system-theme")]
    System,
    #[translate("light-theme")]
    Light,
    #[translate("dark-theme")]
    Dark,
}

impl Config {
    pub fn new(path: PathBuf) -> anyhow::Result<Self> {
        let config_toml = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(err) => match err.kind() {
                std::io::ErrorKind::NotFound => String::new(),
                _ => return Err(anyhow::Error::from(err).context("loading config file")),
            },
        };
        let config_inner: ConfigInner = toml::from_str(&config_toml)?;
        Ok(Self {
            path,
            inner: config_inner,
            write_lock: Arc::new(Mutex::new(())),
        })
    }

    /// Loads configuration from `path`, falling back to defaults if the file is corrupted or unreadable.
    pub fn load_or_default(path: PathBuf) -> Self {
        match Self::new(path.clone()) {
            Ok(config) => config,
            Err(err) => {
                tracing::error!(
                    "failed to load config from {}, using defaults: {err:?}",
                    path.display()
                );
                Self {
                    path,
                    inner: ConfigInner::default(),
                    write_lock: Arc::new(Mutex::new(())),
                }
            }
        }
    }

    pub fn get(&self) -> &ConfigInner {
        &self.inner
    }

    #[must_use]
    pub fn modify(
        &mut self,
        modify: impl Fn(&mut ConfigInner),
    ) -> oneshot::Receiver<anyhow::Result<()>> {
        (modify)(&mut self.inner);
        self.save()
    }

    #[must_use]
    fn save(&self) -> oneshot::Receiver<anyhow::Result<()>> {
        let (sender, receiver) = oneshot::channel();
        let output = match toml::to_string_pretty(&self.inner) {
            Ok(output) => output,
            Err(err) => {
                sender
                    .send(Err(err).context("serializing config file"))
                    .expect("we own the receiver at this point, so the receiver is not closed");
                return receiver;
            }
        };

        let path = self.path.clone();
        let write_lock = self.write_lock.clone();
        thread::spawn(move || {
            let _lock = write_lock
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            tracing::debug!("saving config file to {}", path.display());
            let result = (|| -> anyhow::Result<()> {
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent).context("creating config directory")?;
                }
                let tmp_path = path.with_extension("toml.tmp");
                fs::write(&tmp_path, &output).context("writing temporary config file")?;
                if let Err(err) = fs::rename(&tmp_path, &path) {
                    let _ = fs::remove_file(&tmp_path);
                    return Err(anyhow::Error::from(err).context("replacing config file"));
                }
                Ok(())
            })();
            _ = sender.send(result);
        });
        receiver
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_config_file_uses_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let config = Config::load_or_default(dir.path().join("missing.toml"));
        assert_eq!(config.get(), &ConfigInner::default());
    }

    #[test]
    fn corrupted_config_file_falls_back_to_defaults_without_deleting_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("corrupted.toml");
        fs::write(&path, "not = [valid toml").unwrap();

        assert!(Config::new(path.clone()).is_err());

        let config = Config::load_or_default(path.clone());
        assert_eq!(config.get(), &ConfigInner::default());
        assert!(path.exists());
    }

    #[test]
    fn modify_creates_parent_dirs_and_persists_atomically() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("openscq30-gui-config.toml");

        let mut config = Config::load_or_default(path.clone());
        let receiver = config.modify(|inner| {
            inner.preferred_language = Some("de".to_owned());
            inner.theme = AppTheme::Dark;
        });
        futures::executor::block_on(receiver).unwrap().unwrap();

        assert!(!path.with_extension("toml.tmp").exists());

        let reloaded = Config::new(path).unwrap();
        assert_eq!(reloaded.get().preferred_language.as_deref(), Some("de"));
        assert_eq!(reloaded.get().theme, AppTheme::Dark);
    }
}
