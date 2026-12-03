use crate::{Error, Family, Job, Palette, Paper, Stock, catalog::part_number, profile};
use std::collections::HashMap;
use std::fs::{self, File, Metadata};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

const EXTENSION: &str = "tls-template";
const FORMAT: &str = "tape-label-studio-template=1";
const CALIBRATION_FORMAT: &str = "tape-label-studio-calibration=1";
const CALIBRATION_FILE: &str = "calibration.txt";
const HISTORY_FOLDER_FILE: &str = "history-folder.txt";
const MAX_TEMPLATE_BYTES: u64 = 8 * 1024;
const MAX_CALIBRATION_BYTES: u64 = 4 * 1024;
const MAX_FOLDER_BYTES: u64 = 128 * 1024;
const MAX_NAME_UNITS: usize = 120;
const NAME_ATTEMPTS: usize = 32;
static NEXT_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug)]
pub struct Template {
    pub name: String,
    pub profile_id: String,
    pub part_number: String,
    pub first: String,
    pub count: usize,
    pub copies: usize,
    pub start_slot: usize,
    pub palette: Palette,
    pub stock: Stock,
    pub order_number: String,
    pub sheet_header: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Calibration {
    pub stock: Stock,
    pub sheet_header: bool,
}

#[derive(Debug)]
pub struct Entry {
    pub path: PathBuf,
    pub template: Template,
    pub modified: SystemTime,
}

#[derive(Debug)]
pub struct History {
    folder: PathBuf,
}

pub enum SavePlan {
    New,
    Conflict {
        existing: Option<PathBuf>,
        version: String,
    },
}

impl History {
    pub fn open(folder: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(&folder)?;
        let folder = fs::canonicalize(folder)?;
        Ok(Self { folder })
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    pub fn entries(&self) -> io::Result<(Vec<Entry>, usize)> {
        self.check_folder()?;
        let mut entries = Vec::new();
        let mut unreadable = 0;
        for item in fs::read_dir(&self.folder)? {
            let path = self.folder.join(item?.file_name());
            if !has_template_extension(&path) {
                continue;
            }
            match read_entry(path) {
                Ok(entry) => entries.push(entry),
                Err(_) => unreadable += 1,
            }
        }
        entries.sort_by(|left, right| {
            right
                .modified
                .cmp(&left.modified)
                .then_with(|| right.path.cmp(&left.path))
        });
        Ok((entries, unreadable))
    }

    pub fn plan_save(&self, name: &str) -> io::Result<SavePlan> {
        let (entries, _) = self.entries()?;
        let destination = self.template_path(name);
        let occupied = path_taken(&destination)?;
        let mut named = entries
            .iter()
            .filter(|entry| same_name(&entry.template.name, name));
        let existing = if occupied {
            named.find(|entry| same_filename(&entry.path, &destination))
        } else {
            named.next()
        };
        if !occupied && existing.is_none() {
            return Ok(SavePlan::New);
        }

        let (base, selected_version) = split_version(name);
        let last = entries.iter().fold(selected_version, |last, entry| {
            let (entry_base, number) = split_version(&entry.template.name);
            if number > last
                && (same_name(entry_base, base)
                    || same_name(&entry.template.name, &versioned_name(base, number)))
            {
                number
            } else {
                last
            }
        });
        let mut next = last;
        for _ in 0..NAME_ATTEMPTS {
            next = next.checked_add(1).ok_or_else(name_collision)?;
            let version = versioned_name(base, next);
            if !path_taken(&self.template_path(&version))? {
                return Ok(SavePlan::Conflict {
                    existing: existing.map(|entry| entry.path.clone()),
                    version,
                });
            }
        }
        Err(name_collision())
    }

    fn template_path(&self, name: &str) -> PathBuf {
        self.folder
            .join(format!("{}.{EXTENSION}", filename_stem(name)))
    }

    pub fn create(&self, template: &Template) -> io::Result<PathBuf> {
        let data = template.encode()?;
        if !matches!(self.plan_save(&template.name)?, SavePlan::New) {
            return Err(name_collision());
        }
        let path = self.template_path(&template.name);
        write_staged(&self.folder, data.as_bytes(), |stage| {
            publish_new(stage, &path)
        })?;
        Ok(path)
    }

    pub fn update(&self, path: &Path, template: &Template) -> io::Result<PathBuf> {
        self.check_folder()?;
        let name = path.file_name().filter(|name| {
            !name
                .as_encoded_bytes()
                .iter()
                .any(|byte| matches!(byte, b':' | b'/' | b'\\' | 0))
        });
        let name = name
            .filter(|_| path.parent() == Some(&self.folder) && has_template_extension(path))
            .ok_or_else(|| invalid_input("Шаблон должен находиться в выбранной папке истории."))?;
        let path = self.folder.join(name);
        let data = template.encode()?;
        read_entry(path.clone())?;
        let destination = self.template_path(&template.name);
        if same_filename(&path, &destination) {
            write_staged(&self.folder, data.as_bytes(), |stage| {
                fs::rename(stage, &path)
            })?;
            return Ok(path);
        }
        write_staged(&self.folder, data.as_bytes(), |stage| {
            publish_new(stage, &destination)?;
            if let Err(error) = fs::remove_file(&path) {
                fs::remove_file(&destination)?;
                return Err(error);
            }
            Ok(())
        })?;
        Ok(destination)
    }

    pub fn saved_folder() -> io::Result<Option<PathBuf>> {
        let Some(data) = read_setting(HISTORY_FOLDER_FILE, MAX_FOLDER_BYTES)? else {
            return Ok(None);
        };
        if data.contains('\0') || !Path::new(&data).is_absolute() {
            return Err(invalid_data(
                "Некорректный путь к сохранённой папке истории.",
            ));
        }
        Ok(Some(PathBuf::from(data)))
    }

    pub fn remember_folder(&self) -> io::Result<()> {
        self.check_folder()?;
        let data = self
            .folder
            .to_str()
            .filter(|path| path.len() as u64 <= MAX_FOLDER_BYTES)
            .ok_or_else(|| invalid_input("Не удалось записать путь к папке истории."))?;
        write_setting(HISTORY_FOLDER_FILE, data)
    }

    fn check_folder(&self) -> io::Result<()> {
        if fs::canonicalize(&self.folder)? != self.folder {
            return Err(invalid_input("Выбранная папка истории была перемещена."));
        }
        Ok(())
    }
}

impl Calibration {
    pub fn saved() -> io::Result<Option<Self>> {
        let Some(data) = read_setting(CALIBRATION_FILE, MAX_CALIBRATION_BYTES)? else {
            return Ok(None);
        };
        let mut fields = decode_fields(&data, CALIBRATION_FORMAT)?;
        let calibration = Self {
            stock: decode_stock(&mut fields)?,
            sheet_header: parse_field(&mut fields, "sheet_header")?,
        };
        if !fields.is_empty() {
            return Err(invalid_data("Файл калибровки содержит неизвестные поля."));
        }
        calibration
            .validate(Family::Lto)
            .or_else(|_| calibration.validate(Family::Ibm3592))
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        Ok(Some(calibration))
    }

