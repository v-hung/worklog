//! CSV import/export for Settings (employee mappings and holidays).

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use chrono::NaiveDate;
use csv::{ReaderBuilder, WriterBuilder};
use serde_json::Value;

use crate::constants::holidays::HOLIDAY_CONFIG_VERSION;
use crate::constants::settings_csv::{
    CSV_ENCODING_BOM, HOLIDAY_CSV_HEADER, HOLIDAY_FIELD_DATE, HOLIDAY_FIELD_NAME,
    MAPPING_CSV_HEADER, MAPPING_FIELD_FULL_NAME, MAPPING_FIELD_ROLE, MAPPING_FIELD_SHORT_NAME,
};
use crate::error::{AppError, AppErrorCode};
use crate::models::csv_transfer::{CsvExportResult, CsvRowError};
use crate::models::employee::EmployeeMapping;
use crate::models::holiday::{parse_iso_date_strict, Holiday, HolidayConfig};
use crate::services::employee_store::{
    duplicate_short_name_reason, save_mappings, short_name_key, validate_mapping_fields,
    validate_mappings,
};
use crate::services::holiday_store::validate_holidays;
use crate::services::output_naming::publish_unique_file;

fn csv_import_file_error(reason: impl Into<String>) -> AppError {
    AppError::with_details(
        AppErrorCode::CsvImportInvalid,
        "Tệp CSV cấu hình không hợp lệ.",
        serde_json::to_value(vec![CsvRowError {
            line: 0,
            column: None,
            field: None,
            reason: reason.into(),
        }])
        .unwrap_or(Value::Null),
    )
}

fn csv_import_row_error(message: impl Into<String>, errors: Vec<CsvRowError>) -> AppError {
    AppError::with_details(
        AppErrorCode::CsvImportInvalid,
        message,
        serde_json::to_value(errors).unwrap_or(Value::Null),
    )
}

fn csv_export_error(message: impl Into<String>) -> AppError {
    AppError::new(AppErrorCode::CsvExportFailed, message)
}

fn csv_row_error(
    line: u32,
    column: Option<&str>,
    field: Option<&str>,
    reason: impl Into<String>,
) -> CsvRowError {
    CsvRowError {
        line,
        column: column.map(str::to_string),
        field: field.map(str::to_string),
        reason: reason.into(),
    }
}

fn parse_csv_records(bytes: &[u8]) -> Result<(Vec<String>, Vec<(u32, Vec<String>)>), AppError> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| csv_import_file_error("Tệp CSV không phải UTF-8 hợp lệ."))?;
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);

    let mut reader = ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(text.as_bytes());

    let header_record = match reader.records().next() {
        Some(Ok(record)) => record,
        Some(Err(err)) => {
            return Err(csv_import_file_error(format!(
                "Không thể đọc dòng tiêu đề CSV: {err}"
            )))
        }
        None => return Err(csv_import_file_error("Tệp CSV không có dòng tiêu đề.")),
    };
    let header: Vec<String> = header_record
        .iter()
        .map(|cell| cell.trim().to_string())
        .collect();

    let mut rows = Vec::new();
    for record in reader.records() {
        let record = match record {
            Ok(record) => record,
            Err(err) => {
                let line = err
                    .position()
                    .map(|position| position.line() as u32)
                    .unwrap_or(1);
                return Err(csv_import_row_error(
                    "Tệp CSV cấu hình không hợp lệ.",
                    vec![csv_row_error(
                        line,
                        None,
                        None,
                        format!("Dòng CSV không đúng định dạng: {err}"),
                    )],
                ));
            }
        };
        let line = record
            .position()
            .map(|position| position.line() as u32)
            .unwrap_or(1);
        rows.push((line, record.iter().map(|cell| cell.trim().to_string()).collect()));
    }

    Ok((header, rows))
}

fn validate_header(header: &[String], expected: &[&str]) -> Result<(), AppError> {
    if header.len() == expected.len()
        && header
            .iter()
            .zip(expected.iter())
            .all(|(actual, wanted)| actual == wanted)
    {
        return Ok(());
    }
    Err(csv_import_row_error(
        "Tiêu đề CSV cấu hình không hợp lệ.",
        vec![csv_row_error(
            1,
            None,
            None,
            format!("Tiêu đề CSV phải là: {}.", expected.join(",")),
        )],
    ))
}

