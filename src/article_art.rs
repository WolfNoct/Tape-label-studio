use crate::catalog::{Part, PartFormat::*};
use crate::{Artwork, Barcode, Fill, FontCell, Palette, Rect};

// Coordinates along the label are measured from the inner edge of the
// 1 px frame on the 62 × 295 px Select Label samples.
#[derive(Clone, Copy)]
pub(crate) struct ArticleLayout {
    bars: (f64, f64),
    rail: (f64, f64),
    barcode_rows: (u16, u16),
    volser_rows: (u16, u16),
    media_rows: (u16, u16),
    media_size: f64,
    upright: bool,
    reverse_scan: bool,
}

const STANDARD: ArticleLayout = ArticleLayout {
    bars: (4.70, 12.20),
    rail: (0.15, 4.50),
    barcode_rows: (23, 273),
    volser_rows: (51, 282),
    media_rows: (20, 50),
    media_size: 2.6,
    upright: false,
    reverse_scan: false,
};

const VERTICAL: ArticleLayout = ArticleLayout {
    volser_rows: (13, 243),
    media_rows: (251, 273),
    upright: true,
    ..STANDARD
};

fn along(row: u16) -> f64 {
    f64::from(row - 1) * 79.0 / 293.0
}

impl ArticleLayout {
    pub(crate) fn for_part(part: Part) -> Self {
        let mut layout = match part.format {
            ReferenceAb | Ab => Self {
                bars: (0.10, 11.10),
                rail: (11.25, 5.65),
                ..STANDARD
            },
            AbVertical => Self {
                bars: (0.10, 12.10),
                rail: (12.45, 4.40),
                ..VERTICAL
            },
            Vertical | CleaningVertical | DiagnosticVertical => VERTICAL,
            Compact => Self {
                volser_rows: (32, 147),
                media_rows: (12, 32),
                media_size: 2.45,
                ..STANDARD
            },
            CompactVertical => Self {
                volser_rows: (147, 262),
                media_rows: (262, 284),
                ..VERTICAL
            },
            Qualstar => Self {
                bars: (0.10, 10.65),
                rail: (10.80, 6.10),
                barcode_rows: (24, 276),
                volser_rows: (73, 294),
                media_rows: (22, 52),
                media_size: 4.6,
                reverse_scan: true,
                ..STANDARD
            },
            SpectraLogic => Self {
                bars: (5.10, 11.80),
                barcode_rows: (25, 271),
                volser_rows: (98, 282),
                media_rows: (76, 98),
                media_size: 2.6,
                reverse_scan: true,
                ..STANDARD
            },
            Seven => Self {
                barcode_rows: (27, 270),
                volser_rows: (47, 282),
                media_rows: (20, 47),
                reverse_scan: true,
                ..STANDARD
            },
            SevenVertical => Self {
                barcode_rows: (27, 270),
                volser_rows: (13, 248),
                media_rows: (251, 273),
                reverse_scan: true,
                ..VERTICAL
            },
            Eight => Self {
                barcode_rows: (27, 255),
                volser_rows: (49, 277),
                media_rows: (20, 49),
                ..STANDARD
            },
            EightVertical => Self {
                barcode_rows: (27, 259),
                volser_rows: (20, 249),
                media_rows: (251, 273),
                ..VERTICAL
            },
            Reference | Standard | Cleaning | GenerationCleaning | Diagnostic => STANDARD,
        };
        match part.number {
            "1700-004QT" | "1700-007QT" | "1700-00AQT" => {
                layout.barcode_rows = (25, 277);
                layout.volser_rows.0 = 74;
            }
            "1700-4LUSLT" => layout.barcode_rows = (24, 270),
            "1700-M8T" => layout.barcode_rows = (24, 275),
            "1708-0V7T" | "1708-0V8T" => layout.barcode_rows = (25, 257),
            _ => {}
        }
        layout
    }

    pub(crate) fn barcode_span(self) -> (f64, f64) {
        (along(self.barcode_rows.0), along(self.barcode_rows.1))
    }

