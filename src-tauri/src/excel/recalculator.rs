//! In-process Excel formula recalculation for the report template.

use std::collections::{HashMap, HashSet};

use umya_spreadsheet::{CellRawValue, Workbook};

use crate::error::{AppError, AppErrorCode};
use crate::excel::formula_ast::{
    parse_formula, BinaryOp, Expr, UnaryOp,
};

/// Evaluated value of a cell (the cached value written into the XLSX).
#[derive(Debug, Clone, PartialEq)]
pub enum EvaluatedValue {
    Number(f64),
    Text(String),
    Bool(bool),
    Blank,
}

impl EvaluatedValue {
    pub fn as_number(&self) -> Option<f64> {
        match self {
            Self::Number(value) => Some(*value),
            _ => None,
        }
    }
}

/// Recalculation output: cached values for every formula cell + cell count.
#[derive(Debug, Clone, Default)]
pub struct RecalcOutput {
    pub values: HashMap<(String, u32, u32), EvaluatedValue>,
    pub recalculated_cells: u32,
}

type CellKey = (String, u32, u32);

/// Recalculate every formula cell in the workbook, resolving cross-sheet
/// references and detecting cycles / unsupported formulas.
pub fn recalculate_workbook(workbook: &Workbook) -> Result<RecalcOutput, AppError> {
    let mut formula_cells: Vec<(CellKey, String)> = Vec::new();
    for sheet in workbook.sheet_collection() {
        let sheet_name = sheet.name().to_string();
        for cell in sheet.cells() {
            if cell.is_formula() {
                let formula = cell.formula().to_string();
                let coordinate = cell.coordinate();
                formula_cells.push((
                    (sheet_name.clone(), coordinate.col_num(), coordinate.row_num()),
                    formula,
                ));
            }
        }
    }

    // Parse all formulas upfront so unsupported syntax fails deterministically.
    let mut parsed: HashMap<CellKey, Expr> = HashMap::new();
    for (key, formula) in formula_cells {
        let expr = parse_formula(&formula)?;
        parsed.insert(key, expr);
    }

    let mut evaluator = Evaluator {
        workbook,
        parsed: &parsed,
        cache: HashMap::new(),
        visiting: HashSet::new(),
    };

    let keys: Vec<CellKey> = parsed.keys().cloned().collect();
    for key in keys {
        evaluator.evaluate_formula_key(&key)?;
    }

    let recalculated_cells = evaluator.cache.len() as u32;
    Ok(RecalcOutput {
        values: evaluator.cache,
        recalculated_cells,
    })
}

fn calc_error(message: impl Into<String>) -> AppError {
    AppError::new(AppErrorCode::RecalculationFailed, message.into())
}

struct Evaluator<'a> {
    workbook: &'a Workbook,
    parsed: &'a HashMap<CellKey, Expr>,
    cache: HashMap<CellKey, EvaluatedValue>,
    visiting: HashSet<CellKey>,
}

impl<'a> Evaluator<'a> {
    fn evaluate_formula_key(&mut self, key: &CellKey) -> Result<EvaluatedValue, AppError> {
        if let Some(value) = self.cache.get(key) {
            return Ok(value.clone());
        }
        if self.visiting.contains(key) {
            return Err(calc_error(format!(
                "Phát hiện tham chiếu vòng tại sheet {} ô ({}, {}).",
                key.0, key.2, key.1
            )));
        }
        let Some(expr) = self.parsed.get(key).cloned() else {
            return Err(calc_error(format!(
                "Không tìm thấy công thức tại sheet {} ô ({}, {}).",
                key.0, key.2, key.1
            )));
        };
        self.visiting.insert(key.clone());
        let result = self.eval_expr(&expr, &key.0);
        self.visiting.remove(key);
        let value = result?;
        self.cache.insert(key.clone(), value.clone());
        Ok(value)
    }

    fn sheet_exists(&self, sheet: &str) -> bool {
        self.workbook.sheet_by_name(sheet).is_ok()
    }

