//! Normalize total-row `SUM` formulas on the in-memory workbook copy.
//!
//! Templates may still contain fixed ranges such as `SUM(D6:D28)` or
//! `SUM(D9:D49)`. After the writers build a workbook, this pass scans the
//! summary sheet and every `TimeSheet_*` sheet and rewrites pure `SUM(range)`
//! formulas below the first data row to span from the first data row to the
//! row immediately above the formula row (`contracts/excel-output-contract.md`
//! section 3).

use umya_spreadsheet::Workbook;

use crate::constants::excel_layout::summary::SUMMARY_FIRST_EMPLOYEE_ROW;
use crate::constants::excel_layout::timesheet::TIMESHEET_FIRST_DAY_ROW;
use crate::constants::sheets::{SHEET_SUMMARY, SHEET_TIMESHEET_PREFIX};
use crate::excel::workbook_utils::{col_letter_from_index, parse_cell_coord};

/// Normalize total-row `SUM` formulas across the summary and timesheet sheets.
///
/// Only pure `SUM(range)` formulas on rows below the first data row are
/// rewritten; other formulas and unrelated sheets are left untouched.
pub fn normalize_workbook(workbook: &mut Workbook) {
    let sheet_names: Vec<String> = workbook
        .sheet_collection()
        .iter()
        .map(|sheet| sheet.name().to_string())
        .collect();

    for sheet_name in sheet_names {
        let first_data_row = if sheet_name == SHEET_SUMMARY {
            SUMMARY_FIRST_EMPLOYEE_ROW
        } else if sheet_name.starts_with(SHEET_TIMESHEET_PREFIX) {
            TIMESHEET_FIRST_DAY_ROW
        } else {
            continue;
        };

        let Ok(sheet) = workbook.sheet_by_name_mut(&sheet_name) else {
            continue;
        };

        let rewrites: Vec<(String, String)> = sheet
            .cells()
            .iter()
            .filter_map(|cell| {
                if !cell.is_formula() {
                    return None;
                }
                let coordinate = cell.coordinate();
                let row = coordinate.row_num();
                if row <= first_data_row {
                    return None;
                }
                let rewritten =
                    rewrite_sum_formula(cell.formula(), row, first_data_row)?;
                Some((coordinate.get_coordinate(), rewritten))
            })
            .collect();

        for (coordinate, formula) in rewrites {
            sheet.cell_mut(coordinate.as_str()).set_formula(formula);
        }
    }
}

fn rewrite_sum_formula(formula: &str, total_row: u32, first_data_row: u32) -> Option<String> {
    let trimmed = formula.trim();
    let body = trimmed.strip_prefix('=').unwrap_or(trimmed);
    let upper = body.to_ascii_uppercase();
    if !upper.starts_with("SUM(") || !body.ends_with(')') {
        return None;
    }
    let inner = body.get(4..body.len() - 1)?.trim();
    let (start, end) = inner.split_once(':')?;
    let (start_col, _) = parse_cell_coord(start.trim())?;
    let (end_col, _) = parse_cell_coord(end.trim())?;
    if start_col != end_col {
        return None;
    }
    let column = col_letter_from_index(start_col);
    let last_row = total_row.saturating_sub(1);
    Some(format!(
        "SUM({column}{first_data_row}:{column}{last_row})"
    ))
}

#[cfg(test)]
mod tests {
    use super::normalize_workbook;
    use crate::constants::sheets::{SHEET_SUMMARY, SHEET_TIMESHEET_PREFIX};
    use umya_spreadsheet::{new_file, Workbook};

    fn formula(workbook: &Workbook, sheet_name: &str, coord: &str) -> String {
        workbook
            .sheet_by_name(sheet_name)
            .expect("sheet exists")
            .cell(coord)
            .map(|cell| cell.formula().to_string())
            .unwrap_or_default()
    }

    fn sheet_formulas(workbook: &Workbook, sheet_name: &str) -> Vec<(String, String)> {
        workbook
            .sheet_by_name(sheet_name)
            .expect("sheet exists")
            .cells()
            .iter()
            .filter(|cell| cell.is_formula())
            .map(|cell| {
                (
                    cell.coordinate().get_coordinate(),
                    cell.formula().to_string(),
                )
            })
            .collect()
    }

