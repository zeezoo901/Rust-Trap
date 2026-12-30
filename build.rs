use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    let temp = env::temp_dir().join("rust-trap-icon-build");
    if fs::create_dir_all(&temp).is_err() { return; }
    if fs::copy("assets/app.ico", temp.join("app.ico")).is_err() { return; }
    if fs::write(temp.join("app.rc"), "1 ICON \"app.ico\"\n").is_err() { return; }
    let target = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let output: PathBuf = if target == "gnu" { temp.join("app.o") } else { temp.join("app.res") };
    let status = if target == "gnu" {
        Command::new("windres").current_dir(&temp).args(["app.rc", "-O", "coff", "-o", "app.o"]).status()
    } else {
        Command::new("rc").current_dir(&temp).args(["/fo", "app.res", "app.rc"]).status()
    };
    if status.is_ok_and(|s| s.success()) {
        println!("cargo:rustc-link-arg-bins={}", output.display());
    } else {
        println!("cargo:warning=Windows icon resource compiler unavailable");
    }
}