    pub fn save(self, family: Family) -> io::Result<()> {
        self.validate(family)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
        let stock = encode_stock(self.stock);
        let data = format!(
            "{CALIBRATION_FORMAT}\n{stock}sheet_header={}\n",
            self.sheet_header,
        );
        write_setting(CALIBRATION_FILE, &data)
    }

    fn validate(self, family: Family) -> Result<(), Error> {
        self.stock.validate(family)?;
        if self.sheet_header {
            self.stock.validate_header_position()?;
        }
        Ok(())
    }
}

impl Template {
    fn validate(&self) -> Result<(), Error> {
        for (label, value, max) in [
            ("Название шаблона", self.name.as_str(), MAX_NAME_UNITS),
            ("Первый VOLSER", self.first.as_str(), 15),
            ("Артикул", self.part_number.as_str(), 20),
            ("Номер счёта", self.order_number.as_str(), 20),
        ] {
            if value.encode_utf16().count() > max || value.chars().any(char::is_control) {
                return Err(Error(format!("Недопустимое значение в поле «{label}».")));
            }
        }
        if self.name.trim().is_empty() {
            return Err(Error("Введите название шаблона.".into()));
        }
        let base = profile(&self.profile_id)
            .ok_or_else(|| Error("Шаблон использует неизвестный профиль.".into()))?;
        let part = part_number(&self.part_number);
        let active = part.map_or(Ok(base), |part| part.profile())?;
        let job = Job::with_count(
            active,
            &self.first,
            self.count,
            self.copies,
            self.start_slot,
            self.stock,
            self.palette,
        )?;
        if self.sheet_header {
            let part = part.map_or(self.part_number.as_str(), |part| part.number);
            // Header validation needs a date. The editor supplies the live date when rendering the job.
            job.with_sheet_header(&self.order_number, part, "01.01.2000")?;
        }
        Ok(())
    }