    #[test]
    fn normalizes_summary_total_sum_formulas_and_keeps_other_formulas() {
        let mut workbook = new_file();
        workbook.set_sheet_name(0, SHEET_SUMMARY).unwrap();

        {
            let summary = workbook.sheet_by_name_mut(SHEET_SUMMARY).unwrap();
            // Employee row: non-SUM arithmetic must stay intact.
            summary.cell_mut("I9").set_formula("E9+F9+G9");
            // Total row for 1 employee: t = 9 + 1 = 10 -> range D9:D9.
            summary.cell_mut("D10").set_formula("SUM(D9:D28)");
            summary.cell_mut("E10").set_formula("SUM(E9:E50)");
            summary.cell_mut("F10").set_formula("SUM(F9:F28)");
            summary.cell_mut("G10").set_formula("SUM(G9:G28)");
            summary.cell_mut("H10").set_formula("SUM(H9:H28)");
            summary.cell_mut("I10").set_formula("SUM(I9:I28)");
            summary.cell_mut("J10").set_formula("SUM(J9:J28)");
            // Non-SUM formulas on the total row must not be rewritten.
            summary.cell_mut("K10").set_formula("IF((D10+G10)>0,I10/(D10+G10),0)");
            summary
                .cell_mut("M10")
                .set_formula(r#"COUNTIF(M9:M28,"*要警戒*")"#);
            // Total row for 3 employees: t = 9 + 3 = 12 -> range ends at 11.
            summary.cell_mut("D12").set_formula("SUM(D9:D48)");
        }

        normalize_workbook(&mut workbook);

        assert_eq!(formula(&workbook, SHEET_SUMMARY, "I9"), "E9+F9+G9");
        for column in ["D", "E", "F", "G", "H", "I", "J"] {
            assert_eq!(
                formula(&workbook, SHEET_SUMMARY, &format!("{column}10")),
                format!("SUM({column}9:{column}9)")
            );
        }
        assert_eq!(formula(&workbook, SHEET_SUMMARY, "D12"), "SUM(D9:D11)");
        assert_eq!(
            formula(&workbook, SHEET_SUMMARY, "K10"),
            "IF((D10+G10)>0,I10/(D10+G10),0)"
        );
        assert_eq!(
            formula(&workbook, SHEET_SUMMARY, "M10"),
            r#"COUNTIF(M9:M28,"*要警戒*")"#
        );
    }

    #[test]
    fn normalizes_every_timesheet_sheet_total_row_with_absolute_refs() {
        let mut workbook = new_file();
        workbook.set_sheet_name(0, SHEET_SUMMARY).unwrap();
        workbook
            .new_sheet(format!("{SHEET_TIMESHEET_PREFIX}HungNV"))
            .unwrap();
        workbook
            .new_sheet(format!("{SHEET_TIMESHEET_PREFIX}AnhQTV"))
            .unwrap();
        workbook.new_sheet("Notes").unwrap();

        {
            let hung = workbook
                .sheet_by_name_mut(&format!("{SHEET_TIMESHEET_PREFIX}HungNV"))
                .unwrap();
            // Day row arithmetic is outside the total row and stays unchanged.
            hung.cell_mut("H6").set_formula("D6+E6+F6");
            // Total row for 5 days: t = 6 + 5 = 11 -> range D6:D10.
            hung.cell_mut("D11").set_formula("SUM(D6:D28)");
            hung.cell_mut("E11").set_formula("SUM($E$6:$E$28)");
            hung.cell_mut("F11").set_formula("SUM($F6:F28)");
            hung.cell_mut("G11").set_formula("SUM(G6:G28)");
            hung.cell_mut("H11").set_formula("SUM(H6:H49)");
            hung.cell_mut("I11").set_formula("SUM(I6:I28)");
        }
        {
            let anh = workbook
                .sheet_by_name_mut(&format!("{SHEET_TIMESHEET_PREFIX}AnhQTV"))
                .unwrap();
            // Total row for 2 days: t = 6 + 2 = 8 -> range D6:D7.
            anh.cell_mut("D8").set_formula("SUM(D6:D28)");
            anh.cell_mut("E8").set_formula("SUM($E$6:$E$28)");
        }
        {
            let notes = workbook.sheet_by_name_mut("Notes").unwrap();
            notes.cell_mut("A1").set_formula("SUM(D6:D28)");
        }

        normalize_workbook(&mut workbook);

        assert_eq!(
            formula(&workbook, &format!("{SHEET_TIMESHEET_PREFIX}HungNV"), "H6"),
            "D6+E6+F6"
        );
        for column in ["D", "E", "F", "G", "H", "I"] {
            assert_eq!(
                formula(
                    &workbook,
                    &format!("{SHEET_TIMESHEET_PREFIX}HungNV"),
                    &format!("{column}11")
                ),
                format!("SUM({column}6:{column}10)")
            );
        }
        assert_eq!(
            formula(&workbook, &format!("{SHEET_TIMESHEET_PREFIX}AnhQTV"), "D8"),
            "SUM(D6:D7)"
        );
        assert_eq!(
            formula(&workbook, &format!("{SHEET_TIMESHEET_PREFIX}AnhQTV"), "E8"),
            "SUM(E6:E7)"
        );
        assert_eq!(formula(&workbook, "Notes", "A1"), "SUM(D6:D28)");

        for (coord, text) in sheet_formulas(&workbook, &format!("{SHEET_TIMESHEET_PREFIX}HungNV")) {
            assert!(
                !text.contains("D6:D28") && !text.contains("F6:F28"),
                "legacy fixed range remained at {coord}: {text}"
            );
        }
    }
}
