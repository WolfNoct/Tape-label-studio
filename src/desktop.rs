use std::{cell::RefCell, io, path::PathBuf, ptr::null};
use tape_label_studio::catalog::{PARTS, Part, part_number};
use tape_label_studio::equipment::{EquipmentFilter, LIBRARIES, VENDORS};
use tape_label_studio::history::{Calibration, Entry, History, SavePlan, Template};
use tape_label_studio::viewport::Viewport;
use tape_label_studio::{
    Error, Family, Job, PROFILES, Palette, Paper, Profile, Rect as Millimeters, Stock, pdf,
};

use crate::{
    printer::{self, Transform},
    win::*,
};

const INK: [u8; 3] = [23, 36, 51];
const MUTED: [u8; 3] = [68, 87, 108];
const ACCENT: [u8; 3] = [21, 94, 103];
const BACKGROUND: [u8; 3] = [249, 250, 252];
const PREVIEW: [u8; 3] = [227, 233, 239];
const OUTLINE: [u8; 3] = [191, 201, 213];
const WARNING: [u8; 3] = [158, 53, 44];
const APP_ICON: u16 = 101;
const HEADER_ICON_SIZE: i32 = 40;
const SIDEBAR_X: i32 = 24;
const SIDEBAR_WIDTH: i32 = 372;
const SIDEBAR_HALF: i32 = 180;
const SIDEBAR_SECOND: i32 = SIDEBAR_X + SIDEBAR_HALF + 12;
const WORKSPACE_TOP: i32 = 68;
const PREVIEW_X: i32 = SIDEBAR_X + SIDEBAR_WIDTH + 16;
const FILTER_HEADING: i32 = 104;
const RUN_HEADING: i32 = 232;
const SHEET_HEADING: i32 = 430;
const SHEET_FIRST_ROW: i32 = 454;
const SHEET_OFFSET_ROW: i32 = 546;
const SHEET_BUTTON_ROW: i32 = 594;
const FIELD_LABEL_HEIGHT: i32 = 18;
const FIELD_HEIGHT: i32 = 26;
const VOLSER_TOP: i32 = 302;
const VOLSER_HEIGHT: i32 = 32;
const VOLSER_DIVIDER: [u8; 3] = [202, 213, 224];
const VOLSER_FIXED_BACKGROUND: [u8; 3] = [236, 241, 247];
const VOLSER_FONT: &[u8] = include_bytes!("../assets/volser-mono.otf");
const NAVIGATION_ROW: i32 = 626;
const OUTPUT_ROW: i32 = 662;

const PROFILE: usize = 100;
const PALETTE: usize = 101;
const PAPER: usize = 102;
const FIRST_FIELD: usize = 110;
const RESET: usize = 130;
const PREVIOUS: usize = 131;
const NEXT: usize = 132;
const EXPORT: usize = 133;
const PRINT: usize = 134;
const ORDER_NUMBER: usize = 135;
const PART_NUMBER: usize = 136;
const HEADER_ENABLED: usize = 137;
const TABS: usize = 138;
const VENDOR: usize = 139;
const MODEL: usize = 140;
const MEDIA: usize = 141;
const ZOOM_OUT: usize = 142;
const ZOOM_IN: usize = 143;
const ZOOM_FIT: usize = 144;
const SAVE_EDITOR: usize = 145;
const HISTORY_FOLDER: usize = 146;
const HISTORY_LIST: usize = 147;
const HISTORY_OPEN: usize = 148;
const HISTORY_SAVE: usize = 149;
const HISTORY_COPY: usize = 150;
const HISTORY_REFRESH: usize = 151;
const HISTORY_NAME: usize = 152;
const SAVE_CALIBRATION: usize = 153;
const HISTORY_LIST_TOP: i32 = 256;

const PALETTE_OPTIONS: [(Palette, &str); 7] = [
    (Palette::Gray, "Монохромный"),
    (Palette::Vibrant, "Vibrant-Phaser"),
    (Palette::VibrantOriginal, "Vibrant"),
    (Palette::VibrantOkiData, "Vibrant OKI Data"),
    (Palette::Standard, "Standard"),
    (Palette::Pastel, "Pastel"),
    (Palette::PastelPhaser, "Pastel-Phaser"),
];

const INPUTS: [(&str, &str, i32, i32, i32, usize); 12] = [
    ("Первый VOLSER", "", SIDEBAR_X, VOLSER_TOP, SIDEBAR_HALF, 0),
    (
        "Количество номеров",
        "1",
        SIDEBAR_SECOND,
        302,
        SIDEBAR_HALF,
        6,
    ),
    ("Копий на номер", "1", SIDEBAR_X, 368, SIDEBAR_HALF, 6),
    (
        "Стартовая позиция",
        "1",
        SIDEBAR_SECOND,
        368,
        SIDEBAR_HALF,
        4,
    ),
    ("Столбцы", "", 152, SHEET_FIRST_ROW, 116, 3),
    ("Ряды", "", 280, SHEET_FIRST_ROW, 116, 3),
    ("Слева", "", SIDEBAR_X, 500, 87, 12),
    ("Сверху", "", 119, 500, 87, 12),
    ("Интервал X", "", 214, 500, 87, 12),
    ("Интервал Y", "", 309, 500, 87, 12),
    ("Смещение X", "0", SIDEBAR_X, SHEET_OFFSET_ROW, 100, 12),
    ("Смещение Y", "0", 136, SHEET_OFFSET_ROW, 100, 12),
];

struct FontSet {
    normal: Gdi,
    small: Gdi,
    heading: Gdi,
    title: Gdi,
    mono: Gdi,
}

struct VolserGrid {
    font: Gdi,
    _font_resource: Option<PrivateFont>,
    pitch: i32,
    columns: usize,
    editable: Gdi,
    fixed: Gdi,
}

impl VolserGrid {
    fn new(window: Hwnd, scaled: impl Fn(i32) -> i32) -> io::Result<Self> {
        let font_resource = PrivateFont::load(VOLSER_FONT);
        let font = if font_resource.is_some() {
            font("Tape Label VOLSER", scaled(20), 500)
        } else {
            font("Consolas", scaled(18), 400)
        };
        if font.0.is_null() {
            return Err(io::Error::last_os_error());
        }
        let dc = unsafe { GetDC(window) };
        if dc.is_null() {
            return Err(io::Error::last_os_error());
        }
        let result = (|| {
            let mut size = Size::default();
            let digit = u16::from(b'0');
            let measured = unsafe {
                let old_font = SelectObject(dc, font.0);
                let measured = GetTextExtentPoint32W(dc, &digit, 1, &mut size);
                SelectObject(dc, old_font);
                measured
            };
            if measured == 0 || size.width < 2 {
                return Err(io::Error::other("Не удалось измерить позицию VOLSER."));
            }
            let brush = |color| {
                let tile = Surface::new(dc, size.width, 1).ok_or_else(io::Error::last_os_error)?;
                if !rectangle(tile.dc, Rect::sized(0, 0, size.width, 1), color)
                    || !rectangle(
                        tile.dc,
                        Rect::sized(size.width - 1, 0, 1, 1),
                        VOLSER_DIVIDER,
                    )
                {
                    return Err(io::Error::last_os_error());
                }
                let brush = tile.pattern_brush();
                if brush.0.is_null() {
                    return Err(io::Error::last_os_error());
                }
                Ok(brush)
            };
            Ok(Self {
                font,
                _font_resource: font_resource,
                pitch: size.width,
                columns: PROFILES[0].volser_length(),
                editable: brush([255; 3])?,
                fixed: brush(VOLSER_FIXED_BACKGROUND)?,
            })
        })();
        unsafe { ReleaseDC(window, dc) };
        result
    }
}

#[derive(Clone, Copy)]
enum Action {
    Export,
    Print,
    ChooseHistoryFolder,
    SaveTemplate { as_new: bool },
}

struct App {
    window: Hwnd,
    instance: Handle,
    dpi: f64,
    header_icon: Icon,
    window_icon: Icon,
    fonts: FontSet,
    background: Gdi,
    profile: Hwnd,
    palette: Hwnd,
    paper: Hwnd,
    fields: [Hwnd; INPUTS.len()],
    volser_prefix: Hwnd,
    volser_grid: VolserGrid,
    order_number: Hwnd,
    part_number: Hwnd,
    header_enabled: Hwnd,
    custom_grid: bool,
    previous: Hwnd,
    page_counter: Hwnd,
    next: Hwnd,
    export: Hwnd,
    print: Hwnd,
    page: usize,
    job: Result<Job, Error>,
    status: Option<(String, bool)>,
    tabs: Hwnd,
    history_page: bool,
    editor_controls: Vec<Hwnd>,
    vendor: Hwnd,
    model: Hwnd,
    media: Hwnd,
    model_indices: Vec<usize>,
    media_indices: Vec<usize>,
    filtered_parts: Vec<Part>,
    viewport: Viewport,
    drag: Option<Point>,
    save_editor: Hwnd,
    history_folder: Hwnd,
    history_list: Hwnd,
    history_name: Hwnd,
    history_name_from_order: bool,
    history_open: Hwnd,
    history_save: Hwnd,
    history_copy: Hwnd,
    history_refresh: Hwnd,
    history: Option<History>,
    entries: Vec<Entry>,
    editing: Option<PathBuf>,
    skipped_entries: usize,
}

