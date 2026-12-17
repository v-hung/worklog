//! Minimal Excel formula parser for the whitelist used by the report template:
//! `SUM`, `IF`, `OR`, `COUNTIF`, arithmetic, comparisons, `&` concatenation,
//! cell/range references (including cross-sheet references) and literals.

use crate::error::{AppError, AppErrorCode};

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Number(f64),
    Text(String),
    Bool(bool),
    CellRef {
        sheet: Option<String>,
        col: u32,
        row: u32,
    },
    RangeRef {
        sheet: Option<String>,
        start_col: u32,
        start_row: u32,
        end_col: u32,
        end_row: u32,
    },
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Call {
        name: String,
        args: Vec<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Plus,
    Minus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Concat,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

/// Whitelist of supported Excel function names.
pub const SUPPORTED_FUNCTIONS: [&str; 4] = ["SUM", "IF", "OR", "COUNTIF"];

fn unsupported(message: impl Into<String>) -> AppError {
    AppError::new(AppErrorCode::FormulaUnsupported, message)
}

/// Parse a formula string (with or without a leading `=`).
pub fn parse_formula(input: &str) -> Result<Expr, AppError> {
    let text = input.trim();
    let text = text.strip_prefix('=').unwrap_or(text);
    let mut parser = Parser::new(text);
    let expr = parser.parse_comparison()?;
    parser.skip_whitespace();
    if !parser.is_eof() {
        return Err(unsupported(format!(
            "Công thức chứa phần không được hỗ trợ: '{}'",
            input
        )));
    }
    Ok(expr)
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn new(text: &str) -> Self {
        Self {
            chars: text.chars().collect(),
            pos: 0,
        }
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.chars.len()
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek();
        if ch.is_some() {
            self.pos += 1;
        }
        ch
    }

    fn skip_whitespace(&mut self) {
        while self.peek().is_some_and(|ch| ch.is_whitespace()) {
            self.pos += 1;
        }
    }

    fn consume_char(&mut self, expected: char) -> bool {
        self.skip_whitespace();
        if self.peek() == Some(expected) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect_char(&mut self, expected: char) -> Result<(), AppError> {
        if self.consume_char(expected) {
            Ok(())
        } else {
            Err(unsupported(format!(
                "Công thức thiếu ký tự '{}'.",
                expected
            )))
        }
    }

    fn parse_comparison(&mut self) -> Result<Expr, AppError> {
        let mut left = self.parse_concat()?;
        loop {
            self.skip_whitespace();
            let op = match (self.peek(), self.peek_at(1)) {
                (Some('<'), Some('>')) => {
                    self.pos += 2;
                    BinaryOp::Ne
                }
                (Some('<'), Some('=')) => {
                    self.pos += 2;
                    BinaryOp::Le
                }
                (Some('>'), Some('=')) => {
                    self.pos += 2;
                    BinaryOp::Ge
                }
                (Some('='), _) => {
                    self.pos += 1;
                    BinaryOp::Eq
                }
                (Some('<'), _) => {
                    self.pos += 1;
                    BinaryOp::Lt
                }
                (Some('>'), _) => {
                    self.pos += 1;
                    BinaryOp::Gt
                }
                _ => break,
            };
            let right = self.parse_concat()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_concat(&mut self) -> Result<Expr, AppError> {
        let mut left = self.parse_additive()?;
        loop {
            self.skip_whitespace();
            if self.peek() == Some('&') {
                self.pos += 1;
                let right = self.parse_additive()?;
                left = Expr::Binary {
                    op: BinaryOp::Concat,
                    left: Box::new(left),
                    right: Box::new(right),
                };
            } else {
                break;
            }
        }
        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<Expr, AppError> {
        let mut left = self.parse_multiplicative()?;
        loop {
            self.skip_whitespace();
            let op = match self.peek() {
                Some('+') => BinaryOp::Add,
                Some('-') => BinaryOp::Sub,
                _ => break,
            };
            self.pos += 1;
            let right = self.parse_multiplicative()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, AppError> {
        let mut left = self.parse_unary()?;
        loop {
            self.skip_whitespace();
            let op = match self.peek() {
                Some('*') => BinaryOp::Mul,
                Some('/') => BinaryOp::Div,
                _ => break,
            };
            self.pos += 1;
            let right = self.parse_unary()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, AppError> {
        self.skip_whitespace();
        match self.peek() {
            Some('+') => {
                self.pos += 1;
                Ok(Expr::Unary {
                    op: UnaryOp::Plus,
                    expr: Box::new(self.parse_unary()?),
                })
            }
            Some('-') => {
                self.pos += 1;
                Ok(Expr::Unary {
                    op: UnaryOp::Minus,
                    expr: Box::new(self.parse_unary()?),
                })
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, AppError> {
        self.skip_whitespace();
        let Some(ch) = self.peek() else {
            return Err(unsupported("Công thức rỗng hoặc thiếu biểu thức."));
        };

        if ch == '(' {
            self.pos += 1;
            let expr = self.parse_comparison()?;
            self.expect_char(')')?;
            return Ok(expr);
        }
        if ch == '"' {
            return self.parse_string_literal();
        }
        if ch == '\'' {
            let sheet = self.parse_quoted_sheet_name()?;
            self.expect_char('!')?;
            return self.parse_reference(Some(sheet));
        }
        if ch == '$' {
            return self.parse_reference(None);
        }
        if ch.is_ascii_digit() || ch == '.' {
            return self.parse_number_literal();
        }
        if ch.is_alphabetic() || ch == '_' {
            return self.parse_identifier_or_reference();
        }
        Err(unsupported(format!(
            "Ký tự không hỗ trợ trong công thức: '{ch}'"
        )))
    }

    fn parse_string_literal(&mut self) -> Result<Expr, AppError> {
        self.bump(); // opening quote
        let mut value = String::new();
        loop {
            match self.bump() {
                Some('"') => {
                    if self.peek() == Some('"') {
                        self.pos += 1;
                        value.push('"');
                    } else {
                        return Ok(Expr::Text(value));
                    }
                }
                Some(ch) => value.push(ch),
                None => return Err(unsupported("Chuỗi trong công thức chưa đóng ngoặc kép.")),
            }
        }
    }

    fn parse_number_literal(&mut self) -> Result<Expr, AppError> {
        let start = self.pos;
        let mut seen_dot = false;
        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() {
                self.pos += 1;
            } else if ch == '.' && !seen_dot {
                seen_dot = true;
                self.pos += 1;
            } else {
                break;
            }
        }
        if matches!(self.peek(), Some('e') | Some('E')) {
            let save = self.pos;
            self.pos += 1;
            if matches!(self.peek(), Some('+') | Some('-')) {
                self.pos += 1;
            }
            let digits_start = self.pos;
            while self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
                self.pos += 1;
            }
            if self.pos == digits_start {
                self.pos = save;
            }
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        let value: f64 = text
            .parse()
            .map_err(|_| unsupported(format!("Số không hợp lệ trong công thức: {text}")))?;
        Ok(Expr::Number(value))
    }

    fn parse_quoted_sheet_name(&mut self) -> Result<String, AppError> {
        self.bump(); // opening quote
        let mut name = String::new();
        loop {
            match self.bump() {
                Some('\'') => {
                    if self.peek() == Some('\'') {
                        self.pos += 1;
                        name.push('\'');
                    } else {
                        return Ok(name);
                    }
                }
                Some(ch) => name.push(ch),
                None => return Err(unsupported("Tên sheet trong công thức chưa đóng ngoặc đơn.")),
            }
        }
    }

    fn parse_identifier_or_reference(&mut self) -> Result<Expr, AppError> {
        let start = self.pos;
        while let Some(ch) = self.peek() {
            if ch.is_alphanumeric() || ch == '_' {
                self.pos += 1;
            } else {
                break;
            }
        }
        let word: String = self.chars[start..self.pos].iter().collect();

        // Sheet-qualified reference: SheetName!A1 or SheetName!A1:B2.
        if self.peek() == Some('!') {
            self.pos += 1;
            return self.parse_reference(Some(word));
        }

        // Function call.
        if self.peek() == Some('(') {
            self.pos += 1;
            let upper = word.to_ascii_uppercase();
            if !SUPPORTED_FUNCTIONS.contains(&upper.as_str()) {
                return Err(unsupported(format!(
                    "Hàm '{word}' không nằm trong danh sách hỗ trợ."
                )));
            }
            let mut args = Vec::new();
            self.skip_whitespace();
            if self.peek() == Some(')') {
                self.pos += 1;
                return Ok(Expr::Call { name: upper, args });
            }
            loop {
                args.push(self.parse_comparison()?);
                self.skip_whitespace();
                if self.consume_char(',') {
                    continue;
                }
                self.expect_char(')')?;
                break;
            }
            return Ok(Expr::Call { name: upper, args });
        }

        // Boolean literals.
        if word.eq_ignore_ascii_case("TRUE") {
            return Ok(Expr::Bool(true));
        }
        if word.eq_ignore_ascii_case("FALSE") {
            return Ok(Expr::Bool(false));
        }

        // Cell reference without `$` markers (e.g. D9, AA12).
        let mut letters = String::new();
        let mut digits = String::new();
        for ch in word.chars() {
            if ch.is_ascii_alphabetic() && digits.is_empty() {
                letters.push(ch);
            } else if ch.is_ascii_digit() {
                digits.push(ch);
            } else {
                return Err(unsupported(format!(
                    "Tên hoặc tham chiếu không được hỗ trợ: '{word}'"
                )));
            }
        }
        if letters.is_empty() || digits.is_empty() {
            return Err(unsupported(format!(
                "Tên hoặc tham chiếu không được hỗ trợ: '{word}'"
            )));
        }
        let col = column_from_letters(&letters)?;
        let row: u32 = digits
            .parse()
            .map_err(|_| unsupported(format!("Hàng không hợp lệ: '{word}'")))?;
        if row == 0 {
            return Err(unsupported(format!("Hàng không hợp lệ: '{word}'")));
        }
        self.finish_reference(None, col, row)
    }

    fn parse_reference(&mut self, sheet: Option<String>) -> Result<Expr, AppError> {
        let (col, row) = self.parse_cell_address()?;
        self.finish_reference(sheet, col, row)
    }

    fn finish_reference(
        &mut self,
        sheet: Option<String>,
        col: u32,
        row: u32,
    ) -> Result<Expr, AppError> {
        self.skip_whitespace();
        if self.peek() == Some(':') {
            self.pos += 1;
            let (end_col, end_row) = self.parse_cell_address()?;
            Ok(Expr::RangeRef {
                sheet,
                start_col: col.min(end_col),
                start_row: row.min(end_row),
                end_col: col.max(end_col),
                end_row: row.max(end_row),
            })
        } else {
            Ok(Expr::CellRef { sheet, col, row })
        }
    }

    fn parse_cell_address(&mut self) -> Result<(u32, u32), AppError> {
        self.skip_whitespace();
        if self.peek() == Some('$') {
            self.pos += 1;
        }
        let mut letters = String::new();
        while let Some(ch) = self.peek() {
            if ch.is_ascii_alphabetic() {
                letters.push(ch);
                self.pos += 1;
            } else {
                break;
            }
        }
        if letters.is_empty() {
            return Err(unsupported("Tham chiếu ô thiếu tên cột."));
        }
        if self.peek() == Some('$') {
            self.pos += 1;
        }
        let mut digits = String::new();
        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() {
                digits.push(ch);
                self.pos += 1;
            } else {
                break;
            }
        }
        if digits.is_empty() {
            return Err(unsupported("Tham chiếu ô thiếu số hàng."));
        }
        let col = column_from_letters(&letters)?;
        let row: u32 = digits
            .parse()
            .map_err(|_| unsupported("Số hàng trong tham chiếu không hợp lệ."))?;
        if row == 0 {
            return Err(unsupported("Số hàng trong tham chiếu phải >= 1."));
        }
        Ok((col, row))
    }
}

fn column_from_letters(letters: &str) -> Result<u32, AppError> {
    if letters.chars().count() > 3 {
        return Err(unsupported(format!(
            "Tham chiếu cột không hợp lệ: '{letters}'"
        )));
    }
    let mut index: u32 = 0;
    for ch in letters.chars() {
        let upper = ch.to_ascii_uppercase() as u32;
        if !ch.is_ascii_alphabetic() {
            return Err(unsupported(format!(
                "Tham chiếu cột không hợp lệ: '{letters}'"
            )));
        }
        index = index * 26 + (upper - 'A' as u32 + 1);
    }
    Ok(index)
}

/// Collect all referenced cells (expanded from ranges) in a formula AST.
pub fn collect_references(expr: &Expr, sheet: &str) -> Vec<(String, u32, u32)> {
    let mut refs = Vec::new();
    collect_references_into(expr, sheet, &mut refs);
    refs
}

fn collect_references_into(expr: &Expr, sheet: &str, refs: &mut Vec<(String, u32, u32)>) {
    match expr {
        Expr::Number(_) | Expr::Text(_) | Expr::Bool(_) => {}
        Expr::CellRef {
            sheet: ref_sheet,
            col,
            row,
        } => refs.push((
            ref_sheet.clone().unwrap_or_else(|| sheet.to_string()),
            *col,
            *row,
        )),
        Expr::RangeRef {
            sheet: ref_sheet,
            start_col,
            start_row,
            end_col,
            end_row,
        } => {
            let target = ref_sheet.clone().unwrap_or_else(|| sheet.to_string());
            for row in *start_row..=*end_row {
                for col in *start_col..=*end_col {
                    refs.push((target.clone(), col, row));
                }
            }
        }
        Expr::Unary { expr, .. } => collect_references_into(expr, sheet, refs),
        Expr::Binary { left, right, .. } => {
            collect_references_into(left, sheet, refs);
            collect_references_into(right, sheet, refs);
        }
        Expr::Call { args, .. } => {
            for arg in args {
                collect_references_into(arg, sheet, refs);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_arithmetic_comparison_and_concatenation() {
        assert_eq!(
            parse_formula("=D6+E6+F6").unwrap(),
            Expr::Binary {
                op: BinaryOp::Add,
                left: Box::new(Expr::Binary {
                    op: BinaryOp::Add,
                    left: Box::new(Expr::CellRef {
                        sheet: None,
                        col: 4,
                        row: 6
                    }),
                    right: Box::new(Expr::CellRef {
                        sheet: None,
                        col: 5,
                        row: 6
                    }),
                }),
                right: Box::new(Expr::CellRef {
                    sheet: None,
                    col: 6,
                    row: 6
                }),
            }
        );

        let expr = parse_formula("=IF((D9)>0,I9/(D9),0)").unwrap();
        match expr {
            Expr::Call { name, args } => {
                assert_eq!(name, "IF");
                assert_eq!(args.len(), 3);
            }
            other => panic!("unexpected {other:?}"),
        }

        assert_eq!(
            parse_formula("=$H$5*$C$5-8.5").unwrap(),
            Expr::Binary {
                op: BinaryOp::Sub,
                left: Box::new(Expr::Binary {
                    op: BinaryOp::Mul,
                    left: Box::new(Expr::CellRef {
                        sheet: None,
                        col: 8,
                        row: 5
                    }),
                    right: Box::new(Expr::CellRef {
                        sheet: None,
                        col: 3,
                        row: 5
                    }),
                }),
                right: Box::new(Expr::Number(8.5)),
            }
        );
    }

    #[test]
    fn parses_cross_sheet_ranges_quoted_sheets_and_strings() {
        let expr = parse_formula(
            r##"=COUNTIF(実績稼働時間!M9:M18,"*要警戒*")&" 要警戒 / ""quoted""""##,
        )
        .unwrap();
        let refs = collect_references(&expr, "集計_Dashboard");
        assert_eq!(refs.len(), 10);
        assert!(refs.iter().all(|(sheet, _, _)| sheet == "実績稼働時間"));

        let quoted = parse_formula("='TimeSheet_Team A'!$D$22").unwrap();
        assert_eq!(
            quoted,
            Expr::CellRef {
                sheet: Some("TimeSheet_Team A".to_string()),
                col: 4,
                row: 22
            }
        );
        let escaped = parse_formula("='O''Brien'!$D$22").unwrap();
        assert_eq!(
            escaped,
            Expr::CellRef {
                sheet: Some("O'Brien".to_string()),
                col: 4,
                row: 22
            }
        );

        assert_eq!(
            parse_formula(r##""a""b""##).unwrap(),
            Expr::Text("a\"b".to_string())
        );
    }

    #[test]
    fn parses_if_or_and_nested_functions_with_unary_minus() {
        let expr = parse_formula(
            r##"=IF(K9<$M$5,"【要警戒 / Cảnh báo】",IF(OR(K9<0.85),"-x","【健全 / Tốt】"))"##,
        )
        .unwrap();
        let refs = collect_references(&expr, "実績稼働時間");
        assert_eq!(
            refs,
            vec![
                ("実績稼働時間".to_string(), 11, 9),
                ("実績稼働時間".to_string(), 13, 5),
                ("実績稼働時間".to_string(), 11, 9),
            ]
        );
    }

    #[test]
    fn rejects_unsupported_functions_and_invalid_syntax() {
        let error = parse_formula("=VLOOKUP(A1,B:C,1,0)").unwrap_err();
        assert_eq!(error.code, AppErrorCode::FORMULA_UNSUPPORTED);
        assert!(error.message.contains("VLOOKUP"));

        let error = parse_formula("=SUM(A1:A2").unwrap_err();
        assert_eq!(error.code, AppErrorCode::FORMULA_UNSUPPORTED);

        let error = parse_formula("=A1+").unwrap_err();
        assert_eq!(error.code, AppErrorCode::FORMULA_UNSUPPORTED);

        let error = parse_formula("=UnknownName").unwrap_err();
        assert_eq!(error.code, AppErrorCode::FORMULA_UNSUPPORTED);
    }
}
