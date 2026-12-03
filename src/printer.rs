use crate::win::*;
use std::{ffi::OsString, mem::size_of, os::windows::ffi::OsStringExt, path::PathBuf, ptr::null};
use tape_label_studio::{Job, Paper, Rect as Millimeters, SheetText};

const PD_PAGENUMS: u32 = 0x00000002;
const PD_NOSELECTION: u32 = 0x00000004;
const PD_RETURNDC: u32 = 0x00000100;
const PD_RETURNDEFAULT: u32 = 0x00000400;
const PD_USEDEVMODECOPIESANDCOLLATE: u32 = 0x00040000;
const PD_HIDEPRINTTOFILE: u32 = 0x00100000;
const ARIAL_BOLD_CAP_HEIGHT: f64 = 1466.0 / 2048.0;

#[derive(Clone, Copy)]
pub struct Transform {
    pub left: f64,
    pub top: f64,
    pub scale_x: f64,
    pub scale_y: f64,
}

impl Transform {
    pub fn coords(self, x: f64, y: f64) -> (i32, i32) {
        (
            (self.left + x * self.scale_x).round() as i32,
            (self.top + y * self.scale_y).round() as i32,
        )
    }

    pub fn rect(self, x: f64, y: f64, rect: Millimeters) -> Rect {
        let (left, top) = self.coords(x + rect.x, y + rect.y);
        let (right, bottom) = self.coords(x + rect.x + rect.width, y + rect.y + rect.height);
        Rect {
            left,
            top,
            right,
            bottom,
        }
    }
}

fn draw_sheet_caption(dc: Hdc, transform: Transform, caption: &SheetText) -> bool {
    let (x, y) = transform.coords(caption.x, caption.baseline);
    let text = wide(&caption.text);
    let len = (text.len() - 1) as i32;
    let mut extent = Size::default();
    unsafe {
        if GetTextExtentPoint32W(dc, text.as_ptr(), len, &mut extent) == 0 {
            return false;
        }
        let aspect_ratio = transform.scale_x / transform.scale_y;
        let available_width = caption.max_width * transform.scale_x;
        let horizontal_scale = aspect_ratio.min(available_width / f64::from(extent.width.max(1)));
        if horizontal_scale == 1.0 {
            return TextOutW(dc, x, y, text.as_ptr(), len) != 0;
        }

        let saved = SaveDC(dc);
        if saved == 0 {
            return false;
        }
        let horizontal = XForm {
            scale_x: horizontal_scale as f32,
            shear_y: 0.0,
            shear_x: 0.0,
            scale_y: 1.0,
            offset_x: x as f32,
            offset_y: 0.0,
        };
        let drawn = SetGraphicsMode(dc, GM_ADVANCED) != 0
            && SetWorldTransform(dc, &horizontal) != 0
            && TextOutW(dc, 0, y, text.as_ptr(), len) != 0;
        RestoreDC(dc, saved);
        drawn
    }
}

pub fn draw_page(dc: Hdc, transform: Transform, job: &Job, page: usize) -> bool {
    if let Some(header) = job.sheet_header(page) {
        let size = header[0].cap_height / ARIAL_BOLD_CAP_HEIGHT;
        let typeface = font(
            "Arial",
            (size * transform.scale_y).round().max(1.0) as i32,
            700,
        );
        if typeface.0.is_null() {
            return false;
        }
        let drawn = unsafe {
            let previous_font = SelectObject(dc, typeface.0);
            let previous_mode = SetBkMode(dc, 1);
            let previous_align = SetTextAlign(dc, 0x0018);
            let previous_color = SetTextColor(dc, rgb([0; 3]));
            let drawn = header
                .iter()
                .all(|caption| draw_sheet_caption(dc, transform, caption));
            SetTextColor(dc, previous_color);
            SetTextAlign(dc, previous_align);
            SetBkMode(dc, previous_mode);
            SelectObject(dc, previous_font);
            drawn
        };
        if !drawn {
            return false;
        }
    }
    let labels = job.labels(page);
    let Some(first) = labels.first() else {
        return true;
    };
    let first_art = job.artwork(first);
    let angle = first_art.text[0].angle;
    let scale = if angle == 0 {
        transform.scale_y
    } else {
        transform.scale_x
    };
    let size_to_pixels = |size: f64| (size * scale).round().max(1.0) as i32;
    let full_size = size_to_pixels(first_art.text[0].size);
    let media_size = size_to_pixels(first_art.text.last().unwrap().size);
    let typeface = font_at_angle("Arial", full_size, 700, angle);
    let media_typeface = font_at_angle("Arial", media_size, 700, angle);
    if typeface.0.is_null() || media_typeface.0.is_null() {
        return false;
    }

    unsafe {
        let previous_font = SelectObject(dc, typeface.0);
        let previous_mode = SetBkMode(dc, 1);
        let previous_align = SetTextAlign(dc, 0x0006 | 0x0018);
        let previous_color = SetTextColor(dc, rgb([0; 3]));
        let result = labels.iter().all(|label| {
            let art = job.artwork(label);
            art.fills.iter().all(|fill| {
                let rect = transform.rect(label.x, label.y, fill.rect);
                rect.left == rect.right
                    || rect.top == rect.bottom
                    || rectangle(dc, rect, fill.color)
            }) && art.text.iter().all(|cell| {
                let font = if size_to_pixels(cell.size) == full_size {
                    typeface.0
                } else {
                    media_typeface.0
                };
                SelectObject(dc, font);
                SetTextColor(dc, rgb(cell.color));
                let (x, y) = transform.coords(label.x + cell.x, label.y + cell.baseline);
                let character = cell.character as u16;
                TextOutW(dc, x, y, &character, 1) != 0
            })
        });
        SetTextColor(dc, previous_color);
        SetTextAlign(dc, previous_align);
        SetBkMode(dc, previous_mode);
        SelectObject(dc, previous_font);
        result
    }
}