impl App {
    fn new(window: Hwnd, instance: Handle) -> io::Result<Self> {
        let dpi = f64::from(unsafe { GetDpiForWindow(window) }.max(96)) / 96.0;
        let scaled = |value| (f64::from(value) * dpi).round() as i32;
        let volser_grid = VolserGrid::new(window, scaled)?;
        let mut app = Self {
            window,
            instance,
            dpi,
            header_icon: Icon::load(instance, APP_ICON, scaled(HEADER_ICON_SIZE))?,
            window_icon: Icon::load(instance, APP_ICON, scaled(16))?,
            fonts: FontSet {
                normal: font("Segoe UI", scaled(15), 400),
                small: font("Segoe UI", scaled(13), 400),
                heading: font("Segoe UI", scaled(18), 600),
                title: font("Segoe UI", scaled(26), 650),
                mono: font("Consolas", scaled(18), 600),
            },
            background: Gdi(unsafe { CreateSolidBrush(rgb(BACKGROUND)) }),
            profile: crate::win::null(),
            palette: crate::win::null(),
            paper: crate::win::null(),
            fields: [crate::win::null(); INPUTS.len()],
            volser_prefix: crate::win::null(),
            volser_grid,
            order_number: crate::win::null(),
            part_number: crate::win::null(),
            header_enabled: crate::win::null(),
            custom_grid: false,
            previous: crate::win::null(),
            page_counter: crate::win::null(),
            next: crate::win::null(),
            export: crate::win::null(),
            print: crate::win::null(),
            page: 0,
            job: Err(Error(String::new())),
            status: None,
            tabs: crate::win::null(),
            history_page: false,
            editor_controls: Vec::new(),
            vendor: crate::win::null(),
            model: crate::win::null(),
            media: crate::win::null(),
            model_indices: Vec::new(),
            media_indices: Vec::new(),
            filtered_parts: PARTS.to_vec(),
            viewport: Viewport::default(),
            drag: None,
            save_editor: crate::win::null(),
            history_folder: crate::win::null(),
            history_list: crate::win::null(),
            history_name: crate::win::null(),
            history_name_from_order: true,
            history_open: crate::win::null(),
            history_save: crate::win::null(),
            history_copy: crate::win::null(),
            history_refresh: crate::win::null(),
            history: None,
            entries: Vec::new(),
            editing: None,
            skipped_entries: 0,
        };

        initialize_tabs()?;
        app.tabs = app.control(
            "SysTabControl32",
            "",
            TABS,
            0,
            WS_TABSTOP,
            Rect::sized(SIDEBAR_X, WORKSPACE_TOP, SIDEBAR_WIDTH, 28),
        )?;
        append_tab(app.tabs, 0, "Тираж")?;
        append_tab(app.tabs, 1, "История шаблонов")?;
        let mut last_tab = Rect::default();
        unsafe {
            let rect = &mut last_tab as *mut Rect as isize;
            if SendMessageW(app.tabs, 0x130A, 1, rect) != 0 {
                // TCM_GETITEMRECT
                MoveWindow(
                    app.tabs,
                    app.px(SIDEBAR_X),
                    app.px(WORKSPACE_TOP),
                    last_tab.right + app.px(2),
                    app.px(28),
                    1,
                );
            }
        }
        let order_number_width = 144;
        app.order_number = app.labeled_edit(
            "Номер счёта",
            ORDER_NUMBER,
            "",
            Rect::sized(
                SIDEBAR_X + SIDEBAR_WIDTH - order_number_width,
                WORKSPACE_TOP,
                order_number_width,
                FIELD_HEIGHT,
            ),
            20,
        )?;
        app.vendor = app.combo(
            "Вендор",
            VENDOR,
            std::iter::once("Все вендоры").chain(VENDORS.iter().map(|vendor| vendor.name())),
            Rect::sized(SIDEBAR_X, 128, 124, 170),
        )?;
        app.model = app.combo(
            "Модель",
            MODEL,
            ["Все модели"],
            Rect::sized(160, 128, 236, 310),
        )?;
        app.media = app.combo(
            "Носитель LTO",
            MEDIA,
            ["Все типы LTO"],
            Rect::sized(SIDEBAR_X, 174, SIDEBAR_HALF, 310),
        )?;
        app.part_number = app.combo_with_style(
            "Part Number / Артикул",
            PART_NUMBER,
            PARTS.iter().map(|part| part.number),
            Rect::sized(SIDEBAR_SECOND, 174, SIDEBAR_HALF, 270),
            CBS_DROPDOWN,
        )?;
        unsafe { SendMessageW(app.part_number, CB_LIMITTEXT, 20, 0) };
        app.profile = app.combo(
            "Профиль картриджа",
            PROFILE,
            PROFILES.iter().map(|profile| profile.name),
            Rect::sized(SIDEBAR_X, 256, 220, 272),
        )?;
        app.palette = app.combo(
            "Цвет цифр",
            PALETTE,
            PALETTE_OPTIONS.iter().map(|&(_, name)| name),
            Rect::sized(252, 256, 144, 210),
        )?;
        let first_area = app.label_field(
            INPUTS[0].0,
            Rect::sized(SIDEBAR_X, VOLSER_TOP, SIDEBAR_HALF, VOLSER_HEIGHT),
        )?;
        app.fields[0] = app.control(
            "EDIT",
            "",
            FIRST_FIELD,
            0,
            WS_TABSTOP | ES_AUTOHSCROLL,
            first_area,
        )?;
        app.volser_prefix = app.control("EDIT", "", 0, 0, ES_READONLY, first_area)?;
        unsafe {
            for control in [app.fields[0], app.volser_prefix] {
                SendMessageW(control, WM_SETFONT, app.volser_grid.font.0 as usize, 0);
                SendMessageW(control, EM_SETMARGINS, 3, 0); // Keep the text aligned to the grid.
            }
            ShowWindow(app.volser_prefix, 0);
        }
        app.add_fields(1..4)?;
        app.header_enabled = app.control(
            "BUTTON",
            "Подписи на листе",
            HEADER_ENABLED,
            0,
            WS_TABSTOP | BS_AUTOCHECKBOX,
            Rect::sized(240, SHEET_HEADING - 2, 156, 26),
        )?;
        unsafe {
            SendMessageW(app.header_enabled, BM_SETCHECK, BST_CHECKED, 0);
        }
        app.paper = app.combo(
            "Формат",
            PAPER,
            ["A4", "Letter"],
            Rect::sized(SIDEBAR_X, SHEET_FIRST_ROW, 116, 105),
        )?;
        select(app.paper, 1);
        app.add_fields(4..INPUTS.len())?;
        app.button_in(
            "Сбросить сетку",
            RESET,
            Rect::sized(SIDEBAR_X, SHEET_BUTTON_ROW, 168, FIELD_HEIGHT),
        )?;
        app.button_in(
            "Сохранить калибровку",
            SAVE_CALIBRATION,
            Rect::sized(200, SHEET_BUTTON_ROW, 196, FIELD_HEIGHT),
        )?;

        let nav = |x, width| Rect::sized(x, NAVIGATION_ROW, width, 28);
        app.previous = app.button_in("Назад", PREVIOUS, nav(SIDEBAR_X, 62))?;
        app.page_counter =
            app.control("STATIC", "", 0, 0, SS_CENTER | SS_CENTERIMAGE, nav(90, 84))?;
        app.next = app.button_in("Далее", NEXT, nav(178, 62))?;
        app.button_in("−", ZOOM_OUT, nav(252, 28))?;
        app.button_in("+", ZOOM_IN, nav(284, 28))?;
        app.button_in("Вписать", ZOOM_FIT, nav(316, 80))?;

        let output = |x, width| Rect::sized(x, OUTPUT_ROW, width, 32);
        app.save_editor =
            app.button_in("Сохранить шаблон…", SAVE_EDITOR, output(SIDEBAR_X, 172))?;
        app.export = app.button_in("Экспорт PDF…", EXPORT, output(204, 112))?;
        app.print = app.button_in("Печать…", PRINT, output(324, 72))?;
        let mut child = unsafe { GetWindow(window, 5) }; // GW_CHILD
        while !child.is_null() {
            if child != app.tabs {
                app.editor_controls.push(child);
            }
            child = unsafe { GetWindow(child, 2) }; // GW_HWNDNEXT
        }

        app.history_folder =
            app.button("Выбрать или создать папку…", HISTORY_FOLDER, 24, 111, 233)?;
        app.history_open = app.button("Открыть", HISTORY_OPEN, 270, 111, 118)?;
        app.history_refresh = app.button("Обновить список", HISTORY_REFRESH, 401, 111, 149)?;
        app.history_name = app.edit(HISTORY_NAME, "", Rect::sized(24, 185, 320, 31), 120)?;
        let cue = wide("Название шаблона");
        unsafe { SendMessageW(app.history_name, EM_SETCUEBANNER, 1, cue.as_ptr() as isize) };
        app.history_save = app.button("Сохранить текущий", HISTORY_SAVE, 357, 182, 170)?;
        app.history_copy = app.button("Сохранить как новый", HISTORY_COPY, 540, 182, 177)?;
        app.history_list = app.control(
            "LISTBOX",
            "",
            HISTORY_LIST,
            WS_EX_CLIENTEDGE,
            WS_VSCROLL | WS_TABSTOP | 0x0101,
            Rect::sized(24, HISTORY_LIST_TOP, 800, 390),
        )?;
        app.rebuild_models();
        app.apply_profile();
        app.restore_calibration();
        app.restore_history_folder();
        app.show_tab(false);
        app.reflow();
        Ok(app)
    }

