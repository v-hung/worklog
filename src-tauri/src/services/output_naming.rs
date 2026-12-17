//! Unique, non-overwriting output file naming and atomic publication.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::constants::export::OUTPUT_SUFFIX_TEMPLATE;
use crate::error::{AppError, AppErrorCode};

/// Result of publishing a unique output file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniqueOutput {
    pub path: PathBuf,
    pub file_name: String,
}

/// Split a file name at the last dot into `(stem, extension)`.
///
/// Names without an extension yield `(name, None)`. Leading dots are treated
/// as part of the stem (`".gitignore"` → `(".gitignore", None)`).
pub fn split_file_name(file_name: &str) -> (String, Option<String>) {
    match file_name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && !ext.is_empty() && !ext.contains('/') && !ext.contains('\\') => {
            (stem.to_string(), Some(ext.to_string()))
        }
        _ => (file_name.to_string(), None),
    }
}

/// Candidate file name for attempt `attempt` (0 = original, 1 = `(1)`, ...).
pub fn candidate_file_name(stem: &str, extension: Option<&str>, attempt: u32) -> String {
    let suffix = if attempt == 0 {
        String::new()
    } else {
        OUTPUT_SUFFIX_TEMPLATE.replace("{n}", &attempt.to_string())
    };
    match extension {
        Some(ext) => format!("{stem}{suffix}.{ext}"),
        None => format!("{stem}{suffix}"),
    }
}

