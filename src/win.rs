use std::{ffi::c_void, ptr::null_mut};

pub type Handle = *mut c_void;
pub type Hwnd = Handle;
pub type Hdc = Handle;
pub type Brush = Handle;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub fn sized(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            left: x,
            top: y,
            right: x + width,
            bottom: y + height,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Default)]
pub struct Size {
    pub width: i32,
    pub height: i32,
}

#[repr(C)]
pub struct XForm {
    pub scale_x: f32,
    pub shear_y: f32,
    pub shear_x: f32,
    pub scale_y: f32,
    pub offset_x: f32,
    pub offset_y: f32,
}

#[repr(C)]
pub struct MinMaxInfo {
    reserved: Point,
    max_size: Point,
    max_position: Point,
    pub min_track_size: Point,
    max_track_size: Point,
}

#[repr(C)]
pub struct WndClass {
    pub style: u32,
    pub procedure: unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize,
    pub class_extra: i32,
    pub window_extra: i32,
    pub instance: Handle,
    pub icon: Handle,
    pub cursor: Handle,
    pub background: Brush,
    pub menu_name: *const u16,
    pub class_name: *const u16,
}

#[repr(C)]
#[derive(Default)]
pub struct Message {
    window: Hwnd,
    pub message: u32,
    pub wparam: usize,
    pub lparam: isize,
    time: u32,
    point: Point,
    private: u32,
}

#[repr(C)]
#[derive(Default)]
pub struct Paint {
    pub dc: Hdc,
    erase: i32,
    rect: Rect,
    restore: i32,
    incremental: i32,
    reserved: [u8; 32],
}

#[repr(C)]
#[derive(Default)]
pub struct OpenFileName {
    pub size: u32,
    pub owner: Hwnd,
    instance: Handle,
    pub filter: *const u16,
    custom_filter: *mut u16,
    custom_filter_len: u32,
    pub filter_index: u32,
    pub file: *mut u16,
    pub max_file: u32,
    file_title: *mut u16,
    max_file_title: u32,
    initial_dir: *const u16,
    pub title: *const u16,
    pub flags: u32,
    file_offset: u16,
    extension_offset: u16,
    pub default_extension: *const u16,
    custom: isize,
    hook: Handle,
    template_name: *const u16,
    reserved: Handle,
    reserved_word: u32,
    extended_flags: u32,
}

#[repr(C)]
#[derive(Default)]
pub struct PrintDialog {
    pub size: u32,
    pub owner: Hwnd,
    pub dev_mode: Handle,
    pub dev_names: Handle,
    pub dc: Hdc,
    pub flags: u32,
    pub from_page: u16,
    pub to_page: u16,
    pub min_page: u16,
    pub max_page: u16,
    pub copies: u16,
    instance: Handle,
    custom: isize,
    print_hook: Handle,
    setup_hook: Handle,
    print_template_name: *const u16,
    setup_template_name: *const u16,
    print_template: Handle,
    setup_template: Handle,
}

#[repr(C)]
pub struct DocInfo {
    pub size: i32,
    pub name: *const u16,
    pub output: *const u16,
    pub data_type: *const u16,
    pub flags: u32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn GetModuleHandleW(module: *const u16) -> Handle;
    pub fn GlobalFree(handle: Handle) -> Handle;
    pub fn GlobalLock(handle: Handle) -> Handle;
    pub fn GlobalUnlock(handle: Handle) -> i32;
    pub fn GlobalSize(handle: Handle) -> usize;
    pub fn GetLocalTime(time: *mut SystemTime);
}

