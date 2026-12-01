pub(crate) const MAX_LOG_FILE_SIZE: u64 = 20 * 1024 * 1024;
const LANZOU_LOG_PREFIX: &str = "lanzou-next";

pub(crate) fn log_file_name(date: chrono::NaiveDate) -> String {
    format!("{LANZOU_LOG_PREFIX}-{}.log", date.format("%Y-%m-%d"))
}

pub(crate) fn current_log_file_name() -> String {
    log_file_name(chrono::Local::now().date_naive())
}

/// 校验可用的日志级别（与 log crate LevelFilter 对应）
pub(crate) fn valid_log_level(level: &str) -> bool {
    matches!(level, "error" | "warn" | "info" | "debug" | "trace")
}

/// 将字符串日志级别转为 LevelFilter，非法值回退为 warn
pub(crate) fn log_level_filter(level: &str) -> log::LevelFilter {
    match level {
        "error" => log::LevelFilter::Error,
        "debug" => log::LevelFilter::Debug,
        "info" => log::LevelFilter::Info,
        "trace" => log::LevelFilter::Trace,
        _ => log::LevelFilter::Warn,
    }
}
