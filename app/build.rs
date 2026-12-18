//! Gives joey.exe its icon on Windows: renders design/icon/Joey-icon.svg (via src/logo.rs) into an
//! .ico, compiles it with the Windows SDK resource compiler and links it in. If the resource
//! compiler cannot be found the build still succeeds, only without the .exe icon.

#[path = "src/logo.rs"]
mod logo;

use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=src/logo.rs");
    println!("cargo:rerun-if-changed=build.rs");
    let target = std::env::var("TARGET").unwrap_or_default();
    if !target.contains("windows") || !target.contains("msvc") {
        return;
    }
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let ico = out.join("joey.ico");
    std::fs::write(&ico, logo::ico(&[16, 20, 24, 32, 40, 48, 64, 128, 256])).unwrap();
    let rc = out.join("joey.rc");
    std::fs::write(&rc, format!("1 ICON \"{}\"\n", ico.display().to_string().replace('\\', "\\\\"))).unwrap();
    let res = out.join("joey.res");
    let Some(compiler) = find_rc() else {
        println!("cargo:warning=rc.exe (Windows SDK) not found, joey.exe gets no icon");
        return;
    };
    let ok = Command::new(&compiler).arg("/nologo").arg("/fo").arg(&res).arg(&rc).status().map(|s| s.success()).unwrap_or(false);
    if ok {
        println!("cargo:rustc-link-arg-bins={}", res.display());
    } else {
        println!("cargo:warning=rc.exe failed, joey.exe gets no icon");
    }
}

/// rc.exe from $RC, the PATH or the newest Windows 10/11 SDK.
fn find_rc() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("RC") {
        return Some(PathBuf::from(p));
    }
    if Command::new("rc.exe").arg("/?").output().is_ok() {
        return Some(PathBuf::from("rc.exe"));
    }
    let arch = if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("aarch64") { "arm64" } else if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86") { "x86" } else { "x64" };
    let root = PathBuf::from(std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| r"C:\Program Files (x86)".into())).join(r"Windows Kits\10\bin");
    let mut versions: Vec<PathBuf> = std::fs::read_dir(&root).ok()?.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.join(arch).join("rc.exe").exists()).collect();
    versions.sort();
    versions.pop().map(|v| v.join(arch).join("rc.exe"))
}
