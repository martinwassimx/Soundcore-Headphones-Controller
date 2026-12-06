use cosmic::widget::icon::{self, Handle};
use openscq30_lib::DeviceModel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceCategory {
    OverEarHeadphones,
    TrueWirelessEarbuds,
    OpenEarAudio,
    PortableSpeaker,
    SleepEarbuds,
    Development,
}

impl DeviceCategory {
    pub const fn label(self) -> &'static str {
        match self {
            Self::OverEarHeadphones => "Over-Ear Headphones",
            Self::TrueWirelessEarbuds => "True Wireless Earbuds",
            Self::OpenEarAudio => "Open-Ear Audio",
            Self::PortableSpeaker => "Portable Speaker",
            Self::SleepEarbuds => "Sleep Earbuds",
            Self::Development => "Developer Diagnostic",
        }
    }

    pub fn icon(self) -> Handle {
        let bytes: &'static [u8] = match self {
            Self::OverEarHeadphones => OVER_EAR_SVG,
            Self::TrueWirelessEarbuds => EARBUDS_SVG,
            Self::OpenEarAudio => OPEN_EAR_SVG,
            Self::PortableSpeaker => SPEAKER_SVG,
            Self::SleepEarbuds => SLEEP_SVG,
            Self::Development => DEV_SVG,
        };
        icon::from_svg_bytes(bytes).symbolic(false)
    }
}

pub struct ProductInfo {
    pub model_code: &'static str,
    pub category: DeviceCategory,
    pub summary: &'static str,
}