    fn cell_value(&mut self, sheet: &str, col: u32, row: u32) -> Result<EvaluatedValue, AppError> {
        if !self.sheet_exists(sheet) {
            return Err(calc_error(format!(
                "Công thức tham chiếu tới sheet không tồn tại: '{sheet}'."
            )));
        }
        let key = (sheet.to_string(), col, row);
        if self.parsed.contains_key(&key) {
            return self.evaluate_formula_key(&key);
        }
        let worksheet = self
            .workbook
            .sheet_by_name(sheet)
            .map_err(|_| calc_error(format!("Không đọc được sheet '{sheet}'.")))?;
        let Some(cell) = worksheet.cell((col, row)) else {
            return Ok(EvaluatedValue::Blank);
        };
        Ok(match cell.raw_value() {
            CellRawValue::Numeric(value) => EvaluatedValue::Number(*value),
            CellRawValue::String(text) => EvaluatedValue::Text(text.to_string()),
            CellRawValue::RichText(text) => EvaluatedValue::Text(text.text().into_owned()),
            CellRawValue::Lazy(text) => EvaluatedValue::Text(text.to_string()),
            CellRawValue::Bool(value) => EvaluatedValue::Bool(*value),
            CellRawValue::Error(err) => {
                return Err(calc_error(format!(
                    "Sheet '{sheet}' ô ({col}, {row}) chứa lỗi ô: {err}."
                )))
            }
            CellRawValue::Empty => EvaluatedValue::Blank,
        })
    }

    fn eval_expr(&mut self, expr: &Expr, current_sheet: &str) -> Result<EvaluatedValue, AppError> {
        match expr {
            Expr::Number(value) => Ok(EvaluatedValue::Number(*value)),
            Expr::Text(value) => Ok(EvaluatedValue::Text(value.clone())),
            Expr::Bool(value) => Ok(EvaluatedValue::Bool(*value)),
            Expr::CellRef { sheet, col, row } => {
                let target = sheet.as_deref().unwrap_or(current_sheet);
                self.cell_value(target, *col, *row)
            }
            Expr::RangeRef { .. } => Err(calc_error(
                "Tham chiếu vùng chỉ được hỗ trợ trong SUM/COUNTIF/OR.",
            )),
            Expr::Unary { op, expr } => {
                let value = self.eval_expr(expr, current_sheet)?;
                let number = to_number(&value)?;
                Ok(EvaluatedValue::Number(match op {
                    UnaryOp::Plus => number,
                    UnaryOp::Minus => -number,
                }))
            }
            Expr::Binary { op, left, right } => {
                let left_value = self.eval_expr(left, current_sheet)?;
                let right_value = self.eval_expr(right, current_sheet)?;
                eval_binary(*op, &left_value, &right_value)
            }
            Expr::Call { name, args } => self.eval_call(name, args, current_sheet),
        }
    }

    fn expand_range(
        &mut self,
        sheet: &str,
        start_col: u32,
        start_row: u32,
        end_col: u32,
        end_row: u32,
    ) -> Result<Vec<EvaluatedValue>, AppError> {
        if !self.sheet_exists(sheet) {
            return Err(calc_error(format!(
                "Công thức tham chiếu tới sheet không tồn tại: '{sheet}'."
            )));
        }
        let count = (end_col - start_col + 1) as u64 * (end_row - start_row + 1) as u64;
        if count > 500_000 {
            return Err(calc_error("Vùng tham chiếu công thức quá lớn."));
        }
        let mut values = Vec::new();
        for row in start_row..=end_row {
            for col in start_col..=end_col {
                values.push(self.cell_value(sheet, col, row)?);
            }
        }
        Ok(values)
    }