    fn px(&self, value: i32) -> i32 {
        (f64::from(value) * self.dpi).round() as i32
    }

    fn control(
        &self,
        class: &str,
        caption: &str,
        id: usize,
        ex_style: u32,
        style: u32,
        area: Rect,
    ) -> io::Result<Hwnd> {
        let handle = unsafe {
            CreateWindowExW(
                ex_style,
                wide(class).as_ptr(),
                wide(caption).as_ptr(),
                WS_CHILD | WS_VISIBLE | style,
                self.px(area.left),
                self.px(area.top),
                self.px(area.right - area.left),
                self.px(area.bottom - area.top),
                self.window,
                id as Handle,
                self.instance,
                crate::win::null(),
            )
        };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        unsafe { SendMessageW(handle, WM_SETFONT, self.fonts.normal.0 as usize, 0) };
        Ok(handle)
    }

    fn label_field(&self, caption: &str, mut area: Rect) -> io::Result<Rect> {
        let label = self.control(
            "STATIC",
            caption,
            0,
            0,
            0x0080,
            Rect::sized(
                area.left,
                area.top,
                area.right - area.left,
                FIELD_LABEL_HEIGHT,
            ),
        )?;
        unsafe { SendMessageW(label, WM_SETFONT, self.fonts.small.0 as usize, 0) };
        area.top += FIELD_LABEL_HEIGHT;
        area.bottom += FIELD_LABEL_HEIGHT;
        Ok(area)
    }

    fn edit(&self, id: usize, initial: &str, area: Rect, max: usize) -> io::Result<Hwnd> {
        let field = self.control(
            "EDIT",
            initial,
            id,
            WS_EX_CLIENTEDGE,
            WS_TABSTOP | ES_AUTOHSCROLL,
            area,
        )?;
        unsafe { SendMessageW(field, EM_SETLIMITTEXT, max, 0) };
        Ok(field)
    }

    fn labeled_edit(
        &self,
        caption: &str,
        id: usize,
        initial: &str,
        area: Rect,
        max: usize,
    ) -> io::Result<Hwnd> {
        self.edit(id, initial, self.label_field(caption, area)?, max)
    }

    fn add_fields(&mut self, indices: std::ops::Range<usize>) -> io::Result<()> {
        for index in indices {
            let (label, initial, x, y, width, max) = INPUTS[index];
            self.fields[index] = self.labeled_edit(
                label,
                FIRST_FIELD + index,
                initial,
                Rect::sized(x, y, width, FIELD_HEIGHT),
                max,
            )?;
        }
        Ok(())
    }

