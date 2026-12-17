//! Shared helper for atomic JSON file writes (temp file in same dir + rename).

use std::fs;
use std::io::Write;
use std::path::Path;

use serde::Serialize;

use crate::error::{AppError, AppErrorCode};

/// Serialize `value` as pretty JSON and write it atomically to `path`.
///
/// The temporary file is created in the destination directory so the final
/// rename stays on the same volume. Existing files are only replaced once the
/// new content has been fully written and flushed.
pub fn write_json_atomic<T: Serialize>(
    path: &Path,
    value: &T,
    error_code: AppErrorCode,
) -> Result<(), AppError> {
    let parent = path.parent().filter(|dir| !dir.as_os_str().is_empty());
    if let Some(dir) = parent {
        fs::create_dir_all(dir).map_err(|err| {
            AppError::new(
                error_code,
                format!("Không thể tạo thư mục cấu hình {}: {err}", dir.display()),
            )
        })?;
    }
    let effective_parent = parent.unwrap_or_else(|| Path::new("."));
    let payload = serde_json::to_vec_pretty(value).map_err(|err| {
        AppError::new(
            AppErrorCode::InternalError,
            format!("Không thể chuyển dữ liệu cấu hình sang JSON: {err}"),
        )
    })?;

    let mut temp = tempfile::Builder::new()
        .prefix(".worklog-tmp-")
        .suffix(".json")
        .tempfile_in(effective_parent)
        .map_err(|err| {
            AppError::new(
                error_code,
                format!(
                    "Không thể tạo tệp tạm trong {}: {err}",
                    effective_parent.display()
                ),
            )
        })?;

    temp.write_all(&payload)
        .and_then(|_| temp.write_all(b"\n"))
        .and_then(|_| temp.flush())
        .map_err(|err| {
            AppError::new(
                error_code,
                format!("Không thể ghi tệp cấu hình tạm: {err}"),
            )
        })?;

    temp.persist(path).map_err(|err| {
        AppError::new(
            error_code,
            format!("Không thể ghi tệp cấu hình {}: {}", path.display(), err.error),
        )
    })?;
    Ok(())
}