    fn encode(&self) -> io::Result<String> {
        self.validate()
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
        let stock = encode_stock(self.stock);
        let palette = match self.palette {
            Palette::Gray => "gray",
            Palette::Vibrant => "vibrant-phaser",
            Palette::VibrantOriginal => "vibrant",
            Palette::VibrantOkiData => "vibrant-oki-data",
            Palette::Standard => "standard",
            Palette::Pastel => "pastel",
            Palette::PastelPhaser => "pastel-phaser",
        };
        Ok(format!(
            "{FORMAT}\nname={}\nprofile_id={}\npart_number={}\nfirst={}\ncount={}\ncopies={}\n\
             start_slot={}\npalette={palette}\n{stock}order_number={}\nsheet_header={}\n",
            self.name,
            self.profile_id,
            self.part_number,
            self.first,
            self.count,
            self.copies,
            self.start_slot,
            self.order_number,
            self.sheet_header,
        ))
    }

    fn decode(data: &str) -> io::Result<Self> {
        let mut fields = decode_fields(data, FORMAT)?;
        let palette = match take_field(&mut fields, "palette")? {
            "gray" => Palette::Gray,
            "vibrant-phaser" => Palette::Vibrant,
            "vibrant" => Palette::VibrantOriginal,
            "vibrant-oki-data" => Palette::VibrantOkiData,
            "standard" => Palette::Standard,
            "pastel" => Palette::Pastel,
            "pastel-phaser" => Palette::PastelPhaser,
            _ => return Err(invalid_data("Неизвестная палитра в шаблоне.")),
        };
        let template = Self {
            name: take_field(&mut fields, "name")?.into(),
            profile_id: take_field(&mut fields, "profile_id")?.into(),
            part_number: take_field(&mut fields, "part_number")?.into(),
            first: take_field(&mut fields, "first")?.into(),
            count: parse_field(&mut fields, "count")?,
            copies: parse_field(&mut fields, "copies")?,
            start_slot: parse_field(&mut fields, "start_slot")?,
            palette,
            stock: decode_stock(&mut fields)?,
            order_number: take_field(&mut fields, "order_number")?.into(),
            sheet_header: parse_field(&mut fields, "sheet_header")?,
        };
        if !fields.is_empty() {
            return Err(invalid_data("Файл шаблона содержит неизвестные поля."));
        }
        template
            .validate()
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        Ok(template)
    }
}

fn encode_stock(stock: Stock) -> String {
    let Stock {
        paper,
        columns,
        rows,
        left,
        top,
        gap_x,
        gap_y,
        offset_x,
        offset_y,
    } = stock;
    format!(
        "paper={}\ncolumns={columns}\nrows={rows}\nleft={left}\ntop={top}\n\
         gap_x={gap_x}\ngap_y={gap_y}\noffset_x={offset_x}\noffset_y={offset_y}\n",
        paper.name(),
    )
}

fn decode_stock(fields: &mut HashMap<&str, &str>) -> io::Result<Stock> {
    let paper = match take_field(fields, "paper")? {
        "A4" => Paper::A4,
        "Letter" => Paper::Letter,
        _ => return Err(invalid_data("Неизвестный формат бумаги.")),
    };
    Ok(Stock {
        paper,
        columns: parse_field(fields, "columns")?,
        rows: parse_field(fields, "rows")?,
        left: parse_field(fields, "left")?,
        top: parse_field(fields, "top")?,
        gap_x: parse_field(fields, "gap_x")?,
        gap_y: parse_field(fields, "gap_y")?,
        offset_x: parse_field(fields, "offset_x")?,
        offset_y: parse_field(fields, "offset_y")?,
    })
}

fn decode_fields<'a>(data: &'a str, format: &str) -> io::Result<HashMap<&'a str, &'a str>> {
    let mut lines = data.lines();
    if lines.next() != Some(format) {
        return Err(invalid_data("Формат файла не поддерживается."));
    }
    let mut fields = HashMap::new();
    for line in lines {
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| invalid_data("Некорректная строка в файле."))?;
        if fields.insert(key, value).is_some() {
            return Err(invalid_data(format!("Поле {key} встречается дважды.")));
        }
    }
    Ok(fields)
}

