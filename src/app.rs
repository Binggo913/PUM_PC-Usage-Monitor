//! GUI应用模块 - egui界面逻辑
use std::fs;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::Local;
use eframe::egui;
use egui_extras::{Column, TableBuilder};

use crate::database::Database;
use crate::monitor::get_active_window_info;
use crate::tray::{EXPORT_REPORT, MAIN_HWND, QUIT_APP, SHOW_WINDOW};
use crate::utils::create_chinese_fonts;

pub struct MonitorApp {
    pub db: Arc<Mutex<Database>>,
    pub current_window: String,
    pub current_process: String,
    pub today_stats: Vec<(String, i64)>,
    pub show_settings: bool,
    pub check_interval: u64,
    pub stats_interval: u64,
    pub show_close_dialog: bool,
    pub close_action: Option<String>,
    pub do_not_ask_again: bool,
}

impl MonitorApp {
    pub fn new(db: Arc<Mutex<Database>>) -> Self {
        let close_action = if let Ok(conn) = db.lock() {
            conn.get_setting("close_action").unwrap_or(None)
        } else {
            None
        };

        Self {
            db,
            current_window: "启动中...".to_string(),
            current_process: "".to_string(),
            today_stats: Vec::new(),
            show_settings: false,
            check_interval: 2,
            stats_interval: 10,
            show_close_dialog: false,
            close_action,
            do_not_ask_again: false,
        }
    }

    pub fn update_stats(&mut self) {
        if let Ok(db) = self.db.lock() {
            if let Ok(stats) = db.get_today_stats() {
                self.today_stats = stats;
            }
        }
    }

