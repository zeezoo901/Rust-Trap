//! Edit the same local frame-rate preference used by Roblox's settings.
use std::{fs, path::PathBuf};

pub const UNLIMITED: u16 = 9999;
pub const CAPS: [u16; 8] = [30, 60, 144, 160, 165, 180, 200, 240];
const OPEN: &str = "<int name=\"FramerateCap\">";
const CLOSE: &str = "</int>";

fn path() -> Result<PathBuf, String> {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
        .map(|p| p.join("Roblox").join("GlobalBasicSettings_13.xml"))
        .ok_or_else(|| "Local application data was not found.".into())
}
fn backup() -> PathBuf {
    crate::store::file().with_file_name("previous-frame-cap.txt")
}
fn locate(xml: &str) -> Result<(usize, usize, u16), String> {
    let start = xml.find(OPEN).ok_or("Frame-rate setting not found. Open Roblox once first.")? + OPEN.len();
    if xml[start..].contains(OPEN) { return Err("Multiple frame-rate settings found.".into()); }
    let end = start + xml[start..].find(CLOSE).ok_or("Invalid frame-rate setting.")?;
    let value = xml[start..end].parse::<u16>().map_err(|_| "Invalid frame-rate value.")?;
    Ok((start, end, value))
}
fn replace(xml: &str, cap: u16) -> Result<(String, u16), String> {
    let (start, end, previous) = locate(xml)?;
    let mut result = xml.to_owned();
    result.replace_range(start..end, &cap.to_string());
    Ok((result, previous))
}
#[cfg(windows)]
pub fn client_open() -> bool {
    // The player must be closed or it may overwrite its preferences on exit.
    unsafe {
        let title: Vec<u16> = "Roblox".encode_utf16().chain(Some(0)).collect();
        !windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW(std::ptr::null(), title.as_ptr()).is_null()
    }
}
#[cfg(not(windows))]
pub fn client_open() -> bool { false }

pub fn current() -> Option<u16> {
    let xml = fs::read_to_string(path().ok()?).ok()?;
    locate(&xml).ok().map(|(_, _, cap)| cap)
}
pub fn apply(cap: u16, restoring: bool) -> Result<usize, String> {
    if !restoring && !CAPS.contains(&cap) && cap != UNLIMITED { return Err("Unsupported frame-rate cap.".into()); }
    if client_open() { return Err("Close Roblox before changing its frame-rate setting.".into()); }
    let file = path()?;
    let xml = fs::read_to_string(&file).map_err(|e| format!("Could not read Roblox settings: {e}"))?;
    let cap = if restoring {
        fs::read_to_string(backup()).map_err(|_| "No saved previous frame cap.")?
            .trim().parse::<u16>().map_err(|_| "Invalid saved frame cap.")?
    } else { cap };
    let (updated, previous) = replace(&xml, cap)?;
    if !restoring {
        let backup = backup();
        if !backup.exists() {
            if let Some(parent) = backup.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
            fs::write(backup, previous.to_string()).map_err(|e| e.to_string())?;
        }
    }
    fs::write(file, updated).map_err(|e| format!("Could not write Roblox settings: {e}"))?;
    if restoring { let _ = fs::remove_file(backup()); }
    Ok(1)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replaces_only_the_cap() {
        let xml = "<int name=\"FramerateCap\">60</int><int name=\"Other\">7</int>";
        let (updated, old) = replace(xml, 240).unwrap();
        assert_eq!(old, 60);
        assert!(updated.contains(">240</int>"));
        assert!(updated.ends_with("<int name=\"Other\">7</int>"));
        assert!(replace("missing", 240).is_err());
    }
}