struct Device(PrintDialog);

// Public prefix of Windows DEVMODEW, through the printer paper-size field.
#[repr(C)]
struct PrinterPaperMode {
    name: [u16; 32],
    specification_version: u16,
    driver_version: u16,
    size: u16,
    driver_extra: u16,
    fields: u32,
    orientation: i16,
    paper_size: i16,
}

impl Device {
    fn for_landscape(owner: Hwnd, paper: Paper) -> Self {
        let mut dialog = PrintDialog::default();
        dialog.size = size_of::<PrintDialog>() as u32;
        dialog.owner = owner;
        dialog.flags = PD_RETURNDEFAULT;
        let mut device = Self(dialog);
        if unsafe { PrintDlgW(&mut device.0) } == 0 {
            return device;
        }
        let handle = device.0.dev_mode;
        unsafe {
            if !handle.is_null()
                && GlobalSize(handle) >= size_of::<PrinterPaperMode>()
                && let Some(mode) = GlobalLock(handle).cast::<PrinterPaperMode>().as_mut()
            {
                if usize::from(mode.size) >= size_of::<PrinterPaperMode>() {
                    const CUSTOM_SIZE_FIELDS: u32 = 0x0000000c | 0x00010000;
                    const ORIENTATION_AND_PAPER: u32 = 0x00000003;
                    const DMORIENT_LANDSCAPE: i16 = 2;
                    const DMPAPER_LETTER: i16 = 1;
                    const DMPAPER_A4: i16 = 9;
                    mode.fields = (mode.fields & !CUSTOM_SIZE_FIELDS) | ORIENTATION_AND_PAPER;
                    mode.orientation = DMORIENT_LANDSCAPE;
                    mode.paper_size = match paper {
                        Paper::A4 => DMPAPER_A4,
                        Paper::Letter => DMPAPER_LETTER,
                    };
                }
                GlobalUnlock(handle);
            }
        }
        device
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        unsafe {
            if !self.0.dc.is_null() {
                DeleteDC(self.0.dc);
            }
            if !self.0.dev_mode.is_null() {
                GlobalFree(self.0.dev_mode);
            }
            if !self.0.dev_names.is_null() {
                GlobalFree(self.0.dev_names);
            }
        }
    }
}

pub fn print(owner: Hwnd, job: &Job) -> Result<Option<i32>, String> {
    let mut dialog = Device::for_landscape(owner, job.stock().paper);
    dialog.0.flags =
        PD_NOSELECTION | PD_RETURNDC | PD_USEDEVMODECOPIESANDCOLLATE | PD_HIDEPRINTTOFILE;
    dialog.0.min_page = 1;
    dialog.0.max_page = job.pages() as u16;
    dialog.0.from_page = 1;
    dialog.0.to_page = dialog.0.max_page;
    dialog.0.copies = 1;
    unsafe {
        if PrintDlgW(&mut dialog.0) == 0 {
            return common_dialog_result("Печать");
        }
        let dc = dialog.0.dc;
        if dc.is_null() {
            return Err("Windows не вернула устройство печати.".into());
        }
        let pages = if dialog.0.flags & PD_PAGENUMS != 0 {
            let first = usize::from(dialog.0.from_page);
            let last = usize::from(dialog.0.to_page);
            if first == 0 || last < first || last > job.pages() {
                return Err("Проверьте диапазон страниц для печати.".into());
            }
            first - 1..last
        } else {
            0..job.pages()
        };
        let transform = validate_device(dc, job, pages.clone())?;
        let name = wide("Tape Label Studio");
        let info = DocInfo {
            size: size_of::<DocInfo>() as i32,
            name: name.as_ptr(),
            output: null(),
            data_type: null(),
            flags: 0,
        };
        let job_id = StartDocW(dc, &info);
        if job_id <= 0 {
            if job_id == -3 || std::io::Error::last_os_error().raw_os_error() == Some(1223) {
                return Ok(None);
            }
            return Err(system_error("Не удалось открыть задание печати"));
        }
        for page in pages {
            if StartPage(dc) <= 0 || !draw_page(dc, transform, job, page) || EndPage(dc) <= 0 {
                let error = system_error("Не удалось вывести страницу");
                AbortDoc(dc);
                return Err(error);
            }
        }
        if EndDoc(dc) <= 0 {
            let error = system_error("Очередь не подтвердила приём задания");
            AbortDoc(dc);
            return Err(error);
        }
        Ok(Some(job_id))
    }
}

