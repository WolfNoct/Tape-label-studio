use tape_label_studio::catalog::{PARTS, PartFormat, part_number};
use tape_label_studio::equipment::{
    EquipmentFilter, LIBRARIES, Library, VENDORS, Vendor, part_matches_media,
};
use tape_label_studio::{Family, PROFILES};

fn library(vendor: Vendor, name: &str) -> &'static Library {
    LIBRARIES
        .iter()
        .find(|model| model.vendor == vendor && model.name == name)
        .unwrap()
}

#[test]
fn each_vendor_has_models_and_each_model_has_printable_catalog_parts() {
    let names: Vec<_> = VENDORS.iter().map(|vendor| vendor.name()).collect();
    assert_eq!(names, ["HPE", "IBM", "Dell"]);
    for vendor in VENDORS {
        assert!(LIBRARIES.iter().any(|model| model.vendor == *vendor));
    }
    for model in LIBRARIES {
        let parts: Vec<_> = PARTS
            .iter()
            .copied()
            .filter(|part| model.supports_part(*part))
            .collect();
        assert!(!parts.is_empty(), "{}", model.name);
        for part in parts {
            if !matches!(
                part.format,
                PartFormat::Cleaning | PartFormat::CleaningVertical
            ) {
                assert!(model.supports_media(part.media_id));
            }
            assert!(part.profile().is_ok(), "{}: {}", model.name, part.number);
        }
    }
}

#[test]
fn keeps_confirmed_portal_parts_and_filters_out_other_media_and_formats() {
    let msl2024 = library(Vendor::Hpe, "StoreEver MSL2024");
    let ts4500 = library(Vendor::Ibm, "TS4500");
    for number in [
        "1700-002T",
        "1700-003T",
        "1700-3LTT",
        "1700-004T",
        "1700-005T",
        "1700-5LVT",
        "1700-006T",
        "1700-6LWT",
    ] {
        assert!(
            msl2024.supports_part(part_number(number).unwrap()),
            "{number}"
        );
    }
    for number in [
        "1700-005T",
        "1700-5LVT",
        "1700-006T",
        "1700-6LWT",
        "1700-7LXT",
        "1700-007T",
    ] {
        assert!(
            ts4500.supports_part(part_number(number).unwrap()),
            "{number}"
        );
    }
    for number in ["1700-002T", "1700-009SLT", "1708-006T"] {
        assert!(
            !ts4500.supports_part(part_number(number).unwrap()),
            "{number}"
        );
    }
}

#[test]
fn distinguishes_standard_compact_service_and_checksum_parts() {
    let msl3040 = library(Vendor::Hpe, "StoreEver MSL3040");
    let stack = library(Vendor::Dell, "Spectra Stack (Dell ETC)");
    let part = |number| part_number(number).unwrap();

    for number in ["1700-009ABT", "1700-009LT", "1700-0V9LT"] {
        let item = part(number);
        assert!(msl3040.supports_part(item), "{number}");
        assert!(part_matches_media(item, "L9"), "{number}");
        assert!(!part_matches_media(item, "LZ"), "{number}");
    }
    assert!(stack.supports_part(part("1700-009SLT")));
    assert!(!msl3040.supports_part(part("1700-009SLT")));
    assert!(!stack.supports_part(part("1700-008QT")));
    assert!(!stack.supports_part(part("1707-009T")));

    let lto10_ab = part("1700-0VABT");
    assert!(stack.supports_part(lto10_ab));
    assert!(part_matches_media(lto10_ab, "LA"));
    assert!(!part_matches_media(lto10_ab, "L1"));

    let cn8 = part("1700-CN8T");
    assert!(msl3040.supports_part(cn8));
    for media in ["L8", "LY", "M8"] {
        assert!(part_matches_media(cn8, media), "{media}");
    }
    assert!(!part_matches_media(cn8, "L9"));
    assert!(part_matches_media(part("1700-CUT"), "L9"));
}

#[test]
fn each_model_lists_cleaning_and_compatible_diagnostics() {
    let cn = part_number("1700-CNT").unwrap();
    let cnv = part_number("1700-CNVT").unwrap();
    let cuh = part_number("1700-CUHT").unwrap();
    let cuv = part_number("1700-CUVT").unwrap();
    for model in LIBRARIES {
        for part in [cn, cnv, cuh, cuv] {
            assert!(model.supports_part(part), "{}: {}", model.name, part.number);
        }
    }

    let dg6 = part_number("1700-DG6T").unwrap();
    let dg8v = part_number("1700-DGV8T").unwrap();
    let dg9 = part_number("1700-DG9T").unwrap();
    let msl8096 = library(Vendor::Hpe, "StoreEver MSL8096");
    let tl4000 = library(Vendor::Dell, "PowerVault TL4000");
    let ts4500 = library(Vendor::Ibm, "TS4500");
    assert!(msl8096.supports_part(dg6));
    assert!(!msl8096.supports_part(dg8v));
    assert!(tl4000.supports_part(dg8v));
    assert!(!tl4000.supports_part(dg9));
    assert!(ts4500.supports_part(dg8v));
    assert!(ts4500.supports_part(dg9));
}

#[test]
fn media_filter_keeps_universal_cleaning_and_picks_the_diagnostic_generation() {
    let cn = part_number("1700-CNT").unwrap();
    let cuh = part_number("1700-CUHT").unwrap();
    let dg8 = part_number("1700-DG8T").unwrap();
    let dg9 = part_number("1700-DG9T").unwrap();
    let data = part_number("1700-008T").unwrap();
    for selected in ["L6", "L9", "LY", "LA", "PA", "M8"] {
        assert!(part_matches_media(cn, selected), "{selected}");
        assert!(part_matches_media(cuh, selected), "{selected}");
    }
    assert!(part_matches_media(dg8, "LY"));
    assert!(part_matches_media(dg8, "M8"));
    assert!(part_matches_media(dg9, "L9"));
    assert!(part_matches_media(dg9, "LZ"));
    assert!(!part_matches_media(dg9, "L8"));
    assert!(!part_matches_media(data, "LY"));
}

