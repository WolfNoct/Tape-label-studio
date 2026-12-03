use crate::catalog::{PARTS, Part, PartFormat};
use crate::{Family, PROFILES};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vendor {
    Hpe,
    Ibm,
    Dell,
}

pub const VENDORS: &[Vendor] = &[Vendor::Hpe, Vendor::Ibm, Vendor::Dell];

impl Vendor {
    pub fn name(self) -> &'static str {
        match self {
            Self::Hpe => "HPE",
            Self::Ibm => "IBM",
            Self::Dell => "Dell",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Library {
    pub vendor: Vendor,
    pub name: &'static str,
    media_ids: &'static [&'static str],
    spectra_checksum: bool,
}

impl Library {
    pub fn supports_media(&self, media_id: &str) -> bool {
        self.media_ids.contains(&media_id)
    }

    pub fn supports_part(&self, part: Part) -> bool {
        use PartFormat::*;
        match part.format {
            Cleaning | CleaningVertical => !self.media_ids.is_empty(),
            Reference | ReferenceAb | Standard | Vertical | Ab | AbVertical | Compact
            | CompactVertical | GenerationCleaning | Diagnostic | DiagnosticVertical => {
                self.supports_media(part.media_id)
            }
            SpectraLogic => self.spectra_checksum && self.supports_media(part.media_id),
            _ => false,
        }
    }

    const fn with_spectra_checksum(mut self) -> Self {
        self.spectra_checksum = true;
        self
    }
}

pub fn part_matches_media(part: Part, selected: &str) -> bool {
    use PartFormat::*;
    match part.format {
        Cleaning | CleaningVertical => true,
        GenerationCleaning | Diagnostic | DiagnosticVertical => {
            let drive_media = match selected {
                "LT" => "L3",
                "LU" => "L4",
                "LV" => "L5",
                "LW" => "L6",
                "LX" => "L7",
                "LY" | "M8" => "L8",
                "LZ" => "L9",
                "LH" | "PA" => "LA",
                other => other,
            };
            part.media_id == drive_media
        }
        _ => part.media_id == selected,
    }
}

#[derive(Clone, Copy)]
pub struct EquipmentFilter {
    vendor: Option<Vendor>,
    model: Option<usize>,
}

impl EquipmentFilter {
    pub fn new(vendor: Option<Vendor>, model: Option<usize>) -> Self {
        let model = model.filter(|&index| {
            LIBRARIES
                .get(index)
                .is_some_and(|library| vendor.is_none_or(|vendor| library.vendor == vendor))
        });
        Self { vendor, model }
    }

    pub fn model(self) -> Option<usize> {
        self.model
    }

    pub fn models(self) -> impl Iterator<Item = usize> {
        LIBRARIES
            .iter()
            .enumerate()
            .filter(move |(_, library)| self.vendor.is_none_or(|vendor| library.vendor == vendor))
            .map(|(index, _)| index)
    }

    fn libraries(self) -> impl Iterator<Item = &'static Library> {
        self.models()
            .filter(move |&index| self.model.is_none_or(|model| index == model))
            .map(|index| &LIBRARIES[index])
    }

    pub fn is_active(self) -> bool {
        self.vendor.is_some() || self.model.is_some()
    }

    pub fn media(self) -> impl Iterator<Item = usize> {
        PROFILES
            .iter()
            .enumerate()
            .filter(move |(_, profile)| {
                profile.family == Family::Lto
                    && profile.id == profile.media_id
                    && (!self.is_active()
                        || self
                            .libraries()
                            .any(|library| library.supports_media(profile.media_id)))
            })
            .map(|(index, _)| index)
    }

    pub fn parts(self, media: Option<&str>) -> impl Iterator<Item = Part> {
        PARTS.iter().copied().filter(move |part| {
            media.is_none_or(|media| part_matches_media(*part, media))
                && (!self.is_active()
                    || self.libraries().any(|library| {
                        media.is_none_or(|media| library.supports_media(media))
                            && library.supports_part(*part)
                    }))
        })
    }
}

const fn library(
    vendor: Vendor,
    name: &'static str,
    media_ids: &'static [&'static str],
) -> Library {
    Library {
        vendor,
        name,
        media_ids,
        spectra_checksum: false,
    }
}

const SPECTRA_LTO_MEDIA: &[&str] = &[
    "L6", "LW", "L7", "LX", "M8", "L8", "LY", "L9", "LZ", "LA", "LH", "PA",
];

