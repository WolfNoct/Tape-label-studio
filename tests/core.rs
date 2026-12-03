use tape_label_studio::{FontCell, Job, Palette, Paper, Stock, barcode, profile};

#[test]
fn registers_select_label_parts_and_uses_the_measured_lto9_artwork() {
    use std::collections::BTreeSet;
    use tape_label_studio::catalog::{PARTS, PartFormat, part_number};

    let codes: BTreeSet<_> = PARTS.iter().map(|part| part.number).collect();
    assert_eq!(PARTS.len(), 137);
    assert_eq!(codes.len(), 137);
    let part = part_number(" 1700-009t ").unwrap();
    assert_eq!(part.format, PartFormat::Reference);
    let profile = part.profile().unwrap();
    let job = Job::new(profile, "000081", "", 1, 1, Stock::a4(), Palette::Vibrant).unwrap();
    let labels = job.labels(0);
    assert_eq!(labels[0].payload, "000081L9");
    let art = job.artwork(&labels[0]);
    let bars: Vec<_> = art
        .fills
        .iter()
        .filter(|fill| fill.color == [0; 3])
        .collect();
    assert_eq!(bars.len(), 50);
    assert!(bars[0].rect.y < bars[49].rect.y);
    assert!((bars[0].rect.width - 12.2).abs() < 1e-8);
    for (index, color) in [[255, 77, 0], [255, 169, 3], [255, 255, 0]]
        .into_iter()
        .enumerate()
    {
        let fill = art.fills.iter().find(|fill| fill.color == color).unwrap();
        assert!(
            bars[0].rect.x - fill.rect.x - fill.rect.width <= 0.1,
            "color {index}"
        );
    }

    assert_eq!(
        part_number("1700-009SLT").unwrap().format,
        PartFormat::SpectraLogic
    );
    let cleaning = part_number("1700-CUHT").unwrap().profile().unwrap();
    let reprint = Job::new(cleaning, "CL0001", "", 1, 1, Stock::a4(), Palette::Gray).unwrap();
    assert_eq!(reprint.labels(0)[0].payload, "CL0001CU");
}

#[test]
fn renders_the_payload_of_every_select_label_sample() {
    use tape_label_studio::catalog::PARTS;

    let inventory = include_str!("../specs/001-desktop-label-printing/thumbnail-inventory.json");
    let entries: Vec<_> = inventory.split("\"part_number\": \"").skip(1).collect();
    assert_eq!(entries.len(), PARTS.len());
    for (entry, part) in entries.into_iter().zip(PARTS) {
        let value = |key| {
            let (_, rest) = entry.split_once(key).unwrap();
            rest.split_once('"').unwrap().0
        };
        assert_eq!(entry.split_once('"').unwrap().0, part.number);
        let expected = value("\"payload\":\"");
        let first = value("\"volser_example\": \"");
        let profile = part
            .profile()
            .unwrap_or_else(|error| panic!("{}: {error}", part.number));
        assert_eq!(profile.placeholder(), first, "{}", part.number);
        assert_eq!(profile.volser_length(), first.len(), "{}", part.number);
        assert!(
            first.starts_with(profile.volser_prefix()),
            "{}",
            part.number
        );
        let job = Job::with_count(
            profile,
            first,
            2,
            1,
            1,
            Stock::a4(),
            profile.default_palette(),
        )
        .unwrap_or_else(|error| panic!("{}: {error}", part.number));
        let labels = job.labels(0);
        assert_eq!(labels[0].payload, expected, "{}", part.number);
        let bars = barcode(expected, profile).unwrap().bars;
        assert_eq!(bars.len(), (expected.len() + 2) * 5, "{}", part.number);
        assert!(bars[0].x >= 4.32 - 1e-8, "{}", part.number);
        let last = bars.last().unwrap();
        assert!(79.0 - last.x - last.width >= 4.32 - 1e-8, "{}", part.number);
        let drawing = job.artwork(&labels[0]);
        let bar_fills: Vec<_> = drawing
            .fills
            .iter()
            .filter(|fill| fill.color == [0; 3] && fill.rect.height < 2.0)
            .collect();
        assert_eq!(bar_fills.len(), bars.len(), "{}: artwork", part.number);
        let reverse = value("\"scan_direction\":\"") == "bottom-to-top";
        assert!(
            bar_fills
                .windows(2)
                .all(|pair| (pair[0].rect.y > pair[1].rect.y) == reverse),
            "{}: scan direction",
            part.number
        );
        assert!(
            drawing.fills.iter().all(|fill| {
                fill.rect.x >= 0.0
                    && fill.rect.x + fill.rect.width <= 17.0
                    && fill.rect.y >= 0.0
                    && fill.rect.y + fill.rect.height <= 79.0 + 1e-8
            }),
            "{}: label bounds",
            part.number
        );
        assert_eq!(
            drawing
                .text
                .iter()
                .take(first.len() + 2)
                .map(|cell| cell.character)
                .collect::<String>(),
            format!("{first}{}", part.media_id),
            "{}",
            part.number
        );
        assert!(
            barcode(&labels[1].payload, profile).is_ok(),
            "{}",
            part.number
        );
    }
}