#[repr(C)]
#[derive(Default)]
pub struct SystemTime {
    pub year: u16,
    pub month: u16,
    day_of_week: u16,
    pub day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[link(name = "user32")]
unsafe extern "system" {
    pub fn RegisterClassW(class: *const WndClass) -> u16;
    pub fn CreateWindowExW(
        ex_style: u32,
        class: *const u16,
        text: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Hwnd,
        menu: Handle,
        instance: Handle,
        param: Handle,
    ) -> Hwnd;
    pub fn DefWindowProcW(window: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
    pub fn GetMessageW(msg: *mut Message, window: Hwnd, first: u32, last: u32) -> i32;
    pub fn IsDialogMessageW(window: Hwnd, msg: *mut Message) -> i32;
    pub fn TranslateMessage(msg: *const Message) -> i32;
    pub fn DispatchMessageW(msg: *const Message) -> isize;
    pub fn SetWindowLongPtrW(window: Hwnd, index: i32, value: isize) -> isize;
    pub fn GetWindowLongPtrW(window: Hwnd, index: i32) -> isize;
    pub fn LoadCursorW(instance: Handle, name: *const u16) -> Handle;
    pub fn LoadIconW(instance: Handle, name: *const u16) -> Handle;
    pub fn LoadImageW(
        instance: Handle,
        name: *const u16,
        kind: u32,
        width: i32,
        height: i32,
        flags: u32,
    ) -> Handle;
    pub fn DestroyIcon(icon: Handle) -> i32;
    pub fn DrawIconEx(
        dc: Hdc,
        x: i32,
        y: i32,
        icon: Handle,
        width: i32,
        height: i32,
        step: u32,
        flicker_free_brush: Brush,
        flags: u32,
    ) -> i32;
    pub fn ShowWindow(window: Hwnd, show: i32) -> i32;
    pub fn UpdateWindow(window: Hwnd) -> i32;
    pub fn DestroyWindow(window: Hwnd) -> i32;
    pub fn PostQuitMessage(code: i32);
    pub fn SendMessageW(window: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
    pub fn GetWindowTextLengthW(window: Hwnd) -> i32;
    pub fn GetWindowTextW(window: Hwnd, text: *mut u16, maximum: i32) -> i32;
    pub fn SetWindowTextW(window: Hwnd, text: *const u16) -> i32;
    pub fn MoveWindow(window: Hwnd, x: i32, y: i32, width: i32, height: i32, redraw: i32) -> i32;
    pub fn GetWindow(window: Hwnd, command: u32) -> Hwnd;
    pub fn WindowFromPoint(point: Point) -> Hwnd;
    pub fn SetFocus(window: Hwnd) -> Hwnd;
    pub fn GetFocus() -> Hwnd;
    pub fn GetDC(window: Hwnd) -> Hdc;
    pub fn ReleaseDC(window: Hwnd, dc: Hdc) -> i32;
    pub fn ScreenToClient(window: Hwnd, point: *mut Point) -> i32;
    pub fn SetCapture(window: Hwnd) -> Hwnd;
    pub fn ReleaseCapture() -> i32;
    pub fn EnableWindow(window: Hwnd, enable: i32) -> i32;
    pub fn InvalidateRect(window: Hwnd, rect: *const Rect, erase: i32) -> i32;
    pub fn GetClientRect(window: Hwnd, rect: *mut Rect) -> i32;
    pub fn GetDpiForWindow(window: Hwnd) -> u32;
    pub fn GetDpiForSystem() -> u32;
    pub fn BeginPaint(window: Hwnd, paint: *mut Paint) -> Hdc;
    pub fn EndPaint(window: Hwnd, paint: *const Paint) -> i32;
    pub fn FillRect(dc: Hdc, rect: *const Rect, brush: Brush) -> i32;
    pub fn FrameRect(dc: Hdc, rect: *const Rect, brush: Brush) -> i32;
    pub fn DrawTextW(dc: Hdc, text: *const u16, len: i32, rect: *mut Rect, format: u32) -> i32;
    pub fn MessageBoxW(owner: Hwnd, text: *const u16, title: *const u16, kind: u32) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    pub fn CreateSolidBrush(color: u32) -> Brush;
    pub fn CreatePatternBrush(bitmap: Handle) -> Brush;
    pub fn AddFontMemResourceEx(
        data: *const c_void,
        size: u32,
        reserved: Handle,
        fonts: *mut u32,
    ) -> Handle;
    pub fn RemoveFontMemResourceEx(font: Handle) -> i32;
    pub fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike_out: u32,
        charset: u32,
        output_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> Handle;
    pub fn CreateCompatibleDC(dc: Hdc) -> Hdc;
    pub fn CreateCompatibleBitmap(dc: Hdc, width: i32, height: i32) -> Handle;
    pub fn BitBlt(
        dest: Hdc,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        src: Hdc,
        sx: i32,
        sy: i32,
        mode: u32,
    ) -> i32;
    pub fn DeleteDC(dc: Hdc) -> i32;
    pub fn SaveDC(dc: Hdc) -> i32;
    pub fn RestoreDC(dc: Hdc, saved: i32) -> i32;
    pub fn IntersectClipRect(dc: Hdc, left: i32, top: i32, right: i32, bottom: i32) -> i32;
    pub fn SetGraphicsMode(dc: Hdc, mode: i32) -> i32;
    pub fn SetWorldTransform(dc: Hdc, transform: *const XForm) -> i32;
    pub fn DeleteObject(object: Handle) -> i32;
    pub fn SelectObject(dc: Hdc, object: Handle) -> Handle;
    pub fn GetStockObject(index: i32) -> Handle;
    pub fn SetBkMode(dc: Hdc, mode: i32) -> i32;
    pub fn SetTextAlign(dc: Hdc, align: u32) -> u32;
    pub fn SetTextColor(dc: Hdc, color: u32) -> u32;
    pub fn TextOutW(dc: Hdc, x: i32, y: i32, text: *const u16, len: i32) -> i32;
    pub fn GetTextExtentPoint32W(dc: Hdc, text: *const u16, len: i32, size: *mut Size) -> i32;
    pub fn GetDeviceCaps(dc: Hdc, index: i32) -> i32;
    pub fn StartDocW(dc: Hdc, info: *const DocInfo) -> i32;
    pub fn StartPage(dc: Hdc) -> i32;
    pub fn EndPage(dc: Hdc) -> i32;
    pub fn EndDoc(dc: Hdc) -> i32;
    pub fn AbortDoc(dc: Hdc) -> i32;
}

#[link(name = "comdlg32")]
unsafe extern "system" {
    pub fn GetSaveFileNameW(request: *mut OpenFileName) -> i32;
    pub fn PrintDlgW(request: *mut PrintDialog) -> i32;
    pub fn CommDlgExtendedError() -> u32;
}

pub const GM_ADVANCED: i32 = 2;

pub const WM_DESTROY: u32 = 0x0002;
pub const WM_MOUSEWHEEL: u32 = 0x020A;
pub const WM_MOUSEHWHEEL: u32 = 0x020E;
pub const WM_SIZE: u32 = 0x0005;
pub const WM_PAINT: u32 = 0x000f;
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const WM_SETFONT: u32 = 0x0030;
pub const WM_GETMINMAXINFO: u32 = 0x0024;
pub const WM_SETICON: u32 = 0x0080;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_CTLCOLOREDIT: u32 = 0x0133;
pub const WM_CTLCOLORSTATIC: u32 = 0x0138;
pub const GWLP_USERDATA: i32 = -21;

pub const WS_OVERLAPPEDWINDOW: u32 = 0x00cf0000;
pub const WS_CLIPCHILDREN: u32 = 0x02000000;
pub const WS_VISIBLE: u32 = 0x10000000;
pub const WS_CHILD: u32 = 0x40000000;
pub const WS_TABSTOP: u32 = 0x00010000;
pub const WS_VSCROLL: u32 = 0x00200000;
pub const WS_EX_CLIENTEDGE: u32 = 0x00000200;
pub const WS_EX_CONTROLPARENT: u32 = 0x00010000;
pub const ES_AUTOHSCROLL: u32 = 0x0080;
pub const ES_READONLY: u32 = 0x0800;
pub const EN_SETFOCUS: usize = 0x0100;
pub const EN_KILLFOCUS: usize = 0x0200;
pub const EN_CHANGE: usize = 0x0300;
pub const CBS_DROPDOWN: u32 = 0x0002;
pub const CBS_DROPDOWNLIST: u32 = 0x0003;
pub const CBS_HASSTRINGS: u32 = 0x0200;
pub const CBN_SELCHANGE: usize = 1;
pub const CBN_EDITCHANGE: usize = 5;
pub const CB_LIMITTEXT: u32 = 0x0141;
pub const CB_ADDSTRING: u32 = 0x0143;
pub const CB_GETCURSEL: u32 = 0x0147;
pub const CB_SETCURSEL: u32 = 0x014e;
pub const EM_SETLIMITTEXT: u32 = 0x00c5;
pub const EM_SETMARGINS: u32 = 0x00d3;
pub const BM_GETCHECK: u32 = 0x00f0;
pub const BM_SETCHECK: u32 = 0x00f1;
pub const BST_CHECKED: usize = 1;
pub const BS_AUTOCHECKBOX: u32 = 3;
pub const SS_CENTER: u32 = 0x0001;
pub const SS_CENTERIMAGE: u32 = 0x0200;
pub const EM_SETCUEBANNER: u32 = 0x1501;

pub const WHITE_BRUSH: i32 = 0;
pub const BLACK_BRUSH: i32 = 4;
pub const DT_VCENTER: u32 = 0x0004;
pub const DT_SINGLELINE: u32 = 0x0020;
pub const DT_NOPREFIX: u32 = 0x0800;
pub const DT_END_ELLIPSIS: u32 = 0x8000;

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

pub fn rgb([r, g, b]: [u8; 3]) -> u32 {
    u32::from(r) | (u32::from(g) << 8) | (u32::from(b) << 16)
}

pub struct Gdi(pub Handle);

pub struct PrivateFont(Handle);

impl PrivateFont {
    pub fn load(data: &[u8]) -> Option<Self> {
        let mut count = 0;
        let handle = unsafe {
            AddFontMemResourceEx(
                data.as_ptr().cast(),
                data.len() as u32,
                null_mut(),
                &mut count,
            )
        };
        if handle.is_null() {
            None
        } else {
            Some(Self(handle))
        }
    }
}

impl Drop for PrivateFont {
    fn drop(&mut self) {
        unsafe { RemoveFontMemResourceEx(self.0) };
    }
}

pub struct Icon(pub Handle);

impl Icon {
    pub fn load(instance: Handle, id: u16, size: i32) -> std::io::Result<Self> {
        let icon = unsafe { LoadImageW(instance, usize::from(id) as *const u16, 1, size, size, 0) };
        if icon.is_null() {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(Self(icon))
        }
    }
}

impl Drop for Icon {
    fn drop(&mut self) {
        unsafe { DestroyIcon(self.0) };
    }
}

impl Drop for Gdi {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { DeleteObject(self.0) };
        }
    }
}

pub fn font(face: &str, height: i32, weight: i32) -> Gdi {
    font_at_angle(face, height, weight, 0)
}

pub fn font_at_angle(face: &str, height: i32, weight: i32, angle: i32) -> Gdi {
    Gdi(unsafe {
        CreateFontW(
            -height,
            0,
            angle,
            angle,
            weight,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            wide(face).as_ptr(),
        )
    })
}

pub fn text(window: Hwnd) -> String {
    let count = unsafe { GetWindowTextLengthW(window) }.max(0) as usize;
    let mut buffer = vec![0; count + 1];
    let actual = unsafe { GetWindowTextW(window, buffer.as_mut_ptr(), buffer.len() as i32) };
    String::from_utf16_lossy(&buffer[..actual.max(0) as usize])
}

pub fn set_text(window: Hwnd, text: &str) {
    unsafe { SetWindowTextW(window, wide(text).as_ptr()) };
}

pub fn selected(window: Hwnd) -> usize {
    unsafe { SendMessageW(window, CB_GETCURSEL, 0, 0).max(0) as usize }
}

pub fn select(window: Hwnd, index: usize) {
    unsafe { SendMessageW(window, CB_SETCURSEL, index, 0) };
}

pub fn rectangle(dc: Hdc, rect: Rect, color: [u8; 3]) -> bool {
    unsafe {
        if color == [0; 3] {
            return FillRect(dc, &rect, GetStockObject(BLACK_BRUSH)) != 0;
        }
        let brush = Gdi(CreateSolidBrush(rgb(color)));
        !brush.0.is_null() && FillRect(dc, &rect, brush.0) != 0
    }
}

pub struct Surface {
    pub dc: Hdc,
    bitmap: Gdi,
    previous: Handle,
}

impl Surface {
    pub fn new(dc: Hdc, width: i32, height: i32) -> Option<Self> {
        unsafe {
            let buffer = CreateCompatibleDC(dc);
            if buffer.is_null() {
                return None;
            }
            let bitmap = Gdi(CreateCompatibleBitmap(dc, width, height));
            if bitmap.0.is_null() {
                DeleteDC(buffer);
                return None;
            }
            let previous = SelectObject(buffer, bitmap.0);
            Some(Self {
                dc: buffer,
                bitmap,
                previous,
            })
        }
    }

