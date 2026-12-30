//! Reversible, explicit changes to an installed Roblox Player.
use serde::{Deserialize, Serialize};
use std::{fs, path::{Component, Path, PathBuf}};

#[derive(Serialize, Deserialize)]
struct Entry { relative: PathBuf, backup: Option<String>, applied_hash: u64 }
#[derive(Serialize, Deserialize, Default)]
struct Journal { entries: Vec<Entry> }

fn digest(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100000001b3))
}
fn journal_dir(root: &Path) -> PathBuf {
    let hash = digest(root.to_string_lossy().to_lowercase().as_bytes());
    #[cfg(test)]
    let base = std::env::temp_dir().join("rust-trap-test-journals");
    #[cfg(not(test))]
    let base = crate::store::file().parent().unwrap().join("changes");
    base.join(format!("{hash:016x}"))
}
#[cfg(test)]
pub(crate) fn remove_test_journal(root:&Path) { let _ = fs::remove_dir_all(journal_dir(root)); }
fn load(dir: &Path) -> Result<Journal, String> {
    let path = dir.join("journal.json");
    if !path.exists() { return Ok(Journal::default()); }
    serde_json::from_slice(&fs::read(path).map_err(err)?).map_err(err)
}
fn err(e: impl std::fmt::Display) -> String { e.to_string() }
fn save(dir: &Path, journal: &Journal) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(err)?;
    fs::write(dir.join("journal.json"), serde_json::to_vec_pretty(journal).map_err(err)?).map_err(err)
}
fn checked_path(root: &Path, relative: &Path) -> Result<PathBuf, String> {
    if relative.as_os_str().is_empty() || relative.components().any(|c| !matches!(c, Component::Normal(_))) {
        return Err("Invalid relative path".into());
    }
    let root = root.canonicalize().map_err(err)?;
    let mut current = root.clone();
    for part in relative.components() {
        current.push(part);
        if current.exists() {
            let resolved = current.canonicalize().map_err(err)?;
            if !resolved.starts_with(&root) { return Err("A path points outside the client folder".into()); }
        }
    }
    Ok(current)
}
/// Read the original content, even when a previous profile is active.
pub fn original(root: &Path, relative: &Path) -> Result<Option<Vec<u8>>, String> {
    let path = checked_path(root, relative)?;
    let dir = journal_dir(root);
    let journal = load(&dir)?;
    if let Some(entry) = journal.entries.iter().find(|e| e.relative == relative) {
        return entry.backup.as_ref().map(|name| fs::read(dir.join(name)).map_err(err)).transpose();
    }
    if path.is_file() { Ok(Some(fs::read(path).map_err(err)?)) } else { Ok(None) }
}

/// Preserve each original once. Refuse to overwrite files changed since our last apply.
pub fn apply(root: &Path, files: Vec<(PathBuf, Vec<u8>)>) -> Result<usize, String> {
    let dir = journal_dir(root);
    let mut journal = load(&dir)?;
    for (rel, _) in &files {
        let path = checked_path(root, rel)?;
        if let Some(entry) = journal.entries.iter().find(|e| e.relative == *rel) {
            if fs::read(&path).ok().map(|b| digest(&b)) != Some(entry.applied_hash) {
                return Err(format!("Changed outside Rust Trap: {}", rel.display()));
            }
        }
    }
    fs::create_dir_all(&dir).map_err(err)?;
    let mut count = 0;
    for (rel, data) in files {
        let path = checked_path(root, &rel)?;
        let hash = digest(&data);
        if let Some(entry) = journal.entries.iter_mut().find(|e| e.relative == rel) {
            entry.applied_hash = hash;
        } else {
            let backup = if path.is_file() {
                let name = format!("original-{}.bin", journal.entries.len());
                fs::copy(&path, dir.join(&name)).map_err(err)?;
                Some(name)
            } else { None };
            journal.entries.push(Entry { relative: rel.clone(), backup, applied_hash: hash });
        }
        // Record the original before writing to the client.
        save(&dir, &journal)?;
        if let Some(parent) = path.parent() { fs::create_dir_all(parent).map_err(err)?; }
        fs::write(path, data).map_err(err)?;
        count += 1;
    }
    Ok(count)
}