#[test]
fn code39_recomputes_hidden_mod43_for_each_number() {
    let profile = tape_label_studio::catalog::part_number("1700-009SLT")
        .unwrap()
        .profile()
        .unwrap();
    let job = Job::with_count(profile, "A00002", 2, 1, 1, Stock::a4(), Palette::Gray).unwrap();
    let labels = job.labels(0);
    assert_eq!(labels[0].payload, "A00002L9%");
    assert_eq!(labels[1].payload, "A00003L90");
    let cell_text: String = job
        .artwork(&labels[0])
        .text
        .iter()
        .map(|cell| cell.character)
        .collect();
    assert_eq!(cell_text, "A00002L9SL");
    assert!(barcode(&labels[0].payload, profile).is_ok());
    assert!(barcode("A00002L9U", profile).is_err());
}

#[test]
fn historic_lto2_ab_article_matches_the_vertical_thumbnail() {
    let profile = tape_label_studio::catalog::part_number("1700-002ABT")
        .unwrap()
        .profile()
        .unwrap();
    let job = Job::with_count(profile, "000000", 1, 1, 1, Stock::a4(), Palette::Vibrant).unwrap();
    let labels = job.labels(0);
    assert_eq!(labels[0].payload, "000000L2");
    let artwork = job.artwork(&labels[0]);
    let bars: Vec<_> = artwork
        .fills
        .iter()
        .filter(|fill| fill.color == [0; 3])
        .map(|fill| fill.rect)
        .collect();
    assert_eq!(bars.len(), 50);
    assert!(bars.windows(2).all(|pair| pair[0].y < pair[1].y));

    let bar = bars[0];
    assert!((bar.width - 11.1).abs() < 1e-8);
    assert!(bar.x < 0.2);
    let orange = artwork
        .fills
        .iter()
        .filter(|fill| fill.color == [255, 77, 0])
        .map(|fill| fill.rect);
    assert_eq!(orange.clone().count(), 6);
    for cell in orange {
        assert!(cell.x > bar.x + bar.width);
        assert!(cell.x + cell.width <= 17.0);
    }

    let cells = &artwork.text;
    assert_eq!(cells[6].character, 'L');
    assert_eq!(cells[7].character, '2');
    assert!(
        cells
            .windows(2)
            .all(|pair| pair[0].baseline > pair[1].baseline)
    );
    assert!(
        cells
            .iter()
            .all(|cell| cell.x > bar.x + bar.width && cell.angle == 900)
    );
}

