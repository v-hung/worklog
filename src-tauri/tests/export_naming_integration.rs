//! Integration tests for unique, atomic output naming.

use std::fs;
use std::sync::{Arc, Barrier};
use std::thread;

use tempfile::tempdir;
use worklog_lib::error::AppErrorCode;
use worklog_lib::services::output_naming::{publish_unique_file, split_file_name};

#[test]
fn sequential_publishes_never_overwrite_and_handle_multiple_dots() {
    let dir = tempdir().unwrap();
    let first = publish_unique_file(dir.path(), "a.b.c.xlsx", b"one").unwrap();
    assert_eq!(first.file_name, "a.b.c.xlsx");
    let second = publish_unique_file(dir.path(), "a.b.c.xlsx", b"two").unwrap();
    assert_eq!(second.file_name, "a.b.c(1).xlsx");
    let third = publish_unique_file(dir.path(), "a.b.c.xlsx", b"three").unwrap();
    assert_eq!(third.file_name, "a.b.c(2).xlsx");

    assert_eq!(fs::read(dir.path().join("a.b.c.xlsx")).unwrap(), b"one");
    assert_eq!(fs::read(dir.path().join("a.b.c(1).xlsx")).unwrap(), b"two");
    assert_eq!(fs::read(dir.path().join("a.b.c(2).xlsx")).unwrap(), b"three");
    assert_eq!(
        split_file_name("a.b.c.xlsx"),
        ("a.b.c".to_string(), Some("xlsx".to_string()))
    );
}

#[test]
fn concurrent_publishes_produce_unique_files_with_intact_content() {
    let dir = tempdir().unwrap();
    let worker_count = 6u32;
    let barrier = Arc::new(Barrier::new(worker_count as usize));
    let handles: Vec<_> = (0..worker_count)
        .map(|index| {
            let path = dir.path().to_path_buf();
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                barrier.wait();
                let payload = format!("content-{index}").into_bytes();
                let output =
                    publish_unique_file(&path, "実績稼働時間管理表_製造第二課-20261217.xlsx", &payload)
                        .unwrap();
                (output, payload)
            })
        })
        .collect();

    let results: Vec<_> = handles.into_iter().map(|handle| handle.join().unwrap()).collect();
    let mut names: Vec<_> = results.iter().map(|(out, _)| out.file_name.clone()).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), worker_count as usize);
    for (output, payload) in results {
        assert_eq!(fs::read(&output.path).unwrap(), payload);
    }
}

#[test]
fn missing_output_directory_returns_output_dir_not_writable() {
    let dir = tempdir().unwrap();
    let missing = dir.path().join("missing");
    let error = publish_unique_file(&missing, "report.xlsx", b"data").unwrap_err();
    assert_eq!(error.code, AppErrorCode::OUTPUT_DIR_NOT_WRITABLE);
}
