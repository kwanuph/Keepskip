fn main() {
    // Tauri's default manifest plus supportedOS, which the transparent window over the maximize button (frame.rs) needs. Keep the manifest ASCII only, or the app won't start.
    let windows = tauri_build::WindowsAttributes::new().app_manifest(include_str!("app.manifest"));
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows)).expect("failed to prepare the build");
}
