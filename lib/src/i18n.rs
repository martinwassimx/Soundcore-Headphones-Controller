use std::sync::LazyLock;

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
pub(crate) fn localizer() -> Box<dyn Localizer> {
    Box::from(DefaultLocalizer::new(&*LANGUAGE_LOADER, &Localizations))
}

#[derive(RustEmbed)]
#[folder = "i18n/"]
struct Localizations;

pub(crate) static LANGUAGE_LOADER: LazyLock<FluentLanguageLoader> = LazyLock::new(|| {
    let loader: FluentLanguageLoader = fluent_language_loader!();

    loader
        .load_fallback_language(&Localizations)
        .expect("Error while loading fallback language");

    loader
});

/// Request a localized string by ID from the i18n/ directory.
macro_rules! fl {
    ($message_id:literal) => {{
        i18n_embed_fl::fl!($crate::i18n::LANGUAGE_LOADER, $message_id)
    }};

    ($message_id:literal, $($args:stmt),*) => {{
        i18n_embed_fl::fl!($crate::i18n::LANGUAGE_LOADER, $message_id, $($args), *)
    }};
}
pub(crate) use fl;

#[cfg(test)]
mod tests {
    use std::{collections::HashSet, str::FromStr};

    use i18n_embed::unic_langid::LanguageIdentifier;

    use super::*;

    fn parse_keys(ftl: &str) -> Vec<String> {
        ftl.lines()
            .filter(|l| {
                !l.trim().is_empty()
                    && !l.trim_start().starts_with('#')
                    && !l.starts_with(' ')
                    && !l.starts_with('\t')
            })
            .filter_map(|l| l.split_once('=').map(|(k, _)| k.trim().to_string()))
            .collect()
    }

    #[test]
    fn english_and_arabic_lib_locales_are_complete_and_valid() {
        let en_file = Localizations::get("en/openscq30-lib.ftl").expect("missing en lib ftl");
        let en_keys = parse_keys(std::str::from_utf8(en_file.data.as_ref()).unwrap());
        let en_unique: HashSet<&String> = en_keys.iter().collect();
        assert_eq!(en_keys.len(), en_unique.len(), "duplicate keys in lib en");

        let ar_file = Localizations::get("ar/openscq30-lib.ftl").expect("missing ar lib ftl");
        let ar_keys = parse_keys(std::str::from_utf8(ar_file.data.as_ref()).unwrap());
        let ar_unique: HashSet<&String> = ar_keys.iter().collect();
        assert_eq!(ar_keys.len(), ar_unique.len(), "duplicate keys in lib ar");

        for key in &en_keys {
            assert!(
                ar_unique.contains(key),
                "Arabic lib locale (ar) is missing required key '{key}'"
            );
        }

        for path in Localizations::iter() {
            if let Some((lang, _)) = path.split_once('/') {
                let id = LanguageIdentifier::from_str(lang).unwrap();
                let loader = FluentLanguageLoader::new("openscq30-lib", id.clone());
                loader
                    .load_languages(&Localizations, std::slice::from_ref(&id))
                    .unwrap_or_else(|e| panic!("Fluent syntax/load error for lib {lang}: {e}"));
            }
        }
    }
}