fn validate_device(dc: Hdc, job: &Job, pages: std::ops::Range<usize>) -> Result<Transform, String> {
    let cap = |index| f64::from(unsafe { GetDeviceCaps(dc, index) });
    let x = cap(88) / 25.4;
    let y = cap(90) / 25.4;
    if x <= 0.0 || y <= 0.0 {
        return Err("Драйвер не сообщил разрешение принтера.".into());
    }
    let (width, height) = job.stock().paper.dimensions();
    if (cap(110) / x - width).abs() > 2.0 || (cap(111) / y - height).abs() > 2.0 {
        return Err(format!(
            "Выберите бумагу {} и альбомную ориентацию в свойствах принтера.",
            job.stock().paper.name()
        ));
    }
    let transform = Transform {
        left: -cap(112),
        top: -cap(113),
        scale_x: x,
        scale_y: y,
    };
    let (label_width, label_height) = job.profile().family.sheet_label_dimensions();
    let label_rect = Millimeters {
        x: 0.0,
        y: 0.0,
        width: label_width,
        height: label_height,
    };
    let end_x = cap(8);
    let end_y = cap(10);
    let fits = |rect: Rect| {
        rect.left >= 0
            && rect.top >= 0
            && f64::from(rect.right) <= end_x
            && f64::from(rect.bottom) <= end_y
    };
    if job
        .sheet_header_bounds()
        .is_some_and(|bounds| !fits(transform.rect(0.0, 0.0, bounds)))
    {
        return Err(
            "Подписи выходят за печатаемую область принтера. Для этой очереди отключите подписи."
                .into(),
        );
    }
    for page in pages {
        for label in job.labels(page) {
            let rect = transform.rect(label.x, label.y, label_rect);
            if !fits(rect) {
                return Err("Этикетка выходит за печатаемую область принтера. Скорректируйте поля или сетку.".into());
            }
        }
    }
    Ok(transform)
}

pub fn save_path(owner: Hwnd) -> Result<Option<PathBuf>, String> {
    let filter = wide("Документ PDF (*.pdf)\0*.pdf\0");
    let title = wide("Экспорт этикеток в PDF");
    let extension = wide("pdf");
    let mut buffer = vec![0u16; 32768];
    let name = wide("Этикетки.pdf");
    buffer[..name.len()].copy_from_slice(&name);

    let mut dialog = OpenFileName::default();
    dialog.size = size_of::<OpenFileName>() as u32;
    dialog.owner = owner;
    dialog.filter = filter.as_ptr();
    dialog.filter_index = 1;
    dialog.file = buffer.as_mut_ptr();
    dialog.max_file = buffer.len() as u32;
    dialog.flags = 0x00080000 | 0x00000800 | 0x00000008 | 0x00000002;
    dialog.title = title.as_ptr();
    dialog.default_extension = extension.as_ptr();
    if unsafe { GetSaveFileNameW(&mut dialog) } == 0 {
        return common_dialog_result("Экспорт PDF");
    }
    let len = buffer
        .iter()
        .position(|&char| char == 0)
        .unwrap_or(buffer.len());
    Ok(Some(PathBuf::from(OsString::from_wide(&buffer[..len]))))
}

fn common_dialog_result<T>(action: &str) -> Result<Option<T>, String> {
    let code = unsafe { CommDlgExtendedError() };
    if code == 0 {
        Ok(None)
    } else {
        Err(format!(
            "{action}. Диалог Windows завершился с кодом 0x{code:04X}."
        ))
    }
}

fn system_error(context: &str) -> String {
    format!("{context}. {}", std::io::Error::last_os_error())
}