#[test]
fn volser_examples_are_the_smallest_valid_values_in_supported_profiles() {
    let expected = [
        ("L9", "000000", ""),
        ("JF", "000000", ""),
        ("lto-clean", "CLN000", "CLN"),
        ("lto-diagnostic", "DG 000", "DG "),
        ("3592-clean", "CLN000", "CLN"),
        ("3592-diagnostic", "CE 000", "CE "),
    ];
    for (id, minimum, prefix) in expected {
        let profile = profile(id).unwrap();
        assert_eq!(profile.placeholder(), minimum, "{id}");
        assert_eq!(profile.volser_length(), minimum.len(), "{id}");
        assert_eq!(profile.volser_prefix(), prefix, "{id}");
        let stock = Stock::default_layout(Paper::A4, profile.family);
        assert!(Job::with_count(profile, minimum, 2, 1, 1, stock, Palette::Gray).is_ok());
    }

    use tape_label_studio::catalog::PARTS;
    for part in PARTS {
        if let Ok(profile) = part.profile() {
            assert!(
                Job::with_count(
                    profile,
                    profile.placeholder(),
                    2,
                    1,
                    1,
                    Stock::a4(),
                    Palette::Gray
                )
                .is_ok(),
                "{}",
                part.number
            );
        }
    }
}

#[test]
fn can_encode_an_eight_position_article_in_the_lto_recess() {
    use tape_label_studio::catalog::part_number;
    let profile = part_number("1708-002T").unwrap().profile().unwrap();
    assert_eq!(profile.placeholder(), "00000000");
    let job = Job::new(
        profile,
        "AB000007",
        "AB000010",
        1,
        1,
        Stock::a4(),
        Palette::Vibrant,
    )
    .unwrap();
    let labels = job.labels(0);
    assert_eq!(labels[3].payload, "AB000010L2");
    let bars = barcode(&labels[3].payload, profile).unwrap().bars;
    assert_eq!(bars.len(), 60);
    assert!(bars[0].x >= 4.32);
    let last = bars.last().unwrap();
    assert!(79.0 - last.x - last.width >= 4.32);
}

#[test]
fn adds_sheet_captions_to_every_page_without_moving_labels() {
    let job = Job::new(
        profile("L9").unwrap(),
        "AB0001",
        "AB0003",
        1,
        19,
        Stock::a4(),
        Palette::Gray,
    )
    .unwrap();
    assert!(job.sheet_header(0).is_none());
    let original = job.labels(1)[0].y;
    let job = job
        .with_sheet_header(" RUN(7) ", "ABC-123", "01.12.2026")
        .unwrap();
    let first = job.sheet_header(0).unwrap().map(|item| item.text);
    let second = job.sheet_header(1).unwrap().map(|item| item.text);
    assert_eq!(
        first,
        [
            "Order# RUN(7)",
            "Part# ABC-123",
            "Date 01.12.2026",
            "Page 1 / 2"
        ]
    );
    assert_eq!(second[3], "Page 2 / 2");
    assert!(job.sheet_header(2).is_none());
    assert_eq!(job.labels(1)[0].y, original);

    let pdf = tape_label_studio::pdf::render(&job);
    let text = String::from_utf8_lossy(&pdf);
    assert_eq!(text.matches(r"(Order# RUN\(7\)) Tj").count(), 2);
    assert_eq!(text.matches("(Part# ABC-123) Tj").count(), 2);
    assert_eq!(text.matches("(Date 01.12.2026) Tj").count(), 2);
    assert_eq!(text.matches("(Page 1 / 2) Tj").count(), 1);
    assert_eq!(text.matches("(Page 2 / 2) Tj").count(), 1);
}

