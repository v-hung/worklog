//! Write the `集計_Dashboard` team summary and member rows.

use umya_spreadsheet::{
    ConditionalFormatValues, ConditionalFormattingOperatorValues, ConditionalFormattingRule, Fill,
    Font, Formula, PatternFill, Style, Workbook, Worksheet,
};

use crate::constants::excel_layout::dashboard::*;
use crate::constants::excel_layout::formulas::{
    dashboard_member_formulas, dashboard_team_alert_formula,
    dashboard_team_summary_formulas,
};
use crate::constants::excel_layout::summary::summary_total_row;
use crate::constants::sheets::{SHEET_DASHBOARD, SHEET_SUMMARY};
use crate::error::{AppError, AppErrorCode};
use crate::excel::workbook_utils::{
    clear_rows_from, col_index_from_letter, copy_row_conditional_formats, set_formula,
    shifted_rules,
};

const DASHBOARD_STATUS_UPPER_LIMIT: &str = "0.85";

/// Template cell holding the threshold shared with the summary sheet.
fn status_threshold_cell() -> String {
    format!("{SHEET_SUMMARY}!$M$5")
}

fn dxf_text_style(font_argb: &str, fill_argb: &str) -> Style {
    let mut font = Font::default();
    font.color_mut().set_argb_str(font_argb);

    // Differential formats store the fill colour in `bgColor` without a
    // pattern type, matching how Excel writes conditional-formatting colours.
    let mut pattern_fill = PatternFill::default();
    pattern_fill.background_color_mut().set_argb_str(fill_argb);
    let mut fill = Fill::default();
    fill.set_pattern_fill(pattern_fill);

    let mut style = Style::default();
    style.set_font(font);
    style.set_fill(fill);
    style
}

fn string_formula(text: String) -> Formula {
    let mut formula = Formula::default();
    formula.set_string_value(text);
    formula
}

fn is_below_threshold_rule(rule: &ConditionalFormattingRule) -> bool {
    *rule.get_type() == ConditionalFormatValues::CellIs
        && matches!(
            rule.operator(),
            ConditionalFormattingOperatorValues::LessThan
                | ConditionalFormattingOperatorValues::LessThanOrEqual
        )
}

fn is_between_rule(rule: &ConditionalFormattingRule) -> bool {
    *rule.get_type() == ConditionalFormatValues::CellIs
        && matches!(
            rule.operator(),
            ConditionalFormattingOperatorValues::Between
                | ConditionalFormattingOperatorValues::NotBetween
        )
}

fn is_band_rule(rule: &ConditionalFormattingRule) -> bool {
    *rule.get_type() == ConditionalFormatValues::Expression
        && rule.formula().is_some_and(|formula| {
            let text = formula.address_str();
            text.contains("$M$5") && text.contains("AND(")
        })
}

/// The template keeps the red and yellow rules of `I10` in Excel's `x14`
/// extension list, which umya does not read or write. Rebuild them as standard
/// rules for every member row; the template's green rule is already standard.
fn dashboard_rate_rules(
    template_rules: &[ConditionalFormattingRule],
    from_row: u32,
    row: u32,
) -> Vec<ConditionalFormattingRule> {
    let threshold_cell = status_threshold_cell();
    // umya stores only one formula per rule, so a standard `between` rule loses
    // its upper bound when read. Drop it and recreate the band as an expression.
    let mut between_style = None;
    let mut rules: Vec<ConditionalFormattingRule> =
        shifted_rules(template_rules, from_row, row)
            .into_iter()
            .filter(|rule| {
                if is_between_rule(rule) {
                    between_style = rule.style().cloned();
                    false
                } else {
                    true
                }
            })
            .collect();

    if !template_rules.iter().any(is_below_threshold_rule) {
        let mut rule = ConditionalFormattingRule::default();
        rule.set_type(ConditionalFormatValues::CellIs);
        rule.set_operator(ConditionalFormattingOperatorValues::LessThan);
        rule.set_formula(string_formula(threshold_cell.clone()));
        rule.set_style(dxf_text_style("FF991B1B", "FFFFCCCC"));
        rules.push(rule);
    }

    if !template_rules.iter().any(is_band_rule) {
        let mut rule = ConditionalFormattingRule::default();
        rule.set_type(ConditionalFormatValues::Expression);
        rule.set_formula(string_formula(format!(
            "AND({col}{row}>={threshold_cell},{col}{row}<={DASHBOARD_STATUS_UPPER_LIMIT})",
            col = DASHBOARD_MEMBER_COL_RATE
        )));
        rule.set_style(between_style.unwrap_or_else(|| dxf_text_style("FFC00000", "FFFEF3C7")));
        rules.push(rule);
    }

    rules
}