    fn eval_call(
        &mut self,
        name: &str,
        args: &[Expr],
        current_sheet: &str,
    ) -> Result<EvaluatedValue, AppError> {
        match name {
            "SUM" => {
                let mut total = 0.0;
                for arg in args {
                    let values = self.eval_argument_values(arg, current_sheet)?;
                    for value in values {
                        if let EvaluatedValue::Number(number) = value {
                            total += number;
                        }
                    }
                }
                Ok(EvaluatedValue::Number(total))
            }
            "IF" => {
                if args.len() < 2 || args.len() > 3 {
                    return Err(AppError::new(
                        AppErrorCode::FormulaUnsupported,
                        "Hàm IF cần 2 hoặc 3 đối số.",
                    ));
                }
                let condition = self.eval_expr(&args[0], current_sheet)?;
                if is_truthy(&condition)? {
                    self.eval_expr(&args[1], current_sheet)
                } else if args.len() == 3 {
                    self.eval_expr(&args[2], current_sheet)
                } else {
                    Ok(EvaluatedValue::Bool(false))
                }
            }
            "OR" => {
                for arg in args {
                    let values = self.eval_argument_values(arg, current_sheet)?;
                    for value in values {
                        if is_truthy(&value)? {
                            return Ok(EvaluatedValue::Bool(true));
                        }
                    }
                }
                Ok(EvaluatedValue::Bool(false))
            }
            "COUNTIF" => {
                if args.len() != 2 {
                    return Err(AppError::new(
                        AppErrorCode::FormulaUnsupported,
                        "Hàm COUNTIF cần đúng 2 đối số.",
                    ));
                }
                let values = self.eval_argument_values(&args[0], current_sheet)?;
                let criteria_value = self.eval_expr(&args[1], current_sheet)?;
                let criteria = value_to_text(&criteria_value);
                let mut count = 0u32;
                for value in values {
                    if matches_criteria(&value, &criteria) {
                        count += 1;
                    }
                }
                Ok(EvaluatedValue::Number(f64::from(count)))
            }
            _ => Err(AppError::new(
                AppErrorCode::FormulaUnsupported,
                format!("Hàm '{name}' không được hỗ trợ."),
            )),
        }
    }

    fn eval_argument_values(
        &mut self,
        arg: &Expr,
        current_sheet: &str,
    ) -> Result<Vec<EvaluatedValue>, AppError> {
        match arg {
            Expr::RangeRef {
                sheet,
                start_col,
                start_row,
                end_col,
                end_row,
            } => {
                let target = sheet.as_deref().unwrap_or(current_sheet);
                self.expand_range(target, *start_col, *start_row, *end_col, *end_row)
            }
            other => Ok(vec![self.eval_expr(other, current_sheet)?]),
        }
    }
}

fn to_number(value: &EvaluatedValue) -> Result<f64, AppError> {
    match value {
        EvaluatedValue::Number(number) => Ok(*number),
        EvaluatedValue::Blank => Ok(0.0),
        EvaluatedValue::Bool(flag) => Ok(if *flag { 1.0 } else { 0.0 }),
        EvaluatedValue::Text(text) => text.trim().parse::<f64>().map_err(|_| {
            calc_error(format!(
                "Không thể chuyển chuỗi '{text}' sang số khi tính công thức."
            ))
        }),
    }
}

fn is_truthy(value: &EvaluatedValue) -> Result<bool, AppError> {
    match value {
        EvaluatedValue::Bool(flag) => Ok(*flag),
        EvaluatedValue::Number(number) => Ok(*number != 0.0),
        EvaluatedValue::Blank => Ok(false),
        EvaluatedValue::Text(text) => {
            if text.eq_ignore_ascii_case("TRUE") {
                Ok(true)
            } else if text.eq_ignore_ascii_case("FALSE") {
                Ok(false)
            } else if let Ok(number) = text.trim().parse::<f64>() {
                Ok(number != 0.0)
            } else {
                Ok(!text.is_empty())
            }
        }
    }
}

pub fn format_evaluated_number(value: f64) -> String {
    if !value.is_finite() {
        return "0".to_string();
    }
    let normalized = if value == 0.0 { 0.0 } else { value };
    // Round tiny floating-point noise to 12 decimals for stable cached values.
    let rounded = (normalized * 1e12).round() / 1e12;
    let normalized = if rounded == 0.0 { 0.0 } else { rounded };
    let text = format!("{normalized}");
    if text.contains('e') || text.contains('E') {
        format!("{normalized:.12}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    } else {
        text
    }
}

fn value_to_text(value: &EvaluatedValue) -> String {
    match value {
        EvaluatedValue::Number(number) => format_evaluated_number(*number),
        EvaluatedValue::Text(text) => text.clone(),
        EvaluatedValue::Bool(flag) => {
            if *flag {
                "TRUE".to_string()
            } else {
                "FALSE".to_string()
            }
        }
        EvaluatedValue::Blank => String::new(),
    }
}

fn compare_values(left: &EvaluatedValue, right: &EvaluatedValue) -> std::cmp::Ordering {
    if let (Some(a), Some(b)) = (to_number_opt(left), to_number_opt(right)) {
        return a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal);
    }
    let left_text = value_to_text(left).to_lowercase();
    let right_text = value_to_text(right).to_lowercase();
    left_text.cmp(&right_text)
}

