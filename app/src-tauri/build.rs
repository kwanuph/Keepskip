fn main() {
    // Tauri의 기본 매니페스트에 supportedOS를 더했다. 최대화 단추 위의 투명한 창(frame.rs)에 필요하다. 이 파일에 한글을 적으면 앱이 켜지지 않는다
    let windows = tauri_build::WindowsAttributes::new().app_manifest(include_str!("app.manifest"));
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows)).expect("앱을 만들 준비를 하지 못했습니다");
}