    fn combo<'a>(
        &self,
        caption: &str,
        id: usize,
        entries: impl IntoIterator<Item = &'a str>,
        area: Rect,
    ) -> io::Result<Hwnd> {
        let control = self.combo_with_style(caption, id, entries, area, CBS_DROPDOWNLIST)?;
        select(control, 0);
        Ok(control)
    }

    fn combo_with_style<'a>(
        &self,
        caption: &str,
        id: usize,
        entries: impl IntoIterator<Item = &'a str>,
        area: Rect,
        style: u32,
    ) -> io::Result<Hwnd> {
        let control = self.control(
            "COMBOBOX",
            "",
            id,
            0,
            WS_TABSTOP | WS_VSCROLL | style | CBS_HASSTRINGS,
            self.label_field(caption, area)?,
        )?;
        for entry in entries {
            if unsafe { SendMessageW(control, CB_ADDSTRING, 0, wide(entry).as_ptr() as isize) } < 0
            {
                return Err(io::Error::other("Не удалось заполнить список."));
            }
        }
        Ok(control)
    }

    fn button(&self, caption: &str, id: usize, x: i32, y: i32, width: i32) -> io::Result<Hwnd> {
        self.button_in(caption, id, Rect::sized(x, y, width, 35))
    }

    fn button_in(&self, caption: &str, id: usize, area: Rect) -> io::Result<Hwnd> {
        self.control("BUTTON", caption, id, 0, WS_TABSTOP, area)
    }

    fn client(&self) -> Rect {
        let mut area = Rect::default();
        unsafe { GetClientRect(self.window, &mut area) };
        area
    }

    fn reflow(&self) {
        let area = self.client();
        unsafe {
            MoveWindow(
                self.history_list,
                self.px(24),
                self.px(HISTORY_LIST_TOP),
                (area.right - self.px(48)).max(1),
                (area.bottom - self.px(HISTORY_LIST_TOP + 53)).max(1),
                1,
            );
            InvalidateRect(self.window, null(), 0);
        }
    }

    fn show_tab(&mut self, history: bool) {
        self.history_page = history;
        if history {
            self.fill_template_name_from_order();
        }
        let has_prefix = !crate::win::text(self.volser_prefix).is_empty();
        unsafe {
            SendMessageW(self.tabs, 0x130C, usize::from(history), 0); // TCM_SETCURSEL
            for &control in &self.editor_controls {
                let visible = !history && (control != self.volser_prefix || has_prefix);
                ShowWindow(control, if visible { 5 } else { 0 });
            }
            for control in [
                self.history_folder,
                self.history_list,
                self.history_name,
                self.history_open,
                self.history_save,
                self.history_copy,
                self.history_refresh,
            ] {
                ShowWindow(control, if history { 5 } else { 0 });
            }
        }
        self.sync_buttons();
    }

    fn refill_combo(control: Hwnd, entries: impl IntoIterator<Item = &'static str>) {
        unsafe {
            SendMessageW(control, 0x014B, 0, 0); // CB_RESETCONTENT
            for entry in entries {
                SendMessageW(control, CB_ADDSTRING, 0, wide(entry).as_ptr() as isize);
            }
        }
        select(control, 0);
    }

    fn rebuild_models(&mut self) {
        let filter = self.equipment_filter();
        self.model_indices = filter.models().collect();
        Self::refill_combo(
            self.model,
            std::iter::once("Все модели").chain(
                self.model_indices
                    .iter()
                    .map(|&index| LIBRARIES[index].name),
            ),
        );
        if let Some(model) = filter.model()
            && let Some(index) = self.model_indices.iter().position(|&item| item == model)
        {
            select(self.model, index + 1);
        }
        self.rebuild_media();
    }

    fn equipment_filter(&self) -> EquipmentFilter {
        let vendor = VENDORS.get(selected(self.vendor).wrapping_sub(1)).copied();
        let model = self
            .model_indices
            .get(selected(self.model).wrapping_sub(1))
            .copied();
        EquipmentFilter::new(vendor, model)
    }

    fn rebuild_media(&mut self) {
        let previous = self.selected_media();
        self.media_indices = self.equipment_filter().media().collect();
        Self::refill_combo(
            self.media,
            std::iter::once("Все типы LTO")
                .chain(self.media_indices.iter().map(|&index| PROFILES[index].name)),
        );
        if let Some(previous) = previous
            && let Some(index) = self.media_indices.iter().position(|&item| item == previous)
        {
            select(self.media, index + 1);
        }
        unsafe {
            SendMessageW(self.media, 0x0160, self.px(228) as usize, 0); // CB_SETDROPPEDWIDTH
        }
        self.rebuild_parts();
    }

    fn selected_media(&self) -> Option<usize> {
        self.media_indices
            .get(selected(self.media).wrapping_sub(1))
            .copied()
    }

    fn rebuild_parts(&mut self) {
        let prior = crate::win::text(self.part_number);
        let prior_part = part_number(&prior);
        let media = self.selected_media().map(|index| PROFILES[index].media_id);
        let filter = self.equipment_filter();
        self.filtered_parts = filter.parts(media).collect();
        Self::refill_combo(
            self.part_number,
            self.filtered_parts.iter().map(|part| part.number),
        );
        if let Some(index) = self
            .filtered_parts
            .iter()
            .position(|part| part.number.eq_ignore_ascii_case(prior.trim()))
        {
            select(self.part_number, index);
        } else if prior_part.is_none() {
            set_text(self.part_number, &prior);
        } else {
            set_text(self.part_number, "");
        }
        if self.known_part().is_none() {
            let current = selected(self.profile);
            let default = self.selected_media().unwrap_or_else(|| {
                if filter.is_active() && !self.media_indices.contains(&current) {
                    self.media_indices.first().copied().unwrap_or(current)
                } else {
                    current
                }
            });
            if default != current || prior_part.is_some() {
                select(self.profile, default);
                self.apply_defaults(PROFILES[default]);
                return;
            }
        }
        self.refresh();
    }

    fn selected_profile(&self) -> Profile {
        PROFILES[selected(self.profile)]
    }

    fn known_part(&self) -> Option<Part> {
        part_number(&crate::win::text(self.part_number))
    }

    fn active_profile(&self) -> Result<Profile, Error> {
        if let Some(part) = self.known_part() {
            if !self
                .filtered_parts
                .iter()
                .any(|item| item.number == part.number)
            {
                return Err(Error(
                    "Артикул не входит в текущий подбор. Измените фильтры.".into(),
                ));
            }
            return part.profile();
        }
        let index = selected(self.profile);
        if self.selected_media().is_some_and(|media| media != index)
            || (self.equipment_filter().is_active() && !self.media_indices.contains(&index))
        {
            return Err(Error(
                "Выберите профиль LTO из текущего подбора или сбросьте фильтры.".into(),
            ));
        }
        Ok(self.selected_profile())
    }

    fn selected_paper(&self) -> Paper {
        [Paper::A4, Paper::Letter][selected(self.paper)]
    }

    fn reset_default_grid(&self) {
        let stock = Stock::default_layout(self.selected_paper(), self.selected_profile().family);
        self.set_grid(stock);
    }

    fn set_grid(&self, stock: Stock) {
        let measure = |value: f64| {
            if value.fract() == 0.0 {
                format!("{value:.1}")
            } else {
                value.to_string()
            }
        };
        let values = [
            stock.columns.to_string(),
            stock.rows.to_string(),
            measure(stock.left),
            measure(stock.top),
            measure(stock.gap_x),
            measure(stock.gap_y),
        ];
        for (window, value) in self.fields[4..10].iter().zip(values) {
            set_text(*window, &value);
        }
    }

    fn set_offsets(&self, x: f64, y: f64) {
        set_text(self.fields[10], &x.to_string());
        set_text(self.fields[11], &y.to_string());
    }

    fn set_sheet_layout(&self, stock: Stock, sheet_header: bool) {
        select(self.paper, usize::from(matches!(stock.paper, Paper::Letter)));
        self.set_grid(stock);
        self.set_offsets(stock.offset_x, stock.offset_y);
        unsafe { SendMessageW(self.header_enabled, BM_SETCHECK, usize::from(sheet_header), 0) };
    }

    fn restore_calibration(&mut self) {
        match Calibration::saved() {
            Ok(Some(calibration)) => {
                self.set_sheet_layout(calibration.stock, calibration.sheet_header);
                self.custom_grid = true;
                self.refresh();
            }
            Ok(None) => {}
            Err(error) => {
                self.status = Some((format!("Не удалось загрузить калибровку. {error}"), true));
            }
        }
    }

    fn save_calibration(&mut self) {
        let result = self.read_stock().map_err(io::Error::other).and_then(|stock| {
            let calibration = Calibration {
                stock,
                sheet_header: self.header_checked(),
            };
            calibration.save(self.selected_profile().family)
        });
        self.status = Some(match result {
            Ok(()) => {
                self.custom_grid = true;
                ("Калибровка сохранена.".into(), false)
            }
            Err(error) => (format!("Не удалось сохранить калибровку. {error}"), true),
        });
        self.sync_buttons();
    }

    fn apply_profile(&mut self) {
        if self.known_part().is_some() {
            set_text(self.part_number, "");
        }
        self.apply_defaults(self.selected_profile());
    }

    fn apply_part(&mut self) {
        let Some(part) = self.known_part() else {
            let profile = self.selected_profile();
            let prefix = crate::win::text(self.volser_prefix);
            let allowed = profile.volser_length() - profile.volser_prefix().len();
            let editable = crate::win::text(self.fields[0]);
            if prefix == profile.volser_prefix() && editable.encode_utf16().count() <= allowed {
                self.set_volser_format(profile, &prefix);
            } else {
                self.set_first_volser(profile, profile.placeholder());
            }
            self.refresh();
            return;
        };
        let Ok(profile) = self.active_profile() else {
            if let Ok(profile) = part.profile() {
                self.set_volser_format(profile, profile.volser_prefix());
            }
            set_text(self.fields[0], "");
            self.refresh();
            return;
        };
        debug_assert_eq!(part.media_id, profile.media_id);
        let index = PROFILES
            .iter()
            .position(|base| base.id == profile.id)
            .unwrap();
        select(self.profile, index);
        self.apply_defaults(profile);
    }

    fn apply_defaults(&mut self, profile: Profile) {
        if !self.custom_grid {
            self.reset_default_grid();
        }
        self.set_first_volser(profile, profile.placeholder());
        let palette = PALETTE_OPTIONS
            .iter()
            .position(|&(palette, _)| palette == profile.default_palette())
            .expect("all palettes are available in the selector");
        select(self.palette, palette);
        self.refresh();
    }

    fn volser_frame(&self) -> Rect {
        Rect::sized(
            self.px(SIDEBAR_X),
            self.px(VOLSER_TOP + FIELD_LABEL_HEIGHT),
            self.volser_grid.columns as i32 * self.volser_grid.pitch + 3,
            self.px(VOLSER_HEIGHT),
        )
    }

    fn set_volser_format(&mut self, profile: Profile, prefix: &str) {
        let prefix_len = profile.volser_prefix().len();
        let editable_len = profile.volser_length() - prefix_len;
        self.volser_grid.columns = profile.volser_length();
        let frame = self.volser_frame();
        let fixed_width = prefix_len as i32 * self.volser_grid.pitch;
        let left = frame.left + 1;
        let top = frame.top + 1;
        let height = frame.bottom - frame.top - 2;
        set_text(self.volser_prefix, prefix);
        unsafe {
            MoveWindow(self.volser_prefix, left, top, fixed_width.max(1), height, 1);
            ShowWindow(
                self.volser_prefix,
                if prefix.is_empty() || self.history_page {
                    0
                } else {
                    5
                },
            );
            MoveWindow(
                self.fields[0],
                left + fixed_width,
                top,
                editable_len as i32 * self.volser_grid.pitch + 1,
                height,
                1,
            );
            SendMessageW(self.fields[0], EM_SETLIMITTEXT, editable_len, 0);
        }
    }

    fn set_first_volser(&mut self, profile: Profile, value: &str) {
        let value = value.trim().to_ascii_uppercase();
        // The entire stored value includes the original prefix, including for older CU templates.
        let (prefix, editable) = value.split_at(profile.volser_prefix().len());
        self.set_volser_format(profile, prefix);
        set_text(self.fields[0], editable);
    }

    fn read_count(&self, index: usize) -> Result<usize, Error> {
        crate::win::text(self.fields[index])
            .trim()
            .parse()
            .map_err(|_| Error(format!("«{}» должно быть целым числом.", INPUTS[index].0)))
    }

    fn read_stock(&self) -> Result<Stock, Error> {
        let number = |index: usize| {
            crate::win::text(self.fields[index])
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .map_err(|_| Error(format!("Введите число в поле «{}».", INPUTS[index].0)))
        };
        Ok(Stock {
            paper: self.selected_paper(),
            columns: self.read_count(4)?,
            rows: self.read_count(5)?,
            left: number(6)?,
            top: number(7)?,
            gap_x: number(8)?,
            gap_y: number(9)?,
            offset_x: number(10)?,
            offset_y: number(11)?,
        })
    }

    fn read_template(&self, name: String, profile: Profile) -> Result<Template, Error> {
        let (palette, _) = PALETTE_OPTIONS[selected(self.palette)];
        Ok(Template {
            name,
            profile_id: profile.id.to_owned(),
            part_number: self.known_part().map_or_else(
                || crate::win::text(self.part_number),
                |part| part.number.to_owned(),
            ),
            first: format!(
                "{}{}",
                crate::win::text(self.volser_prefix),
                crate::win::text(self.fields[0]).trim()
            )
            .to_ascii_uppercase(),
            count: self.read_count(1)?,
            copies: self.read_count(2)?,
            start_slot: self.read_count(3)?,
            stock: self.read_stock()?,
            palette,
            order_number: crate::win::text(self.order_number),
            sheet_header: self.header_checked(),
        })
    }

    fn new_job(&self) -> Result<Job, Error> {
        let profile = self.active_profile()?;
        let template = self.read_template(String::new(), profile)?;
        let job = Job::with_count(
            profile,
            &template.first,
            template.count,
            template.copies,
            template.start_slot,
            template.stock,
            template.palette,
        )?;
        if !template.sheet_header {
            return Ok(job);
        }
        let mut time = SystemTime::default();
        unsafe { GetLocalTime(&mut time) };
        let date = format!("{:02}.{:02}.{:04}", time.day, time.month, time.year);
        job.with_sheet_header(&template.order_number, &template.part_number, &date)
    }

    fn header_checked(&self) -> bool {
        unsafe { SendMessageW(self.header_enabled, BM_GETCHECK, 0, 0) == BST_CHECKED as isize }
    }

    fn restore_history_folder(&mut self) {
        match History::saved_folder().and_then(|path| path.map(History::open).transpose()) {
            Ok(history) => {
                self.history = history;
                self.reload_history();
            }
            Err(error) => self.history_problem("Не удалось открыть папку истории", &error),
        }
    }

    fn change_history_folder(&mut self, folder: PathBuf) -> bool {
        match History::open(folder).and_then(|history| {
            history.remember_folder()?;
            Ok(history)
        }) {
            Ok(history) => {
                self.history = Some(history);
                self.editing = None;
                self.status = None;
                self.reload_history();
                true
            }
            Err(error) => {
                self.history_problem("Не удалось выбрать папку истории", &error);
                false
            }
        }
    }

    fn history_problem(&mut self, title: &str, error: &dyn std::fmt::Display) {
        self.status = Some((format!("{title}. {error}"), true));
        self.sync_buttons();
    }

    fn history_selection(&self) -> Option<usize> {
        usize::try_from(unsafe {
            SendMessageW(self.history_list, 0x0188, 0, 0) // LB_GETCURSEL
        })
        .ok()
        .filter(|&index| index < self.entries.len())
    }

    fn reload_history(&mut self) {
        let selected = self
            .history_selection()
            .map(|index| self.entries[index].path.clone());
        self.entries.clear();
        self.skipped_entries = 0;
        unsafe { SendMessageW(self.history_list, 0x0184, 0, 0) }; // LB_RESETCONTENT
        if let Some(history) = &self.history {
            match history.entries() {
                Ok((entries, skipped)) => {
                    self.entries = entries;
                    self.skipped_entries = skipped;
                }
                Err(error) => self.history_problem("Не удалось прочитать папку истории", &error),
            }
        }
        for (index, entry) in self.entries.iter().enumerate() {
            let template = &entry.template;
            let profile = if template.part_number.is_empty() {
                &template.profile_id
            } else {
                &template.part_number
            };
            let caption = wide(&format!(
                "{}   ·   {}   ·   {}   ·   {} ном.",
                template.name, profile, template.first, template.count
            ));
            unsafe {
                SendMessageW(self.history_list, 0x0180, 0, caption.as_ptr() as isize); // LB_ADDSTRING
                if self.editing.as_ref().or(selected.as_ref()) == Some(&entry.path) {
                    SendMessageW(self.history_list, 0x0186, index, 0); // LB_SETCURSEL
                }
            }
        }
        self.sync_buttons();
    }

    fn load_selected_template(&mut self) {
        let Some(index) = self.history_selection() else {
            return;
        };
        let entry = &self.entries[index];
        let template = entry.template.clone();
        let path = entry.path.clone();
        let Some(profile_index) = PROFILES
            .iter()
            .position(|profile| profile.id == template.profile_id)
        else {
            self.history_problem(
                "Шаблон использует неизвестный профиль",
                &template.profile_id,
            );
            return;
        };
        select(self.vendor, 0);
        select(self.model, 0);
        select(self.media, 0);
        self.rebuild_models();
        select(self.profile, profile_index);
        let palette = PALETTE_OPTIONS
            .iter()
            .position(|&(palette, _)| palette == template.palette)
            .unwrap_or(0);
        select(self.palette, palette);
        set_text(self.part_number, &template.part_number);
        set_text(self.order_number, &template.order_number);
        self.show_saved_template_name(&template);
        let profile = self.active_profile().unwrap_or(PROFILES[profile_index]);
        self.set_first_volser(profile, &template.first);
        let values = [
            template.count.to_string(),
            template.copies.to_string(),
            template.start_slot.to_string(),
        ];
        for (control, value) in self.fields.into_iter().skip(1).zip(values) {
            set_text(control, &value);
        }
        self.set_sheet_layout(template.stock, template.sheet_header);
        self.editing = Some(path);
        self.custom_grid = true;
        self.viewport = Viewport::default();
        self.refresh();
        self.status = Some((format!("Открыт шаблон «{}».", template.name), false));
        self.show_tab(false);
    }

    fn fill_template_name_from_order(&self) {
        if self.history_name_from_order {
            let order_number = crate::win::text(self.order_number);
            let suggested = order_number.trim();
            if crate::win::text(self.history_name) != suggested {
                set_text(self.history_name, suggested);
            }
        }
    }

    fn show_saved_template_name(&mut self, template: &Template) {
        set_text(self.history_name, &template.name);
        self.history_name_from_order = template.name == template.order_number.trim();
    }

    fn template_to_save(&mut self) -> Option<Template> {
        self.fill_template_name_from_order();
        let name = crate::win::text(self.history_name);
        if name.trim().is_empty() {
            self.show_tab(true);
            unsafe { SetFocus(self.history_name) };
            self.history_problem(
                "Введите название шаблона",
                &"Поле над списком обозначено «Название шаблона»",
            );
            return None;
        }
        match self
            .active_profile()
            .and_then(|profile| self.read_template(name.trim().to_owned(), profile))
        {
            Ok(template) => Some(template),
            Err(error) => {
                self.history_problem("Не удалось сохранить шаблон", &error);
                None
            }
        }
    }

    fn store_current_template(&mut self, template: Template, replace: Option<PathBuf>) {
        let Some(history) = &self.history else { return };
        let result = if let Some(path) = replace {
            history.update(&path, &template)
        } else {
            history.create(&template)
        };
        match result {
            Ok(path) => {
                self.editing = Some(path);
                self.show_saved_template_name(&template);
                self.status = Some((format!("Шаблон «{}» сохранён.", template.name), false));
                self.reload_history();
            }
            Err(error) => self.history_problem("Не удалось сохранить шаблон", &error),
        }
    }

    fn refresh(&mut self) {
        self.job = self.new_job();
        self.page = 0;
        self.status = None;
        self.sync_buttons();
    }

    fn sync_buttons(&self) {
        let pages = self.job.as_ref().map_or(0, Job::pages);
        let has_job = self.job.is_ok();
        let header_checked = i32::from(self.header_checked());
        unsafe {
            EnableWindow(self.order_number, header_checked);
            EnableWindow(self.export, i32::from(has_job));
            EnableWindow(self.print, i32::from(has_job));
            EnableWindow(self.save_editor, i32::from(has_job));
            EnableWindow(self.history_save, i32::from(has_job));
            EnableWindow(
                self.history_copy,
                i32::from(has_job && self.editing.is_some()),
            );
            EnableWindow(
                self.history_open,
                i32::from(self.history_selection().is_some()),
            );
            EnableWindow(self.history_refresh, i32::from(self.history.is_some()));
            EnableWindow(self.previous, i32::from(self.page > 0));
            EnableWindow(self.next, i32::from(self.page + 1 < pages));
            InvalidateRect(self.window, null(), 0);
        }
        let page_counter = if has_job {
            format!("{} / {}", self.page + 1, pages)
        } else {
            String::new()
        };
        set_text(self.page_counter, &page_counter);
        set_text(
            self.save_editor,
            if self.editing.is_some() {
                "Сохранить изменения"
            } else {
                "Сохранить шаблон…"
            },
        );
    }

    fn command(&mut self, id: usize, notification: usize) -> Option<Action> {
        match (id, notification) {
            (PROFILE, CBN_SELCHANGE) => self.apply_profile(),
            (VENDOR, CBN_SELCHANGE) => self.rebuild_models(),
            (MODEL, CBN_SELCHANGE) => self.rebuild_media(),
            (MEDIA, CBN_SELCHANGE) => self.rebuild_parts(),
            (PART_NUMBER, CBN_SELCHANGE) => {
                if let Some(part) = self.filtered_parts.get(selected(self.part_number)) {
                    set_text(self.part_number, part.number);
                }
                self.apply_part();
            }
            (PART_NUMBER, CBN_EDITCHANGE) => self.apply_part(),
            (PALETTE, CBN_SELCHANGE) => self.refresh(),
            (PAPER, CBN_SELCHANGE) => {
                if !self.custom_grid {
                    self.reset_default_grid();
                }
                self.refresh();
            }
            (ORDER_NUMBER, EN_CHANGE) => {
                self.fill_template_name_from_order();
                self.refresh();
            }
            (HISTORY_NAME, EN_CHANGE) => {
                self.history_name_from_order =
                    crate::win::text(self.history_name).trim().is_empty();
            }
            (HEADER_ENABLED, 0) => self.refresh(),
            (FIRST_FIELD, EN_SETFOCUS | EN_KILLFOCUS) => unsafe {
                InvalidateRect(self.window, &self.volser_frame(), 0);
            },
            (id, EN_CHANGE) if (FIRST_FIELD..FIRST_FIELD + INPUTS.len()).contains(&id) => {
                if (FIRST_FIELD + 4..FIRST_FIELD + 10).contains(&id) {
                    self.custom_grid = true;
                }
                self.refresh();
            }
            (RESET, 0) => {
                self.custom_grid = false;
                self.reset_default_grid();
                self.set_offsets(0.0, 0.0);
                self.refresh();
            }
            (SAVE_CALIBRATION, 0) => self.save_calibration(),
            (PREVIOUS, 0) if self.page > 0 => {
                self.page -= 1;
                self.sync_buttons();
            }
            (NEXT, 0)
                if self
                    .job
                    .as_ref()
                    .is_ok_and(|job| self.page + 1 < job.pages()) =>
            {
                self.page += 1;
                self.sync_buttons();
            }
            (ZOOM_OUT, 0) => self.zoom(None, -1),
            (ZOOM_IN, 0) => self.zoom(None, 1),
            (ZOOM_FIT, 0) => {
                self.viewport = Viewport::default();
                self.sync_buttons();
            }
            (SAVE_EDITOR, 0) if self.editing.is_none() => {
                self.show_tab(true);
                unsafe { SetFocus(self.history_name) };
            }
            (SAVE_EDITOR | HISTORY_SAVE, 0) if self.job.is_ok() => {
                return Some(Action::SaveTemplate { as_new: false });
            }
            (HISTORY_COPY, 0) if self.job.is_ok() => {
                return Some(Action::SaveTemplate { as_new: true });
            }
            (HISTORY_FOLDER, 0) => return Some(Action::ChooseHistoryFolder),
            (HISTORY_OPEN, 0) | (HISTORY_LIST, 2) => self.load_selected_template(),
            (HISTORY_LIST, 1) => self.sync_buttons(),
            (HISTORY_REFRESH, 0) => self.reload_history(),
            (EXPORT, 0) if self.job.is_ok() => return Some(Action::Export),
            (PRINT, 0) if self.job.is_ok() => return Some(Action::Print),
            _ => {}
        }
        None
    }

    fn perform(&self, action: Action) -> (String, bool) {
        let Ok(job) = &self.job else {
            return ("Проверьте параметры тиража.".into(), true);
        };
        let result = match action {
            Action::Export => printer::save_path(self.window).and_then(|path| {
                let Some(path) = path else {
                    return Ok("Экспорт отменён.".into());
                };
                pdf::save(job, &path)
                    .map_err(|error| format!("Не удалось сохранить PDF. {error}"))?;
                Ok(format!("PDF сохранён · {}", path.display()))
            }),
            Action::Print => printer::print(self.window, job).map(|id| match id {
                Some(id) => format!("Очередь Windows приняла задание № {id}."),
                None => "Печать отменена.".into(),
            }),
            _ => unreachable!("history actions are handled before printing"),
        };
        match result {
            Ok(status) => (status, false),
            Err(error) => {
                message(self.window, "Tape Label Studio", &error, 0x30);
                (error, true)
            }
        }
    }

    fn preview_panel(&self, area: Rect) -> Rect {
        Rect {
            left: self.px(PREVIEW_X),
            top: self.px(WORKSPACE_TOP),
            right: area.right - self.px(SIDEBAR_X),
            bottom: area.bottom - self.px(16),
        }
    }

    fn preview_region(&self, area: Rect) -> Rect {
        let panel = self.preview_panel(area);
        Rect {
            left: panel.left + self.px(16),
            top: panel.top + self.px(60),
            right: panel.right - self.px(16),
            bottom: panel.bottom - self.px(30),
        }
    }

    fn view_dimensions(&self) -> Option<(Rect, [f64; 2], [f64; 2])> {
        let job = self.job.as_ref().ok()?;
        let region = self.preview_region(self.client());
        let (width, height) = job.stock().paper.dimensions();
        let pane = [
            f64::from(region.right - region.left),
            f64::from(region.bottom - region.top),
        ];
        Some((region, pane, [width, height]))
    }

    fn zoom(&mut self, point: Option<Point>, steps: i32) {
        if let Some((region, pane, paper)) = self.view_dimensions() {
            let anchor = point.map_or(pane.map(|value| value / 2.0), |point| {
                [
                    f64::from(point.x - region.left),
                    f64::from(point.y - region.top),
                ]
            });
            self.viewport.zoom(pane, paper, anchor, steps);
            unsafe { InvalidateRect(self.window, null(), 0) };
        }
    }

    fn scroll_preview(&mut self, delta: [f64; 2]) {
        if let Some((_, pane, paper)) = self.view_dimensions() {
            self.viewport.scroll(pane, paper, delta);
            unsafe { InvalidateRect(self.window, null(), 0) };
        }
    }

    fn preview_contains(&self, point: Point) -> bool {
        let rect = self.preview_region(self.client());
        !self.history_page
            && self.job.is_ok()
            && (rect.left..rect.right).contains(&point.x)
            && (rect.top..rect.bottom).contains(&point.y)
    }

    fn preview_at_screen_point(&self, mut point: Point) -> Option<Point> {
        // A drop-down list can cover the preview with a separate native window.
        if unsafe { WindowFromPoint(point) } != self.window {
            return None;
        }
        unsafe { ScreenToClient(self.window, &mut point) };
        self.preview_contains(point).then_some(point)
    }

    fn paint_status(&self, dc: Hdc, region: Rect) {
        if let Some((status, error)) = &self.status {
            ui_text(
                dc,
                &self.fonts.small,
                if *error { WARNING } else { ACCENT },
                region,
                status,
            );
        }
    }

    fn paint_history(&self, dc: Hdc, area: Rect) {
        let p = |n| self.px(n);
        let folder = self.history.as_ref().map_or_else(
            || "Выберите папку, чтобы просматривать и сохранять шаблоны.".to_owned(),
            |history| format!("Папка истории · {}", history.folder().display()),
        );
        ui_text(
            dc,
            &self.fonts.small,
            MUTED,
            Rect::sized(p(24), p(152), area.right - p(48), p(24)),
            &folder,
        );
        if self.entries.is_empty() {
            ui_text(
                dc,
                &self.fonts.small,
                MUTED,
                Rect::sized(p(24), p(226), area.right - p(48), p(20)),
                "Сохранённых шаблонов нет.",
            );
        }
        if self.skipped_entries > 0 {
            ui_text(
                dc,
                &self.fonts.small,
                WARNING,
                Rect::sized(p(730), p(192), (area.right - p(754)).max(1), p(30)),
                &format!("Ошибки чтения · {}", self.skipped_entries),
            );
        }
        self.paint_status(
            dc,
            Rect::sized(p(24), area.bottom - p(41), area.right - p(48), p(39)),
        );
    }

    fn paint(&self, dc: Hdc, area: Rect) {
        let p = |n| self.px(n);
        unsafe {
            FillRect(dc, &area, self.background.0);
            DrawIconEx(
                dc,
                p(22),
                p(7),
                self.header_icon.0,
                p(HEADER_ICON_SIZE),
                p(HEADER_ICON_SIZE),
                0,
                crate::win::null(),
                3,
            );
        }
        ui_text(
            dc,
            &self.fonts.title,
            INK,
            Rect::sized(p(72), p(2), p(320), p(32)),
            "Tape Label Studio",
        );
        ui_text(
            dc,
            &self.fonts.small,
            MUTED,
            Rect::sized(p(73), p(32), p(320), p(20)),
            "Этикетки ленточных картриджей",
        );
        rectangle(
            dc,
            Rect::sized(p(SIDEBAR_X), p(56), area.right - p(48), 1),
            OUTLINE,
        );
        if self.history_page {
            self.paint_history(dc, area);
            return;
        }
        for divider in [RUN_HEADING - 6, SHEET_HEADING - 8] {
            rectangle(
                dc,
                Rect::sized(p(SIDEBAR_X), p(divider), p(SIDEBAR_WIDTH), 1),
                OUTLINE,
            );
        }
        for (caption, top) in [
            ("Фильтры", FILTER_HEADING),
            ("Параметры тиража", RUN_HEADING),
            ("Лист и раскладка", SHEET_HEADING),
        ] {
            ui_text(
                dc,
                &self.fonts.heading,
                INK,
                Rect::sized(p(SIDEBAR_X), p(top), p(SIDEBAR_WIDTH), p(22)),
                caption,
            );
        }
        let active = unsafe { GetFocus() == self.fields[0] };
        let frame = Gdi(unsafe { CreateSolidBrush(rgb(if active { ACCENT } else { OUTLINE })) });
        let volser_frame = self.volser_frame();
        unsafe { FrameRect(dc, &volser_frame, frame.0) };
        if let Ok(profile) = self.active_profile() {
            ui_text(
                dc,
                &self.fonts.small,
                MUTED,
                Rect::sized(
                    p(SIDEBAR_X),
                    volser_frame.bottom + p(2),
                    p(SIDEBAR_WIDTH),
                    p(14),
                ),
                &format!(
                    "Минимум · {}   |   Media ID · {}",
                    profile.placeholder(),
                    profile.media_id
                ),
            );
        }
        for (line, caption) in ["Размеры в мм", "Порядок слева направо"].into_iter().enumerate() {
            ui_text(
                dc,
                &self.fonts.small,
                MUTED,
                Rect::sized(
                    p(248),
                    p(SHEET_OFFSET_ROW + 2 + line as i32 * 18),
                    p(148),
                    p(18),
                ),
                caption,
            );
        }

        let panel = self.preview_panel(area);
        let preview = self.preview_region(area);
        let preview_width = preview.right - preview.left;
        rectangle(dc, panel, PREVIEW);
        ui_text(
            dc,
            &self.fonts.heading,
            INK,
            Rect::sized(preview.left, panel.top + p(6), preview_width, p(28)),
            &format!("Предпросмотр · {} %", self.viewport.percent()),
        );

        if let Ok(job) = &self.job {
            let (label_width, label_height) = job.profile().family.sheet_label_dimensions();
            let family = match job.profile().family {
                Family::Lto => "LTO",
                Family::Ibm3592 => "IBM 3592",
            };
            let details = format!(
                "{} · {} этик. · {} × {} мм · {}",
                job.stock().paper.name(),
                job.total(),
                label_width,
                label_height,
                family
            );
            ui_text(
                dc,
                &self.fonts.small,
                MUTED,
                Rect::sized(preview.left, panel.top + p(34), preview_width, p(22)),
                &details,
            );
            self.preview(dc, job, preview);
        } else if let Err(error) = &self.job {
            ui_text(
                dc,
                &self.fonts.normal,
                WARNING,
                Rect::sized(preview.left, preview.top, preview_width, p(65)),
                &error.0,
            );
        }

        let footer = Rect::sized(preview.left, preview.bottom + p(4), preview_width, p(22));
        if self.status.is_some() {
            self.paint_status(dc, footer);
        } else if self.job.is_ok() && self.viewport.percent() > 100 {
            ui_text(
                dc,
                &self.fonts.small,
                MUTED,
                footer,
                "Колесо — прокрутка · Ctrl + колесо — масштаб · Перетаскивание листа",
            );
        }
    }

    fn preview(&self, dc: Hdc, job: &Job, region: Rect) {
        let (width, height) = job.stock().paper.dimensions();
        let placement = self.viewport.placement(
            [
                f64::from(region.right - region.left),
                f64::from(region.bottom - region.top),
            ],
            [width, height],
        );
        let scale = placement.scale;
        if scale <= 0.0 {
            return;
        }
        let transform = Transform {
            left: f64::from(region.left) + placement.origin[0],
            top: f64::from(region.top) + placement.origin[1],
            scale_x: scale,
            scale_y: scale,
        };
        let paper = transform.rect(
            0.0,
            0.0,
            Millimeters {
                x: 0.0,
                y: 0.0,
                width,
                height,
            },
        );
        let shadow = Rect {
            left: paper.left + self.px(3),
            top: paper.top + self.px(4),
            right: paper.right + self.px(3),
            bottom: paper.bottom + self.px(4),
        };
        let saved = unsafe { SaveDC(dc) };
        if saved == 0 {
            return;
        }
        unsafe { IntersectClipRect(dc, region.left, region.top, region.right, region.bottom) };
        rectangle(dc, shadow, [195, 205, 215]);
        unsafe { FillRect(dc, &paper, GetStockObject(WHITE_BRUSH)) };
        let label_outline = Gdi(unsafe { CreateSolidBrush(rgb([212, 219, 227])) });
        let (width, height) = job.profile().family.sheet_label_dimensions();
        let shape = Millimeters {
            x: 0.0,
            y: 0.0,
            width,
            height,
        };
        for label in job.labels(self.page) {
            let rect = transform.rect(label.x, label.y, shape);
            unsafe { FrameRect(dc, &rect, label_outline.0) };
        }
        printer::draw_page(dc, transform, job, self.page);

        // A sample stays readable even when a whole sheet is scaled down.
        let labels = job.labels(self.page);
        if let Some(first) = labels.first() {
            let sample_x = region.left + self.px(8);
            let space = paper.left - sample_x - self.px(12);
            if space >= self.px(120) {
                ui_text(
                    dc,
                    &self.fonts.small,
                    MUTED,
                    Rect::sized(sample_x, region.top + self.px(3), space, self.px(20)),
                    "Первый штрихкод",
                );
                ui_text(
                    dc,
                    &self.fonts.mono,
                    INK,
                    Rect::sized(sample_x, region.top + self.px(23), space, self.px(27)),
                    &first.payload,
                );
            }
        }
        unsafe { RestoreDC(dc, saved) };
    }
}

