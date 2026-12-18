//! Safe helpers around `umya-spreadsheet` worksheets: coordinate parsing,
//! safe merges/unmerges, style cloning and safe row operations.

use umya_spreadsheet::{
    ConditionalFormatting, ConditionalFormattingRule, Formula, Style, Worksheet,
};

/// A normalized rectangular cell range (1-based inclusive bounds).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellRange {
    pub start_col: u32,
    pub start_row: u32,
    pub end_col: u32,
    pub end_row: u32,
}

impl CellRange {
    pub fn cell_count(&self) -> u32 {
        let cols = self.end_col.saturating_sub(self.start_col) + 1;
        let rows = self.end_row.saturating_sub(self.start_row) + 1;
        cols * rows
    }

    pub fn intersects(&self, other: &CellRange) -> bool {
        self.start_col <= other.end_col
            && other.start_col <= self.end_col
            && self.start_row <= other.end_row
            && other.start_row <= self.end_row
    }

    pub fn normalized_string(&self) -> String {
        format!(
            "{}{}:{}{}",
            col_letter_from_index(self.start_col),
            self.start_row,
            col_letter_from_index(self.end_col),
            self.end_row
        )
    }
}

/// Convert a 1-based column index to Excel letters (1 → A, 27 → AA).
pub fn col_letter_from_index(mut index: u32) -> String {
    if index == 0 {
        return String::new();
    }
    let mut letters = Vec::new();
    while index > 0 {
        let remainder = ((index - 1) % 26) as u8;
        letters.push((b'A' + remainder) as char);
        index = (index - 1) / 26;
    }
    letters.iter().rev().collect()
}

/// Convert Excel column letters to a 1-based index (A → 1, AA → 27).
pub fn col_index_from_letter(letters: &str) -> Option<u32> {
    let mut index: u32 = 0;
    let mut has_letter = false;
    for ch in letters.chars() {
        if ch == '$' {
            continue;
        }
        if !ch.is_ascii_alphabetic() {
            return None;
        }
        has_letter = true;
        index = index
            .checked_mul(26)?
            .checked_add(ch.to_ascii_uppercase() as u32 - b'A' as u32 + 1)?;
    }
    if has_letter {
        Some(index)
    } else {
        None
    }
}

/// Parse a single cell coordinate such as `$H$4` into `(col, row)`.
pub fn parse_cell_coord(text: &str) -> Option<(u32, u32)> {
    let mut letters = String::new();
    let mut digits = String::new();
    for ch in text.trim().chars() {
        if ch == '$' {
            continue;
        }
        if ch.is_ascii_alphabetic() && digits.is_empty() {
            letters.push(ch);
        } else if ch.is_ascii_digit() {
            digits.push(ch);
        } else {
            return None;
        }
    }
    if letters.is_empty() || digits.is_empty() {
        return None;
    }
    let col = col_index_from_letter(&letters)?;
    let row: u32 = digits.parse().ok()?;
    if row == 0 {
        return None;
    }
    Some((col, row))
}

/// Parse a range such as `A1:C5` or a single cell `A1`.
pub fn parse_range(range: &str) -> Option<CellRange> {
    let trimmed = range.trim();
    if let Some((start, end)) = trimmed.split_once(':') {
        let (start_col, start_row) = parse_cell_coord(start)?;
        let (end_col, end_row) = parse_cell_coord(end)?;
        Some(CellRange {
            start_col: start_col.min(end_col),
            start_row: start_row.min(end_row),
            end_col: start_col.max(end_col),
            end_row: start_row.max(end_row),
        })
    } else {
        let (col, row) = parse_cell_coord(trimmed)?;
        Some(CellRange {
            start_col: col,
            start_row: row,
            end_col: col,
            end_row: row,
        })
    }
}

/// Remove every existing merged range overlapping `range`.
///
/// Returns the number of removed merges.
pub fn safe_unmerge_overlapping(sheet: &mut Worksheet, range: &CellRange) -> usize {
    let before = sheet.merge_cells().len();
    sheet.merge_cells_mut().retain(|existing| {
        let Some(existing_range) = parse_range(&existing.range()) else {
            return true;
        };
        !existing_range.intersects(range)
    });
    before.saturating_sub(sheet.merge_cells().len())
}