#[test]
fn differentiates_library_hardware_and_cartridge_variants() {
    let ts4300_3555 = library(Vendor::Ibm, "TS4300 (3555)");
    let ts4300_5544 = library(Vendor::Ibm, "TS4300 (5544)");
    assert!(ts4300_3555.supports_media("LV"));
    assert!(ts4300_3555.supports_media("LW"));
    assert!(!ts4300_3555.supports_media("LA"));
    for media_id in ["LA", "LH", "PA", "M8"] {
        assert!(ts4300_5544.supports_media(media_id), "{media_id}");
    }
    assert!(!ts4300_5544.supports_media("L6"));

    let msl8096 = library(Vendor::Hpe, "StoreEver MSL8096");
    assert!(msl8096.supports_media("LW"));
    assert!(!msl8096.supports_media("M8"));

    let storeever_1_8 = library(Vendor::Hpe, "StoreEver 1/8 G2");
    assert!(storeever_1_8.supports_media("L1"));
    assert!(storeever_1_8.supports_media("L2"));

    let tl4000 = library(Vendor::Dell, "PowerVault TL4000");
    assert!(tl4000.supports_media("M8"));
    assert!(!tl4000.supports_media("L9"));
    assert!(!tl4000.supports_media("JF"));
}

#[test]
fn offers_lto10_for_documented_spectra_configurations() {
    let lto10_parts = [
        ("LA", "1700-00AT"),
        ("LH", "1700-ALHT"),
        ("PA", "1700-APAT"),
    ];
    for (vendor, name) in [
        (Vendor::Hpe, "Spectra Cube"),
        (Vendor::Hpe, "Spectra T950"),
        (Vendor::Hpe, "Spectra TFinity Plus"),
        (Vendor::Dell, "Spectra Stack (Dell ETC)"),
        (Vendor::Dell, "Spectra Cube (Dell ETC)"),
    ] {
        let model = library(vendor, name);
        for (media_id, number) in lto10_parts {
            let part = part_number(number).unwrap();
            assert!(model.supports_media(media_id), "{name}: {media_id}");
            assert!(model.supports_part(part), "{name}: {number}");
            assert!(part_matches_media(part, media_id), "{number}: {media_id}");
        }
    }

    for (vendor, name) in [
        (Vendor::Hpe, "StoreEver MSL3040"),
        (Vendor::Hpe, "StoreEver MSL6480"),
        (Vendor::Dell, "PowerVault TL1000"),
        (Vendor::Dell, "PowerVault ML3"),
    ] {
        let model = library(vendor, name);
        for (media_id, number) in lto10_parts {
            assert!(!model.supports_media(media_id), "{name}: {media_id}");
            assert!(
                !model.supports_part(part_number(number).unwrap()),
                "{name}: {number}"
            );
        }
    }
}

#[test]
fn all_vendor_model_and_media_selections_filter_the_same_catalog() {
    let lto_profiles: Vec<_> = PROFILES
        .iter()
        .filter(|p| p.family == Family::Lto && p.id == p.media_id)
        .map(|p| p.media_id)
        .collect();

    for vendor in std::iter::once(None).chain(VENDORS.iter().copied().map(Some)) {
        let models: Vec<_> = LIBRARIES
            .iter()
            .enumerate()
            .filter(|(_, library)| vendor.is_none_or(|vendor| library.vendor == vendor))
            .map(|(index, _)| index)
            .collect();
        assert_eq!(
            EquipmentFilter::new(vendor, None)
                .models()
                .collect::<Vec<_>>(),
            models
        );
        for index in 0..LIBRARIES.len() {
            assert_eq!(
                EquipmentFilter::new(vendor, Some(index)).model(),
                models.contains(&index).then_some(index)
            );
        }

        for model in std::iter::once(None).chain(models.iter().copied().map(Some)) {
            let filter = EquipmentFilter::new(vendor, model);
            let libraries: Vec<_> = models
                .iter()
                .filter(|&&index| model.is_none_or(|selected| index == selected))
                .map(|&index| &LIBRARIES[index])
                .collect();
            let media: Vec<_> = lto_profiles
                .iter()
                .copied()
                .filter(|id| libraries.iter().any(|library| library.supports_media(id)))
                .collect();
            assert_eq!(
                filter
                    .media()
                    .map(|index| PROFILES[index].media_id)
                    .collect::<Vec<_>>(),
                media,
                "{vendor:?} {model:?}"
            );
            for id in std::iter::once(None).chain(lto_profiles.iter().copied().map(Some)) {
                let expected: Vec<_> = PARTS
                    .iter()
                    .filter(|part| {
                        id.is_none_or(|id| part_matches_media(**part, id))
                            && if vendor.is_none() && model.is_none() {
                                true
                            } else {
                                libraries.iter().any(|library| {
                                    id.is_none_or(|id| library.supports_media(id))
                                        && library.supports_part(**part)
                                })
                            }
                    })
                    .map(|part| part.number)
                    .collect();
                let displayed: Vec<_> = filter.parts(id).map(|part| part.number).collect();
                assert_eq!(displayed, expected, "{vendor:?} {model:?} {id:?}");
            }
        }
    }
}