    fn rail_area(self, rows: (u16, u16)) -> Rect {
        Rect {
            x: self.rail.0,
            y: along(rows.0),
            width: self.rail.1,
            height: along(rows.1) - along(rows.0),
        }
    }

    fn character(self, character: char, center: (f64, f64), size: f64, color: [u8; 3]) -> FontCell {
        FontCell {
            character,
            x: center.0 + if self.upright { 0.0 } else { size * 0.36 },
            baseline: center.1 + if self.upright { size * 0.36 } else { 0.0 },
            size,
            angle: if self.upright { 0 } else { 900 },
            color,
        }
    }

    fn badge(self, text: &mut Vec<FontCell>, characters: &str, area: Rect, color: [u8; 3]) {
        for (index, character) in characters.chars().enumerate() {
            let offset = (index as f64 - 0.5) * self.media_size * 0.68;
            let x = area.x + area.width / 2.0 + if self.upright { offset } else { 0.0 };
            let y = area.y + area.height / 2.0 - if self.upright { 0.0 } else { offset };
            text.push(self.character(character, (x, y), self.media_size, color));
        }
    }

    pub(crate) fn artwork(
        self,
        part: Part,
        volser: &str,
        palette: Palette,
        code: Barcode,
    ) -> Artwork {
        let mut fills = Vec::new();
        let mut text = Vec::new();
        let cells = self.rail_area(self.volser_rows);
        let media = self.rail_area(self.media_rows);
        let diagnostic = matches!(part.format, Diagnostic | DiagnosticVertical);
        let body_color = if diagnostic { [255; 3] } else { [0; 3] };
        let reversed_media = diagnostic || part.media_id == "M8";

        if diagnostic {
            let rows = if self.upright { (13, 282) } else { (12, 282) };
            fills.push(Fill {
                color: [0; 3],
                rect: self.rail_area(rows),
            });
        } else if reversed_media {
            fills.push(Fill {
                color: [0; 3],
                rect: media,
            });
        }

        let pitch = cells.height / volser.len() as f64;
        let size = if self.upright {
            (cells.width / 0.95).min(4.7)
        } else {
            (cells.width / 0.79).min(4.7)
        };
        let mut previous_colored = false;
        for (index, character) in volser.chars().enumerate() {
            let row = if self.upright {
                index
            } else {
                volser.len() - 1 - index
            };
            let y = cells.y + row as f64 * pitch;
            let background = character
                .to_digit(10)
                .filter(|_| !diagnostic)
                .and_then(|digit| palette.background(digit as usize));
            if let Some(color) = background {
                fills.push(Fill {
                    color,
                    rect: Rect {
                        y,
                        height: pitch,
                        ..cells
                    },
                });
                if previous_colored {
                    let edge = if self.upright { y } else { y + pitch };
                    fills.push(Fill {
                        color: [42; 3],
                        rect: Rect {
                            y: edge - 0.05,
                            height: 0.10,
                            ..cells
                        },
                    });
                }
            }
            previous_colored = background.is_some();
            text.push(self.character(
                character,
                (cells.x + cells.width / 2.0, y + pitch / 2.0),
                size,
                body_color,
            ));
        }

        self.badge(
            &mut text,
            part.media_id,
            media,
            if reversed_media { [255; 3] } else { [0; 3] },
        );
        if part.format == SpectraLogic {
            self.badge(&mut text, "SL", self.rail_area((38, 63)), [0; 3]);
        }

        let first = code.bars.first().expect("Code 39 has a start symbol");
        let last = code.bars.last().expect("Code 39 has a stop symbol");
        let opposite = first.x + last.x + last.width;
        fills.extend(code.bars.into_iter().map(|bar| Fill {
            color: [0; 3],
            rect: Rect {
                x: self.bars.0,
                y: if self.reverse_scan {
                    opposite - bar.x - bar.width
                } else {
                    bar.x
                },
                width: self.bars.1,
                height: bar.width,
            },
        }));
        Artwork { fills, text }
    }
}
