use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=windows.manifest");
    println!("cargo:rerun-if-changed=assets/windows.rc");
    println!("cargo:rerun-if-changed=assets/tape-cartridge.ico");
    println!("cargo:rerun-if-env-changed=RC");
    println!("cargo:rerun-if-env-changed=WindowsSdkDir");
    if env::var("TARGET").unwrap().ends_with("windows-msvc") {
        let project = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
        let manifest = project.join("windows.manifest");
        let resource = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("app-icon.res");
        let status = Command::new(resource_compiler())
            .current_dir(&project)
            .arg("/nologo")
            .arg("/fo")
            .arg(&resource)
            .arg(project.join("assets/windows.rc"))
            .status()
            .expect("could not run the Windows SDK resource compiler (rc.exe)");
        assert!(
            status.success(),
            "rc.exe could not compile the application icon"
        );
        println!(
            "cargo:rustc-link-arg-bin=tape-label-studio={}",
            resource.display()
        );
        println!("cargo:rustc-link-arg-bin=tape-label-studio=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg-bin=tape-label-studio=/MANIFESTINPUT:{}",
            manifest.display()
        );
        println!("cargo:rustc-link-arg-bin=tape-label-studio=/MANIFESTUAC:NO");
    }
}

fn resource_compiler() -> PathBuf {
    if let Some(path) = env::var_os("RC") {
        return PathBuf::from(path);
    }

    if let Some(path) = env::var_os("PATH").and_then(|path| {
        env::split_paths(&path)
            .map(|dir| dir.join("rc.exe"))
            .find(|file| file.is_file())
    }) {
        return path;
    }

    let sdk_bins = env::var_os("WindowsSdkDir")
        .map(|dir| PathBuf::from(dir).join("bin"))
        .into_iter()
        .chain(
            env::var_os("ProgramFiles(x86)")
                .map(|dir| PathBuf::from(dir).join("Windows Kits/10/bin")),
        );
    for bin in sdk_bins {
        let latest = fs::read_dir(&bin)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let version = entry
                    .file_name()
                    .to_str()?
                    .split('.')
                    .map(str::parse::<u32>)
                    .collect::<Result<Vec<_>, _>>()
                    .ok()?;
                let compiler = entry.path().join("x64/rc.exe");
                compiler.is_file().then_some((version, compiler))
            })
            .max_by(|a, b| a.0.cmp(&b.0));
        if let Some((_, compiler)) = latest {
            return compiler;
        }
    }
    PathBuf::from("rc.exe")
}
