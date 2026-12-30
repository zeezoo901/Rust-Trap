//! Optional, graceful closing of apps explicitly selected for a play session.
use std::path::Path;

fn same_path(a:&str,b:&str) -> bool { a.eq_ignore_ascii_case(b) }
fn permitted(path:&str) -> bool {
    let p=Path::new(path);
    let name=p.file_name().and_then(|s|s.to_str()).unwrap_or("").to_ascii_lowercase();
    let system=std::env::var("SystemRoot").unwrap_or_else(|_|"C:\\Windows".into());
    !name.is_empty() && !path.to_ascii_lowercase().starts_with(&format!("{}\\",system.to_ascii_lowercase()))
        && !["rust-trap.exe","robloxplayerbeta.exe","robloxstudiobeta.exe"].contains(&name.as_str())
}
pub fn selected(list:&[String],path:&str) -> bool { list.iter().any(|s|same_path(s,path)) }

#[cfg(windows)]
mod windows {
    use super::*;
    use windows_sys::Win32::{
        Foundation::{CloseHandle, HWND, LPARAM, BOOL},
        System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION},
        UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, IsWindowVisible, GetWindow,
            GW_OWNER, GetWindowTextLengthW, PostMessageW, WM_CLOSE},
    };
    unsafe fn executable(hwnd:HWND) -> Option<String> {
        let mut pid=0;
        unsafe { GetWindowThreadProcessId(hwnd,&mut pid); }
        if pid==0 || pid==std::process::id() { return None; }
        let handle=unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,0,pid) };
        if handle.is_null() { return None; }
        let mut buf=vec![0u16;32768];
        let mut size=buf.len() as u32;
        let ok=unsafe { QueryFullProcessImageNameW(handle,0,buf.as_mut_ptr(),&mut size) };
        unsafe { CloseHandle(handle); }
        if ok==0 { return None; }
        let path=String::from_utf16_lossy(&buf[..size as usize]);
        permitted(&path).then_some(path)
    }
    unsafe extern "system" fn collect(hwnd:HWND, data:LPARAM) -> BOOL {
        if unsafe { IsWindowVisible(hwnd) }==0 || !unsafe { GetWindow(hwnd,GW_OWNER) }.is_null()
            || unsafe { GetWindowTextLengthW(hwnd) }==0 { return 1; }
        if let Some(path)=unsafe { executable(hwnd) } {
            let list=unsafe { &mut *(data as *mut Vec<(String,HWND)>) };
            list.push((path,hwnd));
        }
        1
    }
    fn windows() -> Vec<(String,HWND)> {
        let mut list=Vec::<(String,HWND)>::new();
        unsafe { EnumWindows(Some(collect), &mut list as *mut _ as LPARAM); }
        list
    }
    pub fn apps() -> Vec<String> {
        let mut result=Vec::new();
        for (path,_) in windows() {
            if !selected(&result,&path) { result.push(path); }
        }
        result.sort_by_key(|p|p.to_ascii_lowercase());
        result
    }
    pub fn close(list:&[String]) -> usize {
        if list.is_empty() { return 0; }
        windows().into_iter().filter(|(path,hwnd)|
            selected(list,path) && unsafe { PostMessageW(*hwnd,WM_CLOSE,0,0) }!=0).count()
    }
}
#[cfg(windows)]
pub use windows::{apps,close};
#[cfg(not(windows))]
pub fn apps() -> Vec<String> { Vec::new() }
#[cfg(not(windows))]
pub fn close(_: &[String]) -> usize { 0 }
