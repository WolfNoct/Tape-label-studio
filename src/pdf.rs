use crate::Job;
use std::fmt::Write as _;
use std::{fs, io, path::Path};

const POINTS_PER_MM: f64 = 72.0 / 25.4;
const HELVETICA_BOLD_CAP_HEIGHT: f64 = 718.0 / 1000.0;
// Advance widths of printable ASCII in Helvetica-Bold's StandardEncoding, in font units.
const HELVETICA_BOLD_WIDTHS: [u16; 95] = [
    278, 333, 474, 556, 556, 889, 722, 278, 333, 333, 389, 584, 278, 333, 278, 278,
    556, 556, 556, 556, 556, 556, 556, 556, 556, 556, 333, 333, 584, 584, 584, 611,
    975, 722, 722, 722, 722, 667, 611, 778, 722, 278, 556, 722, 611, 833, 722, 778,
    667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 333, 278, 333, 584, 556,
    278, 556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556, 278, 889, 611, 611,
    611, 611, 389, 556, 333, 611, 556, 778, 556, 556, 500, 389, 280, 389, 584,
];

fn point(mm: f64) -> f64 {
    mm * POINTS_PER_MM
}

fn page_stream(job: &Job, page: usize, height: f64) -> String {
    let mut stream = String::new();
    if let Some(header) = job.sheet_header(page) {
        stream.push_str("0 g\n");
        for caption in header {
            let size = caption.cap_height / HELVETICA_BOLD_CAP_HEIGHT;
            let advance: u32 = caption
                .text
                .bytes()
                .map(|code| u32::from(HELVETICA_BOLD_WIDTHS[usize::from(code - b' ')]))
                .sum();
            let width = size * f64::from(advance) / 1000.0;
            let horizontal_scale = (caption.max_width / width).min(1.0);
            let text = caption
                .text
                .replace('\\', "\\\\")
                .replace('(', "\\(")
                .replace(')', "\\)");
            writeln!(
                stream,
                "BT /F1 {:.4} Tf {horizontal_scale:.6} 0 0 1 {:.4} {:.4} Tm ({text}) Tj ET",
                point(size),
                point(caption.x),
                point(height - caption.baseline),
            )
            .unwrap();
        }
    }
    for label in job.labels(page) {
        let art = job.artwork(&label);
        for fill in art.fills {
            let [red, green, blue] = fill.color.map(|component| f64::from(component) / 255.0);
            let rect = fill.rect;
            writeln!(
                stream,
                "{red:.4} {green:.4} {blue:.4} rg {:.4} {:.4} {:.4} {:.4} re f",
                point(label.x + rect.x),
                point(height - label.y - rect.y - rect.height),
                point(rect.width),
                point(rect.height),
            )
            .unwrap();
        }
        let mut text_color = None;
        for cell in art.text {
            if text_color != Some(cell.color) {
                let [red, green, blue] = cell.color.map(|component| f64::from(component) / 255.0);
                writeln!(stream, "{red:.4} {green:.4} {blue:.4} rg").unwrap();
                text_color = Some(cell.color);
            }
            // Helvetica-Bold's exact widths for the characters used in this application.
            let glyph_width = match cell.character {
                'I' | ' ' => 278,
                'J' => 556,
                'L' => 611,
                'E' | 'S' | 'T' | 'Z' | 'F' => 667,
                'M' => 833,
                'W' => 944,
                'G' | 'O' | 'Q' => 778,
                '0'..='9' => 556,
                _ => 722,
            };
            let half = cell.size * f64::from(glyph_width) / 2000.0;
            let (matrix, x, y) = match cell.angle {
                900 => ("0 1 -1 0", cell.x, cell.baseline + half),
                -900 => ("0 -1 1 0", cell.x, cell.baseline - half),
                _ => ("1 0 0 1", cell.x - half, cell.baseline),
            };
            writeln!(
                stream,
                "BT /F1 {:.4} Tf {matrix} {:.4} {:.4} Tm ({}) Tj ET",
                point(cell.size),
                point(label.x + x),
                point(height - label.y - y),
                cell.character,
            )
            .unwrap();
        }
    }
    stream
}

pub fn render(job: &Job) -> Vec<u8> {
    use std::io::Write as _;

    let (width, height) = job.stock().paper.dimensions();
    let mut pdf = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = vec![0];

    let object = |pdf: &mut Vec<u8>, offsets: &mut Vec<usize>, value: &str| {
        let number = offsets.len();
        offsets.push(pdf.len());
        writeln!(pdf, "{number} 0 obj\n{value}\nendobj").unwrap();
    };

    object(&mut pdf, &mut offsets, "<< /Type /Catalog /Pages 2 0 R >>");
    let kids: String = (0..job.pages())
        .map(|page| format!("{} 0 R ", 4 + page * 2))
        .collect();
    object(
        &mut pdf,
        &mut offsets,
        &format!("<< /Type /Pages /Count {} /Kids [{kids}] >>", job.pages()),
    );
    object(
        &mut pdf,
        &mut offsets,
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>",
    );

    for page in 0..job.pages() {
        let stream = page_stream(job, page, height);
        object(
            &mut pdf,
            &mut offsets,
            &format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.3} {:.3}] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
                point(width),
                point(height),
                5 + page * 2,
            ),
        );
        object(
            &mut pdf,
            &mut offsets,
            &format!("<< /Length {} >>\nstream\n{stream}endstream", stream.len(),),
        );
    }
    let xref = pdf.len();
    writeln!(pdf, "xref\n0 {}\n0000000000 65535 f ", offsets.len()).unwrap();
    for offset in &offsets[1..] {
        writeln!(pdf, "{offset:010} 00000 n ").unwrap();
    }
    writeln!(
        pdf,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF",
        offsets.len()
    )
    .unwrap();
    pdf
}

pub fn save(job: &Job, path: &Path) -> io::Result<()> {
    use std::io::Write as _;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let (temporary, mut file) = loop {
        let sequence = NEXT.fetch_add(1, Ordering::Relaxed);
        let temporary = parent.join(format!(".tape-label-{}-{sequence}.tmp", std::process::id()));
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
        {
            Ok(file) => break (temporary, file),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    };
    let written = file.write_all(&render(job)).and_then(|()| file.sync_all());
    drop(file);
    let result = written.and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}