fn to_number_opt(value: &EvaluatedValue) -> Option<f64> {
    match value {
        EvaluatedValue::Number(number) => Some(*number),
        EvaluatedValue::Blank => Some(0.0),
        EvaluatedValue::Bool(flag) => Some(if *flag { 1.0 } else { 0.0 }),
        EvaluatedValue::Text(text) => text.trim().parse::<f64>().ok(),
    }
}

fn eval_binary(
    op: BinaryOp,
    left: &EvaluatedValue,
    right: &EvaluatedValue,
) -> Result<EvaluatedValue, AppError> {
    match op {
        BinaryOp::Concat => Ok(EvaluatedValue::Text(format!(
            "{}{}",
            value_to_text(left),
            value_to_text(right)
        ))),
        BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
            let ordering = compare_values(left, right);
            let result = match op {
                BinaryOp::Eq => ordering == std::cmp::Ordering::Equal,
                BinaryOp::Ne => ordering != std::cmp::Ordering::Equal,
                BinaryOp::Lt => ordering == std::cmp::Ordering::Less,
                BinaryOp::Le => ordering != std::cmp::Ordering::Greater,
                BinaryOp::Gt => ordering == std::cmp::Ordering::Greater,
                BinaryOp::Ge => ordering != std::cmp::Ordering::Less,
                _ => unreachable!(),
            };
            Ok(EvaluatedValue::Bool(result))
        }
        BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div => {
            let a = to_number(left)?;
            let b = to_number(right)?;
            let result = match op {
                BinaryOp::Add => a + b,
                BinaryOp::Sub => a - b,
                BinaryOp::Mul => a * b,
                BinaryOp::Div => {
                    if b == 0.0 {
                        return Err(calc_error("Công thức chia cho 0."));
                    }
                    a / b
                }
                _ => unreachable!(),
            };
            if !result.is_finite() {
                return Err(calc_error("Kết quả công thức không hữu hạn."));
            }
            Ok(EvaluatedValue::Number(result))
        }
    }
}

fn wildcard_match(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.to_lowercase().chars().collect();
    let text: Vec<char> = text.to_lowercase().chars().collect();
    let (mut p, mut t) = (0usize, 0usize);
    let mut star_index: Option<usize> = None;
    let mut match_index = 0usize;

    while t < text.len() {
        if p < pattern.len() && (pattern[p] == '?' || pattern[p] == text[t]) {
            p += 1;
            t += 1;
        } else if p < pattern.len() && pattern[p] == '*' {
            star_index = Some(p);
            match_index = t;
            p += 1;
        } else if let Some(star) = star_index {
            p = star + 1;
            match_index += 1;
            t = match_index;
        } else {
            return false;
        }
    }
    while p < pattern.len() && pattern[p] == '*' {
        p += 1;
    }
    p == pattern.len()
}

