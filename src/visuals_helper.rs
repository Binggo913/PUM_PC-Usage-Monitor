
// 自定义视觉风格配置
pub fn configure_custom_visuals(ctx: &egui::Context) {
    let mut visuals = if ctx.style().visuals.dark_mode {
        // 深色模式 - Slate灰蓝风格
        let mut v = egui::Visuals::dark();
        v.window_fill = egui::Color32::from_rgb(32, 33, 36); // 更深的背景
        v.panel_fill = egui::Color32::from_rgb(32, 33, 36);
        
        // 组件背景
        v.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(41, 42, 45); // 卡片背景
        v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(60, 64, 67));
        
        v.selection.bg_fill = egui::Color32::from_rgb(138, 180, 248); // 重点色
        v.selection.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(138, 180, 248));
        v
    } else {
        // 浅色模式 - 柔和白风格
        let mut v = egui::Visuals::light();
        v.window_fill = egui::Color32::from_rgb(248, 249, 250); // 灰白背景
        v.panel_fill = egui::Color32::from_rgb(248, 249, 250);
        
        // 组件背景
        v.widgets.noninteractive.bg_fill = egui::Color32::WHITE; // 卡片纯白
        v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(218, 220, 224));
        
        v.selection.bg_fill = egui::Color32::from_rgb(26, 115, 232); // 谷歌蓝
        v
    };

    // 全局圆角和间距优化
    visuals.widgets.noninteractive.rounding = egui::Rounding::same(8.0);
    visuals.widgets.inactive.rounding = egui::Rounding::same(8.0);
    visuals.widgets.hovered.rounding = egui::Rounding::same(8.0);
    visuals.widgets.active.rounding = egui::Rounding::same(8.0);
    visuals.window_rounding = egui::Rounding::same(12.0);

    ctx.set_visuals(visuals);

    // 字体样式微调
    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::new(24.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::new(14.0, egui::FontFamily::Proportional),
    );
    style.spacing.item_spacing = egui::vec2(8.0, 8.0); // 增加间距
    style.spacing.window_margin = egui::Margin::same(16.0); // 窗口边距
    ctx.set_style(style);
}