#[test]
fn sheet_captions_keep_three_millimeter_cap_height_with_long_fields() {
    let order = "WWWWWWWWWWWWWWWWWWWW";
    let part = "ABCDEFGHIJKLMNOPQRST";
    let profile = profile("L9").unwrap();
    let stock = Stock::default_layout(Paper::Letter, profile.family);
    let job = Job::with_count(profile, "AB0001", 1, 1, 1, stock, Palette::Gray)
        .unwrap()
        .with_sheet_header(order, part, "01.12.2026")
        .unwrap();
    let pdf = tape_label_studio::pdf::render(&job);
    let pdf = String::from_utf8_lossy(&pdf);
    for (text, long_field) in [
        (format!("Order# {order}"), true),
        (format!("Part# {part}"), true),
        ("Date 01.12.2026".into(), false),
        ("Page 1 / 1".into(), false),
    ] {
        let line = pdf
            .lines()
            .find(|line| line.ends_with(&format!("({text}) Tj ET")))
            .unwrap();
        // Helvetica-Bold's cap height is 718 units per 1000-unit em.
        assert!(line.starts_with("BT /F1 11.8439 Tf "), "{line}");
        if long_field {
            let horizontal_scale: f64 = line.split_whitespace().nth(4).unwrap().parse().unwrap();
            assert!((0.0..1.0).contains(&horizontal_scale), "{line}");
        }
    }
}

#[test]
fn checks_caption_inputs_and_top_margin_only_when_enabled() {
    let make = |stock| {
        Job::new(
            profile("L9").unwrap(),
            "AB0001",
            "",
            1,
            1,
            stock,
            Palette::Gray,
        )
        .unwrap()
    };
    let job = make(Stock::a4())
        .with_sheet_header("", "", "01.12.2026")
        .unwrap();
    assert_eq!(job.sheet_header(0).unwrap()[0].text, "Order# -");
    assert!(
        make(Stock::a4())
            .with_sheet_header("Заказ", "A", "01.12.2026")
            .is_err()
    );
    assert!(
        make(Stock::a4())
            .with_sheet_header("A", "B", "01/12/2026")
            .is_err()
    );

    let mut stock = Stock::a4();
    stock.offset_y = 20.0 - stock.top;
    assert_eq!(make(stock).labels(0)[0].y, 20.0);
    assert!(
        make(stock)
            .with_sheet_header("A", "B", "01.12.2026")
            .is_err()
    );
}

#[test]
fn digit_backgrounds_use_the_saved_portal_color_tables() {
    let profile = profile("L9").unwrap();
    for (palette, zero, seven) in [
        (Palette::Vibrant, [255, 77, 0], [147, 193, 0]),
        (Palette::VibrantOriginal, [245, 0, 50], [7, 224, 40]),
        (Palette::VibrantOkiData, [221, 51, 51], [73, 163, 0]),
        (Palette::Standard, [255, 38, 38], [0, 132, 94]),
        (Palette::Pastel, [244, 153, 153], [175, 239, 186]),
        (Palette::PastelPhaser, [224, 122, 122], [191, 255, 201]),
    ] {
        let job = Job::with_count(profile, "AB0077", 1, 1, 1, Stock::a4(), palette).unwrap();
        let art = job.artwork(&job.labels(0)[0]);
        let count = |color| art.fills.iter().filter(|fill| fill.color == color).count();
        assert_eq!(count(zero), 2, "{palette:?} zero");
        assert_eq!(count(seven), 2, "{palette:?} seven");
    }
}

#[test]
fn cartridge_profiles_suggest_the_expected_digit_palette() {
    for (id, expected) in [
        ("L9", Palette::Vibrant),
        ("LZ", Palette::Vibrant),
        ("M8", Palette::Vibrant),
        ("lto-clean", Palette::Gray),
        ("lto-diagnostic", Palette::Gray),
        ("JF", Palette::Gray),
        ("3592-clean", Palette::Gray),
        ("3592-diagnostic", Palette::Gray),
    ] {
        assert_eq!(profile(id).unwrap().default_palette(), expected, "{id}");
    }
}

#[test]
fn code39_uses_the_published_module_and_print_width() {
    let code = barcode("AB0123L9", profile("L9").unwrap()).unwrap();
    assert_eq!(code.bars.len(), 50);
    assert!((code.bars[0].x - 5.25).abs() < 0.0001);
    let last = code.bars.last().unwrap();
    assert!((last.x + last.width + 5.25 - 75.948).abs() < 0.0001);
    assert!(code.bars.iter().all(|bar| bar.height == 11.1));
    let code = barcode("AB0123JF", profile("JF").unwrap()).unwrap();
    let last = code.bars.last().unwrap();
    assert!((last.x + last.width + 5.0 - 85.75).abs() < 0.0001);
}

