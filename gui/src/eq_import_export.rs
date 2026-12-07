use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportedEqProfile {
    pub name: String,
    pub volume_adjustments: Vec<f64>,
}

#[derive(Debug, thiserror::Error)]
pub enum EqImportExportError {
    #[error("Failed to read file: {0}")]
    ReadFailed(#[source] std::io::Error),
    #[error("Failed to write file: {0}")]
    WriteFailed(#[source] std::io::Error),
    #[error("Invalid JSON format: {0}")]
    InvalidJson(#[source] serde_json::Error),
    #[error("No equalizer profiles found in file")]
    EmptyProfiles,
    #[error("Profile name cannot be empty")]
    EmptyProfileName,
    #[error("Profile '{0}' has no frequency bands")]
    EmptyBands(String),
    #[error("Profile '{0}' contains invalid non-numeric values")]
    NonFiniteValue(String),
    #[error("No profiles selected to export")]
    NothingToExport,
}

pub fn parse_and_validate_profiles(
    json: &str,
) -> Result<Vec<ExportedEqProfile>, EqImportExportError> {
    let parsed: Vec<ExportedEqProfile> =
        serde_json::from_str(json).map_err(EqImportExportError::InvalidJson)?;
    if parsed.is_empty() {
        return Err(EqImportExportError::EmptyProfiles);
    }

    let mut seen = HashSet::new();
    let mut normalized: Vec<ExportedEqProfile> = Vec::with_capacity(parsed.len());

    for mut profile in parsed {
        let trimmed = profile.name.trim().to_string();
        if trimmed.is_empty() {
            return Err(EqImportExportError::EmptyProfileName);
        }
        if profile.volume_adjustments.is_empty() {
            return Err(EqImportExportError::EmptyBands(trimmed));
        }
        if profile.volume_adjustments.iter().any(|v| !v.is_finite()) {
            return Err(EqImportExportError::NonFiniteValue(trimmed));
        }
        profile.name = trimmed;
        if seen.insert(profile.name.clone()) {
            normalized.push(profile);
        } else if let Some(existing) = normalized.iter_mut().find(|p| p.name == profile.name) {
            *existing = profile;
        }
    }

    Ok(normalized)
}

pub fn read_profiles_from_file(
    path: &Path,
) -> Result<(Vec<ExportedEqProfile>, String), EqImportExportError> {
    let raw = std::fs::read_to_string(path).map_err(EqImportExportError::ReadFailed)?;
    let profiles = parse_and_validate_profiles(&raw)?;
    let canonical_json =
        serde_json::to_string(&profiles).map_err(EqImportExportError::InvalidJson)?;
    Ok((profiles, canonical_json))
}

pub fn write_profiles_to_file(path: &Path, json: &str) -> Result<usize, EqImportExportError> {
    let profiles: Vec<ExportedEqProfile> =
        serde_json::from_str(json).map_err(EqImportExportError::InvalidJson)?;
    if profiles.is_empty() {
        return Err(EqImportExportError::NothingToExport);
    }
    let validated = parse_and_validate_profiles(json)?;
    let pretty =
        serde_json::to_string_pretty(&validated).map_err(EqImportExportError::InvalidJson)?;
    std::fs::write(path, pretty).map_err(EqImportExportError::WriteFailed)?;
    Ok(validated.len())
}

#[cfg(windows)]
pub async fn pick_import_file() -> Option<PathBuf> {
    tokio::task::spawn_blocking(pick_import_file_sync)
        .await
        .ok()
        .flatten()
}

#[cfg(windows)]
pub async fn pick_export_file(default_filename: &str) -> Option<PathBuf> {
    let default_name = default_filename.to_string();
    tokio::task::spawn_blocking(move || pick_export_file_sync(&default_name))
        .await
        .ok()
        .flatten()
}

#[cfg(not(windows))]
pub async fn pick_import_file() -> Option<PathBuf> {
    None
}

#[cfg(not(windows))]
pub async fn pick_export_file(_default_filename: &str) -> Option<PathBuf> {
    None
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn pick_import_file_sync() -> Option<PathBuf> {
    use windows::{
        Win32::UI::Controls::Dialogs::{
            GetOpenFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OPENFILENAMEW,
        },
        core::PCWSTR,
    };

    let mut buffer = vec![0u16; 32768];
    let filter: Vec<u16> = "JSON Files (*.json)\0*.json\0All Files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title = to_wide_null("Import Equalizer Profiles");
    let def_ext = to_wide_null("json");

    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: windows::core::PWSTR(buffer.as_mut_ptr()),
        nMaxFile: buffer.len() as u32,
        lpstrTitle: PCWSTR(title.as_ptr()),
        lpstrDefExt: PCWSTR(def_ext.as_ptr()),
        Flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };

    let ok = unsafe { GetOpenFileNameW(&mut ofn) }.as_bool();
    if !ok {
        return None;
    }
    let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    Some(PathBuf::from(String::from_utf16_lossy(&buffer[..len])))
}

#[cfg(windows)]
fn pick_export_file_sync(default_filename: &str) -> Option<PathBuf> {
    use windows::{
        Win32::UI::Controls::Dialogs::{
            GetSaveFileNameW, OFN_EXPLORER, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OPENFILENAMEW,
        },
        core::PCWSTR,
    };

    let mut buffer = vec![0u16; 32768];
    let default_wide: Vec<u16> = default_filename.encode_utf16().collect();
    let copy_len = default_wide.len().min(buffer.len().saturating_sub(1));
    buffer[..copy_len].copy_from_slice(&default_wide[..copy_len]);

    let filter: Vec<u16> = "JSON Files (*.json)\0*.json\0All Files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title = to_wide_null("Export Equalizer Profiles");
    let def_ext = to_wide_null("json");

    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: windows::core::PWSTR(buffer.as_mut_ptr()),
        nMaxFile: buffer.len() as u32,
        lpstrTitle: PCWSTR(title.as_ptr()),
        lpstrDefExt: PCWSTR(def_ext.as_ptr()),
        Flags: OFN_EXPLORER | OFN_OVERWRITEPROMPT | OFN_NOCHANGEDIR,
        ..Default::default()
    };

    let ok = unsafe { GetSaveFileNameW(&mut ofn) }.as_bool();
    if !ok {
        return None;
    }
    let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    Some(PathBuf::from(String::from_utf16_lossy(&buffer[..len])))
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;

    fn sample_profiles_json() -> String {
        r#"[
            {"name": "Warm Bass", "volumeAdjustments": [4.5, 3.0, 1.5, 0.0, -0.5, 0.5, 1.0, 1.5]},
            {"name": "Studio Flat", "volumeAdjustments": [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]}
        ]"#
        .to_string()
    }

    #[test]
    fn successful_import_and_multiple_profiles() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("profiles.json");
        std::fs::write(&file, sample_profiles_json()).unwrap();

        let (profiles, canonical) = read_profiles_from_file(&file).unwrap();
        assert_eq!(profiles.len(), 2);
        assert_eq!(profiles[0].name, "Warm Bass");
        assert_eq!(profiles[1].name, "Studio Flat");
        assert!(canonical.contains("Warm Bass"));
    }

