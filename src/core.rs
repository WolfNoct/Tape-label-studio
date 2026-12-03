use crate::article_art::ArticleLayout;
use crate::catalog::{Part, PartFormat};
use std::fmt;

const MAX_LABELS: usize = 10_000;
const HEADER_BASELINE: f64 = 19.5;
const HEADER_CAP_HEIGHT: f64 = 3.0;
const HEADER_ASCENT: f64 = HEADER_CAP_HEIGHT + 0.2;
const HEADER_DESCENT: f64 = 1.2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Lto,
    Ibm3592,
}

impl Family {
    pub fn dimensions(self) -> (f64, f64) {
        match self {
            Self::Lto => (79.0, 17.0),
            Self::Ibm3592 => (88.5, 11.9),
        }
    }

    pub fn sheet_label_dimensions(self) -> (f64, f64) {
        let (width, height) = self.dimensions();
        (height, width)
    }

    fn symbol(self) -> Symbol {
        match self {
            Self::Lto => Symbol {
                module: 0.432,
                quiet: 5.25,
                bar_height: 11.1,
                text_height: 3.2,
            },
            Self::Ibm3592 => Symbol {
                module: 0.500,
                quiet: 5.0,
                bar_height: 7.0,
                text_height: 2.7,
            },
        }
    }
}

struct Symbol {
    module: f64,
    quiet: f64,
    bar_height: f64,
    text_height: f64,
}

#[derive(Clone, Copy, Debug)]
enum Role {
    Data,
    LtoClean,
    TogoUniversalClean,
    LtoDiagnostic,
    IbmClean,
    IbmDiagnostic,
}

#[derive(Clone, Copy, Debug)]
pub struct Profile {
    pub id: &'static str,
    pub name: &'static str,
    pub media_id: &'static str,
    pub family: Family,
    role: Role,
    volser_length: usize,
    part: Option<Part>,
}

impl Profile {
    const fn data(family: Family, id: &'static str, name: &'static str) -> Self {
        Self {
            id,
            name,
            media_id: id,
            family,
            role: Role::Data,
            volser_length: 6,
            part: None,
        }
    }

    pub(crate) fn for_part(part: Part) -> Result<Self, Error> {
        use PartFormat::*;
        let id = match part.format {
            Cleaning | CleaningVertical | GenerationCleaning => "lto-clean",
            Diagnostic | DiagnosticVertical => "lto-diagnostic",
            _ => part.media_id,
        };
        let mut profile =
            profile(id).ok_or_else(|| Error(format!("Нет профиля для {}.", part.number)))?;
        profile.media_id = part.media_id;
        profile.part = Some(part);
        if matches!(part.number, "1700-CUHT" | "1700-CUT") {
            profile.role = Role::TogoUniversalClean;
        }
        profile.volser_length = match part.format {
            Seven | SevenVertical => 7,
            Eight | EightVertical => 8,
            _ => 6,
        };
        Ok(profile)
    }

    pub const fn volser_length(self) -> usize {
        self.volser_length
    }

