//! 窗口监控模块 - Windows API调用
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::database::Database;

#[cfg(windows)]
use windows::{
    Win32::Foundation::HWND,
    Win32::System::ProcessStatus::GetModuleBaseNameW,
    Win32::System::Threading::{OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ},
    Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowTextW},
};

/// 获取当前活动窗口信息
#[cfg(windows)]
pub fn get_active_window_info() -> Option<(String, String)> {
    unsafe {
        let hwnd: HWND = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }

        // 获取窗口标题
        let mut title_buf = [0u16; 512];
        let len = GetWindowTextW(hwnd, &mut title_buf);
        let window_title = String::from_utf16_lossy(&title_buf[..len as usize]);

        // 获取进程ID
        let mut process_id: u32 = 0;
        windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(
            hwnd,
            Some(&mut process_id),
        );

        if process_id == 0 {
            return None;
        }

        // 打开进程获取进程名
        let process_handle = match OpenProcess(
            PROCESS_QUERY_INFORMATION | PROCESS_VM_READ,
            false,
            process_id,
        ) {
            Ok(handle) => handle,
            Err(_) => return Some((window_title, format!("PID:{}", process_id))),
        };

        let mut process_name_buf = [0u16; 512];
        let len = GetModuleBaseNameW(process_handle, None, &mut process_name_buf);
        let process_name = String::from_utf16_lossy(&process_name_buf[..len as usize]);

        Some((window_title, process_name))
    }
}

#[cfg(not(windows))]
pub fn get_active_window_info() -> Option<(String, String)> {
    println!("此程序仅支持Windows平台");
    None
}

/// 后台监控循环
pub fn monitor_loop(db: Arc<Mutex<Database>>) {
    let mut last_window: Option<(String, String)> = None;
    let mut last_time = std::time::Instant::now();
    let check_interval = Duration::from_secs(2);

    loop {
        if let Some((title, process)) = get_active_window_info() {
            if !title.is_empty() {
                let current = (process.clone(), title.clone());

                // 检测到窗口切换
                if last_window.as_ref() != Some(&current) {
                    // 记录上一个窗口的使用时长
                    if let Some((last_proc, last_title)) = last_window {
                        let duration = last_time.elapsed().as_secs() as i64;
                        if duration > 0 {
                            if let Ok(db) = db.lock() {
                                if let Err(e) = db.log_usage(&last_proc, &last_title, duration) {
                                    eprintln!("记录失败: {}", e);
                                }
                            }
                        }
                    }

                    last_window = Some(current);
                    last_time = std::time::Instant::now();
                }
            }
        }

        thread::sleep(check_interval);
    }
}