fn capture_row_styles(sheet: &Worksheet, row: u32) -> (Vec<Style>, Option<f64>, Option<bool>) {
    let styles = (1..=9)
        .map(|col| {
            sheet
                .cell((col, row))
                .map(|cell| cell.style().clone())
                .unwrap_or_default()
        })
        .collect();
    let height = sheet.row_dimension(row).map(|dim| dim.height());
    let custom_height = sheet.row_dimension(row).map(|dim| dim.custom_height());
    (styles, height, custom_height)
}

fn apply_row_styles(
    sheet: &mut Worksheet,
    row: u32,
    styles: &[Style],
    height: Option<f64>,
    custom_height: Option<bool>,
) {
    for (index, style) in styles.iter().enumerate() {
        let col = index as u32 + 1;
        sheet.cell_mut((col, row)).set_style(style.clone());
    }
    if let Some(height) = height {
        let dimension = sheet.row_dimension_mut(row);
        dimension.set_height(height);
        if let Some(custom) = custom_height {
            dimension.set_custom_height(custom);
        }
    }
}

/// Write team-summary row 6 and the dynamic member rows starting at row 10.
pub fn write_dashboard(workbook: &mut Workbook, employee_count: u32) -> Result<(), AppError> {
    let sheet = workbook.sheet_by_name_mut(SHEET_DASHBOARD).map_err(|_| {
        AppError::new(
            AppErrorCode::TemplateInvalid,
            "Tệp mẫu thiếu sheet Dashboard.",
        )
    })?;

    let (member_styles, member_height, member_custom_height) =
        capture_row_styles(sheet, DASHBOARD_TEMPLATE_MEMBER_STYLE_ROW);
    clear_rows_from(sheet, DASHBOARD_FIRST_MEMBER_ROW);

    let summary_total = summary_total_row(employee_count);

    for (column, formula) in dashboard_team_summary_formulas(summary_total) {
        let col = col_index_from_letter(column).ok_or_else(|| {
            AppError::new(
                AppErrorCode::InternalError,
                format!("Cột Dashboard không hợp lệ: {column}"),
            )
        })?;
        set_formula(sheet, col, DASHBOARD_TEAM_SUMMARY_ROW, &formula);
    }
    let alert_col = col_index_from_letter(DASHBOARD_TEAM_ALERT_COL).unwrap_or(DASHBOARD_TEAM_ALERT_COL_INDEX);
    set_formula(
        sheet,
        alert_col,
        DASHBOARD_TEAM_SUMMARY_ROW,
        &dashboard_team_alert_formula(summary_total),
    );

    for index in 0..employee_count {
        let dashboard_row = DASHBOARD_FIRST_MEMBER_ROW + index;
        let summary_row = crate::constants::excel_layout::summary::SUMMARY_FIRST_EMPLOYEE_ROW + index;
        apply_row_styles(
            sheet,
            dashboard_row,
            &member_styles,
            member_height,
            member_custom_height,
        );
        for (column, formula) in dashboard_member_formulas(summary_row) {
            let col = col_index_from_letter(column).ok_or_else(|| {
                AppError::new(
                    AppErrorCode::InternalError,
                    format!("Cột Dashboard không hợp lệ: {column}"),
                )
            })?;
            set_formula(sheet, col, dashboard_row, &formula);
        }
    }

    let member_rows: Vec<u32> = (0..employee_count)
        .map(|index| DASHBOARD_FIRST_MEMBER_ROW + index)
        .collect();
    copy_row_conditional_formats(
        sheet,
        DASHBOARD_TEMPLATE_MEMBER_STYLE_ROW,
        &member_rows,
        |column, rules, row| {
            if column == DASHBOARD_MEMBER_COL_RATE {
                dashboard_rate_rules(rules, DASHBOARD_TEMPLATE_MEMBER_STYLE_ROW, row)
            } else {
                shifted_rules(rules, DASHBOARD_TEMPLATE_MEMBER_STYLE_ROW, row)
            }
        },
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use umya_spreadsheet::{new_file, ConditionalFormatting};

    fn style_fill_argb(rule: &ConditionalFormattingRule) -> String {
        rule.style()
            .unwrap()
            .fill()
            .unwrap()
            .pattern_fill()
            .unwrap()
            .background_color()
            .unwrap()
            .argb_str()
    }

    fn template_rate_rule() -> ConditionalFormattingRule {
        let mut rule = ConditionalFormattingRule::default();
        rule.set_type(ConditionalFormatValues::CellIs);
        rule.set_operator(ConditionalFormattingOperatorValues::GreaterThan);
        rule.set_formula(string_formula(DASHBOARD_STATUS_UPPER_LIMIT.to_string()));
        rule.set_style(dxf_text_style("FF166534", "FFDCFCE7"));
        rule.set_priority(1);
        rule
    }

    fn workbook_with_dashboard_template() -> Workbook {
        let mut workbook = new_file();
        workbook.set_sheet_name(0, SHEET_DASHBOARD).unwrap();
        let mut cf = ConditionalFormatting::default();
        cf.sequence_of_references_mut().set_sqref("I10");
        cf.add_conditional_collection(template_rate_rule());
        workbook
            .sheet_by_name_mut(SHEET_DASHBOARD)
            .unwrap()
            .add_conditional_formatting_collection(cf);
        workbook
    }

    fn rules_at(workbook: &Workbook, sqref: &str) -> Vec<ConditionalFormattingRule> {
        workbook
            .sheet_by_name(SHEET_DASHBOARD)
            .unwrap()
            .conditional_formatting_collection()
            .iter()
            .filter(|cf| cf.sequence_of_references().get_sqref() == sqref)
            .flat_map(|cf| cf.conditional_collection().iter().cloned())
            .collect()
    }

    #[test]
    fn dashboard_member_rate_gets_green_yellow_and_red_rules_per_row() {
        let mut workbook = workbook_with_dashboard_template();
        write_dashboard(&mut workbook, 3).unwrap();

        for row in [10_u32, 11, 12] {
            let rules = rules_at(&workbook, &format!("I{row}"));
            assert_eq!(rules.len(), 3, "row {row}");

            let green = rules
                .iter()
                .find(|rule| {
                    *rule.get_type() == ConditionalFormatValues::CellIs
                        && *rule.operator() == ConditionalFormattingOperatorValues::GreaterThan
                })
                .unwrap();
            assert_eq!(green.formula().unwrap().address_str(), "0.85");
            assert_eq!(style_fill_argb(green), "FFDCFCE7");

            let red = rules
                .iter()
                .find(|rule| {
                    *rule.get_type() == ConditionalFormatValues::CellIs
                        && *rule.operator() == ConditionalFormattingOperatorValues::LessThan
                })
                .unwrap();
            assert_eq!(
                red.formula().unwrap().address_str(),
                "実績稼働時間!$M$5"
            );
            assert_eq!(
                red.style().unwrap().font().unwrap().color().argb_str(),
                "FF991B1B"
            );
            assert_eq!(style_fill_argb(red), "FFFFCCCC");

            let band = rules
                .iter()
                .find(|rule| *rule.get_type() == ConditionalFormatValues::Expression)
                .unwrap();
            assert_eq!(
                band.formula().unwrap().address_str(),
                format!("AND(I{row}>=実績稼働時間!$M$5,I{row}<=0.85)")
            );
            assert_eq!(
                band.style().unwrap().font().unwrap().color().argb_str(),
                "FFC00000"
            );
            assert_eq!(style_fill_argb(band), "FFFEF3C7");
        }

        assert!(rules_at(&workbook, "I13").is_empty());
    }

    #[test]
    fn standard_three_rule_template_is_not_duplicated() {
        let mut workbook = workbook_with_dashboard_template();
        {
            let sheet = workbook.sheet_by_name_mut(SHEET_DASHBOARD).unwrap();
            let mut all = sheet.conditional_formatting_collection().to_vec();
            let cf = all.first_mut().unwrap();
            let mut red = ConditionalFormattingRule::default();
            red.set_type(ConditionalFormatValues::CellIs);
            red.set_operator(ConditionalFormattingOperatorValues::LessThan);
            red.set_formula(string_formula(status_threshold_cell()));
            cf.add_conditional_collection(red);
            let mut band = ConditionalFormattingRule::default();
            band.set_type(ConditionalFormatValues::Expression);
            band.set_formula(string_formula(
                "AND(I10>=実績稼働時間!$M$5,I10<=0.85)".to_string(),
            ));
            cf.add_conditional_collection(band);
            sheet.set_conditional_formatting_collection(all);
        }

        write_dashboard(&mut workbook, 1).unwrap();

        assert_eq!(rules_at(&workbook, "I10").len(), 3);
    }
}
