//! Windows-only notification area integration for this application.
#[cfg(windows)]
mod win {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::{cell::Cell, mem::{size_of, zeroed}, ptr::{null, null_mut},
        sync::mpsc::{self, Receiver, Sender}, thread::{self, JoinHandle}, time::Duration};
    use windows_sys::Win32::{
        Foundation::*, System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
        UI::{Shell::*, WindowsAndMessaging::*},
    };

    const CLASS: &str = "RustTrapIndependentLabTray";
    const MUTEX: &str = "Local\\RustTrapIndependentLabInstance";
    const CALLBACK: u32 = WM_APP + 41;
    const SHOW: u32 = WM_APP + 42;
    thread_local! {
        static MAIN: Cell<isize> = const { Cell::new(0) };
        static EVENTS: std::cell::RefCell<Option<Sender<bool>>> = const { std::cell::RefCell::new(None) };
    }
    fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }
    pub fn window_handle(cc: &eframe::CreationContext<'_>) -> isize {
        cc.window_handle().ok().and_then(|h| match h.as_raw() {
            RawWindowHandle::Win32(w) => Some(w.hwnd.get()), _ => None,
        }).unwrap_or(0)
    }
    pub fn show_window(main: isize) {
        if main != 0 {
            unsafe { ShowWindowAsync(main as HWND, SW_RESTORE); }
        }
    }
    pub fn center_window(main:isize) {
        use windows_sys::Win32::Graphics::Gdi::{
            MonitorFromWindow, GetMonitorInfoW, MONITORINFO, MONITOR_DEFAULTTONEAREST,
        };
        if main==0 { return; }
        unsafe {
            let hwnd=main as HWND;
            let monitor=MonitorFromWindow(hwnd,MONITOR_DEFAULTTONEAREST);
            if monitor.is_null() { return; }
            let mut info:MONITORINFO=zeroed();
            info.cbSize=size_of::<MONITORINFO>() as u32;
            let mut rect:RECT=zeroed();
            if GetMonitorInfoW(monitor,&mut info)==0 || GetWindowRect(hwnd,&mut rect)==0 { return; }
            let work=info.rcWork;
            let x=work.left+((work.right-work.left)-(rect.right-rect.left))/2;
            let y=work.top+((work.bottom-work.top)-(rect.bottom-rect.top))/2;
            SetWindowPos(hwnd,null_mut(),x,y,0,0,SWP_NOSIZE|SWP_NOZORDER|SWP_NOACTIVATE);
        }
    }
    fn deliver(exit: bool) {
        MAIN.with(|m| unsafe {
            let hwnd = m.get() as HWND;
            if !hwnd.is_null() {
                ShowWindowAsync(hwnd, if exit { SW_SHOWNA } else if IsIconic(hwnd) != 0 { SW_RESTORE } else { SW_SHOW });
                if exit { PostMessageW(hwnd, WM_CLOSE, 0, 0); } else { SetForegroundWindow(hwnd); }
            }
        });
        EVENTS.with(|e| { if let Some(tx) = e.borrow().as_ref() { let _ = tx.send(exit); } });
    }
    unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        unsafe {
            match msg {
                SHOW => { deliver(false); 0 }
                CALLBACK if lp as u32 == WM_LBUTTONUP => { deliver(false); 0 }
                CALLBACK if lp as u32 == WM_RBUTTONUP => {
                    let menu = CreatePopupMenu();
                    if !menu.is_null() {
                        AppendMenuW(menu, MF_STRING, 1, wide("Open Rust Trap").as_ptr());
                        AppendMenuW(menu, MF_STRING, 2, wide("Exit Rust Trap").as_ptr());
                        let mut p: POINT = zeroed();
                        GetCursorPos(&mut p);
                        SetForegroundWindow(hwnd);
                        let choice = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, p.x, p.y, 0, hwnd, null());
                        PostMessageW(hwnd, WM_NULL, 0, 0);
                        DestroyMenu(menu);
                        if choice == 1 || choice == 2 { deliver(choice == 2); }
                    }
                    0
                }
                WM_CLOSE => { DestroyWindow(hwnd); 0 }
                WM_DESTROY => { PostQuitMessage(0); 0 }
                _ => DefWindowProcW(hwnd, msg, wp, lp),
            }
        }
    }
    pub struct Instance(HANDLE);
    impl Instance {
        pub fn acquire() -> Option<Self> {
            unsafe {
                let h = CreateMutexW(null(), 0, wide(MUTEX).as_ptr());
                let exists = GetLastError() == ERROR_ALREADY_EXISTS;
                if h.is_null() { return None; }
                if !exists { return Some(Self(h)); }
                CloseHandle(h);
                for _ in 0..100 {
                    let hwnd = FindWindowW(wide(CLASS).as_ptr(), null());
                    if !hwnd.is_null() {
                        let mut pid = 0;
                        GetWindowThreadProcessId(hwnd, &mut pid);
                        AllowSetForegroundWindow(pid);
                        PostMessageW(hwnd, SHOW, 0, 0);
                        break;
                    }
                    thread::sleep(Duration::from_millis(50));
                }
                None
            }
        }
    }
    impl Drop for Instance { fn drop(&mut self) { unsafe { CloseHandle(self.0); } } }

    pub struct Tray { hwnd: isize, pub events: Receiver<bool>, thread: Option<JoinHandle<()>> }
    impl Tray {
        pub fn new(cc: &eframe::CreationContext<'_>, ctx: eframe::egui::Context) -> Option<Self> {
            let main = window_handle(cc);
            let (tx, events) = mpsc::channel();
            let (ready_tx, ready_rx) = mpsc::sync_channel(1);
            let thread = thread::spawn(move || unsafe {
                let instance = GetModuleHandleW(null());
                let name = wide(CLASS);
                let mut class: WNDCLASSW = zeroed();
                class.lpfnWndProc = Some(proc);
                class.hInstance = instance;
                class.lpszClassName = name.as_ptr();
                if RegisterClassW(&class) == 0 { let _ = ready_tx.send(0); return; }
                let hwnd = CreateWindowExW(0, name.as_ptr(), name.as_ptr(), 0, 0, 0, 0, 0, null_mut(), null_mut(), instance, null());
                if hwnd.is_null() { let _ = ready_tx.send(0); return; }
                let mut icon: NOTIFYICONDATAW = zeroed();
                icon.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
                icon.hWnd = hwnd;
                icon.uID = 1;
                icon.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
                icon.uCallbackMessage = CALLBACK;
                icon.hIcon = LoadIconW(instance, 1usize as *const u16);
                if icon.hIcon.is_null() { icon.hIcon = LoadIconW(null_mut(), IDI_APPLICATION); }
                for (a,b) in icon.szTip.iter_mut().zip(wide("Rust Trap")) { *a = b; }
                if Shell_NotifyIconW(NIM_ADD, &icon) == 0 { DestroyWindow(hwnd); let _ = ready_tx.send(0); return; }
                MAIN.with(|m| m.set(main));
                EVENTS.with(|e| *e.borrow_mut() = Some(tx));
                if ready_tx.send(hwnd as isize).is_err() {
                    Shell_NotifyIconW(NIM_DELETE, &icon); DestroyWindow(hwnd); return;
                }
                let mut msg: MSG = zeroed();
                while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                    ctx.request_repaint();
                }
                Shell_NotifyIconW(NIM_DELETE, &icon);
            });
            let hwnd = ready_rx.recv().ok()?;
            if hwnd == 0 { return None; }
            Some(Self { hwnd, events, thread: Some(thread) })
        }
    }
    impl Drop for Tray {
        fn drop(&mut self) {
            unsafe { PostMessageW(self.hwnd as HWND, WM_CLOSE, 0, 0); }
            if let Some(t) = self.thread.take() { let _ = t.join(); }
        }
    }
    pub fn open_url(url: &str) -> bool {
        let verb = wide("open");
        let url = wide(url);
        unsafe { ShellExecuteW(null_mut(), verb.as_ptr(), url.as_ptr(), null(), null(), SW_SHOWNORMAL) as isize > 32 }
    }
    pub fn choose_folder(owner: isize) -> Option<std::path::PathBuf> {
        use windows_sys::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED};
        use std::os::windows::ffi::OsStringExt;
        unsafe {
            let initialized = CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32) >= 0;
            let title = wide("Select a mod folder");
            let mut display = [0u16; 260];
            let info = BROWSEINFOW {
                hwndOwner: owner as HWND, pidlRoot: null_mut(), pszDisplayName: display.as_mut_ptr(),
                lpszTitle: title.as_ptr(), ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE,
                lpfn: None, lParam: 0, iImage: 0,
            };
            let item = SHBrowseForFolderW(&info);
            let result = if item.is_null() { None } else {
                let mut path = [0u16; 32768];
                let ok = SHGetPathFromIDListW(item,path.as_mut_ptr()) != 0;
                CoTaskMemFree(item as *const _);
                if ok {
                    let len = path.iter().position(|c| *c == 0).unwrap_or(path.len());
                    Some(std::ffi::OsString::from_wide(&path[..len]).into())
                } else { None }
            };
            if initialized { CoUninitialize(); }
            result
        }
    }
}
#[cfg(windows)]
pub use win::{Instance, Tray, open_url, window_handle, show_window, center_window, choose_folder};