    fn render_header(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let width = ui.available_width();
            if width < 480.0 {
                ui.vertical_centered(|ui| {
                    ui.heading(egui::RichText::new("📊 PUM 监控").size(24.0).strong());
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            self.render_theme_button(ctx, ui);
                            ui.add_space(8.0);
                            if ui.button("📥 导出报表").clicked() {
                                export_daily_report(&self.db);
                            }
                            ui.add_space(8.0);
                            if ui.button("⚙ 设置").clicked() {
                                self.show_settings = !self.show_settings;
                            }
                        });
                    });
                });
            } else {
                ui.heading(egui::RichText::new("📊 PUM 监控").size(24.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("⚙ 设置").clicked() {
                        self.show_settings = !self.show_settings;
                    }
                    ui.add_space(8.0);
                    if ui.button("📥 导出报表").clicked() {
                        export_daily_report(&self.db);
                    }
                    ui.add_space(8.0);
                    self.render_theme_button(ctx, ui);
                });
            }
        });
        ui.add_space(16.0);
    }

    fn render_theme_button(&self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let is_dark = ctx.style().visuals.dark_mode;
        let icon = if is_dark { "☀" } else { "🌙" };
        if ui.button(icon).clicked() {
            if is_dark {
                ctx.set_visuals(egui::Visuals::light());
            } else {
                ctx.set_visuals(egui::Visuals::dark());
            }
            crate::visuals_helper::configure_custom_visuals(ctx);
        }
    }

    fn render_status_cards(&self, ui: &mut egui::Ui) {
        let card_height = 80.0;
        ui.columns(2, |columns| {
            columns[0].vertical(|ui| {
                egui::Frame::group(ui.style())
                    .fill(ui.visuals().widgets.noninteractive.bg_fill)
                    .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.set_min_height(card_height);
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("📱").size(24.0));
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new("当前应用")
                                        .color(ui.visuals().text_color().gamma_multiply(0.7)),
                                );
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(&self.current_process)
                                            .heading()
                                            .color(egui::Color32::from_rgb(26, 115, 232)),
                                    )
                                    .truncate(),
                                );
                            });
                        });
                    });
            });

            columns[1].vertical(|ui| {
                egui::Frame::group(ui.style())
                    .fill(ui.visuals().widgets.noninteractive.bg_fill)
                    .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.set_min_height(card_height);
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("🪟").size(24.0));
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new("窗口标题")
                                        .color(ui.visuals().text_color().gamma_multiply(0.7)),
                                );
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(&self.current_window)
                                            .heading()
                                            .strong(),
                                    )
                                    .truncate(),
                                );
                            });
                        });
                    });
            });
        });
    }

    fn render_stats_table(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("📈 今日统计").heading().size(18.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("🔄").clicked() {
                    // 刷新由主update处理
                }
            });
        });
        ui.add_space(8.0);

        let table = TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::initial(160.0).at_least(100.0).clip(true))
            .column(Column::initial(100.0).at_least(80.0))
            .column(Column::remainder())
            .min_scrolled_height(0.0);

        table
            .header(24.0, |mut header| {
                header.col(|ui| {
                    ui.strong("应用名称");
                });
                header.col(|ui| {
                    ui.strong("使用时长");
                });
                header.col(|ui| {
                    ui.strong("占比");
                });
            })
            .body(|mut body| {
                let total_seconds: i64 = self.today_stats.iter().map(|(_, s)| s).sum();

                for (process, seconds) in &self.today_stats {
                    body.row(24.0, |mut row| {
                        row.col(|ui| {
                            ui.label(process);
                        });

                        row.col(|ui| {
                            let hours = seconds / 3600;
                            let minutes = (seconds % 3600) / 60;
                            ui.label(format!("{}h {}m", hours, minutes));
                        });

                        row.col(|ui| {
                            if total_seconds > 0 {
                                let ratio = *seconds as f32 / total_seconds as f32;
                                let percentage = ratio * 100.0;

                                let rect = ui.available_rect_before_wrap();
                                let bar_rect = egui::Rect::from_min_size(
                                    rect.min,
                                    egui::vec2(rect.width() * ratio, rect.height() - 4.0),
                                );

                                ui.painter().rect_filled(
                                    rect.shrink(2.0),
                                    4.0,
                                    ui.visuals().widgets.inactive.bg_fill,
                                );

                                ui.painter().rect_filled(
                                    bar_rect.translate(egui::vec2(0.0, 2.0)),
                                    4.0,
                                    egui::Color32::from_rgb(26, 115, 232),
                                );

                                ui.allocate_ui_at_rect(rect, |ui| {
                                    ui.centered_and_justified(|ui| {
                                        ui.label(
                                            egui::RichText::new(format!("{:.1}%", percentage))
                                                .color(ui.visuals().text_color())
                                                .size(12.0),
                                        );
                                    });
                                });
                            } else {
                                ui.label("0%");
                            }
                        });
                    });
                }
            });
    }

    fn render_settings_window(&mut self, ctx: &egui::Context) {
        if self.show_settings {
            egui::Window::new("⚙️ 设置")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.set_min_width(300.0);
                    ui.add_space(10.0);

                    ui.horizontal(|ui| {
                        ui.label("👀 检测间隔:");
                        ui.add(egui::Slider::new(&mut self.check_interval, 1..=10).text("秒"));
                    });
                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        ui.label("📊 刷新频率:");
                        ui.add(egui::Slider::new(&mut self.stats_interval, 5..=60).text("秒"));
                    });

                    ui.add_space(20.0);
                    ui.horizontal(|ui| {
                        if ui.button("💾 保存生效").clicked() {
                            self.show_settings = false;
                        }
                        if ui.button("❌ 取消").clicked() {
                            self.show_settings = false;
                        }
                    });
                });
        }
    }

    fn render_close_dialog(&mut self, ctx: &egui::Context) {
        if self.show_close_dialog {
            egui::Window::new("确认关闭")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.set_min_width(300.0);
                    ui.heading("您希望如何处理关闭操作？");
                    ui.add_space(8.0);
                    ui.label("程序将继续在后台运行，可以通过托盘图标重新打开。");
                    ui.add_space(16.0);

                    ui.horizontal(|ui| {
                        if ui.button("🔽 最小化到托盘").clicked() {
                            self.show_close_dialog = false;
                            if self.do_not_ask_again {
                                self.close_action = Some("minimize".to_string());
                                if let Ok(db) = self.db.lock() {
                                    let _ = db.set_setting("close_action", "minimize");
                                }
                            }
                            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                        }

                        if ui.button("❌ 退出程序").clicked() {
                            self.show_close_dialog = false;
                            if self.do_not_ask_again {
                                self.close_action = Some("exit".to_string());
                                if let Ok(db) = self.db.lock() {
                                    let _ = db.set_setting("close_action", "exit");
                                }
                            }
                            std::process::exit(0);
                        }
                    });

                    ui.add_space(8.0);
                    ui.checkbox(&mut self.do_not_ask_again, "不再询问 (记住我的选择)");
                });
        }
    }
}

