//! Integration tests for unique, atomic output naming.

use std::fs;
use std::sync::{Arc, Barrier};
use std::thread;

use chrono::NaiveDate;
use tempfile::tempdir;
use worklog_lib::constants::export::output_file_name;
use worklog_lib::error::AppErrorCode;
use worklog_lib::services::output_naming::{publish_unique_file, split_file_name};

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

#[test]
fn sequential_publishes_use_period_name_and_suffix_without_overwrite() {
    let dir = tempdir().unwrap();
    let base = output_file_name(date(2026, 12, 14), date(2026, 12, 18));
    assert_eq!(base, "実績稼働時間管理表_製造第二課-20261214-20261218.xlsx");

    let first = publish_unique_file(dir.path(), &base, b"one").unwrap();
    assert_eq!(first.file_name, base);
    let second = publish_unique_file(dir.path(), &base, b"two").unwrap();
    assert_eq!(
        second.file_name,
        "実績稼働時間管理表_製造第二課-20261214-20261218(1).xlsx"
    );
    let third = publish_unique_file(dir.path(), &base, b"three").unwrap();
    assert_eq!(
        third.file_name,
        "実績稼働時間管理表_製造第二課-20261214-20261218(2).xlsx"
    );

    // A different period picks a different name.
    let other_base = output_file_name(date(2026, 12, 21), date(2026, 12, 25));
    assert_ne!(base, other_base);
    let other = publish_unique_file(dir.path(), &other_base, b"other").unwrap();
    assert_eq!(other.file_name, other_base);

    assert_eq!(fs::read(dir.path().join(&base)).unwrap(), b"one");
    assert_eq!(
        fs::read(dir.path().join(&second.file_name)).unwrap(),
        b"two"
    );
    assert_eq!(
        fs::read(dir.path().join(&third.file_name)).unwrap(),
        b"three"
    );
    assert_eq!(
        fs::read(dir.path().join(&other_base)).unwrap(),
        b"other"
    );
}

#[test]
fn sequential_publishes_handle_multiple_dots_without_overwrite() {
    let dir = tempdir().unwrap();
    let dotted = "a.b.c.xlsx";
    let first = publish_unique_file(dir.path(), dotted, b"one").unwrap();
    assert_eq!(first.file_name, "a.b.c.xlsx");
    let second = publish_unique_file(dir.path(), dotted, b"two").unwrap();
    assert_eq!(second.file_name, "a.b.c(1).xlsx");
    let third = publish_unique_file(dir.path(), dotted, b"three").unwrap();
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
    let base = output_file_name(date(2026, 12, 14), date(2026, 12, 18));
    let barrier = Arc::new(Barrier::new(worker_count as usize));
    let handles: Vec<_> = (0..worker_count)
        .map(|index| {
            let path = dir.path().to_path_buf();
            let base = base.clone();
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                barrier.wait();
                let payload = format!("content-{index}").into_bytes();
                let output = publish_unique_file(&path, &base, &payload).unwrap();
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