fn is_blank_row(cells: &[String]) -> bool {
    cells.iter().all(|cell| cell.trim().is_empty())
}

fn mapping_column_for_field(field: &str) -> &'static str {
    match field {
        MAPPING_FIELD_SHORT_NAME => MAPPING_CSV_HEADER[0],
        MAPPING_FIELD_FULL_NAME => MAPPING_CSV_HEADER[1],
        MAPPING_FIELD_ROLE => MAPPING_CSV_HEADER[2],
        _ => "",
    }
}

/// Parse and validate an employee mapping CSV file in memory.
pub fn parse_mappings_csv(bytes: &[u8]) -> Result<Vec<EmployeeMapping>, AppError> {
    let (header, rows) = parse_csv_records(bytes)?;
    validate_header(&header, &MAPPING_CSV_HEADER)?;

    let mut errors: Vec<CsvRowError> = Vec::new();
    let mut parsed: Vec<EmployeeMapping> = Vec::new();
    let mut seen_short_names: HashMap<String, u32> = HashMap::new();
    let column_count = MAPPING_CSV_HEADER.len();

    for (line, cells) in rows {
        if is_blank_row(&cells) {
            continue;
        }
        if cells.len() != column_count {
            errors.push(csv_row_error(
                line,
                None,
                None,
                format!(
                    "Dòng có {} cột; cần đúng {} cột ({}).",
                    cells.len(),
                    column_count,
                    MAPPING_CSV_HEADER.join(",")
                ),
            ));
            continue;
        }

        let short_name = cells[0].trim();
        let full_name = cells[1].trim();
        let role = cells[2].trim();
        let mut row_has_error = false;

        for issue in validate_mapping_fields(short_name, full_name) {
            row_has_error = true;
            errors.push(csv_row_error(
                line,
                Some(mapping_column_for_field(issue.field)),
                Some(issue.field),
                issue.reason,
            ));
        }

        if !short_name.is_empty() {
            let key = short_name_key(short_name);
            if let Some(first_line) = seen_short_names.get(&key) {
                row_has_error = true;
                errors.push(csv_row_error(
                    line,
                    Some(MAPPING_CSV_HEADER[0]),
                    Some(MAPPING_FIELD_SHORT_NAME),
                    duplicate_short_name_reason(&format!("dòng {first_line}")),
                ));
            } else {
                seen_short_names.insert(key, line);
            }
        }

        if !row_has_error {
            parsed.push(EmployeeMapping {
                short_name: short_name.to_string(),
                full_name: full_name.to_string(),
                role: role.to_string(),
            });
        }
    }

    if errors.is_empty() {
        Ok(parsed)
    } else {
        Err(csv_import_row_error(
            "Tệp CSV danh sách ánh xạ nhân sự không hợp lệ.",
            errors,
        ))
    }
}

