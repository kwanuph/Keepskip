//! Works out which folders and files belong to a program or a project. They're never shown, and never deleted or moved.

use crate::scan;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Why a folder is left out: app (a program's folder), code (a development project), parts (materials other files rely on), page (the files of a saved web page)
pub type Why = &'static str;

/// The system's own folders, and folders of parts that programs put together
const SYSTEM: &[&str] = &[
    "$recycle.bin", "system volume information", "windows", "windows.old", "$windows.~bt", "$windows.~ws", "program files", "program files (x86)", "programdata", "appdata", "library", "recovery", "perflogs", "msocache", "applications", "cache", "caches",
    "node_modules", "bower_components", "site-packages", "__pycache__", "__macosx", "venv", "pods", "deriveddata",
];
const PACKED: &[&str] = &["photoslibrary", "app", "bundle", "lrdata", "lrlibrary", "fcpbundle", "imovielibrary", "aplibrary", "framework", "xcodeproj", "xcworkspace", "lproj", "lrplugin", "plugin", "component", "vst3"];
/// Materials. Models, layouts and programs point at these files, and break when one goes missing.
const PARTS: &[&str] = &["textures", "texture", "materials", "hdri", "hdris", "sprites", "shaders", "tilesets", "skins", "multisamples", "wavetables", "soundfonts", "impulse responses", "icons", "fonts", "locales", "텍스처", "텍스쳐", "아이콘", "폰트", "글꼴"];
/// Folders that programs make inside Documents. Only the screenshots and recordings in them are read.
const MIXED: &[&str] = &["my games", "adobe", "autodesk", "rockstar games", "ea games", "electronic arts", "battle.net", "image-line", "native instruments", "ableton", "steinberg", "xfer", "arturia", "izotope", "spectrasonics", "vital", "u-he", "toontrack", "output", "splice", "mcneel", "unreal engine", "epic games", "windowspowershell", "powershell", "custom office templates", "사용자 지정 office 서식 파일"];

/// Program folders whose names go on with a version
const MIXED_HEAD: &[&str] = &["visual studio 20", "twinmotion", "serum 2 presets", "serum presets"];
/// Folders a program keeps for itself. People rarely make even one of these, so two side by side mean the folder around them is a program's.
const KEPT: &[&str] = &["cache", "caches", "config", "configs", "logs", "crashes", "crash reports", "skins", "addons", "add-ons", "plugins", "plug-ins", "presets", "user presets", "factory presets", "multisamples", "wavetables", "shadercache", "webcache"];
/// Instrument sounds and presets. Three or more in one folder mean its recordings are samples, not the user's own.
const SOUND_EXT: &[&str] = &["fxp", "fxb", "vstpreset", "aupreset", "nki", "nkx", "nkc", "nksf", "nicnt", "sfz", "sf2", "sf3", "exs", "h2p", "serumpreset", "serumfx", "vital", "vitaltable", "phaseplant"];

/// The user's own folders. A stray program file here doesn't make the folder a program's.
const OWN: &[&str] = &["desktop", "documents", "downloads", "pictures", "videos", "movies", "music", "onedrive", "dropbox", "google drive", "바탕 화면", "문서", "다운로드", "사진", "동영상"];

const APP_EXT: &[&str] = &["dll", "ocx", "so", "dylib", "sys", "pyd", "pak", "asar", "jar", "vpk", "bsa", "esm", "rhp", "gha", "8bf", "aex", "lib", "mui"];
const CODE_EXT: &[&str] = &["sln", "csproj", "vcxproj", "xcodeproj", "uproject", "uplugin", "uasset", "umap", "unity"];
const CODE: &[&str] = &[".git", ".svn", ".hg", ".idea", "package.json", "manifest.json", "cargo.toml", "go.mod", "pom.xml", "build.gradle", "build.gradle.kts", "cmakelists.txt", "makefile", "pyproject.toml", "setup.py", "composer.json", "gemfile", "pubspec.yaml", "project.godot", "projectsettings", "androidmanifest.xml"];
/// What usually sits next to a program that doesn't need installing
const NEAR_EXT: &[&str] = &["ini", "cfg", "config", "conf", "dat", "bin", "lang", "pdb", "manifest", "xml", "json", "db"];
const NEAR: &[&str] = &["data", "assets", "resources", "res", "lib", "bin", "plugins", "lang", "languages", "help", "skins", "themes", "sounds", "_internal"];

/// Whether a folder with this name is never read, wherever it is. Expects lowercase.
pub fn closed(name: &str) -> Option<Why> {
    if PARTS.contains(&name) {
        return Some("parts");
    }
    (SYSTEM.contains(&name) || PACKED.contains(&scan::ext(name).as_str()) || coded(name)).then_some("app")
}

/// Whether the name is an ID that a program made up, like 0b2e0856-c687-48c9-b076-a5bd24cfd5ca
fn coded(name: &str) -> bool {
    name.len() == 36 && name.bytes().enumerate().all(|(i, c)| if [8, 13, 18, 23].contains(&i) { c == b'-' } else { c.is_ascii_hexdigit() })
}

pub fn mixed(name: &str) -> bool {
    MIXED.contains(&name) || MIXED_HEAD.iter().any(|h| name.starts_with(h))
}

/// Whether what's directly inside a folder shows that a program or project owns it. Expects lowercase names.
pub fn owner<'a>(dir: &Path, list: impl Iterator<Item = &'a str> + Clone) -> Option<Why> {
    let name = dir.file_name().map(|n| scan::joined(&n.to_string_lossy()).to_lowercase()).unwrap_or_default();
    // A drive, one of the user's own folders, or a notes vault kept in Git
    if dir.parent().is_none() || OWN.contains(&name.as_str()) || list.clone().any(|n| n == ".obsidian") {
        return None;
    }
    let (mut exe, mut near, mut page, mut style) = (false, false, false, false);
    let (mut kept, mut sound, mut factory, mut user) = (0, 0, false, false);
    for n in list {
        let e = scan::ext(n);
        let e = e.as_str();
        if CODE.contains(&n) || CODE_EXT.contains(&e) {
            return Some("code");
        }
        if APP_EXT.contains(&e) || e == "exe" && n.starts_with("unins") {
            return Some("app");
        }
        exe |= e == "exe" && !["setup", "install", "설치"].iter().any(|w| n.contains(w));
        near |= NEAR_EXT.contains(&e) || NEAR.contains(&n);
        page |= n == "index.html" || n == "index.htm";
        style |= ["css", "js"].contains(&e) || ["css", "js"].contains(&n);
        kept += KEPT.contains(&n) as u32;
        sound += SOUND_EXT.contains(&e) as u32;
        factory |= n == "factory";
        user |= n == "user";
    }
    // Presets come as a 'Factory' folder next to a 'User' folder
    if exe && near || kept > 1 || sound > 2 || factory && user {
        return Some("app");
    }
    (page && style).then_some("code")
}