    pub fn pattern_brush(&self) -> Gdi {
        Gdi(unsafe { CreatePatternBrush(self.bitmap.0) })
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            if !self.bitmap.0.is_null() && !self.previous.is_null() {
                SelectObject(self.dc, self.previous);
            }
            DeleteDC(self.dc);
        }
    }
}

pub fn message(owner: Hwnd, title: &str, body: &str, kind: u32) {
    unsafe { MessageBoxW(owner, wide(body).as_ptr(), wide(title).as_ptr(), kind) };
}

pub fn default_position() -> i32 {
    i32::MIN
}
pub fn null() -> Handle {
    null_mut()
}

#[repr(C)]
struct CommonControls {
    size: u32,
    classes: u32,
}

#[repr(C)]
pub struct Notification {
    pub window: Hwnd,
    pub id: usize,
    pub code: i32,
}

#[repr(C)]
struct TabItem {
    mask: u32,
    state: u32,
    state_mask: u32,
    text: *const u16,
    text_capacity: i32,
    image: i32,
    data: isize,
}

#[link(name = "comctl32")]
unsafe extern "system" {
    fn InitCommonControlsEx(controls: *const CommonControls) -> i32;
    fn TaskDialogIndirect(
        config: *const TaskDialogConfig,
        button: *mut i32,
        radio: *mut i32,
        verification: *mut i32,
    ) -> i32;
}

