use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}};

#[derive(Clone, Serialize, Deserialize)]
pub struct Place {
    pub id: u64,
    pub name: String,
    pub last_opened: u64,
    #[serde(default)]
    pub pinned: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub theme: usize,
    pub low_power: bool,
    pub animate_background: bool,
    pub minimize_on_launch: bool,
    pub player_path: String,
    pub studio_path: String,
    pub places: Vec<Place>,
    pub graphics: crate::profiles::Graphics,
    pub preset: Option<crate::profiles::Preset>,
    pub mod_folders: Vec<String>,
    pub discover_history: bool,
    pub apply_graphics_on_launch: bool,
    pub game_close_apps: Vec<String>,
    pub change_roots: Vec<String>,
    pub macro_config: crate::macros::MacroConfig,
    pub sky_selection: usize,
    pub sky_folder: String,
}
impl Default for Preferences {
    fn default() -> Self {
        Self { theme: 0, low_power: false, animate_background: true, minimize_on_launch: true,
            player_path: String::new(), studio_path: String::new(), places: Vec::new(),
            graphics: Default::default(), preset: None, mod_folders: Vec::new(), discover_history: true,
            apply_graphics_on_launch: false, game_close_apps: Vec::new(),
            change_roots: Vec::new(), macro_config: Default::default(),
            sky_selection: 0, sky_folder: String::new() }
    }
}
pub fn file() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir());
    base.join("RustTrapIndependentLab").join("preferences.json")
}
pub fn load() -> Preferences {
    let mut prefs: Preferences = fs::read(file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    if let Some(value) = prefs.graphics.options.remove("DFFlagTextureQualityOverrideEnabled") {
        if value.as_bool() == Some(true) {
            prefs.graphics.options.entry("DFIntTextureQualityOverride".into()).or_insert(serde_json::json!(1));
        }
    }
    prefs
}
pub fn save(p: &Preferences) -> Result<(), String> {
    let path = file();
    if let Some(parent) = path.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
    let bytes = serde_json::to_vec_pretty(p).map_err(|e| e.to_string())?;
    fs::write(path, bytes).map_err(|e| e.to_string())
}
pub fn place_id(input: &str) -> Option<u64> {
    let input = input.trim();
    let valid = |s: &str| s.parse::<u64>().ok().filter(|n| *n > 0);
    if let Some(id) = valid(input) { return Some(id); }
    let url = url::Url::parse(input).ok()?;
    if url.scheme() != "https" || !matches!(url.host_str(), Some("roblox.com" | "www.roblox.com")) {
        return None;
    }
    let mut parts = url.path_segments()?;
    if parts.next()? != "games" { return None; }
    valid(parts.next()?)
}
pub fn find_client(studio: bool, configured: &str) -> Option<PathBuf> {
    let name = if studio { "RobloxStudioBeta.exe" } else { "RobloxPlayerBeta.exe" };
    let custom = Path::new(configured.trim());
    if custom.is_file() && custom.file_name().is_some_and(|n| n.eq_ignore_ascii_case(name)) {
        return Some(custom.to_owned());
    }
    let root = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Roblox").join("Versions");
    let mut candidates: Vec<_> = fs::read_dir(root).ok()?.filter_map(Result::ok)
        .map(|e| e.path().join(name)).filter(|p| p.is_file()).collect();
    candidates.sort_by_key(|p| fs::metadata(p).and_then(|m| m.modified()).ok());
    candidates.pop()
}
pub fn launch(studio: bool, configured: &str) -> Result<std::process::Child, String> {
    let exe = find_client(studio, configured).ok_or("Roblox client was not found. Install it or set its path in Settings.")?;
    let mut command = std::process::Command::new(&exe);
    if let Some(dir) = exe.parent() { command.current_dir(dir); }
    if !studio { command.arg("--app"); }
    command.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null()).spawn().map_err(|e| e.to_string())
}
pub fn player_root(configured: &str) -> Result<PathBuf, String> {
    find_client(false, configured).and_then(|p| p.parent().map(Path::to_owned))
        .ok_or_else(|| "Roblox Player was not found. Set its path in Settings.".into())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_only_place_ids_and_roblox_links() {
        assert_eq!(place_id("123"), Some(123));
        assert_eq!(place_id("https://www.roblox.com/games/456/Example"), Some(456));
        assert_eq!(place_id("https://example.com/games/456"), None);
        assert_eq!(place_id("0"), None);
    }
}
