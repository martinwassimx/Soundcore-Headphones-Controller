use cosmic::{Element, iced::alignment, widget};

/// Returns `true` when the currently active UI language is right-to-left (Arabic, Egyptian Arabic, Hebrew).
pub fn is_rtl() -> bool {
    crate::i18n::LANGUAGE_LOADER
        .current_languages()
        .first()
        .is_some_and(|lang| matches!(lang.language.as_str(), "ar" | "arz" | "he"))
}

/// Builds a horizontal `Row` whose visual child order mirrors when `rtl` is `true`.
pub fn dir_row<'a, M>(
    mut items: Vec<Element<'a, M>>,
    rtl: bool,
) -> cosmic::iced::widget::Row<'a, M, cosmic::Theme, cosmic::Renderer> {
    if rtl {
        items.reverse();
    }
    widget::row(items)
}

/// Returns the appropriate back-navigation icon name for the active reading direction.
pub const fn back_icon(rtl: bool) -> &'static str {
    if rtl {
        "go-next-symbolic"
    } else {
        "go-previous-symbolic"
    }
}

/// Returns the horizontal alignment for the start edge (`Right` in RTL, `Left` in LTR).
pub const fn align_start(rtl: bool) -> alignment::Horizontal {
    if rtl {
        alignment::Horizontal::Right
    } else {
        alignment::Horizontal::Left
    }
}

/// Returns the horizontal alignment for the end edge (`Left` in RTL, `Right` in LTR).
pub const fn align_end(rtl: bool) -> alignment::Horizontal {
    if rtl {
        alignment::Horizontal::Left
    } else {
        alignment::Horizontal::Right
    }
}
