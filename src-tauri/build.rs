fn main() {
    // Auto-discover rc.exe so builds work from elevated terminals where
    // Windows Kits isn't in PATH.
    if std::env::var("RC").is_err() {
        if let Some(rc) = find_rc_exe() {
            std::env::set_var("RC", rc);
        }
    }

    println!("cargo:rerun-if-changed=manifest.xml");

    // Pass our manifest (requireAdministrator + Common Controls) to tauri-build
    // so it compiles a single resource file — no duplicate MANIFEST resource.
    let attrs = tauri_build::Attributes::new().windows_attributes(
        tauri_build::WindowsAttributes::new()
            .app_manifest(include_str!("manifest.xml")),
    );
    tauri_build::try_build(attrs).expect("tauri build failed");
}

fn find_rc_exe() -> Option<std::path::PathBuf> {
    let kits_bin = std::path::Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    std::fs::read_dir(kits_bin)
        .ok()?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .map(|e| e.path().join("x64").join("rc.exe"))
        .find(|p| p.exists())
}