// CommCtrl.h declares task-dialog structures with byte alignment.
#[repr(C, packed)]
struct TaskDialogButton {
    id: i32,
    text: *const u16,
}

#[repr(C, packed)]
struct TaskDialogConfig {
    size: u32,
    owner: Hwnd,
    instance: Handle,
    flags: u32,
    common_buttons: u32,
    title: *const u16,
    main_icon: Handle,
    instruction: *const u16,
    content: *const u16,
    button_count: u32,
    buttons: *const TaskDialogButton,
    default_button: i32,
    radio_count: u32,
    radio_buttons: *const TaskDialogButton,
    default_radio: i32,
    verification: *const u16,
    expanded: *const u16,
    expanded_control: *const u16,
    collapsed_control: *const u16,
    footer_icon: Handle,
    footer: *const u16,
    callback: Option<unsafe extern "system" fn(Hwnd, u32, usize, isize, isize) -> i32>,
    callback_data: isize,
    width: u32,
}

pub enum TemplateConflictChoice {
    Overwrite,
    Version,
}

pub fn prompt_template_conflict(
    owner: Hwnd,
    name: &str,
    version: &str,
    can_overwrite: bool,
) -> std::io::Result<Option<TemplateConflictChoice>> {
    use std::ptr::null;
    const OVERWRITE: i32 = 1001;
    const VERSION: i32 = 1002;
    let title = wide("Tape Label Studio");
    let instruction = if can_overwrite {
        wide(&format!("Шаблон «{name}» уже есть в истории"))
    } else {
        wide("Имя файла уже занято")
    };
    let overwrite = wide("Перезаписать шаблон");
    let save_version = wide(&format!("Сохранить как «{version}»"));
    let buttons = [
        TaskDialogButton {
            id: OVERWRITE,
            text: overwrite.as_ptr(),
        },
        TaskDialogButton {
            id: VERSION,
            text: save_version.as_ptr(),
        },
    ];
    let buttons = &buttons[usize::from(!can_overwrite)..];
    let config = TaskDialogConfig {
        size: std::mem::size_of::<TaskDialogConfig>() as u32,
        owner,
        instance: crate::win::null(),
        flags: 0x0008 | 0x0020 | 0x1000, // Cancel, command links, relative position.
        common_buttons: 0x0008,          // TDCBF_CANCEL_BUTTON.
        title: title.as_ptr(),
        main_icon: crate::win::null(),
        instruction: instruction.as_ptr(),
        content: null(),
        button_count: buttons.len() as u32,
        buttons: buttons.as_ptr(),
        default_button: VERSION,
        radio_count: 0,
        radio_buttons: null(),
        default_radio: 0,
        verification: null(),
        expanded: null(),
        expanded_control: null(),
        collapsed_control: null(),
        footer_icon: crate::win::null(),
        footer: null(),
        callback: None,
        callback_data: 0,
        width: 0,
    };
    let mut button = 0;
    let status = unsafe { TaskDialogIndirect(&config, &mut button, null_mut(), null_mut()) };
    if status < 0 {
        return Err(std::io::Error::other(format!(
            "Ошибка открытия диалога (0x{status:08X})."
        )));
    }
    Ok(match button {
        OVERWRITE if can_overwrite => Some(TemplateConflictChoice::Overwrite),
        VERSION => Some(TemplateConflictChoice::Version),
        _ => None,
    })
}