fn ui_text(dc: Hdc, font: &Gdi, color: [u8; 3], mut area: Rect, text: &str) {
    let words = wide(text);
    unsafe {
        let old_font = SelectObject(dc, font.0);
        let old_color = SetTextColor(dc, rgb(color));
        let old_mode = SetBkMode(dc, 1);
        let format = DT_NOPREFIX
            | if area.bottom - area.top > 45 {
                0x0010
            } else {
                DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS
            };
        DrawTextW(dc, words.as_ptr(), -1, &mut area, format);
        SetBkMode(dc, old_mode);
        SetTextColor(dc, old_color);
        SelectObject(dc, old_font);
    }
}

fn perform_action(state: &RefCell<App>, action: Action) {
    match action {
        Action::Export | Action::Print => {
            let result = state.borrow().perform(action);
            let mut app = state.borrow_mut();
            app.status = Some(result);
            app.sync_buttons();
        }
        Action::ChooseHistoryFolder | Action::SaveTemplate { .. } => {
            let choose =
                matches!(action, Action::ChooseHistoryFolder) || state.borrow().history.is_none();
            if choose {
                let owner = state.borrow().window;
                match choose_folder(owner) {
                    Ok(Some(folder)) => {
                        if !state.borrow_mut().change_history_folder(folder) {
                            return;
                        }
                    }
                    Ok(None) => return,
                    Err(error) => {
                        state
                            .borrow_mut()
                            .history_problem("Не удалось выбрать папку", &error);
                        return;
                    }
                }
            }
            if let Action::SaveTemplate { as_new } = action {
                save_template(state, as_new);
            }
        }
    }
}