impl eframe::App for MonitorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 初始化
        static INIT: std::sync::Once = std::sync::Once::new();
        INIT.call_once(|| {
            ctx.set_fonts(create_chinese_fonts());
            crate::visuals_helper::configure_custom_visuals(ctx);

            #[cfg(windows)]
            unsafe {
                use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
                use windows::core::w;
                let hwnd = FindWindowW(None, w!("PC使用监控"));
                if let Ok(h) = hwnd {
                    if !h.0.is_null() {
                        MAIN_HWND.store(h.0 as u32, std::sync::atomic::Ordering::SeqCst);
                    }
                }
            }
        });

        // 处理托盘事件
        if SHOW_WINDOW.swap(false, std::sync::atomic::Ordering::SeqCst) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }

        if EXPORT_REPORT.swap(false, std::sync::atomic::Ordering::SeqCst) {
            export_daily_report(&self.db);
        }

        if QUIT_APP.load(std::sync::atomic::Ordering::SeqCst) {
            std::process::exit(0);
        }

        // 定期更新
        ctx.request_repaint_after(Duration::from_secs(self.check_interval));

        if let Some((title, process)) = get_active_window_info() {
            if !title.is_empty() {
                self.current_window = title;
                self.current_process = process;
            }
        }

        // 自动更新统计
        use std::sync::OnceLock;
        static LAST_UPDATE: OnceLock<std::sync::Mutex<std::time::Instant>> = OnceLock::new();
        let last_update = LAST_UPDATE.get_or_init(|| std::sync::Mutex::new(std::time::Instant::now()));
        if let Ok(mut last) = last_update.lock() {
            if last.elapsed() > Duration::from_secs(self.stats_interval) {
                self.update_stats();
                *last = std::time::Instant::now();
            }
        }

        // 窗口关闭处理
        if ctx.input(|i| i.viewport().close_requested()) {
            if let Some(action) = &self.close_action {
                match action.as_str() {
                    "minimize" => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                    }
                    "exit" => {}
                    _ => {}
                }
            } else {
                self.show_close_dialog = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            }
        }

        // 主界面
        egui::CentralPanel::default().show(ctx, |ui| {
            self.render_header(ctx, ui);
            self.render_status_cards(ui);
            ui.add_space(20.0);
            ui.separator();
            ui.add_space(10.0);
            self.render_stats_table(ui);
        });

        self.render_settings_window(ctx);
        self.render_close_dialog(ctx);
    }
}

fn export_daily_report(db: &Arc<Mutex<Database>>) {
    let today = Local::now().format("%Y-%m-%d").to_string();

    if let Ok(db) = db.lock() {
        match db.generate_daily_report(&today) {
            Ok(report) => {
                let filename = format!("report_{}.md", today);
                if let Err(e) = fs::write(&filename, report) {
                    eprintln!("报表导出失败: {}", e);
                } else {
                    println!("✓ 报表已导出: {}", filename);
                    #[cfg(windows)]
                    {
                        use std::process::Command;
                        let _ = Command::new("explorer").arg(&filename).spawn();
                    }
                }
            }
            Err(e) => eprintln!("生成报表失败: {}", e),
        }
    }
}