/// Browsers save a web page as 'name.html' plus a folder called 'name_files'. Expects lowercase names.
pub fn saved_page<'a>(dir: &str, mut beside: impl Iterator<Item = &'a str>) -> bool {
    let Some(stem) = ["_files", ".files", "_파일"].iter().find_map(|t| dir.strip_suffix(t)) else { return false };
    beside.any(|n| [".html", ".htm"].iter().any(|t| n.strip_suffix(t) == Some(stem)))
}

/// Whether this file came with a program, going by its name: read-me files, licenses and web icons
pub fn supplied(name: &str) -> bool {
    let low = scan::joined(name).to_lowercase();
    let stem = low.rsplit_once('.').map(|s| s.0).unwrap_or(&low);
    let head = ["readme", "read me", "read_me", "license", "licence", "changelog", "third-party", "thirdparty", "third party", "third_party", "favicon", "apple-touch-icon", "android-chrome-"];
    let text = ["txt", "md", "markdown", "pdf", "rtf", "png", "jpg", "webp"].contains(&scan::ext(&low).as_str());
    text && (head.iter().any(|h| stem.starts_with(h)) || ["copying", "eula", "notice", "authors", "contributing", "code_of_conduct", "release notes", "release_notes", "requirements", "robots", "cmakelists"].contains(&stem))
}

/// Longest side of a picture that's only ever an icon
pub const ICON: i64 = 128;

/// Folders of screenshots stay readable even inside a program's folder
pub fn captured(path: &str, kind: &str) -> bool {
    kind == "shot" || kind == "video" && scan::recorded(path)
}

fn names(dir: &Path) -> Vec<String> {
    fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| Some(e.file_name().to_str()?.to_lowercase())).collect()
}

/// Whether a folder the user picked by hand belongs to the system or a program
pub fn taken(root: &Path) -> bool {
    let up: Vec<String> = root.ancestors().filter_map(|p| Some(scan::joined(p.file_name()?.to_str()?).to_lowercase())).collect();
    // Cloud folders on a Mac, Steam's screenshots and other captures live inside system folders. So do temporary folders, which the tests use.
    if up.iter().any(|n| ["mobile documents", "cloudstorage", "userdata", "temp", "screenshots", "captures"].contains(&n.as_str())) {
        return false;
    }
    // On an iPhone, every folder inside the user can pick sits deep in the system. Programs aren't among them.
    if cfg!(target_os = "ios") {
        return false;
    }
    if up.iter().any(|n| SYSTEM.contains(&n.as_str())) || cfg!(target_os = "macos") && ["/System", "/usr", "/bin", "/opt", "/private/var/db"].iter().any(|p| root.starts_with(p)) {
        return true;
    }
    let l = names(root);
    owner(root, l.iter().map(String::as_str)) == Some("app")
}

