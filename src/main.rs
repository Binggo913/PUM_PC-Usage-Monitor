mod app;
mod database;
mod monitor;
mod tray;
mod utils;
pub mod visuals_helper;

use std::sync::{Arc, Mutex};
use std::thread;

use app::MonitorApp;
use database::Database;
use monitor::monitor_loop;
use tray::start_tray_thread;
use utils::create_app_icon;

fn main() {
    println!("PC使用监控启动中...");

    // 初始化数据库
    let db = match Database::new() {
        Ok(db) => {
            println!("✓ 数据库初始化成功");
            Arc::new(Mutex::new(db))
        }
        Err(e) => {
            eprintln!("✗ 数据库初始化失败: {}", e);
            return;
        }
    };

    // 启动托盘线程
    #[cfg(windows)]
    {
        start_tray_thread();
        println!("✓ 系统托盘已启动");
    }

    println!("✓ 启动GUI界面");

    // 启动后台监控线程
    let db_monitor = db.clone();
    thread::spawn(move || {
        monitor_loop(db_monitor);
    });

    // 启动GUI
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([480.0, 600.0])
            .with_min_inner_size([400.0, 500.0])
            .with_icon(create_app_icon()),
        ..Default::default()
    };

    let mut app = MonitorApp::new(db);
    app.update_stats();

    eframe::run_native(
        "PC使用监控",
        options,
        Box::new(|_cc| Ok(Box::new(app))),
    )
    .unwrap();
}
