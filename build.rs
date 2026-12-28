//! Embeds the Downtrail icon and version info into the Windows executable.

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-env-changed=WINDRES");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    if !std::path::Path::new("assets/icon.ico").exists() {
        println!("cargo:warning=assets/icon.ico missing; run `cargo run --example gen_icons --features icons`");
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon.ico")
        .set("ProductName", "Downtrail")
        .set("FileDescription", "Downtrail")
        .set("CompanyName", "smirsyad")
        .set("LegalCopyright", "Copyright (c) 2026 smirsyad")
        .set("OriginalFilename", "Downtrail.exe");
    // A tool set for the target (WINDRES_aarch64_pc_windows_gnullvm) wins over the plain one,
    // so a cross build doesn't get this PC's own windres.
    let target = std::env::var("TARGET").unwrap_or_default().replace('-', "_");
    if let Ok(path) = std::env::var(format!("WINDRES_{target}")).or_else(|_| std::env::var("WINDRES")) {
        res.set_windres_path(&path);
    }
    if let Ok(path) = std::env::var(format!("AR_{target}")) {
        res.set_ar_path(&path);
    }
    if let Err(e) = res.compile() {
        println!("cargo:warning=could not embed the exe icon: {e}");
    }
}