fn save_template(state: &RefCell<App>, as_new: bool) {
    let Some(mut template) = state.borrow_mut().template_to_save() else {
        return;
    };
    let (owner, plan) = {
        let app = state.borrow();
        let Some(history) = &app.history else { return };
        (app.window, history.plan_save(&template.name))
    };
    let replace = match plan {
        Ok(SavePlan::New) => {
            if as_new {
                None
            } else {
                state.borrow().editing.clone()
            }
        }
        Ok(SavePlan::Conflict { existing, version }) => {
            match prompt_template_conflict(owner, &template.name, &version, existing.is_some()) {
                Ok(Some(TemplateConflictChoice::Overwrite)) => existing,
                Ok(Some(TemplateConflictChoice::Version)) => {
                    template.name = version;
                    None
                }
                Ok(None) => return,
                Err(error) => {
                    state
                        .borrow_mut()
                        .history_problem("Не удалось выбрать вариант сохранения", &error);
                    return;
                }
            }
        }
        Err(error) => {
            state
                .borrow_mut()
                .history_problem("Не удалось подобрать имя шаблона", &error);
            return;
        }
    };
    state.borrow_mut().store_current_template(template, replace);
}

fn message_point(value: isize) -> Point {
    Point {
        x: value as i16 as i32,
        y: (value >> 16) as i16 as i32,
    }
}

