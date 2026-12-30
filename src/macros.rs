use serde::{Deserialize, Serialize};
use std::{sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc}, thread, time::Duration};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MacroConfig {
    pub sequence: String,
    pub interval_ms: u64,
    pub repeats: u32,
}
impl Default for MacroConfig {
    fn default() -> Self {
        Self { sequence: "SPACE".into(), interval_ms: 250, repeats: 10 }
    }
}
fn key(name: &str) -> Option<u16> {
    let name = name.to_ascii_uppercase();
    if name.len() == 1 {
        let c = name.as_bytes()[0];
        if c.is_ascii_alphanumeric() { return Some(c as u16); }
    }
    match name.as_str() {
        "SPACE" => Some(0x20), "ENTER" => Some(0x0D), "TAB" => Some(0x09),
        "ESC" => Some(0x1B), "UP" => Some(0x26), "DOWN" => Some(0x28),
        "LEFT" => Some(0x25), "RIGHT" => Some(0x27),
        "SHIFT" => Some(0x10), "CTRL" => Some(0x11), "BACKSPACE" => Some(0x08),
        _ => name.strip_prefix('F').and_then(|s| s.parse::<u16>().ok())
            .filter(|n| (1..=12).contains(n) && *n != 8).map(|n| 0x6F+n),
    }
}
pub fn parse(config: &MacroConfig) -> Result<Vec<u16>, String> {
    if !(50..=10000).contains(&config.interval_ms) || !(1..=100).contains(&config.repeats) {
        return Err("Use 50–10000 ms and 1–100 repeats.".into());
    }
    let keys: Vec<_> = config.sequence.split_whitespace().collect();
    if keys.is_empty() || keys.len() > 32 { return Err("Enter 1–32 keys.".into()); }
    keys.into_iter().map(|k| key(k).ok_or_else(|| format!("Unknown key: {k}. F8 is reserved for Stop."))).collect()
}

#[cfg(windows)]
mod platform {
    use windows_sys::Win32::UI::{
        Input::KeyboardAndMouse::*,
        WindowsAndMessaging::{GetForegroundWindow, GetWindowTextW},
    };
    pub fn stopped() -> bool { unsafe { GetAsyncKeyState(0x77) < 0 } }
    pub fn roblox_focused() -> bool {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.is_null() { return false; }
            let mut title = [0u16; 256];
            let n = GetWindowTextW(hwnd, title.as_mut_ptr(), title.len() as i32);
            n > 0 && String::from_utf16_lossy(&title[..n as usize]).eq_ignore_ascii_case("Roblox")
        }
    }
    fn input(vk: u16, flags: u32) -> INPUT {
        INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 {
            ki: KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 }
        } }
    }
    pub fn press(vk: u16) -> bool {
        unsafe {
            let down = input(vk, 0);
            let up = input(vk, KEYEVENTF_KEYUP);
            if SendInput(1, &down, std::mem::size_of::<INPUT>() as i32) != 1 { return false; }
            std::thread::sleep(std::time::Duration::from_millis(30));
            SendInput(1, &up, std::mem::size_of::<INPUT>() as i32) == 1
        }
    }
}
#[cfg(not(windows))]
mod platform {
    pub fn stopped() -> bool { false }
    pub fn roblox_focused() -> bool { false }
    pub fn press(_: u16) -> bool { false }
}

pub struct Runner {
    running: Arc<AtomicBool>,
    cancel: Arc<AtomicBool>,
    tx: mpsc::Sender<String>,
    pub events: mpsc::Receiver<String>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Runner {
    pub fn new() -> Self {
        let (tx, events) = mpsc::channel();
        Self { running: Arc::new(AtomicBool::new(false)), cancel: Arc::new(AtomicBool::new(false)), tx, events, worker: None }
    }
    pub fn running(&self) -> bool { self.running.load(Ordering::SeqCst) }
    pub fn stop(&self) { self.cancel.store(true, Ordering::SeqCst); }
    pub fn start(&mut self, config: &MacroConfig, ctx: eframe::egui::Context) -> Result<(), String> {
        let keys = parse(config)?;
        if self.running.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
            return Err("A macro is already running.".into());
        }
        if let Some(worker) = self.worker.take() { let _ = worker.join(); }
        self.cancel.store(false, Ordering::SeqCst);
        let cancel = self.cancel.clone();
        let running = self.running.clone();
        let tx = self.tx.clone();
        let interval = config.interval_ms;
        let repeats = config.repeats;
        self.worker = Some(thread::spawn(move || {
            let wait = |ms: u64| {
                for _ in 0..ms.div_ceil(20) {
                    if cancel.load(Ordering::SeqCst) || platform::stopped() { return false; }
                    thread::sleep(Duration::from_millis(20));
                }
                true
            };
            let result = (|| {
                if !wait(5000) { return "Macro stopped."; }
                for _ in 0..repeats {
                    for &vk in &keys {
                        if cancel.load(Ordering::SeqCst) || platform::stopped() { return "Macro stopped."; }
                        if !platform::roblox_focused() { return "Stopped because Roblox is not focused."; }
                        if !platform::press(vk) { return "Windows could not send the key."; }
                        if !wait(interval.saturating_sub(30)) { return "Macro stopped."; }
                    }
                }
                "Macro completed."
            })();
            running.store(false, Ordering::SeqCst);
            let _ = tx.send(result.into());
            ctx.request_repaint();
        }));
        Ok(())
    }
}
impl Drop for Runner {
    fn drop(&mut self) {
        self.stop();
        if let Some(worker) = self.worker.take() { let _ = worker.join(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_keys_and_limits() {
        let mut c = MacroConfig { sequence: "W SPACE LEFT F4".into(), ..Default::default() };
        assert_eq!(parse(&c).unwrap(), vec![0x57,0x20,0x25,0x73]);
        c.sequence = "F8".into();
        assert!(parse(&c).is_err());
        c.sequence = "SPACE".into(); c.repeats = 0;
        assert!(parse(&c).is_err());
    }
}
