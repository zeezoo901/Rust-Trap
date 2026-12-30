//! Recover recently opened place IDs from local Roblox Player logs.
use std::{fs, io::{Read, Seek, SeekFrom}, time::UNIX_EPOCH};
use crate::store::{Place, Preferences};

fn ids(text: &str) -> Vec<u64> {
    let lower = text.to_ascii_lowercase();
    let mut out = Vec::new();
    for (index, _) in lower.match_indices("placeid") {
        let tail = &lower[index + 7..];
        let tail = tail.trim_start_matches([' ', '\t', '"', '\'']);
        let Some(tail) = tail.strip_prefix(['=', ':']) else { continue; };
        let tail = tail.trim_start_matches([' ', '\t', '"', '\'']);
        let n: String = tail.chars().take_while(char::is_ascii_digit).take(20).collect();
        if let Ok(id) = n.parse::<u64>() && id > 0 { out.push(id); }
    }
    out
}
pub fn sync(prefs: &mut Preferences) -> usize {
    let Some(base) = std::env::var_os("LOCALAPPDATA") else { return 0; };
    let dir = std::path::PathBuf::from(base).join("Roblox").join("logs");
    let Ok(entries) = fs::read_dir(dir) else { return 0; };
    let mut logs: Vec<_> = entries.filter_map(Result::ok).filter_map(|e| {
        let name = e.file_name().to_string_lossy().to_ascii_lowercase();
        if !name.contains("player") || !(name.ends_with(".log") || name.ends_with(".txt")) { return None; }
        let meta = e.metadata().ok()?;
        let time = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs();
        Some((time, e.path(), meta.len()))
    }).collect();
    logs.sort_by_key(|x| std::cmp::Reverse(x.0));
    let mut found = Vec::new();
    for (time, path, len) in logs.into_iter().take(20) {
        let Ok(mut file) = fs::File::open(path) else { continue; };
        if file.seek(SeekFrom::Start(len.saturating_sub(2_000_000))).is_err() { continue; }
        let mut bytes = Vec::new();
        if file.take(2_000_000).read_to_end(&mut bytes).is_err() { continue; }
        for id in ids(&String::from_utf8_lossy(&bytes)).into_iter().rev() {
            if !found.iter().any(|(_, existing)| *existing == id) { found.push((time, id)); }
            if found.len() >= 10 { break; }
        }
        if found.len() >= 10 { break; }
    }
    let mut added = 0;
    for (time, id) in found {
        if let Some(p) = prefs.places.iter_mut().find(|p| p.id == id) {
            p.last_opened = p.last_opened.max(time);
        } else {
            prefs.places.push(Place { id, name: format!("Place {id}"), last_opened: time, pinned: false });
            added += 1;
        }
    }
    added
}
#[cfg(test)]
mod tests {
    #[test]
    fn parses_ids_without_retaining_log_text() {
        assert_eq!(super::ids(r#"placeId=123 "placeId": 456 placeId=oops"#), vec![123, 456]);
    }
}