/// Parse and validate a holiday CSV file in memory (sorted by date).
pub fn parse_holidays_csv(bytes: &[u8]) -> Result<Vec<Holiday>, AppError> {
    let (header, rows) = parse_csv_records(bytes)?;
    validate_header(&header, &HOLIDAY_CSV_HEADER)?;

    let mut errors: Vec<CsvRowError> = Vec::new();
    let mut parsed: Vec<Holiday> = Vec::new();
    let mut seen_dates: HashMap<NaiveDate, u32> = HashMap::new();
    let column_count = HOLIDAY_CSV_HEADER.len();

    for (line, cells) in rows {
        if is_blank_row(&cells) {
            continue;
        }
        if cells.len() != column_count {
            errors.push(csv_row_error(
                line,
                None,
                None,
                format!(
                    "Dòng có {} cột; cần đúng {} cột ({}).",
                    cells.len(),
                    column_count,
                    HOLIDAY_CSV_HEADER.join(",")
                ),
            ));
            continue;
        }

        let date_text = cells[0].trim();
        let name = cells[1].trim();
        let mut row_has_error = false;

        let date = if date_text.is_empty() {
            row_has_error = true;
            errors.push(csv_row_error(
                line,
                Some(HOLIDAY_CSV_HEADER[0]),
                Some(HOLIDAY_FIELD_DATE),
                "Ngày nghỉ lễ không được để trống.",
            ));
            None
        } else {
            match parse_iso_date_strict(date_text) {
                Some(date) => Some(date),
                None => {
                    row_has_error = true;
                    errors.push(csv_row_error(
                        line,
                        Some(HOLIDAY_CSV_HEADER[0]),
                        Some(HOLIDAY_FIELD_DATE),
                        format!("Ngày '{date_text}' không hợp lệ (cần YYYY-MM-DD và ngày có thật)."),
                    ));
                    None
                }
            }
        };

        if let Some(date) = date {
            if let Some(first_line) = seen_dates.get(&date) {
                row_has_error = true;
                errors.push(csv_row_error(
                    line,
                    Some(HOLIDAY_CSV_HEADER[0]),
                    Some(HOLIDAY_FIELD_DATE),
                    format!("Ngày {date} bị trùng với dòng {first_line}."),
                ));
            } else {
                seen_dates.insert(date, line);
            }
        }

        if name.is_empty() {
            row_has_error = true;
            errors.push(csv_row_error(
                line,
                Some(HOLIDAY_CSV_HEADER[1]),
                Some(HOLIDAY_FIELD_NAME),
                "Tên ngày lễ không được để trống.",
            ));
        }

        if let (false, Some(date)) = (row_has_error, date) {
            parsed.push(Holiday {
                date,
                name: name.to_string(),
            });
        }
    }

    if errors.is_empty() {
        parsed.sort_by_key(|holiday| holiday.date);
        Ok(parsed)
    } else {
        Err(csv_import_row_error(
            "Tệp CSV danh sách ngày lễ không hợp lệ.",
            errors,
        ))
    }
}

fn read_csv_file(csv_path: &Path) -> Result<Vec<u8>, AppError> {
    fs::read(csv_path).map_err(|err| {
        csv_import_file_error(format!(
            "Không thể đọc tệp CSV {}: {err}",
            csv_path.display()
        ))
    })
}

/// Import employee mappings from CSV and atomically replace the persisted store.
pub fn import_mappings_csv(
    csv_path: &Path,
    store_path: &Path,
) -> Result<Vec<EmployeeMapping>, AppError> {
    let bytes = read_csv_file(csv_path)?;
    let mappings = parse_mappings_csv(&bytes)?;
    // All rows validated; persist the complete replacement atomically.
    save_mappings(store_path, &mappings)
}

/// Import holidays from CSV and atomically replace the persisted store as v2.
pub fn import_holidays_csv(
    csv_path: &Path,
    store_path: &Path,
) -> Result<HolidayConfig, AppError> {
    let bytes = read_csv_file(csv_path)?;
    let holidays = parse_holidays_csv(&bytes)?;
    let config = HolidayConfig {
        version: HOLIDAY_CONFIG_VERSION,
        holidays,
    };
    crate::services::holiday_store::save_holiday_config(store_path, &config)
}

fn serialize_csv(header: &[&str], rows: &[Vec<String>]) -> Result<Vec<u8>, AppError> {
    let mut writer = WriterBuilder::new().from_writer(Vec::new());
    writer
        .write_record(header)
        .map_err(|err| csv_export_error(format!("Không thể tạo nội dung CSV: {err}")))?;
    for row in rows {
        writer
            .write_record(row)
            .map_err(|err| csv_export_error(format!("Không thể tạo nội dung CSV: {err}")))?;
    }
    let body = writer
        .into_inner()
        .map_err(|err| csv_export_error(format!("Không thể hoàn tất nội dung CSV: {err}")))?;

    let mut bytes = Vec::with_capacity(body.len() + CSV_ENCODING_BOM.len());
    bytes.extend_from_slice(CSV_ENCODING_BOM.as_bytes());
    bytes.extend_from_slice(&body);
    Ok(bytes)
}

fn publish_csv(path: &Path, bytes: &[u8]) -> Result<CsvExportResult, AppError> {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .ok_or_else(|| csv_export_error(format!("Đường dẫn CSV không hợp lệ: {}", path.display())))?;
    let directory = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    if !directory.is_dir() {
        return Err(csv_export_error(format!(
            "Thư mục đích không tồn tại hoặc không phải thư mục: {}",
            directory.display()
        )));
    }
    let published = publish_unique_file(directory, file_name, bytes)
        .map_err(|err| csv_export_error(err.message))?;
    Ok(CsvExportResult {
        path: published.path.to_string_lossy().into_owned(),
        file_name: published.file_name,
    })
}

