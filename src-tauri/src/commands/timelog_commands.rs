//! Tauri command handlers for the timelog CSV session.

use tauri::State;

use crate::error::{AppError, AppErrorCode};
use crate::services::session_store::TimelogSessionView;
use crate::AppState;

fn lock_error() -> AppError {
    AppError::new(
        AppErrorCode::InternalError,
        "Không thể truy cập phiên làm việc hiện tại.",
    )
}

/// Add CSV files to the current session and return the updated snapshot.
#[tauri::command]
pub fn import_timelog_files(
    state: State<'_, AppState>,
    paths: Vec<String>,
) -> Result<TimelogSessionView, AppError> {
    let mut session = state.session.lock().map_err(|_| lock_error())?;
    Ok(session.import_paths(&paths))
}

/// Remove one file from the session and recompute the summaries.
#[tauri::command]
pub fn remove_timelog_file(
    state: State<'_, AppState>,
    file_id: String,
) -> Result<TimelogSessionView, AppError> {
    let mut session = state.session.lock().map_err(|_| lock_error())?;
    session.remove_file(&file_id)
}

/// Remove one personnel from the current session without touching files or settings.
#[tauri::command]
pub fn remove_timelog_user(
    state: State<'_, AppState>,
    user: String,
) -> Result<TimelogSessionView, AppError> {
    let mut session = state.session.lock().map_err(|_| lock_error())?;
    Ok(session.remove_user(&user))
}

/// Clear all files from the session.
#[tauri::command]
pub fn clear_timelog_files(state: State<'_, AppState>) -> Result<TimelogSessionView, AppError> {
    let mut session = state.session.lock().map_err(|_| lock_error())?;
    Ok(session.clear())
}

/// Read the current session snapshot.
#[tauri::command]
pub fn get_timelog_session(state: State<'_, AppState>) -> Result<TimelogSessionView, AppError> {
    let session = state.session.lock().map_err(|_| lock_error())?;
    Ok(session.snapshot())
}