#[test]
fn count_includes_the_first_volser_and_keeps_copies_on_each_number() {
    let job = Job::with_count(
        profile("L9").unwrap(),
        " bc0001 ",
        3,
        2,
        19,
        Stock::a4(),
        Palette::Vibrant,
    )
    .unwrap();
    assert_eq!(job.total(), 6);
    assert_eq!(job.pages(), 2);
    let payloads: Vec<_> = (0..job.pages())
        .flat_map(|page| job.labels(page).into_iter().map(|label| label.payload))
        .collect();
    assert_eq!(
        payloads,
        [
            "BC0001L9", "BC0001L9", "BC0002L9", "BC0002L9", "BC0003L9", "BC0003L9"
        ]
    );
}

#[test]
fn count_rejects_overflow_and_keeps_the_profile_width() {
    let profile = profile("L9").unwrap();
    let job = |from, count, copies| {
        Job::with_count(profile, from, count, copies, 1, Stock::a4(), Palette::Gray)
    };
    assert!(job("BC0001", 0, 1).is_err());
    assert!(job("BC9999", 2, 1).is_err());
    assert!(job("999999", 2, 1).is_err());
    assert!(job("BC0001", usize::MAX, 1).is_err());
    assert!(job("000001", 5_001, 2).is_err());
    assert!(job("ABCDEF", 2, 1).is_err());
    assert_eq!(
        job("ABCDEF", 1, 1).unwrap().labels(0)[0].payload,
        "ABCDEFL9"
    );
    assert_eq!(
        job("BC9998", 2, 1).unwrap().labels(0)[1].payload,
        "BC9999L9"
    );
}

#[test]
fn range_preserves_zeroes_and_crosses_pages_at_the_starting_slot() {
    let job = Job::new(
        profile("L9").unwrap(),
        "ABC007",
        "ABC009",
        2,
        19,
        Stock::a4(),
        Palette::Gray,
    )
    .unwrap();
    assert_eq!(job.total(), 6);
    assert_eq!(job.pages(), 2);
    let first = job.labels(0);
    assert_eq!(first.len(), 2);
    assert_eq!(first[0].slot, 19);
    assert_eq!(first[1].payload, "ABC007L9");
    let next = job.labels(1);
    assert_eq!(next[0].slot, 1);
    assert_eq!(next[0].payload, "ABC008L9");
    assert_eq!(next[3].payload, "ABC009L9");
}

#[test]
fn validates_media_roles_and_bounds() {
    let make = |id, from, to| {
        let profile = profile(id).unwrap();
        Job::new(
            profile,
            from,
            to,
            1,
            1,
            Stock::default_layout(Paper::A4, profile.family),
            Palette::Gray,
        )
    };
    assert!(make("L9", "ABC001", "ABD004").is_err());
    assert!(make("L9", "ABC010", "ABC009").is_err());
    assert!(make("L9", "CLNU01", "").is_err());
    assert!(make("L9", "DG A01", "").is_err());
    assert!(make("L9", "AB 001", "").is_err());
    assert_eq!(
        make("lto-clean", "CLNU01", "").unwrap().labels(0)[0].payload,
        "CLNU01L1"
    );
    assert_eq!(
        make("lto-diagnostic", "DG A01", "").unwrap().labels(0)[0].payload,
        "DG A01L1"
    );
    assert_eq!(
        make("3592-diagnostic", "CE 012", "").unwrap().labels(0)[0].payload,
        "CE 012JA"
    );
    assert!(make("3592-diagnostic", "CE 01X", "").is_err());
}

