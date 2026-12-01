use tauri::{AppHandle, Manager, Runtime};

use crate::error::AppError;
use crate::log_policy::current_log_file_name;

/// 当前日志文件路径（可能尚不存在）
#[tauri::command]
pub fn log_get_file<R: Runtime>(app: AppHandle<R>) -> Result<String, AppError> {
    let log_dir = app.path().app_log_dir()?;
    Ok(log_dir
        .join(current_log_file_name())
        .to_string_lossy()
        .into_owned())
}

/// 清空今天的日志文件
#[tauri::command]
pub fn log_clear<R: Runtime>(app: AppHandle<R>) -> Result<(), AppError> {
    let log_dir = app.path().app_log_dir()?;
    let log_file = log_dir.join(current_log_file_name());
    if log_file.exists() {
        std::fs::OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(log_file)?;
    }
    Ok(())
}
