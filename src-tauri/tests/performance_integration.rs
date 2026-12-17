//! Performance smoke tests matching SC-001: 10 employees across >= 3 CSV files
//! in one month must import/aggregate in under 2 seconds and export promptly.

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use chrono::{Datelike, NaiveDate, Weekday};
use worklog_lib::constants::categories::{
    CATEGORY_MAIN_WORK_LABEL, CATEGORY_OVERTIME_LABEL, CATEGORY_SUPPORT_LABEL,
    CATEGORY_WAITING_LABEL,
};
use worklog_lib::constants::export::output_file_name;
use worklog_lib::excel::exporter::export_report;
use worklog_lib::models::employee::EmployeeMapping;
use worklog_lib::models::report::MonthlyReportConfig;
use worklog_lib::services::session_store::SessionStore;

const EMPLOYEE_COUNT: usize = 10;
const FILE_COUNT: usize = 3;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

fn december_weekdays(limit: usize) -> Vec<NaiveDate> {
    let mut days = Vec::new();
    let mut day = 1u32;
    while days.len() < limit {
        let date = NaiveDate::from_ymd_opt(2026, 12, day).expect("valid December date");
        if !matches!(date.weekday(), Weekday::Sat | Weekday::Sun) {
            days.push(date);
        }
        day += 1;
    }
    days
}

fn employee_name(index: usize) -> String {
    format!("Employee {:02}", index + 1)
}

fn short_name(index: usize) -> String {
    format!("Emp{:02}", index + 1)
}

#[test]
fn ten_employees_three_files_import_under_two_seconds_and_export_completes() {
    let dir = tempfile::tempdir().unwrap();
    let output_dir = dir.path().join("output");
    fs::create_dir_all(&output_dir).unwrap();

    let days = december_weekdays(10);
    let labels = [
        CATEGORY_MAIN_WORK_LABEL,
        CATEGORY_SUPPORT_LABEL,
        CATEGORY_OVERTIME_LABEL,
        CATEGORY_WAITING_LABEL,
    ];
    let mut csv_paths = Vec::new();
    for file_index in 0..FILE_COUNT {
        let path = dir.path().join(format!("timelog_{file_index}.csv"));
        let mut content = String::from("Date,User,Issue,Comment,Hours\n");
        for (employee_index, employee) in (0..EMPLOYEE_COUNT)
            .map(|index| (index, employee_name(index)))
            .collect::<Vec<_>>()
            .into_iter()
        {
            for (day_index, date) in days.iter().enumerate() {
                let label = labels[(employee_index + day_index + file_index) % labels.len()];
                let issue_code = 3764 + (employee_index % 4);
                let hours = 1.5 + ((day_index % 3) as f64) * 0.25;
                content.push_str(&format!(
                    "{}/{}/2026,{},Task #{issue_code}: {},Comment {} {} {},{}\n",
                    date.month(),
                    date.day(),
                    employee,
                    label,
                    file_index,
                    employee_index,
                    day_index,
                    hours
                ));
            }
        }
        fs::write(&path, content).unwrap();
        csv_paths.push(path);
    }

    let mut session = SessionStore::new();
    let import_started = Instant::now();
    let view = session.import_paths(&csv_paths);
    let import_elapsed = import_started.elapsed();

    assert_eq!(view.files.len(), FILE_COUNT);
    assert!(view.warnings.is_empty());
    assert_eq!(view.summaries.len(), EMPLOYEE_COUNT * days.len());
    assert!(
        import_elapsed < Duration::from_secs(2),
        "import + aggregation took {:?}, exceeding the 2 second SC-001 budget",
        import_elapsed
    );

    let mappings: Vec<EmployeeMapping> = (0..EMPLOYEE_COUNT)
        .map(|index| EmployeeMapping {
            short_name: short_name(index),
            full_name: employee_name(index),
            role: "SE".to_string(),
        })
        .collect();
    let template = fixture_path("template_standard.xlsx");
    let period_start = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
    let period_end = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
    let config = MonthlyReportConfig {
        year: 2026,
        month: 12,
        period_start,
        period_end,
        standard_daily_hours: 8.0,
        holidays: Vec::new(),
        output_dir: output_dir.to_string_lossy().into_owned(),
        template_path: Some(template.to_string_lossy().into_owned()),
    };

    let export_started = Instant::now();
    let result = export_report(&config, &view.summaries, &mappings, &template)
        .expect("report export succeeds for 10 employees");
    let export_elapsed = export_started.elapsed();

    assert_eq!(result.employees_exported as usize, EMPLOYEE_COUNT);
    assert_eq!(result.file_name, output_file_name(period_start, period_end));
    assert!(PathBuf::from(&result.output_path).exists());
    assert!(
        export_elapsed < Duration::from_secs(20),
        "export took {:?}, exceeding the reasonable performance budget",
        export_elapsed
    );
}