fn take_field<'a>(fields: &mut HashMap<&str, &'a str>, key: &str) -> io::Result<&'a str> {
    fields
        .remove(key)
        .ok_or_else(|| invalid_data(format!("Отсутствует поле {key}.")))
}

fn parse_field<T: FromStr>(fields: &mut HashMap<&str, &str>, key: &str) -> io::Result<T> {
    take_field(fields, key)?
        .parse()
        .map_err(|_| invalid_data(format!("Некорректное значение в поле {key}.")))
}

fn has_template_extension(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case(EXTENSION))
}

fn filename_stem(name: &str) -> String {
    let replaced: String = name
        .trim()
        .chars()
        .map(|symbol| {
            if symbol.is_control()
                || matches!(symbol, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
            {
                '_'
            } else {
                symbol
            }
        })
        .collect();
    let stem = replaced.trim_end_matches([' ', '.']);
    if stem.is_empty() {
        return "Шаблон".into();
    }
    let first = stem
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    let is_port = ["COM", "LPT"].into_iter().any(|prefix| {
        matches!(
            first.strip_prefix(prefix),
            Some("1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³")
        )
    });
    if is_port
        || matches!(
            first.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        )
    {
        format!("_{stem}")
    } else {
        stem.to_owned()
    }
}

fn same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

fn same_filename(a: &Path, b: &Path) -> bool {
    let file_a = a.file_name().and_then(|name| name.to_str());
    let file_b = b.file_name().and_then(|name| name.to_str());
    file_a.zip(file_b).is_some_and(|(a, b)| same_name(a, b))
}

fn path_taken(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

fn split_version(name: &str) -> (&str, u64) {
    let name = name.trim();
    if let Some((base, suffix)) = name.rsplit_once(' ')
        && let Some(number) = suffix.strip_prefix(['V', 'v'])
        && !number.is_empty()
        && number.bytes().all(|character| character.is_ascii_digit())
        && let Ok(number) = number.parse::<u64>()
        && number >= 2
    {
        return (base.trim_end(), number);
    }
    (name, 1)
}

fn versioned_name(base: &str, number: u64) -> String {
    let suffix = format!(" V{number}");
    let available = MAX_NAME_UNITS - suffix.len();
    let mut units = 0;
    let extra = base.char_indices().find(|&(_, character)| {
        units += character.len_utf16();
        units > available
    });
    let end = extra.map_or(base.len(), |(index, _)| index);
    format!("{}{suffix}", base[..end].trim_end())
}

fn read_entry(path: PathBuf) -> io::Result<Entry> {
    let (data, metadata) = read_text(&path, MAX_TEMPLATE_BYTES)?;
    Ok(Entry {
        path,
        template: Template::decode(&data)?,
        modified: metadata.modified()?,
    })
}

fn read_text(path: &Path, max_bytes: u64) -> io::Result<(String, Metadata)> {
    let metadata = fs::symlink_metadata(path)?;
    check_readable(&metadata, max_bytes)?;
    let mut options = File::options();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let file = options.open(path)?;
    let metadata = file.metadata()?;
    check_readable(&metadata, max_bytes)?;
    let mut data = String::new();
    file.take(max_bytes + 1).read_to_string(&mut data)?;
    if data.len() as u64 > max_bytes {
        return Err(invalid_data("Файл превышает допустимый размер."));
    }
    Ok((data, metadata))
}

fn check_readable(metadata: &Metadata, max_bytes: u64) -> io::Result<()> {
    if !metadata.is_file() || is_reparse_point(metadata) {
        return Err(invalid_data("Ожидался обычный файл."));
    }
    if metadata.len() > max_bytes {
        return Err(invalid_data("Файл превышает допустимый размер."));
    }
    Ok(())
}

#[cfg(windows)]
fn is_reparse_point(metadata: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn is_reparse_point(_: &Metadata) -> bool {
    false
}

fn settings_file(filename: &str) -> io::Result<PathBuf> {
    let local_data = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Не найдена папка LOCALAPPDATA."))?;
    Ok(local_data.join("TapeLabelStudio").join(filename))
}

fn read_setting(filename: &str, max_bytes: u64) -> io::Result<Option<String>> {
    let path = settings_file(filename)?;
    match read_text(&path, max_bytes) {
        Ok((data, _)) => Ok(Some(data)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn write_setting(filename: &str, data: &str) -> io::Result<()> {
    let path = settings_file(filename)?;
    let folder = path.parent().expect("settings file has a parent directory");
    fs::create_dir_all(folder)?;
    write_staged(folder, data.as_bytes(), |stage| fs::rename(stage, &path))
}

fn write_staged(
    folder: &Path,
    contents: &[u8],
    publish: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<()> {
    for _ in 0..NAME_ATTEMPTS {
        let stage = folder.join(format!(".template-{}.tmp", file_id()));
        let mut file = match File::options().write(true).create_new(true).open(&stage) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        };
        let written = file.write_all(contents).and_then(|()| file.sync_all());
        drop(file);
        let result = written.and_then(|()| publish(&stage));
        if result.is_err() {
            let _ = fs::remove_file(stage);
        }
        return result;
    }
    Err(name_collision())
}

// The standard rename operation replaces existing files. Windows can also move
// a file without replacing its destination, including on volumes without hard links.
#[cfg(windows)]
fn publish_new(source: &Path, destination: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileExW(source: *const u16, destination: *const u16, flags: u32) -> i32;
    }

    let source: Vec<u16> = source.as_os_str().encode_wide().chain([0]).collect();
    let destination: Vec<u16> = destination.as_os_str().encode_wide().chain([0]).collect();
    // Both paths are NUL-terminated and share a parent. Zero flags disallow replacement.
    if unsafe { MoveFileExW(source.as_ptr(), destination.as_ptr(), 0) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(not(windows))]
fn publish_new(source: &Path, destination: &Path) -> io::Result<()> {
    fs::hard_link(source, destination)?;
    let _ = fs::remove_file(source);
    Ok(())
}

fn file_id() -> String {
    let time = SystemTime::UNIX_EPOCH
        .elapsed()
        .unwrap_or_default()
        .as_nanos();
    let pid = std::process::id();
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    format!("{time:039}-{pid:08x}-{id:016x}")
}

fn name_collision() -> io::Error {
    io::Error::new(
        io::ErrorKind::AlreadyExists,
        "Не удалось подобрать имя файла истории.",
    )
}

fn invalid_input(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}