pub const fn product_info(model: DeviceModel) -> ProductInfo {
    match model {
        DeviceModel::SoundcoreA3004 => ProductInfo {
            model_code: "A3004",
            category: DeviceCategory::OverEarHeadphones,
            summary: "Wireless ANC over-ear headphones",
        },
        DeviceModel::SoundcoreA3005 => ProductInfo {
            model_code: "A3005",
            category: DeviceCategory::OverEarHeadphones,
            summary: "Wireless over-ear headphones",
        },
        DeviceModel::SoundcoreA3027 => ProductInfo {
            model_code: "A3027",
            category: DeviceCategory::OverEarHeadphones,
            summary: "Multi-mode ANC over-ear headphones",
        },
        DeviceModel::SoundcoreA3028 => ProductInfo {
            model_code: "A3028",
            category: DeviceCategory::OverEarHeadphones,
            summary: "Hybrid ANC over-ear headphones",
        },
        DeviceModel::SoundcoreA3029 => ProductInfo {
            model_code: "A3029",
            category: DeviceCategory::OverEarHeadphones,
            summary: "Hybrid ANC over-ear headphones",
        },
        DeviceModel::SoundcoreA3030 => ProductInfo {
            model_code: "A3030",
            category: DeviceCategory::OverEarHeadphones,
            summary: "Multi-mode ANC over-ear headphones",
        },
        DeviceModel::SoundcoreA3031 => ProductInfo {
            model_code: "A3031",
            category: DeviceCategory::OverEarHeadphones,
            summary: "Over-ear wireless headphones",
        },
        DeviceModel::SoundcoreA3033 => ProductInfo {
            model_code: "A3033",
            category: DeviceCategory::OverEarHeadphones,
            summary: "BassUp over-ear wireless headphones",
        },
        DeviceModel::SoundcoreA3035 => ProductInfo {
            model_code: "A3035",
            category: DeviceCategory::OverEarHeadphones,
            summary: "Adaptive ANC over-ear headphones",
        },
        DeviceModel::SoundcoreA3040 => ProductInfo {
            model_code: "A3040",
            category: DeviceCategory::OverEarHeadphones,
            summary: "Adaptive ANC flagship headphones",
        },
        DeviceModel::SoundcoreA3062 => ProductInfo {
            model_code: "A3062",
            category: DeviceCategory::OverEarHeadphones,
            summary: "Pro adaptive ANC headphones",
        },
        DeviceModel::SoundcoreA3116 => ProductInfo {
            model_code: "A3116",
            category: DeviceCategory::PortableSpeaker,
            summary: "Hi-Res portable Bluetooth speaker",
        },
        DeviceModel::SoundcoreA3330 => ProductInfo {
            model_code: "A3330",
            category: DeviceCategory::OpenEarAudio,
            summary: "Clip-on open-ear wireless earbuds",
        },
        DeviceModel::SoundcoreA3388 => ProductInfo {
            model_code: "A3388",
            category: DeviceCategory::OpenEarAudio,
            summary: "Adaptive clip-on open-ear audio",
        },
        DeviceModel::SoundcoreA3876 => ProductInfo {
            model_code: "A3876",
            category: DeviceCategory::OpenEarAudio,
            summary: "Open-ear sports wireless earbuds",
        },
        DeviceModel::SoundcoreA3909 => ProductInfo {
            model_code: "A3909",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "Astria coaxial acoustic earbuds",
        },
        DeviceModel::SoundcoreA3926 => ProductInfo {
            model_code: "A3926",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "Compact true wireless earbuds",
        },
        DeviceModel::SoundcoreA3930 => ProductInfo {
            model_code: "A3930",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "Upgraded coaxial wireless earbuds",
        },
        DeviceModel::SoundcoreA3931 => ProductInfo {
            model_code: "A3931",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "Multi-mode ANC wireless earbuds",
        },
        DeviceModel::SoundcoreA3933 => ProductInfo {
            model_code: "A3933",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "Multi-mode ANC stem earbuds",
        },
        DeviceModel::SoundcoreA3935 => ProductInfo {
            model_code: "A3935",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "Multi-mode ANC compact earbuds",
        },
        DeviceModel::SoundcoreA3936 => ProductInfo {
            model_code: "A3936",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "Auto-adaptive ANC earbuds",
        },
        DeviceModel::SoundcoreA3939 => ProductInfo {
            model_code: "A3939",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "Multi-mode ANC wireless earbuds",
        },
        DeviceModel::SoundcoreA3944 => ProductInfo {
            model_code: "A3944",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "Compact EQ-enabled earbuds",
        },
        DeviceModel::SoundcoreA3945 => ProductInfo {
            model_code: "A3945",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "Multi-driver wireless earbuds",
        },
        DeviceModel::SoundcoreA3947 => ProductInfo {
            model_code: "A3947",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "Adaptive ANC 2.0 wireless earbuds",
        },
        DeviceModel::SoundcoreA3948 => ProductInfo {
            model_code: "A3948",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "Pocket-sized EQ earbuds",
        },
        DeviceModel::SoundcoreA3949 => ProductInfo {
            model_code: "A3949",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "Bass-tuned wireless earbuds",
        },
        DeviceModel::SoundcoreA3951 => ProductInfo {
            model_code: "A3951",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "Targeted ANC wireless earbuds",
        },
        DeviceModel::SoundcoreA3952 => ProductInfo {
            model_code: "A3952",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "Dual-driver ACAA 2.0 earbuds",
        },
        DeviceModel::SoundcoreA3953 => ProductInfo {
            model_code: "A3953",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "ACAA 3.0 spatial audio earbuds",
        },
        DeviceModel::SoundcoreA3954 => ProductInfo {
            model_code: "A3954",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "Adaptive ANC 3.0 dual-driver",
        },
        DeviceModel::SoundcoreA3955 => ProductInfo {
            model_code: "A3955",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "Smart ANC stem earbuds",
        },
        DeviceModel::SoundcoreA3957 => ProductInfo {
            model_code: "A3957",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "Adaptive ANC wireless earbuds",
        },
        DeviceModel::SoundcoreA3959 => ProductInfo {
            model_code: "A3959",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "ANC wireless earbuds & stand",
        },
        DeviceModel::SoundcoreA3968 => ProductInfo {
            model_code: "A3968",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "Ear-hook sport ANC earbuds",
        },
        DeviceModel::SoundcoreD1101 => ProductInfo {
            model_code: "D1101",
            category: DeviceCategory::OpenEarAudio,
            summary: "Open-ear clip wireless audio",
        },
        DeviceModel::SoundcoreD1202 => ProductInfo {
            model_code: "D1202",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "ANC true wireless earbuds",
        },
        DeviceModel::SoundcoreD1202C => ProductInfo {
            model_code: "D1202C",
            category: DeviceCategory::TrueWirelessEarbuds,
            summary: "ANC true wireless earbuds",
        },
        DeviceModel::SoundcoreD1301 => ProductInfo {
            model_code: "D1301",
            category: DeviceCategory::SleepEarbuds,
            summary: "ANC sleep & alarm earbuds",
        },
        DeviceModel::SoundcoreD1402 => ProductInfo {
            model_code: "D1402",
            category: DeviceCategory::OverEarHeadphones,
            summary: "Next-gen Space ANC headphones",
        },
        DeviceModel::SoundcoreDevelopment => ProductInfo {
            model_code: "DEV",
            category: DeviceCategory::Development,
            summary: "Raw state-packet diagnostic mode",
        },
    }
}

