use std::fs::{self, File, FileTimes};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};
use tape_label_studio::history::{Calibration, History, SavePlan, Template};
use tape_label_studio::{Family, Palette, Paper, Stock};

static NEXT_DIRECTORY: AtomicUsize = AtomicUsize::new(0);

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let timestamp = SystemTime::UNIX_EPOCH.elapsed().unwrap().as_nanos();
        let id = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "tape-label-studio-test-{}-{timestamp}-{id}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn template(name: &str) -> Template {
    Template {
        name: name.into(),
        profile_id: "L3".into(),
        part_number: "1708-003T".into(),
        first: "AB000041".into(),
        count: 15,
        copies: 2,
        start_slot: 3,
        palette: Palette::PastelPhaser,
        stock: Stock {
            paper: Paper::Letter,
            columns: 9,
            rows: 2,
            left: 20.25,
            top: 24.5,
            gap_x: 7.25,
            gap_y: 11.5,
            offset_x: -0.5,
            offset_y: 0.125,
        },
        order_number: "ORD=42".into(),
        sheet_header: true,
    }
}

#[test]
fn restores_every_template_setting_from_a_unicode_folder() {
    let temp = TestDirectory::new();
    let folder = temp.0.join("Шаблоны").join("Принтер №1");
    let history = History::open(folder.clone()).unwrap();
    let path = history
        .create(&template("№ 42: партия / клиент 🏷"))
        .unwrap();
    assert_eq!(path.parent(), Some(history.folder()));
    assert_eq!(
        path.file_name().unwrap(),
        "№ 42_ партия _ клиент 🏷.tls-template"
    );

    let (entries, invalid) = History::open(folder).unwrap().entries().unwrap();
    assert_eq!(invalid, 0);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].path, path);
    let loaded = &entries[0].template;
    assert_eq!(loaded.name, "№ 42: партия / клиент 🏷");
    assert_eq!(loaded.profile_id, "L3");
    assert_eq!(loaded.part_number, "1708-003T");
    assert_eq!(loaded.first, "AB000041");
    assert_eq!((loaded.count, loaded.copies, loaded.start_slot), (15, 2, 3));
    assert_eq!(loaded.palette, Palette::PastelPhaser);
    assert!(matches!(loaded.stock.paper, Paper::Letter));
    assert_eq!((loaded.stock.columns, loaded.stock.rows), (9, 2));
    assert_eq!(
        [
            loaded.stock.left,
            loaded.stock.top,
            loaded.stock.gap_x,
            loaded.stock.gap_y,
            loaded.stock.offset_x,
            loaded.stock.offset_y,
        ],
        [20.25, 24.5, 7.25, 11.5, -0.5, 0.125]
    );
    assert_eq!(loaded.order_number, "ORD=42");
    assert!(loaded.sheet_header);
}

#[test]
fn uses_named_files_and_offers_the_next_version_without_filling_gaps() {
    let temp = TestDirectory::new();
    let history = History::open(temp.0.clone()).unwrap();
    let original = template("test");
    let first = history.create(&original).unwrap();
    assert_eq!(first.file_name().unwrap(), "test.tls-template");
    assert_eq!(
        history.create(&original).unwrap_err().kind(),
        std::io::ErrorKind::AlreadyExists
    );
    assert!(matches!(history.plan_save("test").unwrap(),
        SavePlan::Conflict { existing: Some(path), version } if path == first && version == "test V2"));
    let existing_v5 = history.create(&template("test V5")).unwrap();
    assert!(matches!(history.plan_save("test").unwrap(),
        SavePlan::Conflict { existing: Some(path), version } if path == first && version == "test V6"));
    assert!(matches!(history.plan_save("test v5").unwrap(),
        SavePlan::Conflict { existing: Some(path), version } if path == existing_v5 && version == "test V6"));
    assert_eq!(
        history
            .create(&template("test V6"))
            .unwrap()
            .file_name()
            .unwrap(),
        "test V6.tls-template"
    );
}

