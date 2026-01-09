//! 数据库模块 - SQLite数据持久化
use chrono::Local;
use rusqlite::{Connection, Result};

use crate::utils::extract_website_info;

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new() -> Result<Self> {
        let db_path = std::env::var("USERPROFILE")
            .map(|p| format!("{}\\pc_usage.db", p))
            .unwrap_or_else(|_| "pc_usage.db".to_string());
        let conn = Connection::open(&db_path)?;

        // 创建使用记录表
        conn.execute(
            "CREATE TABLE IF NOT EXISTS usage_logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                process_name TEXT NOT NULL,
                window_title TEXT NOT NULL,
                start_time TEXT NOT NULL,
                end_time TEXT,
                duration_seconds INTEGER
            )",
            [],
        )?;

        // 创建设置表
        conn.execute(
            "CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            )",
            [],
        )?;

        Ok(Database { conn })
    }

    /// 获取设置
    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT value FROM settings WHERE key = ?1")?;
        let mut rows = stmt.query([key])?;

        if let Some(row) = rows.next()? {
            Ok(Some(row.get(0)?))
        } else {
            Ok(None)
        }
    }

    /// 保存设置
    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            [key, value],
        )?;
        Ok(())
    }

    /// 记录窗口使用
    pub fn log_usage(&self, process: &str, title: &str, duration: i64) -> Result<()> {
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let (final_process, final_title) = extract_website_info(process, title);

        self.conn.execute(
            "INSERT INTO usage_logs (process_name, window_title, start_time, duration_seconds) 
             VALUES (?1, ?2, ?3, ?4)",
            (&final_process, &final_title, &now, duration),
        )?;
        Ok(())
    }

    /// 获取今日统计
    pub fn get_today_stats(&self) -> Result<Vec<(String, i64)>> {
        let today = Local::now().format("%Y-%m-%d").to_string();

        let mut stmt = self.conn.prepare(
            "SELECT process_name, SUM(duration_seconds) as total 
             FROM usage_logs 
             WHERE start_time LIKE ?1 || '%'
             GROUP BY process_name 
             ORDER BY total DESC",
        )?;

        let stats = stmt.query_map([today], |row| Ok((row.get(0)?, row.get(1)?)))?;
        stats.collect()
    }

    /// 生成每日报表
    pub fn generate_daily_report(&self, date: &str) -> Result<String> {
        let mut stmt = self.conn.prepare(
            "SELECT process_name, SUM(duration_seconds) as total 
             FROM usage_logs 
             WHERE start_time LIKE ?1 || '%'
             GROUP BY process_name 
             ORDER BY total DESC",
        )?;

        let stats: Vec<(String, i64)> = stmt
            .query_map([date], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<Vec<_>>>()?;

        let mut report = format!("# PC使用报告 - {}\n\n", date);
        report.push_str("## 应用使用时长统计\n\n");
        report.push_str("| 应用名称 | 使用时长 |\n");
        report.push_str("|---------|----------|\n");

        let mut total_seconds = 0i64;
        for (process, seconds) in &stats {
            let hours = seconds / 3600;
            let minutes = (seconds % 3600) / 60;
            report.push_str(&format!("| {} | {}小时{}分钟 |\n", process, hours, minutes));
            total_seconds += seconds;
        }

        let total_hours = total_seconds / 3600;
        let total_minutes = (total_seconds % 3600) / 60;
        report.push_str(&format!(
            "\n**总计**: {}小时{}分钟\n",
            total_hours, total_minutes
        ));

        Ok(report)
    }
}