/// Merge `range` safely: single-cell ranges are not merged, overlapping merges
/// are removed first, and duplicates cannot accumulate.
///
/// Returns `true` when the range was merged.
pub fn safe_merge(sheet: &mut Worksheet, range: &str) -> bool {
    let Some(parsed) = parse_range(range) else {
        return false;
    };
    if parsed.cell_count() < 2 {
        return false;
    }
    safe_unmerge_overlapping(sheet, &parsed);
    sheet.add_merge_cells(parsed.normalized_string());
    true
}

/// Unmerge any existing merge overlapping the given coordinate/range.
pub fn safe_unmerge_range(sheet: &mut Worksheet, range: &str) -> bool {
    match parse_range(range) {
        Some(parsed) => safe_unmerge_overlapping(sheet, &parsed) > 0,
        None => false,
    }
}

/// Clone the style of one cell to another coordinate.
pub fn clone_cell_style(sheet: &mut Worksheet, source: (u32, u32), target: (u32, u32)) {
    let style = sheet
        .cell(source)
        .map(|cell| cell.style().clone())
        .unwrap_or_default();
    sheet.cell_mut(target).set_style(style);
}

/// Clone the style of all cells in a source row (columns 1..=13) to another
/// row, including the row height/custom-height attributes.
pub fn clone_row_style(
    sheet: &mut Worksheet,
    source_row: u32,
    target_row: u32,
    first_col: u32,
    last_col: u32,
) {
    let styles: Vec<(u32, Style)> = (first_col..=last_col)
        .map(|col| {
            let style = sheet
                .cell((col, source_row))
                .map(|cell| cell.style().clone())
                .unwrap_or_default();
            (col, style)
        })
        .collect();
    let height = sheet.row_dimension(source_row).map(|row| row.height());
    let custom_height = sheet
        .row_dimension(source_row)
        .map(|row| row.custom_height());
    for (col, style) in styles {
        sheet.cell_mut((col, target_row)).set_style(style);
    }
    if let Some(height) = height {
        let row = sheet.row_dimension_mut(target_row);
        row.set_height(height);
        if let Some(custom) = custom_height {
            row.set_custom_height(custom);
        }
    }
}

/// Insert rows safely via the library helper.
pub fn insert_rows_safe(sheet: &mut Worksheet, at_row: u32, count: u32) {
    if count == 0 {
        return;
    }
    sheet.insert_new_row(at_row, count);
}

/// Remove rows safely via the library helper.
pub fn remove_rows_safe(sheet: &mut Worksheet, at_row: u32, count: u32) {
    if count == 0 {
        return;
    }
    sheet.remove_row(at_row, count);
}

/// Remove all cells at or below `start_row` and drop merges anchored there.
pub fn clear_rows_from(sheet: &mut Worksheet, start_row: u32) {
    let coords: Vec<(u32, u32)> = sheet
        .cells()
        .iter()
        .filter_map(|cell| {
            let coordinate = cell.coordinate();
            let row = coordinate.row_num();
            (row >= start_row).then(|| (coordinate.col_num(), row))
        })
        .collect();
    for coordinate in coords {
        sheet.remove_cell(coordinate);
    }
    sheet.merge_cells_mut().retain(|existing| {
        parse_range(&existing.range())
            .map(|parsed| parsed.start_row < start_row)
            .unwrap_or(true)
    });
}

/// Clear every cell inside an inclusive range (does not touch merges).
pub fn clear_range(sheet: &mut Worksheet, range: &CellRange) {
    for row in range.start_row..=range.end_row {
        for col in range.start_col..=range.end_col {
            sheet.remove_cell((col, row));
        }
    }
}

/// Set a numeric cell value.
pub fn set_number(sheet: &mut Worksheet, col: u32, row: u32, value: f64) {
    let cell = sheet.cell_mut((col, row));
    if value.is_finite() {
        cell.set_value_number(if value == 0.0 { 0.0 } else { value });
    } else {
        cell.set_value_number(0.0);
    }
}

/// Set a text cell value.
pub fn set_text(sheet: &mut Worksheet, col: u32, row: u32, value: &str) {
    sheet.cell_mut((col, row)).set_value(value.to_string());
}

/// Set a formula cell value (without the leading `=`).
pub fn set_formula(sheet: &mut Worksheet, col: u32, row: u32, formula: &str) {
    let trimmed = formula.strip_prefix('=').unwrap_or(formula);
    sheet.cell_mut((col, row)).set_formula(trimmed.to_string());
}