unsafe extern "system" fn procedure(window: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize {
    let state = unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } as *const RefCell<App>;
    let app = unsafe { state.as_ref() };
    match msg {
        WM_GETMINMAXINFO => {
            if let Some(info) = unsafe { (lparam as *mut MinMaxInfo).as_mut() } {
                let dpi = f64::from(unsafe { GetDpiForWindow(window) }.max(96)) / 96.0;
                info.min_track_size.x = (920.0 * dpi).round() as i32;
                info.min_track_size.y = (744.0 * dpi).round() as i32;
            }
            0
        }
        WM_ERASEBKGND if app.is_some() => 1,
        WM_SIZE => {
            if let Some(app) = app.and_then(|state| state.try_borrow().ok()) {
                app.reflow();
            }
            0
        }
        WM_CTLCOLOREDIT | WM_CTLCOLORSTATIC => {
            let dc = wparam as Hdc;
            if let Some(app) = app.and_then(|state| state.try_borrow().ok()) {
                let control = lparam as Hwnd;
                let style = match msg {
                    WM_CTLCOLOREDIT if control == app.fields[0] => {
                        Some((&app.volser_grid.editable, INK))
                    }
                    WM_CTLCOLORSTATIC if control == app.volser_prefix => {
                        Some((&app.volser_grid.fixed, MUTED))
                    }
                    WM_CTLCOLORSTATIC => Some((&app.background, INK)),
                    _ => None,
                };
                if let Some((brush, color)) = style {
                    unsafe {
                        SetTextColor(dc, rgb(color));
                        SetBkMode(dc, 1);
                    }
                    return brush.0 as isize;
                }
            }
            unsafe { DefWindowProcW(window, msg, wparam, lparam) }
        }
        WM_PAINT => {
            let mut paint = Paint::default();
            let dc = unsafe { BeginPaint(window, &mut paint) };
            if let Some(app) = app.and_then(|state| state.try_borrow().ok()) {
                let area = app.client();
                if let Some(buffer) = Surface::new(dc, area.right, area.bottom) {
                    app.paint(buffer.dc, area);
                    unsafe {
                        BitBlt(
                            dc,
                            0,
                            0,
                            area.right,
                            area.bottom,
                            buffer.dc,
                            0,
                            0,
                            0x00cc0020,
                        )
                    };
                } else {
                    app.paint(dc, area);
                }
            }
            unsafe { EndPaint(window, &paint) };
            0
        }
        0x004E => {
            // WM_NOTIFY
            let notification = unsafe { (lparam as *const Notification).as_ref() };
            if let Some(notification) = notification
                && notification.id == TABS && notification.code == -551 // TCN_SELCHANGE
                && let Some(mut app) = app.and_then(|state| state.try_borrow_mut().ok())
            {
                let history = unsafe { SendMessageW(notification.window, 0x130B, 0, 0) } == 1;
                app.show_tab(history);
            }
            0
        }
        WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
            if let Some(mut app) = app.and_then(|state| state.try_borrow_mut().ok())
                && let Some(point) = app.preview_at_screen_point(message_point(lparam))
            {
                let delta = (wparam >> 16) as i16 as i32;
                if wparam & 0x0008 != 0 && msg == WM_MOUSEWHEEL {
                    let steps = if delta.abs() < 120 {
                        delta.signum()
                    } else {
                        delta / 120
                    };
                    app.zoom(Some(point), steps);
                } else {
                    let pixels = f64::from(app.px(72)) * f64::from(delta) / 120.0;
                    let shift = wparam & 0x0004 != 0;
                    let movement = if msg == WM_MOUSEHWHEEL {
                        [pixels, 0.0]
                    } else if shift {
                        [-pixels, 0.0]
                    } else {
                        [0.0, -pixels]
                    };
                    app.scroll_preview(movement);
                }
                return 0;
            }
            unsafe { DefWindowProcW(window, msg, wparam, lparam) }
        }
        0x0201 => {
            // WM_LBUTTONDOWN
            if let Some(mut app) = app.and_then(|state| state.try_borrow_mut().ok()) {
                let point = message_point(lparam);
                if app.preview_contains(point) && app.viewport.percent() > 100 {
                    app.drag = Some(point);
                    unsafe { SetCapture(window) };
                    return 0;
                }
            }
            unsafe { DefWindowProcW(window, msg, wparam, lparam) }
        }
        0x0200 => {
            // WM_MOUSEMOVE
            if let Some(mut app) = app.and_then(|state| state.try_borrow_mut().ok())
                && let Some(previous) = app.drag
            {
                let point = message_point(lparam);
                app.drag = Some(point);
                app.scroll_preview([
                    f64::from(previous.x - point.x),
                    f64::from(previous.y - point.y),
                ]);
                return 0;
            }
            unsafe { DefWindowProcW(window, msg, wparam, lparam) }
        }
        0x0202 | 0x0215 => {
            // WM_LBUTTONUP, WM_CAPTURECHANGED
            let dragged = app
                .and_then(|state| state.try_borrow_mut().ok())
                .is_some_and(|mut app| app.drag.take().is_some());
            if dragged && msg == 0x0202 {
                unsafe { ReleaseCapture() };
            }
            unsafe { DefWindowProcW(window, msg, wparam, lparam) }
        }
        WM_COMMAND => {
            if let Some(state) = app {
                let id = wparam & 0xffff;
                let notification = wparam >> 16;
                let action = state
                    .try_borrow_mut()
                    .ok()
                    .and_then(|mut app| app.command(id, notification));
                if let Some(action) = action {
                    perform_action(state, action);
                }
            }
            0
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            0
        }
        _ => unsafe { DefWindowProcW(window, msg, wparam, lparam) },
    }
}

