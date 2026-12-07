use std::{str::FromStr, sync::LazyLock};

use i18n_embed::{
    DefaultLocalizer, LanguageLoader, Localizer,
    fluent::{FluentLanguageLoader, fluent_language_loader},
    unic_langid::LanguageIdentifier,
};
use rust_embed::RustEmbed;

/// Applies the requested language(s) to requested translations from the `fl!()` macro.
pub fn init(requested_languages: &[LanguageIdentifier]) {
    if let Err(why) = localizer().select(requested_languages) {
        eprintln!("error while loading fluent localizations: {why}");
    }
}

// Get the `Localizer` to be used for localizing this library.
#[must_use]
pub fn localizer() -> Box<dyn Localizer> {
    Box::from(DefaultLocalizer::new(&*LANGUAGE_LOADER, &Localizations))
}

#[derive(RustEmbed)]
#[folder = "i18n/"]
struct Localizations;

pub fn languages() -> impl Iterator<Item = (LanguageIdentifier, String)> {
    language_identifiers().map(|identifier| {
        let name = language_name(&identifier);
        (identifier, name)
    })
}

fn language_identifiers() -> impl Iterator<Item = LanguageIdentifier> {
    Localizations::iter()
        .map(|path| {
            path.split_once('/')
                .map(|it| it.0.to_string())
                .unwrap_or(path.to_string())
        })
        .map(|language| {
            LanguageIdentifier::from_str(&language)
                .expect("language dirs should be valid language identifiers")
        })
}

// TODO consider doing this at build time so we don't need to load every single language at runtime
fn language_name(identifier: &LanguageIdentifier) -> String {
    let loader = FluentLanguageLoader::new("openscq30-gui", identifier.to_owned());
    loader
        .load_languages(&Localizations, std::slice::from_ref(identifier))
        .unwrap();
    if loader.has("language-name") {
        loader.get("language-name")
    } else {
        identifier.to_string()
    }
}

pub static LANGUAGE_LOADER: LazyLock<FluentLanguageLoader> = LazyLock::new(|| {
    let loader: FluentLanguageLoader = fluent_language_loader!();

    loader
        .load_fallback_language(&Localizations)
        .expect("Error while loading fallback language");

    loader
});

/// Request a localized string by ID from the i18n/ directory.
#[macro_export]
macro_rules! fl {
    ($message_id:literal) => {{
        i18n_embed_fl::fl!($crate::i18n::LANGUAGE_LOADER, $message_id)
    }};

    ($message_id:literal, $($args:stmt),*) => {{
        i18n_embed_fl::fl!($crate::i18n::LANGUAGE_LOADER, $message_id, $($args), *)
    }};
}

pub use fl;

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use super::*;

    fn parse_keys_and_vars(ftl: &str) -> (Vec<String>, HashMap<String, HashSet<String>>) {
        let mut keys = Vec::new();
        let mut vars: HashMap<String, HashSet<String>> = HashMap::new();
        let mut current: Option<String> = None;
        for line in ftl.lines() {
            if line.trim().is_empty() || line.trim_start().starts_with('#') {
                continue;
            }
            if !line.starts_with(' ')
                && !line.starts_with('\t')
                && let Some((k, v)) = line.split_once('=')
            {
                let key = k.trim().to_string();
                keys.push(key.clone());
                vars.insert(key.clone(), extract_vars(v));
                current = Some(key);
            } else if let Some(ref cur) = current {
                vars.entry(cur.clone())
                    .or_default()
                    .extend(extract_vars(line));
            }
        }
        (keys, vars)
    }

    fn extract_vars(s: &str) -> HashSet<String> {
        let mut out = HashSet::new();
        let bytes = s.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'$' {
                let start = i + 1;
                let mut end = start;
                while end < bytes.len()
                    && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_')
                {
                    end += 1;
                }
                if end > start {
                    out.insert(s[start..end].to_string());
                }
                i = end;
            } else {
                i += 1;
            }
        }
        out
    }

    #[test]
    fn languages_doesnt_panic() {
        let langs: Vec<_> = languages().collect();
        assert!(langs.iter().any(|(id, _)| id.language.as_str() == "en"));
        assert!(langs.iter().any(|(id, _)| id.language.as_str() == "ar"));
    }

    #[test]
    fn all_gui_locales_have_complete_keys_valid_syntax_and_matching_vars() {
        let en_file = Localizations::get("en/openscq30-gui.ftl").expect("missing en ftl");
        let en_text = std::str::from_utf8(en_file.data.as_ref()).unwrap();
        let (en_keys, en_vars) = parse_keys_and_vars(en_text);
        let en_unique: HashSet<&String> = en_keys.iter().collect();
        assert_eq!(en_keys.len(), en_unique.len(), "duplicate keys in en");

        for (id, _) in languages() {
            let path = format!("{id}/openscq30-gui.ftl");
            let file =
                Localizations::get(&path).unwrap_or_else(|| panic!("missing ftl file for {id}"));
            let text = std::str::from_utf8(file.data.as_ref()).unwrap();
            let (keys, vars) = parse_keys_and_vars(text);

            let unique: HashSet<&String> = keys.iter().collect();
            assert_eq!(
                keys.len(),
                unique.len(),
                "duplicate keys found in locale {id}"
            );

            for key in &en_keys {
                assert!(
                    unique.contains(key),
                    "locale {id} is missing required key '{key}'"
                );
                assert_eq!(
                    vars.get(key),
                    en_vars.get(key),
                    "placeholder variable mismatch in locale {id} for key '{key}'"
                );
            }

            // Ensure FluentLanguageLoader parses and loads without error
            let loader = FluentLanguageLoader::new("openscq30-gui", id.clone());
            loader
                .load_languages(&Localizations, std::slice::from_ref(&id))
                .unwrap_or_else(|e| panic!("Fluent syntax/load error for {id}: {e}"));
        }
    }
}