    #[test]
    fn successful_export_and_reimport_round_trip() {
        let dir = tempdir().unwrap();
        let export_file = dir.path().join("exported.json");

        let count = write_profiles_to_file(&export_file, &sample_profiles_json()).unwrap();
        assert_eq!(count, 2);

        let (reimported, _) = read_profiles_from_file(&export_file).unwrap();
        assert_eq!(reimported.len(), 2);
        assert_eq!(reimported[0].name, "Warm Bass");
        assert_eq!(
            reimported[0].volume_adjustments,
            vec![4.5, 3.0, 1.5, 0.0, -0.5, 0.5, 1.0, 1.5]
        );
    }

    #[test]
    fn import_followed_by_export_preserves_data() {
        let dir = tempdir().unwrap();
        let in_file = dir.path().join("in.json");
        let out_file = dir.path().join("out.json");
        std::fs::write(&in_file, sample_profiles_json()).unwrap();

        let (imported, canonical) = read_profiles_from_file(&in_file).unwrap();
        let exported_count = write_profiles_to_file(&out_file, &canonical).unwrap();
        assert_eq!(exported_count, imported.len());

        let (reloaded, _) = read_profiles_from_file(&out_file).unwrap();
        assert_eq!(imported, reloaded);
    }

    #[test]
    fn rejects_invalid_json() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("bad.json");
        std::fs::write(&file, "{ not valid json").unwrap();

        let err = read_profiles_from_file(&file).unwrap_err();
        assert!(matches!(err, EqImportExportError::InvalidJson(_)));
    }

    #[test]
    fn rejects_invalid_profile_data() {
        let empty_name = r#"[{"name": "   ", "volumeAdjustments": [0.0, 1.0]}]"#;
        assert!(matches!(
            parse_and_validate_profiles(empty_name),
            Err(EqImportExportError::EmptyProfileName)
        ));

        let empty_bands = r#"[{"name": "Broken", "volumeAdjustments": []}]"#;
        assert!(matches!(
            parse_and_validate_profiles(empty_bands),
            Err(EqImportExportError::EmptyBands(_))
        ));
    }

    #[test]
    fn rejects_empty_profiles_on_import_and_export() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("empty.json");
        std::fs::write(&file, "[]").unwrap();
        assert!(matches!(
            read_profiles_from_file(&file),
            Err(EqImportExportError::EmptyProfiles)
        ));

        let out = dir.path().join("out_empty.json");
        assert!(matches!(
            write_profiles_to_file(&out, "[]"),
            Err(EqImportExportError::NothingToExport)
        ));
        assert!(!out.exists());
    }

    #[test]
    fn deduplicates_duplicate_profile_names_keeping_latest() {
        let json = r#"[
            {"name": "Custom", "volumeAdjustments": [1.0, 1.0]},
            {"name": "Custom", "volumeAdjustments": [2.0, 2.0]}
        ]"#;
        let profiles = parse_and_validate_profiles(json).unwrap();
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].volume_adjustments, vec![2.0, 2.0]);
    }

    #[test]
    fn reports_file_read_and_write_failures() {
        let dir = tempdir().unwrap();
        let missing = dir.path().join("does_not_exist.json");
        assert!(matches!(
            read_profiles_from_file(&missing),
            Err(EqImportExportError::ReadFailed(_))
        ));

        let missing_parent = dir.path().join("no_such_dir").join("out.json");
        assert!(matches!(
            write_profiles_to_file(&missing_parent, &sample_profiles_json()),
            Err(EqImportExportError::WriteFailed(_))
        ));
    }
}
