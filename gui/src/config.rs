use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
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
    write_state: Arc<Mutex<u64>>,
    next_seq: Arc<AtomicU64>,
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
            write_state: Arc::new(Mutex::new(0)),
            next_seq: Arc::new(AtomicU64::new(0)),
        })
    }

    /// Loads configuration from `path`, falling back to defaults if the file is corrupted or unreadable.
    /// When `path` exists and fails to parse, a `.corrupted` copy is preserved alongside it for diagnosis.
    pub fn load_or_default(path: PathBuf) -> Self {
        match Self::new(path.clone()) {
            Ok(config) => config,
            Err(err) => {
                tracing::error!(
                    "failed to load config from {}, using defaults: {err:?}",
                    path.display()
                );
                if path.is_file() {
                    let backup_path = diagnostic_backup_path(&path);
                    if let Err(backup_err) = fs::copy(&path, &backup_path) {
                        tracing::warn!(
                            "failed to preserve corrupted config backup at {}: {backup_err:?}",
                            backup_path.display()
                        );
                    }
                }
                Self {
                    path,
                    inner: ConfigInner::default(),
                    write_state: Arc::new(Mutex::new(0)),
                    next_seq: Arc::new(AtomicU64::new(0)),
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
        let write_state = self.write_state.clone();
        let seq = self.next_seq.fetch_add(1, Ordering::SeqCst) + 1;
        thread::spawn(move || {
            let mut last_written_seq = write_state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if seq <= *last_written_seq {
                _ = sender.send(Ok(()));
                return;
            }
            tracing::debug!("saving config file to {}", path.display());
            let result = write_atomic(&path, &output, seq);
            if result.is_ok() {
                *last_written_seq = seq;
            }
            _ = sender.send(result);
        });
        receiver
    }
}

fn diagnostic_backup_path(path: &Path) -> PathBuf {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("config.toml");
    path.with_file_name(format!("{file_name}.corrupted"))
}

fn temp_config_path(path: &Path, seq: u64) -> PathBuf {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("config.toml");
    path.with_file_name(format!("{file_name}.{}.{seq}.tmp", std::process::id()))
}

fn write_atomic(path: &Path, contents: &str, seq: u64) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).context("creating config directory")?;
    }
    let tmp_path = temp_config_path(path, seq);
    let write_result = (|| -> anyhow::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)
            .context("creating temporary config file")?;
        file.write_all(contents.as_bytes())
            .context("writing temporary config file")?;
        file.sync_all().context("syncing temporary config file")?;
        drop(file);
        fs::rename(&tmp_path, path).context("replacing config file")?;
        Ok(())
    })();
    if write_result.is_err() {
        let _ = fs::remove_file(&tmp_path);
    }
    write_result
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
    fn corrupted_config_file_preserves_original_and_diagnostic_backup() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("openscq30-gui-config.toml");
        let corrupted = "not = [valid toml";
        fs::write(&path, corrupted).unwrap();

        assert!(Config::new(path.clone()).is_err());

        let mut config = Config::load_or_default(path.clone());
        assert_eq!(config.get(), &ConfigInner::default());
        assert_eq!(fs::read_to_string(&path).unwrap(), corrupted);
        let backup_path = diagnostic_backup_path(&path);
        assert_eq!(fs::read_to_string(&backup_path).unwrap(), corrupted);

        // Even after a subsequent save overwrites the live config, the diagnostic backup remains.
        let receiver = config.modify(|inner| inner.theme = AppTheme::Light);
        futures::executor::block_on(receiver).unwrap().unwrap();
        assert_eq!(fs::read_to_string(&backup_path).unwrap(), corrupted);
        assert_eq!(Config::new(path).unwrap().get().theme, AppTheme::Light);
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

        let leftover_temps = fs::read_dir(path.parent().unwrap())
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(".tmp"))
            .count();
        assert_eq!(leftover_temps, 0);

        let reloaded = Config::new(path).unwrap();
        assert_eq!(reloaded.get().preferred_language.as_deref(), Some("de"));
        assert_eq!(reloaded.get().theme, AppTheme::Dark);
    }

    #[test]
    fn repeated_and_rapid_saves_replace_existing_destination_in_order() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("openscq30-gui-config.toml");

        let mut config = Config::load_or_default(path.clone());
        let r1 = config.modify(|inner| {
            inner.preferred_language = Some("fr".to_owned());
            inner.theme = AppTheme::Light;
        });
        let r2 = config.modify(|inner| {
            inner.preferred_language = Some("es".to_owned());
            inner.theme = AppTheme::Dark;
        });
        let r3 = config.modify(|inner| {
            inner.preferred_language = Some("ja".to_owned());
            inner.theme = AppTheme::System;
        });

        futures::executor::block_on(r1).unwrap().unwrap();
        futures::executor::block_on(r2).unwrap().unwrap();
        futures::executor::block_on(r3).unwrap().unwrap();

        let reloaded = Config::new(path.clone()).unwrap();
        assert_eq!(reloaded.get().preferred_language.as_deref(), Some("ja"));
        assert_eq!(reloaded.get().theme, AppTheme::System);

        let leftover_temps = fs::read_dir(dir.path())
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(".tmp"))
            .count();
        assert_eq!(leftover_temps, 0);
    }

    #[test]
    fn existing_valid_config_is_preserved_when_replacement_fails() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("openscq30-gui-config.toml");

        let mut config = Config::load_or_default(path.clone());
        let initial = config.modify(|inner| {
            inner.preferred_language = Some("en".to_owned());
            inner.theme = AppTheme::Dark;
        });
        futures::executor::block_on(initial).unwrap().unwrap();

        // Hold read-only attribute on Windows so replacement fails, and verify the existing valid
        // file and its contents remain intact with no leftover .tmp files.
        let mut perms = fs::metadata(&path).unwrap().permissions();
        perms.set_readonly(true);
        fs::set_permissions(&path, perms).unwrap();

        #[cfg(windows)]
        {
            let failed_save = config.modify(|inner| {
                inner.preferred_language = Some("fr".to_owned());
                inner.theme = AppTheme::Light;
            });
            assert!(futures::executor::block_on(failed_save).unwrap().is_err());
        }

        // Also test write_atomic directly against a directory path where rename always fails.
        let blocked_dir = dir.path().join("blocked");
        fs::create_dir_all(&blocked_dir).unwrap();
        assert!(write_atomic(&blocked_dir, "theme = \"light\"\n", 99).is_err());
        assert!(!temp_config_path(&blocked_dir, 99).exists());

        // Restore writable permissions on `path` before tempdir cleanup and verify original config is intact.
        let mut reset_perms = fs::metadata(&path).unwrap().permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        reset_perms.set_readonly(false);
        fs::set_permissions(&path, reset_perms).unwrap();

        let reloaded = Config::new(path).unwrap();
        assert_eq!(reloaded.get().preferred_language.as_deref(), Some("en"));
        assert_eq!(reloaded.get().theme, AppTheme::Dark);
    }
}