pub fn run() -> io::Result<()> {
    unsafe {
        let instance = GetModuleHandleW(null());
        let class_name = wide("TapeLabelStudioWindow");
        let class = WndClass {
            style: 0,
            procedure,
            class_extra: 0,
            window_extra: 0,
            instance,
            icon: LoadIconW(instance, usize::from(APP_ICON) as *const u16),
            cursor: LoadCursorW(crate::win::null(), 32512 as *const u16),
            background: (6 as Brush),
            menu_name: null(),
            class_name: class_name.as_ptr(),
        };
        if RegisterClassW(&class) == 0 {
            return Err(io::Error::last_os_error());
        }
        let dpi = f64::from(GetDpiForSystem().max(96)) / 96.0;
        let window = CreateWindowExW(
            WS_EX_CONTROLPARENT,
            class_name.as_ptr(),
            wide("Tape Label Studio").as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            default_position(),
            default_position(),
            (1090.0 * dpi).round() as i32,
            (768.0 * dpi).round() as i32,
            crate::win::null(),
            crate::win::null(),
            instance,
            crate::win::null(),
        );
        if window.is_null() {
            return Err(io::Error::last_os_error());
        }
        let app = match App::new(window, instance) {
            Ok(app) => Box::new(RefCell::new(app)),
            Err(error) => {
                DestroyWindow(window);
                return Err(error);
            }
        };
        SetWindowLongPtrW(
            window,
            GWLP_USERDATA,
            (&*app as *const RefCell<App>) as isize,
        );
        SendMessageW(window, WM_SETICON, 0, app.borrow().window_icon.0 as isize);
        ShowWindow(window, 5);
        UpdateWindow(window);

        let mut msg = Message::default();
        loop {
            let result = GetMessageW(&mut msg, crate::win::null(), 0, 0);
            if result == 0 {
                break;
            }
            if result < 0 {
                DestroyWindow(window);
                return Err(io::Error::last_os_error());
            }
            if matches!(msg.message, WM_MOUSEWHEEL | WM_MOUSEHWHEEL)
                && app
                    .borrow()
                    .preview_at_screen_point(message_point(msg.lparam))
                    .is_some()
            {
                SendMessageW(window, msg.message, msg.wparam, msg.lparam);
                continue;
            }
            if IsDialogMessageW(window, &mut msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
    Ok(())
}
