use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../packaging/windows/throw-trash.rc");
    println!("cargo:rerun-if-changed=../../packaging/windows/app.manifest");
    println!("cargo:rerun-if-changed=../../packaging/windows/throw-trash.ico");
    println!("cargo:rerun-if-env-changed=RC");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // Rune's debug layout can exceed the 1 MiB default Windows main stack.
        let flag = if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
            "/STACK:16777216"
        } else {
            "-Wl,--stack,16777216"
        };
        println!("cargo:rustc-link-arg-bin=throw-trash={flag}");
        embed_windows_resources();
    }
}

fn embed_windows_resources() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let rc_dir = manifest.join("../../packaging/windows");
    if env::var("TARGET").as_deref() == Ok("x86_64-pc-windows-gnu") {
        let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join("throw-trash.o");
        let rc = env::var_os("RC").unwrap_or_else(|| {
            if cfg!(windows) {
                "windres".into()
            } else {
                "x86_64-w64-mingw32-windres".into()
            }
        });
        let status = Command::new(rc)
            .current_dir(&rc_dir)
            .args(["throw-trash.rc", "-O", "coff", "-o"])
            .arg(&out)
            .status()
            .expect("MinGW windres is required for the Windows icon and manifest");
        assert!(status.success(), "windres failed");
        println!("cargo:rustc-link-arg={}", out.display());
        return;
    }
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let rc_file = rc_dir.join("throw-trash.rc");
    if !rc_file.is_file() {
        return;
    }
    let Some(rc) = find_rc() else {
        panic!("rc.exe is required to embed the MSIX identity. Install the Windows SDK.");
    };
    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join("throw-trash.res");
    let status = Command::new(&rc)
        .current_dir(&rc_dir)
        .arg("/nologo")
        .arg("/fo")
        .arg(&out)
        .arg("throw-trash.rc")
        .status();
    if matches!(status, Ok(status) if status.success() && out.is_file()) {
        println!("cargo:rustc-link-arg={}", out.display());
    } else {
        panic!("Failed to embed throw-trash.rc");
    }
}

fn find_rc() -> Option<PathBuf> {
    if let Some(rc) = env::var_os("RC") {
        let rc = PathBuf::from(rc);
        if rc.is_file() {
            return Some(rc);
        }
    }
    if let Some(path) = env::var_os("PATH") {
        for dir in env::split_paths(&path) {
            let candidate = dir.join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    let sdk_root = env::var_os("WindowsSdkDir")
        .map(|dir| PathBuf::from(dir).join("bin"))
        .or_else(|| {
            env::var_os("ProgramFiles(x86)")
                .map(|p| PathBuf::from(p).join("Windows Kits").join("10").join("bin"))
        })?;
    let mut versions: Vec<PathBuf> = std::fs::read_dir(&sdk_root)
        .ok()?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.is_dir())
        .collect();
    versions.sort();
    for version in versions.into_iter().rev() {
        for arch in ["x64", "x86"] {
            let candidate = version.join(arch).join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}