#[test]
fn replaces_the_named_template_and_upgrades_a_legacy_filename() {
    let temp = TestDirectory::new();
    let history = History::open(temp.0.clone()).unwrap();
    let old_name = history.create(&template("test")).unwrap();
    let legacy = history
        .folder()
        .join("template-00000000000000001.tls-template");
    fs::rename(&old_name, &legacy).unwrap();
    assert_eq!(
        history.create(&template("TEST")).unwrap_err().kind(),
        std::io::ErrorKind::AlreadyExists
    );
    assert!(matches!(history.plan_save("test").unwrap(),
        SavePlan::Conflict { existing: Some(path), version } if path == legacy && version == "test V2"));
    let mut edited = template("test");
    edited.count = 10;
    let named = history.update(&legacy, &edited).unwrap();
    assert_eq!(named, old_name);
    assert!(!legacy.exists());
    edited.name = "Исправлено".into();
    let renamed = history.update(&named, &edited).unwrap();
    assert_eq!(renamed.file_name().unwrap(), "Исправлено.tls-template");
    assert!(!named.exists());
    assert_eq!(history.entries().unwrap().0[0].template.count, 10);
}

#[test]
fn sanitized_file_conflicts_do_not_offer_overwriting_another_template() {
    let temp = TestDirectory::new();
    let history = History::open(temp.0.clone()).unwrap();
    let file = history.create(&template("Тираж/1")).unwrap();
    assert_eq!(file.file_name().unwrap(), "Тираж_1.tls-template");
    let reserved = history.create(&template("NUL.txt")).unwrap();
    assert_eq!(reserved.file_name().unwrap(), "_NUL.txt.tls-template");
    assert!(matches!(history.plan_save("Тираж:1").unwrap(),
        SavePlan::Conflict { existing: None, version } if version == "Тираж:1 V2"));
    assert_eq!(history.entries().unwrap().0.len(), 2);
}

#[test]
fn sorts_entries_by_modification_time() {
    let temp = TestDirectory::new();
    let history = History::open(temp.0.clone()).unwrap();
    let newer = history.create(&template("Newer")).unwrap();
    let older = history.create(&template("Older")).unwrap();
    let reference = SystemTime::UNIX_EPOCH + Duration::from_secs(1_600_000_000);
    for (path, timestamp) in [
        (older, reference),
        (newer, reference + Duration::from_secs(10)),
    ] {
        File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_times(FileTimes::new().set_modified(timestamp))
            .unwrap();
    }

    let (entries, invalid) = history.entries().unwrap();
    assert_eq!(invalid, 0);
    assert_eq!(entries[0].template.name, "Newer");
    assert_eq!(entries[1].template.name, "Older");
    assert!(entries[0].modified > entries[1].modified);
}

#[test]
fn skips_invalid_templates_and_leaves_existing_files_intact() {
    let temp = TestDirectory::new();
    let history = History::open(temp.0.clone()).unwrap();
    let good = template("Good");
    let original = history.create(&good).unwrap();
    let source = fs::read_to_string(&original).unwrap();
    let (_, body) = source.split_once('\n').unwrap();
    let malformed = [
        (
            "truncated",
            b"tape-label-studio-template=1\nname=broken\n".to_vec(),
        ),
        (
            "future",
            format!("tape-label-studio-template=999\n{body}").into_bytes(),
        ),
        ("duplicate", format!("{source}name=Second\n").into_bytes()),
        (
            "bad-count",
            source.replace("count=15", "count=0").into_bytes(),
        ),
        (
            "bad-number",
            source.replace("top=24.5", "top=NaN").into_bytes(),
        ),
        ("big", vec![b'x'; 256 * 1024]),
        ("invalid-unicode", vec![0xFF]),
    ];
    for (name, data) in &malformed {
        let path = history.folder().join(format!("{name}.tls-template"));
        fs::write(&path, data).unwrap();
        assert!(history.update(&path, &good).is_err());
        assert_eq!(&fs::read(path).unwrap(), data);
    }
    fs::write(history.folder().join("anything.txt"), b"unrelated").unwrap();

    let (entries, invalid) = history.entries().unwrap();
    assert_eq!(invalid, malformed.len());
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].path, original);

    let mut bad = good;
    bad.count = usize::MAX;
    assert!(history.create(&bad).is_err());
    assert!(history.update(&original, &bad).is_err());
    assert_eq!(fs::read_to_string(original).unwrap(), source);
}

#[test]
fn rejects_updates_to_other_folders_and_missing_files() {
    let temp = TestDirectory::new();
    let history = History::open(temp.0.join("history")).unwrap();
    let outside = History::open(temp.0.join("other")).unwrap();
    let save = template("Original");
    let outside_path = outside.create(&save).unwrap();
    let source = fs::read(&outside_path).unwrap();
    let revised = template("Changed");
    assert!(history.update(&outside_path, &revised).is_err());
    let traversal = history
        .folder()
        .join("..")
        .join("other")
        .join(outside_path.file_name().unwrap());
    assert!(history.update(&traversal, &revised).is_err());
    assert_eq!(fs::read(outside_path).unwrap(), source);

    let missing = history.folder().join("missing.tls-template");
    assert!(history.update(&missing, &revised).is_err());
    assert!(!missing.exists());
    let path = history.folder().join("not-a-template.txt");
    fs::write(&path, &source).unwrap();
    assert!(history.update(&path, &revised).is_err());
    assert_eq!(fs::read(path).unwrap(), source);
}