const OVER_EAR_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" fill="none">
  <rect x="2" y="2" width="60" height="60" rx="16" fill="#0B1936" stroke="#3B82F6" stroke-opacity="0.45" stroke-width="1.5"/>
  <path d="M16 36V31C16 21.6 23.2 14 32 14C40.8 14 48 21.6 48 31V36" stroke="#60A5FA" stroke-width="4" stroke-linecap="round"/>
  <rect x="12" y="31" width="9" height="17" rx="4.5" fill="#3B82F6" stroke="#22D3EE" stroke-width="1.2"/>
  <rect x="43" y="31" width="9" height="17" rx="4.5" fill="#3B82F6" stroke="#22D3EE" stroke-width="1.2"/>
</svg>"##;

const EARBUDS_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" fill="none">
  <rect x="2" y="2" width="60" height="60" rx="16" fill="#0B1936" stroke="#3B82F6" stroke-opacity="0.45" stroke-width="1.5"/>
  <circle cx="22" cy="26" r="7.5" fill="#3B82F6" stroke="#22D3EE" stroke-width="1.5"/>
  <rect x="19" y="32" width="5.5" height="15" rx="2.75" fill="#60A5FA"/>
  <circle cx="42" cy="26" r="7.5" fill="#3B82F6" stroke="#22D3EE" stroke-width="1.5"/>
  <rect x="39.5" y="32" width="5.5" height="15" rx="2.75" fill="#60A5FA"/>
</svg>"##;

const OPEN_EAR_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" fill="none">
  <rect x="2" y="2" width="60" height="60" rx="16" fill="#0B1936" stroke="#3B82F6" stroke-opacity="0.45" stroke-width="1.5"/>
  <path d="M22 44C15 44 13 35 17 26C20 19 28 17 31 22" stroke="#60A5FA" stroke-width="3.5" stroke-linecap="round"/>
  <circle cx="29" cy="24" r="5" fill="#22D3EE"/>
  <path d="M42 44C49 44 51 35 47 26C44 19 36 17 33 22" stroke="#60A5FA" stroke-width="3.5" stroke-linecap="round"/>
  <circle cx="35" cy="24" r="5" fill="#22D3EE"/>
</svg>"##;

const SPEAKER_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" fill="none">
  <rect x="2" y="2" width="60" height="60" rx="16" fill="#0B1936" stroke="#3B82F6" stroke-opacity="0.45" stroke-width="1.5"/>
  <rect x="12" y="21" width="40" height="22" rx="7" fill="#1D4ED8" stroke="#60A5FA" stroke-width="1.8"/>
  <circle cx="23" cy="32" r="6" fill="#0B1936" stroke="#22D3EE" stroke-width="2"/>
  <circle cx="41" cy="32" r="6" fill="#0B1936" stroke="#22D3EE" stroke-width="2"/>
</svg>"##;

const SLEEP_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" fill="none">
  <rect x="2" y="2" width="60" height="60" rx="16" fill="#0B1936" stroke="#3B82F6" stroke-opacity="0.45" stroke-width="1.5"/>
  <path d="M38 18C30 19 24 26 25 34C26 41 32 46 40 46C34 49 25 46 21 39C17 32 19 22 27 18C31 16 35 16 38 18Z" fill="#22D3EE"/>
  <circle cx="44" cy="23" r="2.5" fill="#60A5FA"/>
</svg>"##;

const DEV_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" fill="none">
  <rect x="2" y="2" width="60" height="60" rx="16" fill="#0B1936" stroke="#22D3EE" stroke-opacity="0.6" stroke-width="1.5"/>
  <path d="M24 24L15 32L24 40" stroke="#60A5FA" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M40 24L49 32L40 40" stroke="#60A5FA" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M35 20L29 44" stroke="#22D3EE" stroke-width="3.5" stroke-linecap="round"/>
</svg>"##;

#[cfg(test)]
mod tests {
    use strum::VariantArray;

    use super::*;

    #[test]
    fn every_device_model_has_valid_catalog_metadata_and_icon() {
        for &model in DeviceModel::VARIANTS {
            let info = product_info(model);
            assert!(!info.model_code.is_empty());
            assert!(!info.summary.is_empty());
            assert!(!info.category.label().is_empty());
            let _ = info.category.icon();
        }
    }
}
