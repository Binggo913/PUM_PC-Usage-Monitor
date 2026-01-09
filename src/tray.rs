//! 系统托盘模块 - Windows原生托盘实现
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::thread;

pub static SHOW_WINDOW: AtomicBool = AtomicBool::new(false);
pub static EXPORT_REPORT: AtomicBool = AtomicBool::new(false);
pub static QUIT_APP: AtomicBool = AtomicBool::new(false);
pub static TRAY_HWND: AtomicU32 = AtomicU32::new(0);
pub static MAIN_HWND: AtomicU32 = AtomicU32::new(0);

#[cfg(windows)]
mod windows_tray {
    use super::*;
    use windows::core::*;
    use windows::Win32::Foundation::*;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Shell::*;
    use windows::Win32::UI::WindowsAndMessaging::*;

    const WM_TRAYICON: u32 = WM_USER + 1;
    const ID_TRAY_SHOW: u32 = 1001;
    const ID_TRAY_EXPORT: u32 = 1002;
    const ID_TRAY_QUIT: u32 = 1003;

    pub fn start_tray_thread() {
        thread::spawn(|| {
            println!("[托盘] 线程启动");
            unsafe { run_tray_loop() }
        });
    }

    unsafe fn run_tray_loop() {
        let class_name = w!("PUM_TrayClass");
        let hinstance = GetModuleHandleW(None).unwrap();

        let wc = WNDCLASSW {
            lpfnWndProc: Some(tray_wnd_proc),
            hInstance: hinstance.into(),
            lpszClassName: class_name,
            ..Default::default()
        };
        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class_name,
            w!("PUM Tray"),
            WINDOW_STYLE(0),
            0, 0, 0, 0,
            None, None, hinstance, None,
        ).unwrap();

        TRAY_HWND.store(hwnd.0 as u32, Ordering::SeqCst);

        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = 1;
        nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        nid.uCallbackMessage = WM_TRAYICON;
        nid.hIcon = create_tray_icon();

        let tip = "PC使用监控";
        let tip_wide: Vec<u16> = tip.encode_utf16().chain(std::iter::once(0)).collect();
        nid.szTip[..tip_wide.len()].copy_from_slice(&tip_wide);

        Shell_NotifyIconW(NIM_ADD, &nid);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            if QUIT_APP.load(Ordering::SeqCst) {
                let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
                break;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    unsafe extern "system" fn tray_wnd_proc(
        hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_TRAYICON => {
                let event = lparam.0 as u32;
                match event {
                    WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                        let main_hwnd = MAIN_HWND.load(Ordering::SeqCst);
                        if main_hwnd != 0 {
                            let h = HWND(main_hwnd as *mut std::ffi::c_void);
                            ShowWindow(h, SW_SHOW);
                            ShowWindow(h, SW_RESTORE);
                            let _ = SetForegroundWindow(h);
                        }
                        SHOW_WINDOW.store(true, Ordering::SeqCst);
                    }
                    WM_RBUTTONUP => show_context_menu(hwnd),
                    _ => {}
                }
                LRESULT(0)
            }
            WM_COMMAND => {
                let cmd = (wparam.0 & 0xFFFF) as u32;
                match cmd {
                    ID_TRAY_SHOW => {
                        let main_hwnd = MAIN_HWND.load(Ordering::SeqCst);
                        if main_hwnd != 0 {
                            let h = HWND(main_hwnd as *mut std::ffi::c_void);
                            ShowWindow(h, SW_SHOW);
                            ShowWindow(h, SW_RESTORE);
                            let _ = SetForegroundWindow(h);
                        }
                        SHOW_WINDOW.store(true, Ordering::SeqCst);
                    }
                    ID_TRAY_EXPORT => EXPORT_REPORT.store(true, Ordering::SeqCst),
                    ID_TRAY_QUIT => QUIT_APP.store(true, Ordering::SeqCst),
                    _ => {}
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    unsafe fn show_context_menu(hwnd: HWND) {
        let menu = CreatePopupMenu().unwrap();
        AppendMenuW(menu, MF_STRING, ID_TRAY_SHOW as usize, w!("显示窗口")).unwrap();
        AppendMenuW(menu, MF_STRING, ID_TRAY_EXPORT as usize, w!("导出报表")).unwrap();
        AppendMenuW(menu, MF_SEPARATOR, 0, None).unwrap();
        AppendMenuW(menu, MF_STRING, ID_TRAY_QUIT as usize, w!("退出程序")).unwrap();

        let mut pt: POINT = std::mem::zeroed();
        GetCursorPos(&mut pt).unwrap();
        let _ = SetForegroundWindow(hwnd);
        let _ = TrackPopupMenu(menu, TPM_BOTTOMALIGN | TPM_LEFTALIGN, pt.x, pt.y, 0, hwnd, None);
        let _ = DestroyMenu(menu);
    }

    unsafe fn create_tray_icon() -> HICON {
        let (width, height) = (16i32, 16i32);
        let icon_pattern: [u8; 256] = [
            0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,
            0,0,0,0,1,1,1,1,1,1,1,1,0,0,0,0,
            0,0,1,1,1,1,1,1,1,1,1,1,1,1,0,0,
            0,1,1,1,1,1,1,1,1,1,1,1,1,1,1,0,
            0,1,1,1,1,0,0,1,1,0,0,1,1,1,1,0,
            1,1,1,1,0,0,0,0,0,0,0,0,1,1,1,1,
            1,1,1,0,0,0,0,0,0,0,0,0,0,1,1,1,
            1,1,1,0,0,0,1,1,1,1,0,0,0,1,1,1,
            1,1,1,0,0,0,1,1,1,1,0,0,0,1,1,1,
            1,1,1,0,0,0,0,0,0,0,0,0,0,1,1,1,
            1,1,1,1,0,0,0,0,0,0,0,0,1,1,1,1,
            0,1,1,1,1,0,0,1,1,0,0,1,1,1,1,0,
            0,1,1,1,1,1,1,1,1,1,1,1,1,1,1,0,
            0,0,1,1,1,1,1,1,1,1,1,1,1,1,0,0,
            0,0,0,0,1,1,1,1,1,1,1,1,0,0,0,0,
            0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,
        ];

        let mut color_bits: Vec<u8> = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height {
            for x in 0..width {
                let idx = ((height - 1 - y) * width + x) as usize;
                if icon_pattern[idx] == 1 {
                    color_bits.extend_from_slice(&[215, 120, 0, 255]);
                } else {
                    color_bits.extend_from_slice(&[0, 0, 0, 0]);
                }
            }
        }

        let mask_bits: Vec<u8> = vec![0; ((width + 7) / 8 * height) as usize];
        CreateIcon(None, width, height, 1, 32, mask_bits.as_ptr(), color_bits.as_ptr())
            .unwrap_or(LoadIconW(None, IDI_APPLICATION).unwrap())
    }
}

#[cfg(windows)]
pub use windows_tray::start_tray_thread;

#[cfg(not(windows))]
pub fn start_tray_thread() {
    println!("托盘功能仅支持Windows");
}