/// Remembers what it found out about each folder while a batch of files is checked
#[derive(Default)]
pub struct Guard(HashMap<PathBuf, bool>);

impl Guard {
    /// Checks a file right before it's deleted or moved. `root` is the folder the user chose, so it isn't checked itself.
    pub fn owned(&mut self, path: &Path, root: &Path) -> bool {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else { return true };
        if supplied(name) {
            return true;
        }
        let shot = path.to_str().is_some_and(|p| scan::kind(p).is_some_and(|k| captured(p, k)));
        path.ancestors().skip(1).take_while(|d| *d != root && d.starts_with(root)).any(|d| self.holds(d, shot))
    }

    fn holds(&mut self, dir: &Path, shot: bool) -> bool {
        let low = dir.file_name().map(|n| scan::joined(&n.to_string_lossy()).to_lowercase()).unwrap_or_default();
        if closed(&low).is_some() || mixed(&low) && !shot {
            return true;
        }
        if let Some(k) = self.0.get(dir) {
            return *k;
        }
        let (own, up) = (names(dir), if low.ends_with("files") || low.ends_with("파일") { dir.parent().map(names).unwrap_or_default() } else { Vec::new() });
        let k = owner(dir, own.iter().map(String::as_str)).is_some() || saved_page(&low, up.iter().map(String::as_str));
        self.0.insert(dir.into(), k);
        k
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(dir: &str, l: &[&str]) -> Option<Why> {
        owner(Path::new(dir), l.iter().copied())
    }

    #[test]
    fn programs_and_projects() {
        assert_eq!(of("/d/Blender", &["blender.exe", "python311.dll", "readme.html"]), Some("app"));
        assert_eq!(of("/d/Small tool", &["tool.exe", "tool.ini", "back.png"]), Some("app"));
        assert_eq!(of("/d/Old game", &["game.exe", "data"]), Some("app"));
        assert_eq!(of("/d/Tool", &["unins000.exe", "logo.png"]), Some("app"));
        assert_eq!(of("/d/site", &["index.html", "css", "hero.jpg"]), Some("code"));
        assert_eq!(of("/d/web", &["package.json", "logo.png"]), Some("code"));
        assert_eq!(of("/d/Game project", &["assets", "projectsettings"]), Some("code"));
        assert_eq!(of("/home/Documents/Twinmotion2025.2", &["cache", "config", "library", "templatescloudlibrary"]), Some("app"));
        assert_eq!(of("/home/Documents/Synth/Presets", &["arp banks", "skins", "presets", "samples"]), Some("app"));
        assert_eq!(of("/home/Documents/Synth/Samples", &["factory", "user"]), Some("app"));
        assert_eq!(of("/d/Strings", &["a.sfz", "b.sfz", "c.sfz", "a1.flac"]), Some("app"));
        // Folders people keep their own files in
        assert_eq!(of("/d/Studio", &["presets", "renders", "final.jpg"]), None);
        assert_eq!(of("/d/Song", &["lead.fxp", "take 1.wav", "take 2.wav"]), None);
        assert_eq!(of("/d/Site visit", &["factory", "bridge", "img_1.jpg"]), None);
        assert_eq!(of("/d/Trip", &["img_1.jpg", "notes.txt"]), None);
        assert_eq!(of("/d/Installers", &["zoom-setup.exe", "vscodeusersetup-x64.exe", "photo.jpg"]), None);
        assert_eq!(of("/home/Downloads", &["tool.dll", "tool.exe", "tool.ini", "a.jpg"]), None);
        assert_eq!(of("/home/Vault", &[".git", ".obsidian", "today.md"]), None);
        assert_eq!(of("/d/Homework", &["report.docx", "main.py", "result.png"]), None);
    }

    #[test]
    fn names_alone() {
        assert!(closed("program files").is_some() && closed("textures").is_some() && closed("node_modules").is_some() && closed("rhino.app").is_some());
        assert!(closed("skins").is_some() && closed("0b2e0856-c687-48c9-b076-a5bd24cfd5ca").is_some());
        assert!(closed("summer").is_none() && closed("assets").is_none() && closed("factory").is_none() && closed("0b2e0856-c687-48c9-b076-photos-2025a").is_none());
        assert!(mixed("twinmotion2025.2") && mixed("xfer") && !mixed("my renders"));
        assert!(saved_page("article_files", ["article.html"].into_iter()));
        assert!(!saved_page("scanned_files", ["other.html"].into_iter()));
        for n in ["README.md", "LICENSE.txt", "Third-Party Notices.txt", "favicon-32x32.png", "EULA.rtf", "requirements.txt"] {
            assert!(supplied(n), "{n}");
        }
        for n in ["reading list.txt", "notes.txt", "Groceries.md", "contract.pdf", "readme.jpg.mov", "IMG_1.jpg"] {
            assert!(!supplied(n), "{n}");
        }
    }
}