fn matches_criteria(value: &EvaluatedValue, criteria: &str) -> bool {
    if criteria.contains('*') || criteria.contains('?') {
        return wildcard_match(criteria, &value_to_text(value));
    }
    compare_values(value, &EvaluatedValue::Text(criteria.to_string()))
        == std::cmp::Ordering::Equal
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::sheets::{SHEET_DASHBOARD, SHEET_SUMMARY};
    use umya_spreadsheet::new_file;

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() <= 1e-9,
            "expected {expected}, got {actual}"
        );
    }

    fn build_workbook() -> Workbook {
        let mut book = new_file();
        book.set_sheet_name(0, SHEET_SUMMARY).unwrap();
        book.new_sheet(SHEET_DASHBOARD).unwrap();
        book.new_sheet("TimeSheet_A").unwrap();

        let ts = book.sheet_by_name_mut("TimeSheet_A").unwrap();
        ts.cell_mut("D6").set_value_number(8.0);
        ts.cell_mut("E6").set_value_number(1.5);
        ts.cell_mut("H6").set_formula("D6+E6+F6");
        ts.cell_mut("D7").set_value_number(1.0);
        ts.cell_mut("H7").set_formula("D7+E7+F7");
        ts.cell_mut("H8").set_formula("SUM(H6:H7)");
        ts.cell_mut("M6").set_value("【要警戒 / Cảnh báo】");
        ts.cell_mut("M7").set_value("【健全 / Tốt】");

        let summary = book.sheet_by_name_mut(SHEET_SUMMARY).unwrap();
        summary.cell_mut("C5").set_value_number(8.0);
        summary.cell_mut("M5").set_value_number(0.75);
        summary.cell_mut("H5").set_value_number(20.0);
        summary.cell_mut("D9").set_formula("=$H$5*$C$5-1.5");
        summary.cell_mut("E9").set_formula("=TimeSheet_A!$H$8");
        summary.cell_mut("I9").set_formula("=E9+0");
        summary.cell_mut("J9").set_formula("=I9/$C$5");
        summary.cell_mut("K9").set_formula("=IF((D9)>0,I9/(D9),0)");
        summary.cell_mut("M9").set_formula(
            r#"=IF(K9<$M$5,"【要警戒 / Cảnh báo】",IF(OR(K9<0.85),"【要注意 / Lưu ý】","【健全 / Tốt】"))"#,
        );
        summary.cell_mut("M10").set_formula(
            r#"=COUNTIF(M9:M9,"*要警戒*")&" 要警戒 / "&COUNTIF(M9:M9,"*要注意*")&" 要注意""#,
        );

        let dash = book.sheet_by_name_mut(SHEET_DASHBOARD).unwrap();
        dash.cell_mut("A6").set_formula("=実績稼働時間!D9");
        dash.cell_mut("I6")
            .set_formula(r#"=COUNTIF(実績稼働時間!M9:M9,"*要警戒*")"#);
        book
    }

    #[test]
    fn recalculates_cross_sheet_formulas_and_wildcard_countif() {
        let book = build_workbook();
        let output = recalculate_workbook(&book).unwrap();
        assert_eq!(output.recalculated_cells, 12);
        assert_close(
            output
                .values
                .get(&("TimeSheet_A".to_string(), 8, 8))
                .and_then(EvaluatedValue::as_number)
                .unwrap(),
            10.5,
        );
        assert_close(
            output
                .values
                .get(&(SHEET_SUMMARY.to_string(), 4, 9))
                .and_then(EvaluatedValue::as_number)
                .unwrap(),
            158.5,
        );
        assert_close(
            output
                .values
                .get(&(SHEET_SUMMARY.to_string(), 9, 9))
                .and_then(EvaluatedValue::as_number)
                .unwrap(),
            10.5,
        );
        assert_close(
            output
                .values
                .get(&(SHEET_SUMMARY.to_string(), 10, 9))
                .and_then(EvaluatedValue::as_number)
                .unwrap(),
            10.5 / 8.0,
        );
        assert_close(
            output
                .values
                .get(&(SHEET_SUMMARY.to_string(), 11, 9))
                .and_then(EvaluatedValue::as_number)
                .unwrap(),
            10.5 / 158.5,
        );
        assert_eq!(
            output.values.get(&(SHEET_SUMMARY.to_string(), 13, 9)),
            Some(&EvaluatedValue::Text("【要警戒 / Cảnh báo】".to_string()))
        );
        assert_eq!(
            output.values.get(&(SHEET_SUMMARY.to_string(), 13, 10)),
            Some(&EvaluatedValue::Text("1 要警戒 / 0 要注意".to_string()))
        );
        assert_close(
            output
                .values
                .get(&(SHEET_DASHBOARD.to_string(), 1, 6))
                .and_then(EvaluatedValue::as_number)
                .unwrap(),
            158.5,
        );
        assert_close(
            output
                .values
                .get(&(SHEET_DASHBOARD.to_string(), 9, 6))
                .and_then(EvaluatedValue::as_number)
                .unwrap(),
            1.0,
        );
    }

    #[test]
    fn if_short_circuits_unselected_division_by_zero_branch() {
        let mut book = new_file();
        book.set_sheet_name(0, SHEET_SUMMARY).unwrap();
        {
            let sheet = book.sheet_by_name_mut(SHEET_SUMMARY).unwrap();
            sheet.cell_mut("A1").set_value_number(0.0);
            sheet.cell_mut("B1").set_formula("=IF(A1>0,10/A1,42)");
        }
        let output = recalculate_workbook(&book).unwrap();
        assert_close(
            output
                .values
                .get(&(SHEET_SUMMARY.to_string(), 2, 1))
                .and_then(EvaluatedValue::as_number)
                .unwrap(),
            42.0,
        );

        book.sheet_by_name_mut(SHEET_SUMMARY)
            .unwrap()
            .cell_mut("C1")
            .set_formula("=10/A1");
        let error = recalculate_workbook(&book).unwrap_err();
        assert_eq!(error.code, AppErrorCode::RECALCULATION_FAILED);
    }

    #[test]
    fn detects_cycles_and_unsupported_functions() {
        let mut book = new_file();
        book.set_sheet_name(0, SHEET_SUMMARY).unwrap();
        let sheet = book.sheet_by_name_mut(SHEET_SUMMARY).unwrap();
        sheet.cell_mut("A1").set_formula("=B1+1");
        sheet.cell_mut("B1").set_formula("=A1+1");
        let error = recalculate_workbook(&book).unwrap_err();
        assert_eq!(error.code, AppErrorCode::RECALCULATION_FAILED);
        assert!(error.message.contains("vòng"));

        let mut book = new_file();
        book.set_sheet_name(0, SHEET_SUMMARY).unwrap();
        book.sheet_by_name_mut(SHEET_SUMMARY)
            .unwrap()
            .cell_mut("A1")
            .set_formula("=VLOOKUP(A2,B:C,1,0)");
        let error = recalculate_workbook(&book).unwrap_err();
        assert_eq!(error.code, AppErrorCode::FORMULA_UNSUPPORTED);

        let mut book = new_file();
        book.set_sheet_name(0, SHEET_SUMMARY).unwrap();
        book.sheet_by_name_mut(SHEET_SUMMARY)
            .unwrap()
            .cell_mut("A1")
            .set_formula("=MissingSheet!A1");
        let error = recalculate_workbook(&book).unwrap_err();
        assert_eq!(error.code, AppErrorCode::RECALCULATION_FAILED);
    }

    #[test]
    fn wildcard_and_criteria_matching_behave_like_excel() {
        assert!(wildcard_match("*要警戒*", "【要警戒 / Cảnh báo】"));
        assert!(!wildcard_match("*要警戒*", "【健全 / Tốt】"));
        assert!(wildcard_match("*ABC*", "xxabcxx"));
        assert!(wildcard_match("A?C", "abc"));
        assert!(wildcard_match("*", ""));
        assert!(!wildcard_match("A*C", "ab"));
        assert!(matches_criteria(
            &EvaluatedValue::Text("【要注意 / Lưu ý】".to_string()),
            "*要注意*"
        ));
        assert!(matches_criteria(&EvaluatedValue::Number(5.0), "5"));
        assert!(matches_criteria(
            &EvaluatedValue::Text("YES".to_string()),
            "yes"
        ));
    }

    #[test]
    fn evaluates_sum_or_and_text_concatenation() {
        assert!(parse_formula("=1 2").is_err());

        let mut book = new_file();
        book.set_sheet_name(0, SHEET_SUMMARY).unwrap();
        let sheet = book.sheet_by_name_mut(SHEET_SUMMARY).unwrap();
        sheet.cell_mut("A1").set_value_number(1.5);
        sheet.cell_mut("A2").set_value_number(2.5);
        sheet.cell_mut("A3").set_value("text");
        sheet.cell_mut("B1").set_formula(r#"=SUM(A1:A3)+OR(FALSE,TRUE)+(-1)"#);
        sheet.cell_mut("B2").set_formula(r#"="A"&"-"&(1+2)"#);
        let output = recalculate_workbook(&book).unwrap();
        assert_close(
            output
                .values
                .get(&(SHEET_SUMMARY.to_string(), 2, 1))
                .and_then(EvaluatedValue::as_number)
                .unwrap(),
            4.0,
        );
        assert_eq!(
            output.values.get(&(SHEET_SUMMARY.to_string(), 2, 2)),
            Some(&EvaluatedValue::Text("A-3".to_string()))
        );
    }
}