    pub const fn volser_prefix(self) -> &'static str {
        match self.role {
            Role::Data => "",
            Role::LtoClean | Role::IbmClean => "CLN",
            Role::TogoUniversalClean => "CL",
            Role::LtoDiagnostic => "DG ",
            Role::IbmDiagnostic => "CE ",
        }
    }

    pub fn placeholder(self) -> &'static str {
        match self.role {
            Role::Data if self.volser_length == 8 => "00000000",
            Role::Data if self.volser_length == 7 => "0000000",
            Role::Data => "000000",
            Role::TogoUniversalClean => "CL0000",
            Role::LtoClean | Role::IbmClean => "CLN000",
            Role::LtoDiagnostic => "DG 000",
            Role::IbmDiagnostic => "CE 000",
        }
    }

    pub fn default_palette(self) -> Palette {
        if self
            .part
            .is_some_and(|part| matches!(part.number, "1707-009T" | "1708-009T"))
        {
            return Palette::VibrantOkiData;
        }
        match (self.family, self.role) {
            (Family::Lto, Role::Data) => Palette::Vibrant,
            _ => Palette::Gray,
        }
    }

    fn checksummed(self) -> bool {
        self.part.is_some_and(|part| {
            matches!(part.format, PartFormat::Qualstar | PartFormat::SpectraLogic)
        })
    }

    fn validate(self, value: &str) -> Result<(), Error> {
        let bytes = value.as_bytes();
        let ascii_alnum = |part: &[u8]| {
            part.iter()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        };
        let digits = |part: &[u8]| part.iter().all(u8::is_ascii_digit);

        let valid = bytes.len() == self.volser_length
            && match self.role {
                Role::Data => ascii_alnum(bytes) && !value.starts_with("CLN"),
                Role::TogoUniversalClean => ascii_alnum(bytes),
                Role::LtoClean => {
                    value.starts_with(self.volser_prefix())
                        && ascii_alnum(&bytes[3..4])
                        && digits(&bytes[4..])
                }
                Role::LtoDiagnostic | Role::IbmClean => {
                    value.starts_with(self.volser_prefix()) && ascii_alnum(&bytes[3..])
                }
                Role::IbmDiagnostic => {
                    value.starts_with(self.volser_prefix()) && digits(&bytes[3..])
                }
            };

        if valid {
            Ok(())
        } else {
            Err(Error(format!(
                "Проверьте VOLSER «{value}». Пример для этого профиля — {}.",
                self.placeholder()
            )))
        }
    }
}

use Family::{Ibm3592, Lto};

pub const PROFILES: &[Profile] = &[
    Profile::data(Lto, "L9", "LTO‑9 · L9 · 18 ТБ"),
    Profile::data(Lto, "L8", "LTO‑8 · L8 · 12 ТБ"),
    Profile::data(Lto, "L7", "LTO‑7 · L7 · 6 ТБ"),
    Profile::data(Lto, "M8", "LTO‑7 Type M · M8 · 9 ТБ"),
    Profile::data(Lto, "L6", "LTO‑6 · L6"),
    Profile::data(Lto, "L5", "LTO‑5 · L5"),
    Profile::data(Lto, "L4", "LTO‑4 · L4"),
    Profile::data(Lto, "L3", "LTO‑3 · L3"),
    Profile::data(Lto, "L2", "LTO‑2 · L2"),
    Profile::data(Lto, "L1", "LTO‑1 · L1"),
    Profile::data(Lto, "LA", "LTO‑10 Type A · LA · 30 ТБ"),
    Profile::data(Lto, "PA", "LTO‑10 Type P · PA · 40 ТБ"),
    Profile::data(Lto, "LZ", "LTO‑9 WORM · LZ"),
    Profile::data(Lto, "LY", "LTO‑8 WORM · LY"),
    Profile::data(Lto, "LX", "LTO‑7 WORM · LX"),
    Profile::data(Lto, "LW", "LTO‑6 WORM · LW"),
    Profile::data(Lto, "LV", "LTO‑5 WORM · LV"),
    Profile::data(Lto, "LU", "LTO‑4 WORM · LU"),
    Profile::data(Lto, "LT", "LTO‑3 WORM · LT"),
    Profile::data(Lto, "LH", "LTO‑10 WORM · LH"),
    Profile {
        id: "lto-clean",
        name: "LTO · чистка · L1",
        media_id: "L1",
        family: Lto,
        role: Role::LtoClean,
        ..Profile::data(Lto, "lto-clean", "LTO · чистка · L1")
    },
    Profile {
        id: "lto-diagnostic",
        name: "LTO · диагностика · L1",
        media_id: "L1",
        family: Lto,
        role: Role::LtoDiagnostic,
        ..Profile::data(Lto, "lto-diagnostic", "LTO · диагностика · L1")
    },
    Profile::data(Ibm3592, "JA", "IBM 3592 · данные · JA"),
    Profile::data(Ibm3592, "JB", "IBM 3592 · данные · JB"),
    Profile::data(Ibm3592, "JC", "IBM 3592 · данные · JC"),
    Profile::data(Ibm3592, "JD", "IBM 3592 · данные · JD"),
    Profile::data(Ibm3592, "JE", "IBM 3592 · данные · JE"),
    Profile::data(Ibm3592, "JF", "IBM 3592 · данные · JF"),
    Profile::data(Ibm3592, "JJ", "IBM 3592 · Economy · JJ"),
    Profile::data(Ibm3592, "JK", "IBM 3592 · Economy · JK"),
    Profile::data(Ibm3592, "JL", "IBM 3592 · Economy · JL"),
    Profile::data(Ibm3592, "JM", "IBM 3592 · Economy · JM"),
    Profile::data(Ibm3592, "JR", "IBM 3592 · WORM · JR"),
    Profile::data(Ibm3592, "JW", "IBM 3592 · WORM · JW"),
    Profile::data(Ibm3592, "JX", "IBM 3592 · WORM · JX"),
    Profile::data(Ibm3592, "JY", "IBM 3592 · WORM · JY"),
    Profile::data(Ibm3592, "JZ", "IBM 3592 · WORM · JZ"),
    Profile::data(Ibm3592, "JV", "IBM 3592 · WORM · JV"),
    Profile {
        id: "3592-clean",
        name: "IBM 3592 · чистка · JA",
        media_id: "JA",
        family: Ibm3592,
        role: Role::IbmClean,
        ..Profile::data(Ibm3592, "3592-clean", "IBM 3592 · чистка · JA")
    },
    Profile {
        id: "3592-diagnostic",
        name: "IBM 3592 · диагностика · JA",
        media_id: "JA",
        family: Ibm3592,
        role: Role::IbmDiagnostic,
        ..Profile::data(Ibm3592, "3592-diagnostic", "IBM 3592 · диагностика · JA")
    },
];