/// Validate and export employee mappings to a UTF-8 BOM CSV without overwriting.
pub fn export_mappings_csv(
    path: &Path,
    mappings: &[EmployeeMapping],
) -> Result<CsvExportResult, AppError> {
    let normalized = validate_mappings(mappings)?;
    let rows: Vec<Vec<String>> = normalized
        .iter()
        .map(|mapping| {
            vec![
                mapping.short_name.clone(),
                mapping.full_name.clone(),
                mapping.role.clone(),
            ]
        })
        .collect();
    let bytes = serialize_csv(&MAPPING_CSV_HEADER, &rows)?;
    publish_csv(path, &bytes)
}

/// Validate and export holidays (sorted by date) to a UTF-8 BOM CSV without overwriting.
pub fn export_holidays_csv(
    path: &Path,
    holidays: &[Holiday],
) -> Result<CsvExportResult, AppError> {
    let normalized = validate_holidays(holidays)?;
    let rows: Vec<Vec<String>> = normalized
        .iter()
        .map(|holiday| vec![holiday.date.to_string(), holiday.name.clone()])
        .collect();
    let bytes = serialize_csv(&HOLIDAY_CSV_HEADER, &rows)?;
    publish_csv(path, &bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;

    use chrono::NaiveDate;
    use serde_json::json;
    use tempfile::tempdir;

    use crate::constants::settings_csv::{
        CSV_ENCODING_BOM, HOLIDAY_CSV_HEADER, MAPPING_CSV_HEADER,
    };
    use crate::error::{AppError, AppErrorCode};
    use crate::models::employee::EmployeeMapping;
    use crate::models::holiday::Holiday;

    fn mapping(short: &str, full: &str, role: &str) -> EmployeeMapping {
        EmployeeMapping {
            short_name: short.to_string(),
            full_name: full.to_string(),
            role: role.to_string(),
        }
    }

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn holiday(year: i32, month: u32, day: u32, name: &str) -> Holiday {
        Holiday {
            date: date(year, month, day),
            name: name.to_string(),
        }
    }

    fn row_errors(error: &AppError) -> Vec<serde_json::Value> {
        assert_eq!(error.code, AppErrorCode::CSV_IMPORT_INVALID);
        error
            .details
            .as_ref()
            .and_then(|details| details.as_array())
            .expect("CSV_IMPORT_INVALID details must be an array of CsvRowError")
            .clone()
    }

    fn assert_row_error(
        errors: &[serde_json::Value],
        line: u64,
        column: Option<&str>,
        field: Option<&str>,
    ) {
        assert!(
            errors.iter().any(|error| {
                error["line"] == json!(line)
                    && match column {
                        Some(expected) => error["column"] == json!(expected),
                        None => true,
                    }
                    && match field {
                        Some(expected) => error["field"] == json!(expected),
                        None => true,
                    }
                    && error["reason"]
                        .as_str()
                        .is_some_and(|reason| !reason.trim().is_empty())
            }),
            "expected a row error for line {line}, column {column:?}, field {field:?}; got {errors:?}"
        );
    }

    fn mapping_header() -> String {
        MAPPING_CSV_HEADER.join(",")
    }

    fn holiday_header() -> String {
        HOLIDAY_CSV_HEADER.join(",")
    }

    // ---------------------------------------------------------------------
    // Mapping CSV parsing
    // ---------------------------------------------------------------------

    #[test]
    fn parse_mappings_accepts_bom_and_rfc4180_quoted_values_and_trims_cells() {
        let content = format!(
            "{CSV_ENCODING_BOM}{}\n HungNV ,\"Nguyen, Viet Hung\", SE \nAnhQTV,\"Tran \"\"Quoc\"\" Anh\",\nMinhNV,\"Nguyen\nVan Minh\",Dev\n",
            mapping_header()
        );
        let parsed = parse_mappings_csv(content.as_bytes()).unwrap();
        assert_eq!(
            parsed,
            vec![
                mapping("HungNV", "Nguyen, Viet Hung", "SE"),
                mapping("AnhQTV", "Tran \"Quoc\" Anh", ""),
                mapping("MinhNV", "Nguyen\nVan Minh", "Dev"),
            ]
        );

        // UTF-8 without BOM is also accepted.
        let no_bom = format!("{}\nLanNTT,Nguyen Thi Lan,QA\n", mapping_header());
        let parsed_no_bom = parse_mappings_csv(no_bom.as_bytes()).unwrap();
        assert_eq!(
            parsed_no_bom,
            vec![mapping("LanNTT", "Nguyen Thi Lan", "QA")]
        );
    }

    #[test]
    fn parse_mappings_allows_empty_role_and_skips_fully_blank_lines_including_commas() {
        let content = format!(
            "{}\nHungNV,Nguyen Viet Hung,\n\n,,  \n   ,   ,   \n\nAnhQTV,Tran Quoc Anh,QA\n",
            mapping_header()
        );
        let parsed = parse_mappings_csv(content.as_bytes()).unwrap();
        assert_eq!(
            parsed,
            vec![
                mapping("HungNV", "Nguyen Viet Hung", ""),
                mapping("AnhQTV", "Tran Quoc Anh", "QA"),
            ]
        );
    }

    #[test]
    fn parse_mappings_rejects_wrong_missing_or_extra_headers_with_line_one() {
        let cases = [
            "full_name,short_name,role\nHungNV,Nguyen Viet Hung,SE\n",
            "short_name,full_name\nHungNV,Nguyen Viet Hung\n",
            "short_name,full_name,role,extra\nHungNV,Nguyen Viet Hung,SE,x\n",
        ];
        for content in cases {
            let error = parse_mappings_csv(content.as_bytes()).unwrap_err();
            let errors = row_errors(&error);
            assert!(
                errors.iter().any(|item| item["line"] == json!(1)),
                "wrong header must report line 1: {errors:?}"
            );
        }
    }

    #[test]
    fn parse_mappings_collects_required_invalid_character_and_duplicate_errors_with_line_column_field() {
        let content = format!(
            "{}\n,Nguyen Van A,SE\nTranB,,Dev\nBad/Name,User 3,QA\n'Quote,User4,QA\nTrail',User5,QA\nDup,User 1,SE\nDUP,User 999,SE\n",
            mapping_header()
        );
        let error = parse_mappings_csv(content.as_bytes()).unwrap_err();
        let errors = row_errors(&error);

        assert_row_error(&errors, 2, Some("short_name"), Some("shortName"));
        assert_row_error(&errors, 3, Some("full_name"), Some("fullName"));
        assert_row_error(&errors, 4, Some("short_name"), Some("shortName"));
        assert_row_error(&errors, 5, Some("short_name"), Some("shortName"));
        assert_row_error(&errors, 6, Some("short_name"), Some("shortName"));
        assert_row_error(&errors, 8, Some("short_name"), Some("shortName"));
        assert!(
            errors.len() >= 6,
            "all row errors should be collected, got {errors:?}"
        );

        let duplicate = errors
            .iter()
            .find(|item| item["line"] == json!(8))
            .and_then(|item| item["reason"].as_str())
            .unwrap_or_default();
        assert!(
            duplicate.contains('7'),
            "duplicate error should mention the original line: {duplicate}"
        );

        // Duplicate detection is case-insensitive and points to the duplicate line.
        let simple_duplicate = format!(
            "{}\nHungNV,User 1,SE\nhungnv,User 2,SE\n",
            mapping_header()
        );
        let dup_errors = row_errors(&parse_mappings_csv(simple_duplicate.as_bytes()).unwrap_err());
        assert_row_error(&dup_errors, 3, Some("short_name"), Some("shortName"));
    }

    #[test]
    fn parse_mappings_reports_invalid_utf8_as_file_level_error() {
        let bytes = [0xFF, 0xFE, 0x00, 0x80];
        let error = parse_mappings_csv(&bytes).unwrap_err();
        let errors = row_errors(&error);
        assert!(
            errors.iter().any(|item| item["line"] == json!(0)
                && item["reason"]
                    .as_str()
                    .is_some_and(|reason| !reason.trim().is_empty())),
            "invalid UTF-8 should be reported at line 0: {errors:?}"
        );
    }

    // ---------------------------------------------------------------------
    // Holiday CSV parsing
    // ---------------------------------------------------------------------

    #[test]
    fn parse_holidays_accepts_bom_quotes_and_skips_blank_lines() {
        let content = format!(
            "{CSV_ENCODING_BOM}{}\n2026-11-03,\"文化の日, lễ\"\n,\n   ,   \n2026-11-23,\"Tên \"\"đặc biệt\"\"\nXuống dòng\"\n",
            holiday_header()
        );
        let parsed = parse_holidays_csv(content.as_bytes()).unwrap();
        assert_eq!(
            parsed,
            vec![
                holiday(2026, 11, 3, "文化の日, lễ"),
                holiday(2026, 11, 23, "Tên \"đặc biệt\"\nXuống dòng"),
            ]
        );
    }

    #[test]
    fn parse_holidays_rejects_wrong_headers_at_line_one() {
        let cases = [
            "name,date\n2026-11-03,Lễ\n",
            "date\n2026-11-03\n",
            "date,name,extra\n2026-11-03,Lễ,x\n",
        ];
        for content in cases {
            let errors = row_errors(&parse_holidays_csv(content.as_bytes()).unwrap_err());
            assert!(
                errors.iter().any(|item| item["line"] == json!(1)),
                "wrong header must report line 1: {errors:?}"
            );
        }
    }

    #[test]
    fn parse_holidays_rejects_nonexistent_or_non_strict_dates_empty_name_and_duplicates() {
        let content = format!(
            "{}\n2026-02-30,Ngày không tồn tại\n2026/11/03,Sai định dạng\n2026-11-03,\n2026-11-04,Lễ hợp lệ\n2026-11-04,Trùng ngày\n",
            holiday_header()
        );
        let error = parse_holidays_csv(content.as_bytes()).unwrap_err();
        let errors = row_errors(&error);
        assert_row_error(&errors, 2, Some("date"), Some("date"));
        assert_row_error(&errors, 3, Some("date"), Some("date"));
        assert_row_error(&errors, 4, Some("name"), Some("name"));
        assert_row_error(&errors, 6, Some("date"), Some("date"));
        let duplicate = errors
            .iter()
            .find(|item| item["line"] == json!(6))
            .and_then(|item| item["reason"].as_str())
            .unwrap_or_default();
        assert!(
            duplicate.contains('5'),
            "duplicate holiday error should mention the original line: {duplicate}"
        );

        for bad_date in [
            "2026-2-03",
            "2026-11-3",
            "26-11-03",
            "2026-11-03T00:00:00",
            "2026-13-01",
        ] {
            let content = format!("{}\n{bad_date},Lễ\n", holiday_header());
            let errors = row_errors(&parse_holidays_csv(content.as_bytes()).unwrap_err());
            assert_row_error(&errors, 2, Some("date"), Some("date"));
        }
    }

    #[test]
    fn parse_holidays_reports_invalid_utf8_as_file_level_error() {
        let errors = row_errors(&parse_holidays_csv(&[0xC3, 0x28]).unwrap_err());
        assert!(errors.iter().any(|item| item["line"] == json!(0)));
    }

    // ---------------------------------------------------------------------
    // CSV export
    // ---------------------------------------------------------------------

    #[test]
    fn export_mappings_writes_bom_header_quotes_and_round_trips_without_overwriting() {
        let dir = tempdir().unwrap();
        let target = dir.path().join("employee_mappings.csv");
        let mappings = vec![
            mapping(" HungNV ", "Nguyen, Viet Hung", " SE "),
            mapping("AnhQTV", "Tran \"Quoc\" Anh", ""),
            mapping("MinhNV", "Nguyen\nVan Minh", "Dev"),
        ];

        let first = export_mappings_csv(&target, &mappings).unwrap();
        assert_eq!(first.file_name, "employee_mappings.csv");
        assert_eq!(first.path, target.to_string_lossy().into_owned());
        let first_bytes = fs::read(&target).unwrap();
        assert_eq!(&first_bytes[..3], &[0xEF, 0xBB, 0xBF]);
        let text = String::from_utf8(first_bytes.clone()).unwrap();
        assert_eq!(
            text.strip_prefix(CSV_ENCODING_BOM).unwrap().lines().next(),
            Some(mapping_header().as_str())
        );
        assert!(text.contains("\"Nguyen, Viet Hung\""));
        assert!(text.contains("\"Tran \"\"Quoc\"\" Anh\""));
        assert!(text.contains("\"Nguyen\nVan Minh\""));

        let round_trip = parse_mappings_csv(&first_bytes).unwrap();
        assert_eq!(
            round_trip,
            vec![
                mapping("HungNV", "Nguyen, Viet Hung", "SE"),
                mapping("AnhQTV", "Tran \"Quoc\" Anh", ""),
                mapping("MinhNV", "Nguyen\nVan Minh", "Dev"),
            ]
        );

        let second = export_mappings_csv(&target, &mappings).unwrap();
        let third = export_mappings_csv(&target, &mappings).unwrap();
        assert_eq!(second.file_name, "employee_mappings(1).csv");
        assert_eq!(third.file_name, "employee_mappings(2).csv");
        assert_ne!(second.path, first.path);
        assert_ne!(third.path, second.path);
        assert_eq!(fs::read(&target).unwrap(), first_bytes);
        assert!(Path::new(&second.path).exists());
        assert!(Path::new(&third.path).exists());
    }

    #[test]
    fn export_mappings_rejects_invalid_mappings_without_creating_a_file() {
        let dir = tempdir().unwrap();
        let target = dir.path().join("invalid_mappings.csv");
        let error = export_mappings_csv(
            &target,
            &[mapping("Bad/Name", "", "SE")],
        )
        .unwrap_err();
        assert_eq!(error.code, AppErrorCode::MAPPING_INVALID);
        assert!(!target.exists());
        assert_eq!(
            fs::read_dir(dir.path()).unwrap().count(),
            0,
            "no partial output file may be created"
        );
    }

    #[test]
    fn export_holidays_sorts_by_date_writes_bom_round_trips_and_publishes_unique_names() {
        let dir = tempdir().unwrap();
        let target = dir.path().join("holidays.csv");
        let holidays = vec![
            holiday(2026, 11, 23, "勤労感謝の日"),
            holiday(2026, 11, 3, "文化の日, lễ"),
        ];

        let first = export_holidays_csv(&target, &holidays).unwrap();
        assert_eq!(first.file_name, "holidays.csv");
        let bytes = fs::read(&target).unwrap();
        assert_eq!(&bytes[..3], &[0xEF, 0xBB, 0xBF]);
        let text = String::from_utf8(bytes.clone()).unwrap();
        assert_eq!(
            text.strip_prefix(CSV_ENCODING_BOM).unwrap().lines().next(),
            Some(holiday_header().as_str())
        );
        let parsed = parse_holidays_csv(&bytes).unwrap();
        assert_eq!(
            parsed,
            vec![
                holiday(2026, 11, 3, "文化の日, lễ"),
                holiday(2026, 11, 23, "勤労感謝の日"),
            ]
        );
        let first_content = fs::read_to_string(&target).unwrap();
        assert!(first_content.find("2026-11-03").unwrap() < first_content.find("2026-11-23").unwrap());

        let second = export_holidays_csv(&target, &holidays).unwrap();
        let third = export_holidays_csv(&target, &holidays).unwrap();
        assert_eq!(second.file_name, "holidays(1).csv");
        assert_eq!(third.file_name, "holidays(2).csv");
        assert_eq!(fs::read_to_string(&target).unwrap(), first_content);
    }

    #[test]
    fn export_holidays_rejects_invalid_or_duplicate_data_without_creating_a_file() {
        let dir = tempdir().unwrap();
        let target = dir.path().join("invalid_holidays.csv");
        for holidays in [
            vec![holiday(2026, 11, 3, "")],
            vec![
                holiday(2026, 11, 3, "A"),
                holiday(2026, 11, 3, "B"),
            ],
        ] {
            let error = export_holidays_csv(&target, &holidays).unwrap_err();
            assert_eq!(error.code, AppErrorCode::HOLIDAY_CONFIG_INVALID);
            assert!(!target.exists());
            assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
        }
    }

    #[test]
    fn export_write_failure_returns_csv_export_failed() {
        let dir = tempdir().unwrap();
        let missing_parent = dir.path().join("missing").join("mappings.csv");
        let error = export_mappings_csv(
            &missing_parent,
            &[mapping("HungNV", "Nguyen Viet Hung", "SE")],
        )
        .unwrap_err();
        assert_eq!(error.code, AppErrorCode::CSV_EXPORT_FAILED);
        assert!(!missing_parent.exists());
    }

    #[test]
    fn import_error_does_not_touch_existing_store_file() {
        let dir = tempdir().unwrap();
        let csv_path = dir.path().join("bad.csv");
        let store_path = dir.path().join("employee_mappings.json");
        let original = r#"[{"shortName":"HungNV","fullName":"Nguyen Viet Hung","role":"SE"}]"#;
        fs::write(&store_path, original).unwrap();
        fs::write(
            &csv_path,
            format!("{}\n,Nguyen Van A,SE\n", mapping_header()),
        )
        .unwrap();

        let error = import_mappings_csv(&csv_path, &store_path).unwrap_err();
        assert_eq!(error.code, AppErrorCode::CSV_IMPORT_INVALID);
        assert_eq!(fs::read_to_string(&store_path).unwrap(), original);
        assert_eq!(
            fs::read_dir(dir.path()).unwrap().count(),
            2,
            "no temporary store files may be left behind"
        );
    }

    #[test]
    fn import_mappings_replaces_store_atomically() {
        let dir = tempdir().unwrap();
        let csv_path = dir.path().join("mappings.csv");
        let store_path = dir.path().join("employee_mappings.json");
        fs::write(
            &store_path,
            r#"[{"shortName":"Old","fullName":"Old User","role":"SE"}]"#,
        )
        .unwrap();
        fs::write(
            &csv_path,
            format!(
                "{}\nHungNV,\"Nguyen, Viet Hung\",SE\nAnhQTV,Tran Quoc Anh,\n",
                mapping_header()
            ),
        )
        .unwrap();

        let imported = import_mappings_csv(&csv_path, &store_path).unwrap();
        assert_eq!(
            imported,
            vec![
                mapping("HungNV", "Nguyen, Viet Hung", "SE"),
                mapping("AnhQTV", "Tran Quoc Anh", ""),
            ]
        );
        let stored = fs::read_to_string(&store_path).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&stored).unwrap();
        assert!(parsed.is_array());
        assert_eq!(parsed.as_array().unwrap().len(), 2);
        assert_eq!(parsed[0]["shortName"], json!("HungNV"));
        assert_eq!(parsed[1]["role"], json!(""));
        assert_eq!(
            fs::read_dir(dir.path()).unwrap().count(),
            2,
            "only the CSV and store files may remain"
        );
    }

    #[test]
    fn import_holidays_csv_sorts_replaces_store_as_v2_and_keeps_original_on_error() {
        let dir = tempdir().unwrap();
        let csv_path = dir.path().join("holidays.csv");
        let store_path = dir.path().join("holiday_config.json");
        fs::write(
            &store_path,
            r#"{"holidays":["2026-01-01"]}"#,
        )
        .unwrap();
        fs::write(
            &csv_path,
            format!(
                "{}\n2026-11-23,勤労感謝の日\n2026-11-03,\"文化の日, lễ\"\n",
                holiday_header()
            ),
        )
        .unwrap();

        let imported = import_holidays_csv(&csv_path, &store_path).unwrap();
        assert_eq!(
            imported.holidays,
            vec![
                holiday(2026, 11, 3, "文化の日, lễ"),
                holiday(2026, 11, 23, "勤労感謝の日"),
            ]
        );
        let raw: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&store_path).unwrap()).unwrap();
        assert_eq!(raw["version"], json!(2));
        assert_eq!(raw["holidays"][0]["date"], json!("2026-11-03"));
        assert_eq!(raw["holidays"][0]["name"], json!("文化の日, lễ"));

        let valid_store = fs::read_to_string(&store_path).unwrap();
        fs::write(
            &csv_path,
            format!("{}\n2026-02-30,Ngày không tồn tại\n", holiday_header()),
        )
        .unwrap();
        let error = import_holidays_csv(&csv_path, &store_path).unwrap_err();
        assert_eq!(error.code, AppErrorCode::CSV_IMPORT_INVALID);
        assert_eq!(fs::read_to_string(&store_path).unwrap(), valid_store);
    }
}