pub fn restore(root: &Path) -> Result<usize, String> {
    let dir = journal_dir(root);
    let mut journal = load(&dir)?;
    let mut remaining = Vec::new();
    let mut count = 0;
    for entry in journal.entries.drain(..) {
        let path = checked_path(root, &entry.relative)?;
        if fs::read(&path).ok().map(|b| digest(&b)) != Some(entry.applied_hash) {
            remaining.push(entry); continue;
        }
        let result = match &entry.backup {
            Some(name) => fs::copy(dir.join(name), &path).map(|_| ()),
            None => fs::remove_file(&path),
        };
        if result.is_ok() { count += 1; } else { remaining.push(entry); }
    }
    journal.entries = remaining;
    let skipped = journal.entries.len();
    save(&dir, &journal)?;
    if skipped > 0 { return Err(format!("Restored {count}; {skipped} changed or unavailable files were left untouched.")); }
    Ok(count)
}

pub fn apply_mod(root: &Path, folder: &Path) -> Result<usize, String> {
    fn walk(base: &Path, dir: &Path, files: &mut Vec<(PathBuf, Vec<u8>)>, total: &mut u64, depth: usize) -> Result<(), String> {
        if depth > 16 { return Err("Mod folder is too deeply nested".into()); }
        for item in fs::read_dir(dir).map_err(err)? {
            let item = item.map_err(err)?;
            let kind = item.file_type().map_err(err)?;
            if kind.is_symlink() { continue; }
            let path = item.path();
            if kind.is_dir() { walk(base, &path, files, total, depth + 1)?; continue; }
            if !kind.is_file() { continue; }
            let rel = path.strip_prefix(base).map_err(err)?;
            let first = rel.components().next().and_then(|c| c.as_os_str().to_str()).unwrap_or("");
            let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
            if !matches!(first, "content" | "PlatformContent" | "ExtraContent")
                || !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "dds" | "tga" | "webp" | "ogg" | "mp3" | "wav" | "ttf" | "otf" | "mesh") { continue; }
            let len = item.metadata().map_err(err)?.len();
            *total += len;
            if len > 32_000_000 || *total > 256_000_000 || files.len() >= 5000 {
                return Err("Mod exceeds the file size or count limit".into());
            }
            files.push((rel.to_owned(), fs::read(path).map_err(err)?));
        }
        Ok(())
    }
    let mut files = Vec::new();
    walk(folder, folder, &mut files, &mut 0, 0)?;
    if files.is_empty() { return Err("No supported content files found in the mod folder".into()); }
    apply(root, files)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn applies_and_restores_without_overwriting_external_edits() {
        let root = std::env::temp_dir().join(format!("rust-trap-test-client-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let relative = PathBuf::from("content").join("test.png");
        fs::create_dir_all(root.join("content")).unwrap();
        fs::write(root.join(&relative), b"original").unwrap();
        apply(&root, vec![(relative.clone(), b"modified".to_vec())]).unwrap();
        assert_eq!(restore(&root).unwrap(), 1);
        assert_eq!(fs::read(root.join(&relative)).unwrap(), b"original");
        apply(&root, vec![(relative.clone(), b"modified".to_vec())]).unwrap();
        fs::write(root.join(&relative), b"external").unwrap();
        assert!(restore(&root).is_err());
        assert_eq!(fs::read(root.join(&relative)).unwrap(), b"external");
        assert!(checked_path(&root, Path::new("../outside")).is_err());
        fs::remove_dir_all(journal_dir(&root)).unwrap();
        fs::remove_dir_all(root).unwrap();
    }
}
