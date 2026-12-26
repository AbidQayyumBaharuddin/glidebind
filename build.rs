// SPDX-License-Identifier: AGPL-3.0-only
use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=assets/Mouse.ico");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let sdk = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap()).join("Windows Kits/10/bin");
    let rc = fs::read_dir(sdk)
        .unwrap()
        .flatten()
        .map(|d| d.path().join("x64/rc.exe"))
        .filter(|p| p.exists())
        .max()
        .expect("Install Windows SDK");
    fs::write(out.join("app.rc"), "1 ICON \"Mouse.ico\"\n").unwrap();
    let res = out.join("app.res");
    assert!(Command::new(rc)
        .current_dir("assets")
        .args(["/nologo", "/fo"])
        .arg(&res)
        .arg(out.join("app.rc"))
        .status()
        .unwrap()
        .success());
    println!("cargo:rustc-link-arg={}", res.display());
}