/// Publish `bytes` into `dir` under a unique name derived from `base_file_name`.
///
/// The suffix `(1)`, `(2)`, ... is inserted right before the last extension.
/// Content is written to a temp file in the same directory, then published
/// with an atomic hard-link (`create_new` fallback). Existing files are never
/// overwritten, even when multiple threads race for the same name.
pub fn publish_unique_file(
    dir: &Path,
    base_file_name: &str,
    bytes: &[u8],
) -> Result<UniqueOutput, AppError> {
    if !dir.is_dir() {
        return Err(AppError::new(
            AppErrorCode::OutputDirNotWritable,
            format!("Thư mục đích không tồn tại: {}", dir.display()),
        ));
    }

    let (stem, extension) = split_file_name(base_file_name);

    let mut temp = tempfile::Builder::new()
        .prefix(".worklog-export-")
        .suffix(".tmp")
        .tempfile_in(dir)
        .map_err(|err| {
            AppError::new(
                AppErrorCode::OutputDirNotWritable,
                format!("Không thể tạo tệp tạm trong {}: {err}", dir.display()),
            )
        })?;
    temp.write_all(bytes)
        .and_then(|_| temp.flush())
        .map_err(|err| {
            AppError::new(
                AppErrorCode::OutputWriteFailed,
                format!("Không thể ghi nội dung báo cáo: {err}"),
            )
        })?;

    let mut attempt = 0u32;
    loop {
        let file_name = candidate_file_name(&stem, extension.as_deref(), attempt);
        let candidate = dir.join(&file_name);
        match fs::hard_link(temp.path(), &candidate) {
            Ok(()) => {
                return Ok(UniqueOutput {
                    path: candidate,
                    file_name,
                });
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {
                attempt += 1;
                continue;
            }
            Err(_) => {
                // Fallback for filesystems without hard-link support.
                match OpenOptions::new().write(true).create_new(true).open(&candidate) {
                    Ok(mut file) => {
                        if let Err(write_err) = file.write_all(bytes).and_then(|_| file.flush()) {
                            drop(file);
                            let _ = fs::remove_file(&candidate);
                            return Err(AppError::new(
                                AppErrorCode::OutputWriteFailed,
                                format!("Không thể ghi tệp báo cáo {file_name}: {write_err}"),
                            ));
                        }
                        return Ok(UniqueOutput {
                            path: candidate,
                            file_name,
                        });
                    }
                    Err(open_err) if open_err.kind() == std::io::ErrorKind::AlreadyExists => {
                        attempt += 1;
                        continue;
                    }
                    Err(open_err) => {
                        return Err(AppError::new(
                            AppErrorCode::OutputWriteFailed,
                            format!("Không thể tạo tệp báo cáo {file_name}: {open_err}"),
                        ));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Barrier};
    use std::thread;
    use tempfile::tempdir;

    #[test]
    fn split_file_name_keeps_intermediate_dots() {
        assert_eq!(
            split_file_name("a.b.c.xlsx"),
            ("a.b.c".to_string(), Some("xlsx".to_string()))
        );
        assert_eq!(
            split_file_name("report.xlsx"),
            ("report".to_string(), Some("xlsx".to_string()))
        );
        assert_eq!(split_file_name("noext"), ("noext".to_string(), None));
        assert_eq!(
            split_file_name(".gitignore"),
            (".gitignore".to_string(), None)
        );
    }

    #[test]
    fn candidate_names_insert_suffix_before_last_extension() {
        assert_eq!(candidate_file_name("report", Some("xlsx"), 0), "report.xlsx");
        assert_eq!(candidate_file_name("report", Some("xlsx"), 1), "report(1).xlsx");
        assert_eq!(candidate_file_name("report", Some("xlsx"), 2), "report(2).xlsx");
        assert_eq!(
            candidate_file_name("a.b.c", Some("xlsx"), 1),
            "a.b.c(1).xlsx"
        );
        assert_eq!(candidate_file_name("report", None, 3), "report(3)");
    }

    #[test]
    fn publish_uses_original_then_increments_without_overwrite() {
        let dir = tempdir().unwrap();
        let first = publish_unique_file(dir.path(), "report-20261217.xlsx", b"one").unwrap();
        assert_eq!(first.file_name, "report-20261217.xlsx");
        assert_eq!(fs::read(&first.path).unwrap(), b"one");

        let second = publish_unique_file(dir.path(), "report-20261217.xlsx", b"two").unwrap();
        assert_eq!(second.file_name, "report-20261217(1).xlsx");
        assert_eq!(fs::read(&second.path).unwrap(), b"two");

        // Existing `(1)` must move to `(2)`, no regex "last number" guesses.
        let third = publish_unique_file(dir.path(), "report-20261217.xlsx", b"three").unwrap();
        assert_eq!(third.file_name, "report-20261217(2).xlsx");
        assert_eq!(fs::read(&third.path).unwrap(), b"three");

        // Existing manual files `báo cáo.xlsx` and `báo cáo(1).xlsx` must push
        // the next publish to `báo cáo(2).xlsx` without inspecting regex tails.
        fs::write(dir.path().join("báo cáo.xlsx"), b"manual-0").unwrap();
        fs::write(dir.path().join("báo cáo(1).xlsx"), b"manual-1").unwrap();
        let next = publish_unique_file(dir.path(), "báo cáo.xlsx", b"new").unwrap();
        assert_eq!(next.file_name, "báo cáo(2).xlsx");
        assert_eq!(fs::read(dir.path().join("báo cáo.xlsx")).unwrap(), b"manual-0");
        assert_eq!(
            fs::read(dir.path().join("báo cáo(1).xlsx")).unwrap(),
            b"manual-1"
        );
    }

    #[test]
    fn publish_handles_multiple_dots_and_preserves_old_files() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("a.b.c.xlsx"), b"old").unwrap();
        let out = publish_unique_file(dir.path(), "a.b.c.xlsx", b"new").unwrap();
        assert_eq!(out.file_name, "a.b.c(1).xlsx");
        assert_eq!(fs::read(dir.path().join("a.b.c.xlsx")).unwrap(), b"old");
        assert_eq!(fs::read(&out.path).unwrap(), b"new");
    }

    #[test]
    fn concurrent_publishes_are_unique_and_content_exact() {
        let dir = tempdir().unwrap();
        let workers = 8u32;
        let barrier = Arc::new(Barrier::new(workers as usize));
        let mut handles = Vec::new();
        for index in 0..workers {
            let dir_path = dir.path().to_path_buf();
            let barrier = Arc::clone(&barrier);
            handles.push(thread::spawn(move || {
                let payload = format!("payload-{index}").into_bytes();
                barrier.wait();
                let output = publish_unique_file(&dir_path, "report.xlsx", &payload).unwrap();
                (output, payload)
            }));
        }

        let results: Vec<(UniqueOutput, Vec<u8>)> =
            handles.into_iter().map(|h| h.join().unwrap()).collect();
        let mut names: Vec<String> = results.iter().map(|(o, _)| o.file_name.clone()).collect();
        names.sort();
        let mut expected: Vec<String> = (0..workers)
            .map(|n| {
                if n == 0 {
                    "report.xlsx".to_string()
                } else {
                    format!("report({n}).xlsx")
                }
            })
            .collect();
        expected.sort();
        assert_eq!(names, expected);

        for (output, payload) in results {
            assert_eq!(fs::read(&output.path).unwrap(), payload);
        }
    }

    #[test]
    fn missing_directory_errors_and_leaves_nothing_behind() {
        let dir = tempdir().unwrap();
        let missing = dir.path().join("does-not-exist");
        let error = publish_unique_file(&missing, "report.xlsx", b"x").unwrap_err();
        assert_eq!(error.code, AppErrorCode::OUTPUT_DIR_NOT_WRITABLE);
        assert!(fs::read_dir(dir.path()).unwrap().next().is_none());
    }
}