/// Shift relative references to `from_row` onto `to_row` (`M9` → `M12`).
/// Absolute references, other rows and string literals stay unchanged.
pub fn shift_row_reference(formula: &str, from_row: u32, to_row: u32) -> String {
    let from = from_row.to_string();
    let to = to_row.to_string();
    let chars: Vec<char> = formula.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let starts_token = i == 0
            || !(chars[i - 1].is_ascii_alphanumeric() || chars[i - 1] == '$' || chars[i - 1] == '_');
        if starts_token && chars[i].is_ascii_uppercase() {
            let letters_end = (i..chars.len())
                .find(|&k| !chars[k].is_ascii_uppercase())
                .unwrap_or(chars.len());
            let digits_end = (letters_end..chars.len())
                .find(|&k| !chars[k].is_ascii_digit())
                .unwrap_or(chars.len());
            let digits: String = chars[letters_end..digits_end].iter().collect();
            let followed_by_word = chars
                .get(digits_end)
                .is_some_and(|ch| ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '(');
            if digits_end > letters_end && digits == from && !followed_by_word {
                out.extend(&chars[i..letters_end]);
                out.push_str(&to);
                i = digits_end;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// Copy conditional-format rules from `from_row` to `to_row`, shifting relative row references.
pub fn shifted_rules(
    rules: &[ConditionalFormattingRule],
    from_row: u32,
    to_row: u32,
) -> Vec<ConditionalFormattingRule> {
    rules
        .iter()
        .map(|rule| {
            let mut rule = rule.clone();
            let shifted = rule
                .formula()
                .map(|formula| shift_row_reference(&formula.address_str(), from_row, to_row));
            if let Some(text) = shifted {
                let mut formula = Formula::default();
                formula.set_string_value(text);
                rule.set_formula(formula);
            }
            rule
        })
        .collect()
}

/// Conditional formats are attached to fixed cells, so the ones on a template row
/// (e.g. `K9`, `I10`) are re-created for every target row. `expand` receives the
/// column letter, the template rules and the target row, and returns the rules for it.
pub fn copy_row_conditional_formats<F>(sheet: &mut Worksheet, template_row: u32, rows: &[u32], expand: F)
where
    F: Fn(&str, &[ConditionalFormattingRule], u32) -> Vec<ConditionalFormattingRule>,
{
    let existing = sheet.conditional_formatting_collection().to_vec();
    let mut priority = existing
        .iter()
        .flat_map(|cf| cf.conditional_collection().iter())
        .map(|rule| rule.priority())
        .max()
        .unwrap_or(0);
    let suffix = template_row.to_string();

    let mut kept = Vec::new();
    let mut templates: Vec<(String, ConditionalFormatting)> = Vec::new();
    for cf in existing {
        let sqref = cf.sequence_of_references().get_sqref();
        match sqref.strip_suffix(&suffix) {
            Some(column)
                if !column.is_empty() && column.chars().all(|ch| ch.is_ascii_uppercase()) =>
            {
                templates.push((column.to_string(), cf));
            }
            _ => kept.push(cf),
        }
    }

    for &row in rows {
        for (column, cf) in &templates {
            let rules = expand(column, cf.conditional_collection(), row);
            if rules.is_empty() {
                continue;
            }
            let mut copy = ConditionalFormatting::default();
            copy.sequence_of_references_mut()
                .set_sqref(format!("{column}{row}"));
            for mut rule in rules {
                priority += 1;
                rule.set_priority(priority);
                copy.add_conditional_collection(rule);
            }
            kept.push(copy);
        }
    }

    sheet.set_conditional_formatting_collection(kept);
}

/// Apply a solid background fill to a cell while preserving other style parts.
pub fn apply_solid_fill(sheet: &mut Worksheet, col: u32, row: u32, argb: &str) {
    let mut style = sheet.style((col, row)).clone();
    style.set_background_color_solid(argb);
    sheet.cell_mut((col, row)).set_style(style);
}

#[cfg(test)]
mod tests {
    use super::*;
    use umya_spreadsheet::new_file;

    #[test]
    fn column_letters_and_cell_coordinates_round_trip() {
        assert_eq!(col_index_from_letter("A"), Some(1));
        assert_eq!(col_index_from_letter("Z"), Some(26));
        assert_eq!(col_index_from_letter("AA"), Some(27));
        assert_eq!(col_index_from_letter("AB"), Some(28));
        assert_eq!(col_index_from_letter(""), None);
        assert_eq!(col_index_from_letter("A1"), None);

        assert_eq!(col_letter_from_index(1), "A");
        assert_eq!(col_letter_from_index(26), "Z");
        assert_eq!(col_letter_from_index(27), "AA");
        assert_eq!(col_letter_from_index(28), "AB");
        assert_eq!(col_letter_from_index(0), "");

        assert_eq!(parse_cell_coord("H4"), Some((8, 4)));
        assert_eq!(parse_cell_coord("$H$4"), Some((8, 4)));
        assert_eq!(parse_cell_coord("AA12"), Some((27, 12)));
        assert_eq!(parse_cell_coord("4H"), None);
        assert_eq!(parse_cell_coord("H0"), None);
    }

    #[test]
    fn parse_range_normalizes_and_checks_intersection() {
        assert_eq!(
            parse_range("A1:C3"),
            Some(CellRange {
                start_col: 1,
                start_row: 1,
                end_col: 3,
                end_row: 3
            })
        );
        let reversed = parse_range("C3:A1").unwrap();
        assert_eq!(reversed.normalized_string(), "A1:C3");
        let single = parse_range("B6").unwrap();
        assert_eq!(single.cell_count(), 1);
        let range = parse_range("B6:B10").unwrap();
        assert_eq!(range.cell_count(), 5);

        let other = parse_range("B7:B8").unwrap();
        assert!(other.intersects(&range));
        let disjoint = parse_range("D1:E5").unwrap();
        assert!(!disjoint.intersects(&range));
    }

    #[test]
    fn safe_merge_skips_single_cells_and_replaces_overlapping_merges() {
        let mut book = new_file();
        let sheet = book.sheet_mut(0).unwrap();

        assert!(!safe_merge(sheet, "B6:B6"));
        assert!(sheet.merge_cells().is_empty());

        assert!(safe_merge(sheet, "B6:B10"));
        assert_eq!(sheet.merge_cells().len(), 1);
        assert_eq!(sheet.merge_cells()[0].range(), "B6:B10");

        // Shrinking week merge: overlapping old merge is removed first.
        assert!(safe_merge(sheet, "B6:B7"));
        assert_eq!(sheet.merge_cells().len(), 1);
        assert_eq!(sheet.merge_cells()[0].range(), "B6:B7");

        assert!(safe_merge(sheet, "J6:L6"));
        assert!(safe_merge(sheet, "J7:L7"));
        assert_eq!(sheet.merge_cells().len(), 3);

        assert!(safe_unmerge_range(sheet, "J6:L6"));
        assert_eq!(sheet.merge_cells().len(), 2);
        assert!(!safe_unmerge_range(sheet, "J6:L6"));
    }

    #[test]
    fn row_style_clone_and_row_operations_work() {
        let mut book = new_file();
        let sheet = book.sheet_mut(0).unwrap();
        sheet.cell_mut((1, 6)).set_value("sample");
        sheet
            .cell_mut((1, 6))
            .style_mut()
            .set_background_color_solid("FFD9D9D9");
        sheet.row_dimension_mut(6).set_height(24.0);
        sheet.row_dimension_mut(6).set_custom_height(true);

        clone_row_style(sheet, 6, 12, 1, 3);
        assert_eq!(
            sheet.style((1, 12)).fill().and_then(|f| f.pattern_fill().and_then(|p| p.foreground_color())).map(|c| c.argb_str()),
            sheet.style((1, 6)).fill().and_then(|f| f.pattern_fill().and_then(|p| p.foreground_color())).map(|c| c.argb_str())
        );
        assert_eq!(sheet.row_dimension(12).map(|r| r.height()), Some(24.0));

        insert_rows_safe(sheet, 2, 2);
        sheet.cell_mut((1, 1)).set_value("top");
        sheet.cell_mut((1, 4)).set_value("shifted");
        assert_eq!(sheet.value((1, 1)), "top");
        remove_rows_safe(sheet, 2, 2);
        assert_eq!(sheet.value((1, 1)), "top");
    }

    #[test]
    fn clear_rows_from_removes_cells_and_lower_merges() {
        let mut book = new_file();
        let sheet = book.sheet_mut(0).unwrap();
        sheet.cell_mut((1, 8)).set_value("keep");
        sheet.cell_mut((1, 9)).set_value("old");
        sheet.cell_mut((1, 10)).set_value("old total");
        safe_merge(sheet, "A1:C1");
        safe_merge(sheet, "A10:C10");

        clear_rows_from(sheet, 9);
        assert_eq!(sheet.value((1, 8)), "keep");
        assert_eq!(sheet.value((1, 9)), "");
        assert_eq!(sheet.value((1, 10)), "");
        assert_eq!(sheet.merge_cells().len(), 1);
        assert_eq!(sheet.merge_cells()[0].range(), "A1:C1");
    }
}
