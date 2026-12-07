#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

use std::{fs::OpenOptions, path::Path, str::FromStr, sync::Mutex};

use i18n_embed::unic_langid::LanguageIdentifier;
use tracing::level_filters::LevelFilter;
use tracing_subscriber::EnvFilter;

mod add_device;
mod app;
mod config;
mod device_selection;
mod device_settings;
pub mod eq_sharing;
pub mod equalizer_line;
mod i18n;
pub mod icons;
mod openscq30_v1_migration;
mod product_catalog;
pub mod rtl;
mod theme;
mod throttle;
mod utils;
mod warning;

fn init_logging(config_dir: &Path) -> anyhow::Result<()> {
    let env_filter = EnvFilter::builder()
        .with_default_directive(LevelFilter::WARN.into())
        .from_env()?;

    if let Err(err) = std::fs::create_dir_all(config_dir) {
        eprintln!(
            "failed to create log directory {}: {err}",
            config_dir.display()
        );
    }

    let log_path = config_dir.join("openscq30-gui.log");
    match OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&log_path)
    {
        Ok(file) => {
            tracing_subscriber::fmt()
                .with_file(true)
                .with_line_number(true)
                .with_target(true)
                .with_ansi(false)
                .with_writer(Mutex::new(file))
                .with_env_filter(env_filter)
                .pretty()
                .init();
        }
        Err(_) => {
            tracing_subscriber::fmt()
                .with_file(true)
                .with_line_number(true)
                .with_target(true)
                .with_env_filter(env_filter)
                .pretty()
                .init();
        }
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let config_dir = dirs::config_dir()
        .ok_or_else(|| anyhow::anyhow!("failed to find config dir"))?
        .join("openscq30");

    init_logging(&config_dir)?;

    let config = config::Config::load_or_default(config_dir.join("openscq30-gui-config.toml"));

    let requested_languages = {
        let mut requested_languages = i18n_embed::DesktopLanguageRequester::requested_languages();
        if let Some(language) = &config.get().preferred_language {
            match LanguageIdentifier::from_str(language) {
                Ok(language_identifier) => requested_languages.insert(0, language_identifier),
                Err(err) => tracing::warn!(
                    "failed to parse preferred language from config file: {language}, {err:?}"
                ),
            }
        }
        requested_languages
    };

    i18n::init(&requested_languages);
    openscq30_lib::i18n::init(&requested_languages);

    let cosmic_settings = match config.get().theme {
        config::AppTheme::System | config::AppTheme::Dark => {
            cosmic::app::Settings::default().theme(theme::brand_dark_theme())
        }
        config::AppTheme::Light => cosmic::app::Settings::default().theme(cosmic::Theme::light()),
    };
    cosmic::app::run::<app::AppModel>(cosmic_settings, app::AppFlags { config, config_dir })?;

    Ok(())
}
