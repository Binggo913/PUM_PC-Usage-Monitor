//! 工具函数模块 - 字体、图标、网站提取
use eframe::egui;
use regex::Regex;

/// 创建中文字体配置
pub fn create_chinese_fonts() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();

    #[cfg(windows)]
    {
        let font_paths = [
            "C:/Windows/Fonts/msyh.ttc",   // 微软雅黑
            "C:/Windows/Fonts/simsun.ttc", // 宋体
            "C:/Windows/Fonts/simhei.ttf", // 黑体
            "C:/Windows/Fonts/SIMKAI.TTF", // 楷体
        ];

        for font_path in &font_paths {
            if let Ok(font_data) = std::fs::read(font_path) {
                fonts
                    .font_data
                    .insert("chinese".to_owned(), egui::FontData::from_owned(font_data));

                fonts
                    .families
                    .entry(egui::FontFamily::Proportional)
                    .or_default()
                    .insert(0, "chinese".to_owned());

                fonts
                    .families
                    .entry(egui::FontFamily::Monospace)
                    .or_default()
                    .insert(0, "chinese".to_owned());

                println!("✓ 加载中文字体: {}", font_path);
                break;
            }
        }
    }

    fonts
}

/// 创建应用图标
pub fn create_app_icon() -> egui::IconData {
    let icon_pattern = [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0,
        0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
        1, 1, 1, 0, 0, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 1, 1, 1, 1, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0,
        0, 0, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1,
        1, 1, 0, 0, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 1, 1, 1,
        1, 0, 0, 1, 1, 0, 0, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0,
        1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ];

    let mut rgba_data = Vec::with_capacity(16 * 16 * 4);
    for &pixel in &icon_pattern {
        if pixel == 1 {
            rgba_data.extend_from_slice(&[0, 120, 215, 255]); // 蓝色
        } else {
            rgba_data.extend_from_slice(&[0, 0, 0, 0]); // 透明
        }
    }

    egui::IconData {
        rgba: rgba_data,
        width: 16,
        height: 16,
    }
}

/// 提取浏览器网站信息
pub fn extract_website_info(process: &str, title: &str) -> (String, String) {
    let process_lower = process.to_lowercase();

    // 检查是否为浏览器
    if process_lower.contains("chrome")
        || process_lower.contains("edge")
        || process_lower.contains("firefox")
        || process_lower.contains("browser")
    {
        let domain_patterns = [
            r"^(.+?)\s*-\s*Google Chrome$",
            r"^(.+?)\s*-\s*Microsoft Edge$",
            r"^(.+?)\s*-\s*Mozilla Firefox$",
            r"^(.+?)\s*-\s*.+(?:Chrome|Edge|Firefox|Browser)$",
        ];

        for pattern in &domain_patterns {
            if let Ok(re) = Regex::new(pattern) {
                if let Some(caps) = re.captures(title) {
                    if let Some(page_title) = caps.get(1) {
                        let clean_title = page_title.as_str().trim();

                        if let Some(domain) = extract_domain_from_title(clean_title) {
                            return (format!("网站:{}", domain), clean_title.to_string());
                        }
                        return (format!("浏览器:{}", process), clean_title.to_string());
                    }
                }
            }
        }
    }

    (process.to_string(), title.to_string())
}

/// 从页面标题中提取域名
fn extract_domain_from_title(title: &str) -> Option<String> {
    let domain_patterns = [
        r"(?:https?://)?(?:www\.)?([a-zA-Z0-9-]+\.[a-zA-Z]{2,})",
        r"^([a-zA-Z0-9-]+/[a-zA-Z0-9-]+)",
    ];

    for pattern in &domain_patterns {
        if let Ok(re) = Regex::new(pattern) {
            if let Some(caps) = re.captures(title) {
                if let Some(domain) = caps.get(1) {
                    let domain_str = domain.as_str();
                    if domain_str.contains('/') {
                        return Some("github.com".to_string());
                    }
                    return Some(domain_str.to_string());
                }
            }
        }
    }

    // 关键词推断
    let title_lower = title.to_lowercase();
    if title_lower.contains("github") {
        return Some("github.com".to_string());
    }
    if title_lower.contains("google") {
        return Some("google.com".to_string());
    }
    if title_lower.contains("youtube") {
        return Some("youtube.com".to_string());
    }
    if title_lower.contains("bilibili") {
        return Some("bilibili.com".to_string());
    }
    if title_lower.contains("baidu") {
        return Some("baidu.com".to_string());
    }

    None
}