pub fn profile(id: &str) -> Option<Profile> {
    PROFILES.iter().copied().find(|profile| profile.id == id)
}

#[derive(Debug)]
pub struct Error(pub String);

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

#[derive(Clone, Copy, Debug)]
pub enum Paper {
    A4,
    Letter,
}

impl Paper {
    pub fn dimensions(self) -> (f64, f64) {
        match self {
            Self::A4 => (297.0, 210.0),
            Self::Letter => (279.4, 215.9),
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::A4 => "A4",
            Self::Letter => "Letter",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Stock {
    pub paper: Paper,
    pub columns: usize,
    pub rows: usize,
    pub left: f64,
    pub top: f64,
    pub gap_x: f64,
    pub gap_y: f64,
    pub offset_x: f64,
    pub offset_y: f64,
}

impl Stock {
    pub fn a4() -> Self {
        Self::default_layout(Paper::A4, Family::Lto)
    }

    pub fn default_layout(paper: Paper, family: Family) -> Self {
        let columns = 10;
        let (left, gap_x) = match (paper, family) {
            (Paper::Letter, Family::Lto) => (21.9, 7.7),
            _ => {
                let column_pitch = 24.5;
                let (label_width, _) = family.sheet_label_dimensions();
                let grid_width = (columns - 1) as f64 * column_pitch + label_width;
                let left = ((paper.dimensions().0 - grid_width) * 5.0).round() / 10.0;
                (left, column_pitch - label_width)
            }
        };
        let (top, gap_y) = match family {
            Family::Lto => (34.0, 11.0),
            Family::Ibm3592 => (22.5, 3.5),
        };
        Self {
            paper,
            columns,
            rows: 2,
            left,
            top,
            gap_x,
            gap_y,
            offset_x: 0.0,
            offset_y: 0.0,
        }
    }

    pub(crate) fn validate(self, family: Family) -> Result<(), Error> {
        if self.columns == 0 || self.rows == 0 || self.columns > 32 || self.rows > 32 {
            return Err(Error(
                "Число столбцов и рядов должно быть от 1 до 32.".into(),
            ));
        }
        let (paper_width, paper_height) = self.paper.dimensions();
        let (width, height) = family.sheet_label_dimensions();
        let x = self.left + self.offset_x;
        let y = self.top + self.offset_y;
        let right = x + self.columns as f64 * width + (self.columns - 1) as f64 * self.gap_x;
        let bottom = y + self.rows as f64 * height + (self.rows - 1) as f64 * self.gap_y;
        let values = [
            self.left,
            self.top,
            self.gap_x,
            self.gap_y,
            self.offset_x,
            self.offset_y,
            right,
            bottom,
        ];
        if values.iter().any(|value| !value.is_finite())
            || [self.left, self.top, self.gap_x, self.gap_y, x, y]
                .iter()
                .any(|&value| value < 0.0)
            || right > paper_width + 1e-8
            || bottom > paper_height + 1e-8
        {
            return Err(Error(
                "Сетка этикеток выходит за пределы листа. Проверьте поля и интервалы.".into(),
            ));
        }
        Ok(())
    }

    pub(crate) fn validate_header_position(self) -> Result<(), Error> {
        if self.top + self.offset_y < 22.0 {
            return Err(Error(
                "Для подписей нужен верхний отступ от 22 мм с учётом смещения Y. Увеличьте отступ или выключите подписи."
                    .into(),
            ));
        }
        Ok(())
    }

    pub fn capacity(self) -> usize {
        self.columns * self.rows
    }

    pub fn position(self, slot: usize, family: Family) -> (f64, f64) {
        let (width, height) = family.sheet_label_dimensions();
        (
            self.left + self.offset_x + (slot % self.columns) as f64 * (width + self.gap_x),
            self.top + self.offset_y + (slot / self.columns) as f64 * (height + self.gap_y),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Palette {
    Gray,
    /// Vibrant-Phaser, the default for LTO data labels.
    Vibrant,
    VibrantOriginal,
    VibrantOkiData,
    Standard,
    Pastel,
    PastelPhaser,
}

impl Palette {
    pub(crate) fn background(self, digit: usize) -> Option<[u8; 3]> {
        // RGB entries for 0–9 in the saved Setup Colors tables.
        let table: &[u32; 10] = match self {
            Self::Gray => return None,
            Self::Vibrant => &[
                0xFF4D00, 0xFFFF00, 0xC1D100, 0x7FE2FF, 0xBABEBA, 0xD18444, 0xF763D6, 0x93C100,
                0xFFA903, 0x9668D1,
            ],
            Self::VibrantOriginal => &[
                0xF50032, 0xFFFF00, 0x8CB226, 0x33FFFF, 0xBABEBA, 0xD16D1E, 0xE060A8, 0x07E028,
                0xFFA903, 0x754CFF,
            ],
            Self::VibrantOkiData => &[
                0xDD3333, 0xFFFF00, 0xADE02D, 0x69EBFF, 0x9EA59E, 0xD18444, 0xF763D6, 0x49A300,
                0xFCB017, 0x9981E2,
            ],
            Self::Standard => &[
                0xFF2626, 0x440C00, 0x26FF47, 0x006289, 0x6B6B6B, 0xD16D1E, 0x269EFF, 0x00845E,
                0x9E673A, 0x2B00D1,
            ],
            Self::Pastel => &[
                0xF49999, 0xFFFF00, 0xB2EF16, 0x93E0EF, 0xFF9B4C, 0x70EF70, 0xD16D1E, 0xAFEFBA,
                0xFFA5CC, 0xBFC1FF,
            ],
            Self::PastelPhaser => &[
                0xE07A7A, 0xFFFF00, 0xC1D100, 0x7FE2FF, 0xFFA903, 0xD6FFA3, 0xD16D1E, 0xBFFFC9,
                0xFFA3D6, 0xD3B2FF,
            ],
        };
        let [_, red, green, blue] = table[digit].to_be_bytes();
        Some([red, green, blue])
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug)]
pub struct Barcode {
    pub bars: Vec<Rect>,
}

const CODE39_ALPHABET: &[u8; 43] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ-. $/+%";

fn code39_index(character: u8) -> Option<usize> {
    CODE39_ALPHABET.iter().position(|&item| item == character)
}

fn code39_checksum(data: &str) -> Option<u8> {
    let sum = data
        .bytes()
        .try_fold(0, |sum, c| Some(sum + code39_index(c)?))?;
    Some(CODE39_ALPHABET[sum % CODE39_ALPHABET.len()])
}

pub fn barcode(payload: &str, profile: Profile) -> Result<Barcode, Error> {
    const ENCODINGS: [u16; 43] = [
        0x034, 0x121, 0x061, 0x160, 0x031, 0x130, 0x070, 0x025, 0x124, 0x064, 0x109, 0x049, 0x148,
        0x019, 0x118, 0x058, 0x00d, 0x10c, 0x04c, 0x01c, 0x103, 0x043, 0x142, 0x013, 0x112, 0x052,
        0x007, 0x106, 0x046, 0x016, 0x181, 0x0c1, 0x1c0, 0x091, 0x190, 0x0d0, 0x085, 0x184, 0x0c4,
        0x0a8, 0x0a2, 0x08a, 0x02a,
    ];
    let data = if profile.checksummed() {
        let Some((data, check)) =
            payload.split_at_checked(profile.volser_length + profile.media_id.len())
        else {
            return Err(Error("Требуется контрольный знак Code 39.".into()));
        };
        if !code39_checksum(data).is_some_and(|expected| check.as_bytes() == [expected]) {
            return Err(Error("Неверный контрольный знак Code 39.".into()));
        }
        data
    } else {
        payload
    };
    let Some(value) = data.strip_suffix(profile.media_id) else {
        return Err(Error("Код носителя не соответствует профилю.".into()));
    };
    profile.validate(value)?;

    let mut symbol = profile.family.symbol();
    if let Some(part) = profile.part {
        let (start, end) = ArticleLayout::for_part(part).barcode_span();
        let label_length = profile.family.dimensions().0;
        let character_count = (payload.len() + 2) as f64;
        // Each character has six narrow elements and three 2.75× elements.
        let units = character_count * 14.25 + character_count - 1.0;
        let quiet_margin = 4.32;
        if payload.len() > 8 {
            let max_module = (label_length - 2.0 * quiet_margin) / units;
            symbol.module = ((end - start) / units).clamp(0.356, max_module.min(symbol.module));
        }
        if !matches!(part.format, PartFormat::Reference | PartFormat::ReferenceAb) {
            let span = units * symbol.module;
            symbol.quiet = ((start + end - span) / 2.0)
                .clamp(quiet_margin, label_length - quiet_margin - span);
        }
    }
    let (_, label_height) = profile.family.dimensions();
    let mut x = symbol.quiet;
    let mut bars = Vec::with_capacity((payload.len() + 2) * 5);
    for c in std::iter::once(b'*')
        .chain(payload.bytes())
        .chain(std::iter::once(b'*'))
    {
        let encoding = match c {
            b'*' => 0x094,
            _ => ENCODINGS[code39_index(c).expect("validated Code 39 character")],
        };
        for element in 0..9 {
            let width = if encoding & (1 << (8 - element)) != 0 {
                symbol.module * 2.75
            } else {
                symbol.module
            };
            if element % 2 == 0 {
                bars.push(Rect {
                    x,
                    y: label_height - 0.55 - symbol.bar_height,
                    width,
                    height: symbol.bar_height,
                });
            }
            x += width;
        }
        x += symbol.module;
    }
    Ok(Barcode { bars })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontCell {
    pub character: char,
    pub x: f64,
    pub baseline: f64,
    pub size: f64,
    pub angle: i32,
    pub color: [u8; 3],
}

pub struct Fill {
    pub color: [u8; 3],
    pub rect: Rect,
}

pub struct Artwork {
    pub fills: Vec<Fill>,
    pub text: Vec<FontCell>,
}

#[derive(Debug)]
pub struct Label {
    pub payload: String,
    pub slot: usize,
    pub x: f64,
    pub y: f64,
}

#[derive(Debug)]
enum Sequence {
    Single(String),
    Range {
        prefix: String,
        width: usize,
        start: usize,
        count: usize,
    },
}

impl Sequence {
    fn new(profile: Profile, from: &str, to: &str) -> Result<Self, Error> {
        let from = from.trim().to_ascii_uppercase();
        let to = to.trim().to_ascii_uppercase();
        profile.validate(&from)?;
        if to.is_empty() || to == from {
            return Ok(Self::Single(from));
        }
        profile.validate(&to)?;

        let (prefix, digits) = Self::split_suffix(&from);
        let suffix = to
            .strip_prefix(prefix)
            .filter(|suffix| suffix.len() == digits.len());
        let Some((start, end)) = digits
            .parse::<usize>()
            .ok()
            .zip(suffix.and_then(|number| number.parse::<usize>().ok()))
        else {
            return Err(Error(
                "Для диапазона задайте общий префикс и числовое окончание одной длины.".into(),
            ));
        };
        if end < start {
            return Err(Error(
                "Конец диапазона должен быть не меньше начала.".into(),
            ));
        }
        Ok(Self::Range {
            prefix: prefix.into(),
            width: digits.len(),
            start,
            count: end - start + 1,
        })
    }

    fn with_count(profile: Profile, from: &str, count: usize) -> Result<Self, Error> {
        let from = from.trim().to_ascii_uppercase();
        profile.validate(&from)?;
        if !(1..=MAX_LABELS).contains(&count) {
            return Err(Error(format!(
                "Количество номеров должно быть от 1 до {MAX_LABELS}."
            )));
        }
        if count == 1 {
            return Ok(Self::Single(from));
        }

        let (prefix, digits) = Self::split_suffix(&from);
        let start = digits.parse::<usize>().map_err(|_| {
            Error("Для нескольких номеров первый VOLSER должен оканчиваться цифрами.".into())
        })?;
        let available = 10_usize.pow(digits.len() as u32) - start;
        if count > available {
            return Err(Error(format!(
                "Максимальное количество от «{from}» — {available}. Уменьшите количество или измените первый VOLSER."
            )));
        }
        Ok(Self::Range {
            prefix: prefix.into(),
            width: digits.len(),
            start,
            count,
        })
    }

    fn split_suffix(value: &str) -> (&str, &str) {
        let prefix = value.trim_end_matches(|c: char| c.is_ascii_digit());
        value.split_at(prefix.len())
    }

    fn len(&self) -> usize {
        match self {
            Self::Single(_) => 1,
            Self::Range { count, .. } => *count,
        }
    }

    fn at(&self, index: usize) -> String {
        match self {
            Self::Single(value) => value.clone(),
            Self::Range {
                prefix,
                width,
                start,
                ..
            } => format!("{prefix}{:0width$}", start + index),
        }
    }
}

pub struct Job {
    profile: Profile,
    stock: Stock,
    sequence: Sequence,
    copies: usize,
    start_slot: usize,
    palette: Palette,
    header: Option<SheetHeader>,
}

struct SheetHeader {
    order: String,
    part: String,
    date: String,
}

pub struct SheetText {
    pub text: String,
    pub x: f64,
    pub baseline: f64,
    /// Height from the baseline to the top of a flat capital, in millimeters.
    pub cap_height: f64,
    pub max_width: f64,
}

impl Job {
    pub fn new(
        profile: Profile,
        from: &str,
        to: &str,
        copies: usize,
        start_slot: usize,
        stock: Stock,
        palette: Palette,
    ) -> Result<Self, Error> {
        Self::from_sequence(
            profile,
            Sequence::new(profile, from, to),
            copies,
            start_slot,
            stock,
            palette,
        )
    }

    pub fn with_count(
        profile: Profile,
        first: &str,
        count: usize,
        copies: usize,
        start_slot: usize,
        stock: Stock,
        palette: Palette,
    ) -> Result<Self, Error> {
        Self::from_sequence(
            profile,
            Sequence::with_count(profile, first, count),
            copies,
            start_slot,
            stock,
            palette,
        )
    }

    fn from_sequence(
        profile: Profile,
        sequence: Result<Sequence, Error>,
        copies: usize,
        start_slot: usize,
        stock: Stock,
        palette: Palette,
    ) -> Result<Self, Error> {
        stock.validate(profile.family)?;
        let sequence = sequence?;
        if copies == 0 || copies > MAX_LABELS / sequence.len() {
            return Err(Error(format!(
                "Тираж должен содержать от 1 до {MAX_LABELS} этикеток."
            )));
        }
        if !(1..=stock.capacity()).contains(&start_slot) {
            return Err(Error(format!(
                "Начальная позиция должна быть от 1 до {}.",
                stock.capacity()
            )));
        }
        Ok(Self {
            profile,
            stock,
            sequence,
            copies,
            start_slot,
            palette,
            header: None,
        })
    }

    pub fn with_sheet_header(mut self, order: &str, part: &str, date: &str) -> Result<Self, Error> {
        let order = order.trim();
        let part = part.trim();
        for (name, value) in [("Номер счёта", order), ("Артикул", part)] {
            if value.len() > 20 || !value.bytes().all(|byte| (b' '..=b'~').contains(&byte)) {
                return Err(Error(format!(
                    "В поле «{name}» можно ввести до 20 латинских букв, цифр или знаков ASCII."
                )));
            }
        }
        if date.len() != 10
            || !date.bytes().enumerate().all(|(index, byte)| match index {
                2 | 5 => byte == b'.',
                _ => byte.is_ascii_digit(),
            })
        {
            return Err(Error("Дата листа должна быть в формате ДД.ММ.ГГГГ.".into()));
        }
        self.stock.validate_header_position()?;
        self.header = Some(SheetHeader {
            order: if order.is_empty() { "-" } else { order }.into(),
            part: if part.is_empty() { "-" } else { part }.into(),
            date: date.into(),
        });
        Ok(self)
    }

    pub fn sheet_header(&self, page: usize) -> Option<[SheetText; 4]> {
        let header = self.header.as_ref()?;
        if page >= self.pages() {
            return None;
        }
        let (width, _) = self.stock.paper.dimensions();
        let positions = [0.112, 0.408, 0.568, 0.690].map(|ratio| width * ratio);
        let columns = [
            format!("Order# {}", header.order),
            format!("Part# {}", header.part),
            format!("Date {}", header.date),
            format!("Page {} / {}", page + 1, self.pages()),
        ];
        let ends = [
            positions[1] - 3.0,
            positions[2] - 3.0,
            positions[3] - 3.0,
            width - 12.0,
        ];
        let mut spans = positions.into_iter().zip(ends);
        Some(columns.map(|text| {
            let (x, end) = spans.next().expect("each caption has a column");
            SheetText {
                text,
                x,
                baseline: HEADER_BASELINE,
                cap_height: HEADER_CAP_HEIGHT,
                max_width: end - x,
            }
        }))
    }

    pub fn sheet_header_bounds(&self) -> Option<Rect> {
        let [first, _, _, last] = self.sheet_header(self.pages() - 1)?;
        // A conservative bound on the page number's width in either rendering font.
        let last_width = (last.cap_height * 1.5 * last.text.len() as f64).min(last.max_width);
        Some(Rect {
            x: first.x,
            y: HEADER_BASELINE - HEADER_ASCENT,
            width: last.x + last_width - first.x,
            height: HEADER_ASCENT + HEADER_DESCENT,
        })
    }

    pub fn profile(&self) -> Profile {
        self.profile
    }
    pub fn stock(&self) -> Stock {
        self.stock
    }
    pub fn total(&self) -> usize {
        self.sequence.len() * self.copies
    }

    pub fn pages(&self) -> usize {
        (self.start_slot - 1 + self.total()).div_ceil(self.stock.capacity())
    }

    pub fn labels(&self, page: usize) -> Vec<Label> {
        if page >= self.pages() {
            return Vec::new();
        }
        let capacity = self.stock.capacity();
        let start = page * capacity;
        let occupied = self.start_slot - 1;
        (start.max(occupied)..(start + capacity).min(occupied + self.total()))
            .map(|index| {
                let slot = index % capacity;
                let (x, y) = self.stock.position(slot, self.profile.family);
                let mut payload = self.sequence.at((index - occupied) / self.copies);
                payload.push_str(self.profile.media_id);
                if self.profile.checksummed() {
                    payload.push(char::from(
                        code39_checksum(&payload).expect("validated Code 39 data"),
                    ));
                }
                Label {
                    payload,
                    slot: slot + 1,
                    x,
                    y,
                }
            })
            .collect()
    }

    pub fn artwork(&self, label: &Label) -> Artwork {
        let code = barcode(&label.payload, self.profile).expect("job contains a validated payload");
        if let Some(part) = self.profile.part {
            let volser = &label.payload[..self.profile.volser_length];
            return ArticleLayout::for_part(part).artwork(part, volser, self.palette, code);
        }
        let symbol = self.profile.family.symbol();
        let (width, _) = self.profile.family.dimensions();
        let lto = self.profile.family == Family::Lto;
        let volser_length = self.profile.volser_length;
        let (rail_x, rail_width, pitch, inset) = if lto {
            (0.15, 4.50, (width - 20.0) / volser_length as f64, 5.0)
        } else {
            (0.38, 3.75, (width - 11.0) / 8.0, 5.5)
        };
        let mut fills = Vec::new();
        let mut text = Vec::new();
        let mut previous_colored = false;
        for (index, character) in label.payload.chars().enumerate() {
            let media = index >= volser_length;
            let along = if lto && media {
                width - 9.5 + (index - volser_length) as f64 * 2.4
            } else {
                inset + (index as f64 + 0.5) * pitch
            };
            let center_y = width - along;
            let color = character
                .to_digit(10)
                .filter(|_| !media)
                .and_then(|digit| self.palette.background(digit as usize));
            if let Some(color) = color {
                fills.push(Fill {
                    color,
                    rect: Rect {
                        x: rail_x,
                        y: center_y - pitch / 2.0,
                        width: rail_width,
                        height: pitch,
                    },
                });
                if lto && previous_colored {
                    let edge = center_y + pitch / 2.0;
                    fills.push(Fill {
                        color: [42; 3],
                        rect: Rect {
                            x: rail_x,
                            y: edge - 0.05,
                            width: rail_width,
                            height: 0.10,
                        },
                    });
                }
            }
            previous_colored = color.is_some();
            let size = match (lto, media) {
                (true, false) => 4.25,
                (true, true) => 2.6,
                (false, _) => symbol.text_height,
            };
            let x = if lto {
                rail_x + (rail_width + size * 0.72) / 2.0
            } else {
                3.45
            };
            text.push(FontCell {
                character,
                x,
                baseline: center_y,
                size,
                angle: 900,
                color: [0; 3],
            });
        }
        fills.extend(code.bars.into_iter().map(|rect| Fill {
            color: [0; 3],
            rect: Rect {
                x: if lto { 4.70 } else { rect.y },
                y: if lto {
                    rect.x
                } else {
                    width - rect.x - rect.width
                },
                width: if lto { 12.2 } else { rect.height },
                height: rect.width,
            },
        }));
        Artwork { fills, text }
    }
}