pub fn initialize_tabs() -> std::io::Result<()> {
    let controls = CommonControls {
        size: std::mem::size_of::<CommonControls>() as u32,
        classes: 0x0008, // ICC_TAB_CLASSES
    };
    if unsafe { InitCommonControlsEx(&controls) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

pub fn append_tab(window: Hwnd, index: usize, title: &str) -> std::io::Result<()> {
    let title = wide(title);
    let item = TabItem {
        mask: 1,
        state: 0,
        state_mask: 0,
        text: title.as_ptr(),
        text_capacity: 0,
        image: -1,
        data: 0,
    };
    if unsafe { SendMessageW(window, 0x133E, index, (&item as *const TabItem) as isize) } < 0 {
        return Err(std::io::Error::other("Не удалось создать вкладку."));
    }
    Ok(())
}

#[repr(C)]
struct BrowseInfo {
    owner: Hwnd,
    root: Handle,
    display_name: *mut u16,
    title: *const u16,
    flags: u32,
    callback: Option<unsafe extern "system" fn(Hwnd, u32, isize, isize) -> i32>,
    data: isize,
    image: i32,
}

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(reserved: Handle, mode: u32) -> i32;
    fn CoUninitialize();
    fn CoTaskMemFree(memory: Handle);
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn SHBrowseForFolderW(info: *mut BrowseInfo) -> Handle;
    fn SHGetPathFromIDListEx(folder: Handle, path: *mut u16, count: u32, options: u32) -> i32;
}

pub fn choose_folder(owner: Hwnd) -> std::io::Result<Option<std::path::PathBuf>> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    let title = wide("Выберите или создайте папку для истории шаблонов");
    let mut display_name = [0; 260];
    let mut info = BrowseInfo {
        owner,
        root: null(),
        display_name: display_name.as_mut_ptr(),
        title: title.as_ptr(),
        flags: 0x0001 | 0x0010 | 0x0040,
        callback: None,
        data: 0,
        image: 0,
    };
    let mut path = vec![0; 32768];
    unsafe {
        if CoInitializeEx(null(), 2) < 0 {
            return Err(std::io::Error::other("Не удалось открыть выбор папки."));
        }
        let folder = SHBrowseForFolderW(&mut info);
        let result = if folder.is_null() {
            Ok(None)
        } else if SHGetPathFromIDListEx(folder, path.as_mut_ptr(), path.len() as u32, 0) != 0 {
            let end = path
                .iter()
                .position(|&value| value == 0)
                .unwrap_or(path.len());
            Ok(Some(OsString::from_wide(&path[..end]).into()))
        } else {
            Err(std::io::Error::other("Не удалось определить путь к папке."))
        };
        if !folder.is_null() {
            CoTaskMemFree(folder);
        }
        CoUninitialize();
        result
    }
}