#[cfg(windows)]
#[test]
fn retains_the_previous_template_when_windows_refuses_replacement() {
    use std::os::windows::fs::OpenOptionsExt;

    let temp = TestDirectory::new();
    let history = History::open(temp.0.clone()).unwrap();
    let path = history.create(&template("Saved")).unwrap();
    let original = fs::read(&path).unwrap();
    // Let other handles read the template while denying rename and deletion.
    let open = File::options()
        .read(true)
        .share_mode(0x0000_0001)
        .open(&path)
        .unwrap();

    assert!(history.update(&path, &template("Replacement")).is_err());
    assert_eq!(fs::read(&path).unwrap(), original);
    assert_eq!(fs::read_dir(history.folder()).unwrap().count(), 1);
    drop(open);
}

#[test]
fn remembers_the_selected_folder_in_local_app_data() {
    let local_app_data = std::env::var_os("LOCALAPPDATA");
    if let Some(settings) = std::env::var_os("TAPE_LABEL_STUDIO_HISTORY_CONFIG_TEST")
        .filter(|value| local_app_data.as_ref() == Some(value))
    {
        let settings = PathBuf::from(settings);
        assert!(History::saved_folder().unwrap().is_none());
        let first = History::open(settings.join("Шаблоны")).unwrap();
        first.remember_folder().unwrap();
        assert_eq!(
            History::saved_folder().unwrap().as_deref(),
            Some(first.folder())
        );
        let second = History::open(settings.join("Сохранено")).unwrap();
        second.remember_folder().unwrap();
        assert_eq!(
            History::saved_folder().unwrap().as_deref(),
            Some(second.folder())
        );
        return;
    }

    let temp = TestDirectory::new();
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "remembers_the_selected_folder_in_local_app_data"])
        .env("TAPE_LABEL_STUDIO_HISTORY_CONFIG_TEST", &temp.0)
        .env("LOCALAPPDATA", &temp.0)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[test]
fn restores_the_latest_calibration_in_a_new_process() {
    let local_app_data = std::env::var_os("LOCALAPPDATA");
    if std::env::var_os("TAPE_LABEL_STUDIO_CALIBRATION_DIR")
        .is_some_and(|path| local_app_data.as_ref() == Some(&path))
    {
        let expected = template("Калибровка").stock;
        if std::env::var_os("TAPE_LABEL_STUDIO_CALIBRATION_WRITE").unwrap() == "1" {
            assert!(Calibration::saved().unwrap().is_none());
            Calibration {
                stock: Stock::a4(),
                sheet_header: true,
            }
            .save(Family::Lto)
            .unwrap();
            Calibration {
                stock: expected,
                sheet_header: false,
            }
            .save(Family::Lto)
            .unwrap();
            Calibration {
                stock: Stock { columns: 0, ..expected },
                sheet_header: false,
            }
            .save(Family::Lto)
            .unwrap_err();
        } else {
            let saved = Calibration::saved().unwrap().unwrap();
            assert!(!saved.sheet_header);
            let stock = saved.stock;
            assert!(matches!(stock.paper, Paper::Letter));
            assert_eq!((stock.columns, stock.rows), (expected.columns, expected.rows));
            assert_eq!((stock.left, stock.top), (expected.left, expected.top));
            assert_eq!((stock.gap_x, stock.gap_y), (expected.gap_x, expected.gap_y));
            assert_eq!(
                (stock.offset_x, stock.offset_y),
                (expected.offset_x, expected.offset_y),
            );
            assert!(History::saved_folder().unwrap().is_none());
        }
        return;
    }

    let temp = TestDirectory::new();
    for write in ["1", "0"] {
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "restores_the_latest_calibration_in_a_new_process"])
            .env("LOCALAPPDATA", &temp.0)
            .env("TAPE_LABEL_STUDIO_CALIBRATION_DIR", &temp.0)
            .env("TAPE_LABEL_STUDIO_CALIBRATION_WRITE", write)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stdout),
        );
    }
}