// Documented data cartridge options across drive configurations for each model.
// Source revisions and drive restrictions are in equipment-filters.md.
pub const LIBRARIES: &[Library] = &[
    library(
        Vendor::Hpe,
        "StoreEver 1/8 G2",
        &[
            "L1", "L2", "L3", "LT", "L4", "LU", "L5", "LV", "L6", "LW", "L7", "LX", "M8", "L8",
            "LY", "L9", "LZ",
        ],
    ),
    library(
        Vendor::Hpe,
        "StoreEver MSL2024",
        &[
            "L2", "L3", "LT", "L4", "LU", "L5", "LV", "L6", "LW", "L7", "LX", "M8", "L8", "LY",
            "L9", "LZ",
        ],
    ),
    library(
        Vendor::Hpe,
        "MSL2024 G4",
        &["L7", "LX", "L8", "LY", "L9", "LZ"],
    ),
    library(
        Vendor::Hpe,
        "StoreEver MSL3040",
        &["L6", "LW", "L7", "LX", "M8", "L8", "LY", "L9", "LZ"],
    ),
    library(
        Vendor::Hpe,
        "StoreEver MSL4048",
        &[
            "L3", "LT", "L4", "LU", "L5", "LV", "L6", "LW", "L7", "LX", "M8", "L8", "LY",
        ],
    ),
    library(
        Vendor::Hpe,
        "StoreEver MSL6480",
        &[
            "L4", "LU", "L5", "LV", "L6", "LW", "L7", "LX", "M8", "L8", "LY", "L9", "LZ",
        ],
    ),
    library(
        Vendor::Hpe,
        "StoreEver MSL8048",
        &["L3", "LT", "L4", "LU", "L5", "LV", "L6", "LW"],
    ),
    library(
        Vendor::Hpe,
        "StoreEver MSL8096",
        &["L3", "LT", "L4", "LU", "L5", "LV", "L6", "LW"],
    ),
    library(Vendor::Hpe, "Spectra Cube", SPECTRA_LTO_MEDIA).with_spectra_checksum(),
    library(Vendor::Hpe, "Spectra T950", SPECTRA_LTO_MEDIA).with_spectra_checksum(),
    library(Vendor::Hpe, "Spectra TFinity Plus", SPECTRA_LTO_MEDIA).with_spectra_checksum(),
    library(
        Vendor::Ibm,
        "TS2900",
        &[
            "L2", "L3", "LT", "L4", "LU", "L5", "LV", "L6", "LW", "L7", "LX", "M8", "L8", "LY",
            "L9", "LZ",
        ],
    ),
    library(
        Vendor::Ibm,
        "TS3100",
        &[
            "L2", "L3", "LT", "L4", "LU", "L5", "LV", "L6", "LW", "L7", "LX", "M8", "L8", "LY",
        ],
    ),
    library(
        Vendor::Ibm,
        "TS3200",
        &[
            "L2", "L3", "LT", "L4", "LU", "L5", "LV", "L6", "LW", "L7", "LX", "M8", "L8", "LY",
        ],
    ),
    library(
        Vendor::Ibm,
        "TS3310",
        &[
            "L3", "LT", "L4", "LU", "L5", "LV", "L6", "LW", "L7", "LX", "M8", "L8", "LY",
        ],
    ),
    library(
        Vendor::Ibm,
        "TS3500",
        &[
            "L1", "L2", "L3", "LT", "L4", "LU", "L5", "LV", "L6", "LW", "L7", "LX", "M8", "L8",
            "LY",
        ],
    ),
    library(
        Vendor::Ibm,
        "TS4300 (3555)",
        &[
            "L5", "LV", "L6", "LW", "L7", "LX", "M8", "L8", "LY", "L9", "LZ",
        ],
    ),
    library(
        Vendor::Ibm,
        "TS4300 (5544)",
        &["L7", "LX", "M8", "L8", "LY", "L9", "LZ", "LA", "LH", "PA"],
    ),
    library(
        Vendor::Ibm,
        "TS4500",
        &[
            "L5", "LV", "L6", "LW", "L7", "LX", "M8", "L8", "LY", "L9", "LZ", "LA", "LH", "PA",
        ],
    ),
    library(
        Vendor::Ibm,
        "Diamondback",
        &["L8", "LY", "L9", "LZ", "LA", "LH", "PA"],
    ),
    library(
        Vendor::Dell,
        "PowerVault TL1000",
        &[
            "L3", "LT", "L4", "LU", "L5", "LV", "L6", "LW", "L7", "LX", "M8", "L8", "LY", "L9",
            "LZ",
        ],
    ),
    library(
        Vendor::Dell,
        "PowerVault TL2000",
        &[
            "L3", "LT", "L4", "LU", "L5", "LV", "L6", "LW", "L7", "LX", "M8", "L8", "LY",
        ],
    ),
    library(
        Vendor::Dell,
        "PowerVault TL4000",
        &[
            "L3", "LT", "L4", "LU", "L5", "LV", "L6", "LW", "L7", "LX", "M8", "L8", "LY",
        ],
    ),
    library(
        Vendor::Dell,
        "PowerVault ML6000",
        &[
            "L3", "LT", "L4", "LU", "L5", "LV", "L6", "LW", "L7", "LX", "M8", "L8", "LY",
        ],
    ),
    library(
        Vendor::Dell,
        "PowerVault ML3",
        &[
            "L4", "LU", "L5", "LV", "L6", "LW", "L7", "LX", "M8", "L8", "LY", "L9", "LZ",
        ],
    ),
    library(
        Vendor::Dell,
        "Spectra Stack (Dell ETC)",
        &[
            "L5", "LV", "L6", "LW", "L7", "LX", "M8", "L8", "LY", "L9", "LZ", "LA", "LH", "PA",
        ],
    )
    .with_spectra_checksum(),
    library(Vendor::Dell, "Spectra Cube (Dell ETC)", SPECTRA_LTO_MEDIA).with_spectra_checksum(),
];