#[test]
fn stock_sizing_and_label_artwork_share_physical_coordinates() {
    let profile = profile("JF").unwrap();
    let mut stock = Stock::default_layout(Paper::Letter, profile.family);
    let left = stock.left;
    stock.offset_x = -2.0;
    let job = Job::new(profile, "AB0123", "", 1, 1, stock, Palette::Pastel).unwrap();
    let label = &job.labels(0)[0];
    assert_eq!(label.x, left - 2.0);
    let art = job.artwork(label);
    assert_eq!(art.text.len(), 8);
    assert_eq!(
        art.text[0],
        FontCell {
            character: 'A',
            x: 3.45,
            baseline: 88.5 - (5.5 + (88.5 - 11.0) / 16.0),
            size: 2.7,
            angle: 900,
            color: [0; 3],
        }
    );
    assert!(
        art.fills
            .iter()
            .filter(|fill| fill.color != [0, 0, 0])
            .all(|fill| fill.rect.x < 4.0)
    );
    stock.rows = 3;
    assert!(Job::new(profile, "AB0123", "", 1, 1, stock, Palette::Gray).is_err());
}

#[test]
fn produces_pdf_with_the_selected_paper_and_page_count() {
    let job = Job::new(
        profile("L9").unwrap(),
        "ABC001",
        "ABC005",
        1,
        20,
        Stock::a4(),
        Palette::Vibrant,
    )
    .unwrap();
    let document = tape_label_studio::pdf::render(&job);
    let text = String::from_utf8_lossy(&document);
    assert!(text.starts_with("%PDF-1.4"));
    assert!(text.contains("/Count 2"));
    assert!(text.contains("/MediaBox [0 0 841.890 595.276]"));
    assert!(text.contains(" 0 1 -1 0 "));
    assert!(text.contains("startxref"));
}

#[test]
fn letter_default_layout_matches_the_calibrated_grid() {
    let stock = Stock::default_layout(Paper::Letter, profile("L9").unwrap().family);
    assert_eq!((stock.columns, stock.rows), (10, 2));
    assert_eq!((stock.left, stock.top), (21.9, 34.0));
    assert_eq!((stock.gap_x, stock.gap_y), (7.7, 11.0));
    assert_eq!((stock.offset_x, stock.offset_y), (0.0, 0.0));
}

#[test]
fn landscape_layout_places_ten_vertical_labels_per_row_under_the_header() {
    let profile = profile("LZ").unwrap();
    for (paper, dimensions) in [(Paper::A4, (297.0, 210.0)), (Paper::Letter, (279.4, 215.9))] {
        assert_eq!(paper.dimensions(), dimensions);
        let stock = Stock::default_layout(paper, profile.family);
        assert_eq!((stock.columns, stock.rows), (10, 2));
        assert_eq!(profile.family.sheet_label_dimensions(), (17.0, 79.0));
        let job = Job::new(profile, "SM0001", "SM0020", 1, 1, stock, Palette::Vibrant)
            .unwrap()
            .with_sheet_header("DEMO", "1700-9LZT", "01.12.2026")
            .unwrap();
        let labels = job.labels(0);
        assert_eq!(job.pages(), 1);
        assert_eq!(labels[9].payload, "SM0010LZ");
        assert_eq!(labels[10].payload, "SM0011LZ");
        assert_eq!(labels[0].y, labels[9].y);
        assert_eq!(labels[0].x, labels[10].x);
        assert_eq!(labels[10].y, labels[0].y + 79.0 + stock.gap_y);

        let artwork = job.artwork(&labels[0]);
        let bar = artwork
            .fills
            .iter()
            .find(|fill| fill.color == [0; 3])
            .unwrap()
            .rect;
        assert_eq!(bar.width, 12.2);
        assert!((bar.height - 0.432).abs() < 1e-8);
        assert!(artwork.text[0].baseline > artwork.text[7].baseline);
        assert!(artwork.text[0].baseline - artwork.text[7].baseline > 55.0);
        assert!(artwork.text[0].x < bar.x);
        let [order, part, date, pages] = job.sheet_header(0).unwrap();
        assert!((order.x / dimensions.0 - 0.112).abs() < 1e-8);
        assert!(order.x < part.x && part.x < date.x && date.x < pages.x);
        assert!(order.baseline < labels[0].y && order.baseline > 16.0);
    }
}
