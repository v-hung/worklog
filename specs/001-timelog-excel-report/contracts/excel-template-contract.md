# Contract: Excel Template, Tọa độ ô & Quy tắc xuất file

**Feature**: `001-timelog-excel-report` | **Plan**: [plan.md](../plan.md) | **Data model**: [data-model.md](../data-model.md)

Hợp đồng này là nguồn tham chiếu cho:
- `src-tauri/src/constants/sheets.rs`
- `src-tauri/src/constants/excel_layout/{summary,dashboard,timesheet,formulas}.rs`
- `src-tauri/src/excel/{template_validator,timesheet_writer,summary_writer,dashboard_writer,chart_patcher,recalculator,exporter}.rs`

**Quy tắc bắt buộc**: không có chuỗi tên sheet, nhãn loại công việc, chuỗi trạng thái, màu tô, địa chỉ ô/hàng/cột/merge hay tham chiếu chart nào được viết trực tiếp trong writer/exporter. Mọi giá trị dưới đây phải được định nghĩa 1-1 bằng hằng trong module constants tương ứng và tham chiếu từ code.

---

## 1. Tên sheet & template

| Hằng constant | Giá trị | Ghi chú |
|---|---|---|
| `SHEET_SUMMARY` | `実績稼働時間` | Sheet tổng hợp nhân sự |
| `SHEET_DASHBOARD` | `集計_Dashboard` | Sheet dashboard + biểu đồ |
| `SHEET_TIMESHEET_PREFIX` | `TimeSheet_` | Prefix cho từng nhân sự |
| `SHEET_TIMESHEET_TEMPLATE` | `TimeSheet_` | Tên sheet mẫu trong template (đúng bằng prefix) |
| `REQUIRED_TEMPLATE_SHEETS` | `[SHEET_SUMMARY, SHEET_DASHBOARD, SHEET_TIMESHEET_TEMPLATE]` | Thiếu bất kỳ sheet nào → `TEMPLATE_INVALID` |
| `TEMPLATE_FILE_NAME` | `実績稼働時間管理表_製造第二課.xlsx` | Tên template chuẩn |
| `OUTPUT_BASE_STEM` | `実績稼働時間管理表_製造第二課` | Thân tên file xuất |
| `OUTPUT_EXTENSION` | `xlsx` | Phần mở rộng |
| `OUTPUT_DATE_FORMAT` | `YYYYMMDD` | Định dạng ngày trong tên file (từ `MonthlyReportConfig.export_date`) |
| `OUTPUT_SUFFIX_TEMPLATE` | `({n})` | Hậu tố chống trùng, đặt ngay trước `.xlsx` |
| `DEFAULT_TEMPLATE_RESOURCE` | `resources/templates/実績稼働時間管理表_製造第二課.xlsx` | Template mặc định khi `template_path = None` |

**Tên file xuất**: `{OUTPUT_BASE_STEM}-{export_date theo OUTPUT_DATE_FORMAT}.{OUTPUT_EXTENSION}`, ví dụ `実績稼働時間管理表_製造第二課-20261217.xlsx`. Nếu tồn tại → `...(1).xlsx`, `...(2).xlsx`... (chi tiết mục 6).

**Sheet nhân sự**: `{SHEET_TIMESHEET_PREFIX}{short_name}` (ví dụ `TimeSheet_HungNV`). Sau khi tạo xong các sheet nhân sự, xóa sheet mẫu `TimeSheet_` khỏi file kết quả. Chỉ tạo sheet cho nhân sự có ≥ 1 dòng timelog hợp lệ trong kỳ.

---

## 2. Sheet `実績稼働時間` — tọa độ & hằng constants

### 2.1 Ô, hàng, cột, merge tĩnh

| Hằng constant | Tọa độ / Giá trị | Vai trò trong template | Hành vi khi export |
|---|---|---|---|
| `SUMMARY_TITLE_CELL` | `A1` | Tiêu đề | Giữ nguyên |
| `SUMMARY_TITLE_MERGE` | `A1:M1` | Merge tiêu đề | Giữ nguyên |
| `SUMMARY_SUBTITLE_CELL` | `A2` | Phụ đề | Giữ nguyên |
| `SUMMARY_SUBTITLE_MERGE` | `A2:M2` | Merge phụ đề | Giữ nguyên |
| `SUMMARY_PROJECT_LABEL_MERGE` | `A4:B4` | Nhãn dự án | Giữ nguyên |
| `SUMMARY_PROJECT_VALUE_MERGE` | `C4:E4` | Giá trị dự án (`製造第二課`) | Giữ nguyên |
| `SUMMARY_PERIOD_LABEL_MERGE` | `F4:G4` | Nhãn kỳ | Giữ nguyên |
| `SUMMARY_PERIOD_VALUE_CELL` | `H4` | Giá trị kỳ (ghi) | Ghi `YYYY/MM/DD->YYYY/MM/DD` từ `period_start`/`period_end` |
| `SUMMARY_PERIOD_VALUE_MERGE` | `H4:I4` | Merge giá trị kỳ | Giữ nguyên |
| `SUMMARY_TEAM_SIZE_LABEL_MERGE` | `J4:K4` | Nhãn quy mô | Giữ nguyên |
| `SUMMARY_TEAM_SIZE_CELL` | `L4` | Giá trị quy mô (ghi) | Ghi `{N}名` với N = số nhân sự xuất báo cáo |
| `SUMMARY_TEAM_SIZE_MERGE` | `L4:M4` | Merge quy mô | Giữ nguyên |
| `SUMMARY_DAILY_BASE_LABEL_MERGE` | `A5:B5` | Nhãn giờ/ngày | Giữ nguyên |
| `SUMMARY_DAILY_BASE_CELL` | `C5` | Giờ/ngày chuẩn (giá trị mẫu `8`) | Đọc làm hằng số giờ/ngày (validate > 0); không ghi đè khi export |
| `SUMMARY_DAILY_BASE_UNIT_CELL` | `D5` | Đơn vị `h/ngày` | Giữ nguyên |
| `SUMMARY_STANDARD_DAYS_LABEL_MERGE` | `F5:G5` | Nhãn ngày chuẩn | Giữ nguyên |
| `SUMMARY_STANDARD_DAYS_CELL` | `H5` | Ngày chuẩn (ghi) | Ghi `standard_days` (mặc định số ngày tháng/kỳ, cho ghi đè) |
| `SUMMARY_STANDARD_DAYS_UNIT_CELL` | `I5` | Đơn vị `ngày/tháng` | Giữ nguyên |
| `SUMMARY_WARNING_THRESHOLD_LABEL_MERGE` | `J5:L5` | Nhãn ngưỡng cảnh báo | Giữ nguyên |
| `SUMMARY_WARNING_THRESHOLD_CELL` | `M5` | Ngưỡng cảnh báo (mẫu `0.75`) | Đọc làm ngưỡng cho công thức cột M; giữ nguyên |
| `SUMMARY_SECTION_CELL` | `A7` | Tiêu đề mục 1 | Giữ nguyên |
| `SUMMARY_SECTION_MERGE` | `A7:M7` | Merge tiêu đề mục | Giữ nguyên |
| `SUMMARY_HEADER_ROW` | `8` | Hàng tiêu đề cột (A8:M8) | Giữ nguyên |
| `SUMMARY_FIRST_EMPLOYEE_ROW` | `9` | Hàng nhân sự đầu tiên (mẫu A9) | Hàng dữ liệu đầu tiên luôn là 9 |
| `SUMMARY_TEMPLATE_EMPLOYEE_ROW` | `9` | Hàng style nhân sự mẫu | Dùng clone style trước khi ghi dữ liệu |
| `SUMMARY_TEMPLATE_TOTAL_ROW` | `10` | Hàng tổng mẫu (A10) | Không dùng cố định; chụp style tổng rồi xóa/đẩy động |
| `SUMMARY_TOTAL_LABEL_RANGE` | `A{t}:C{t}` (mẫu `A10:C10`) | Merge nhãn dòng tổng | Merge động tại `t = 9 + N` |
| `SUMMARY_TOTAL_LABEL_CELL` | `A{t}` | Nhãn tổng | Ghi nhãn tổng (có thể chèn số người N từ constant format) |
| `SUMMARY_EMPLOYEE_ROW_COUNT` | `N` | Số nhân sự có dữ liệu trong kỳ | `t = SUMMARY_FIRST_EMPLOYEE_ROW + N`; hàng nhân sự cuối `t - 1` |

### 2.2 Cột A–M (1-based column index & chữ cái)

| Hằng constant | Cột | Index | Header template | Nội dung ghi |
|---|---|---|---|---|
| `SUMMARY_COL_NO` | A | 1 | `No.` | Số thứ tự 1..N |
| `SUMMARY_COL_MEMBER` | B | 2 | `メンバー` | Tên viết tắt (`EmployeeMapping.short_name`) |
| `SUMMARY_COL_ROLE` | C | 3 | `役割` | Vai trò (`EmployeeMapping.role`, có thể rỗng) |
| `SUMMARY_COL_STD_HOURS` | D | 4 | `所定時間 (h)` | Công thức giờ chuẩn trừ giờ nghỉ thiếu |
| `SUMMARY_COL_MAIN` | E | 5 | `主業務時間 (h)` | Ref chéo `TimeSheet_<short>!$D$<totalRow>` |
| `SUMMARY_COL_SUPPORT` | F | 6 | `兼務・支援・会議 (h)` | Ref chéo `TimeSheet_<short>!$E$<totalRow>` |
| `SUMMARY_COL_OT` | G | 7 | `OT時間 (h)` | Ref chéo `TimeSheet_<short>!$F$<totalRow>` |
| `SUMMARY_COL_WAITING` | H | 8 | `待機・手待ち (h)` | Ref chéo `TimeSheet_<short>!$G$<totalRow>` |
| `SUMMARY_COL_WORK` | I | 9 | `実質稼働時間 (h)` | `=E{r}+F{r}+G{r}` |
| `SUMMARY_COL_MD` | J | 10 | `実質稼働日数 (MD)` | `=I{r}/$C$5` |
| `SUMMARY_COL_RATE` | K | 11 | `実質稼働率` | `=IF((D{r})>0,I{r}/(D{r}),0)` |
| `SUMMARY_COL_CAUSE` | L | 12 | `待機・遅延・負荷の主な要因` | Theo template (để trống/giữ giá trị template) |
| `SUMMARY_COL_STATUS` | M | 13 | `判定` | Công thức trạng thái theo `M5`/`K{r}` (chuỗi lấy từ `constants/status.rs`) |

### 2.3 Công thức sheet `実績稼働時間`

Với `r` = hàng nhân sự (9..`t-1`), `t` = hàng tổng (`9 + N`), `leave` = tổng `max(0, 8 - tổng_giờ_ngày)` trên các ngày Thứ 2–Thứ 6, không phải lễ, có ≥ 1 dòng timelog (số thập phân, format không dấu phẩy):

| Ô | Công thức (dựng bởi `excel_layout/formulas.rs`) |
|---|---|
| `D{r}` | `=$H$5*$C$5-{leave}` |
| `E{r}` | `={sheetRef(TimeSheet_<short>)}!$D${totalRow}` |
| `F{r}` | `={sheetRef(TimeSheet_<short>)}!$E${totalRow}` |
| `G{r}` | `={sheetRef(TimeSheet_<short>)}!$F${totalRow}` |
| `H{r}` | `={sheetRef(TimeSheet_<short>)}!$G${totalRow}` |
| `I{r}` | `=E{r}+F{r}+G{r}` |
| `J{r}` | `=I{r}/$C$5` |
| `K{r}` | `=IF((D{r})>0,I{r}/(D{r}),0)` |
| `M{r}` | `=IF(K{r}<$M$5,"{STATUS_WARNING}",IF(OR(K{r}<{CAUTION_THRESHOLD}),"{STATUS_CAUTION}","{STATUS_GOOD}"))` — chuỗi/ngưỡng từ `constants/status.rs` |
| `D{t}`..`J{t}` | `=SUM({col}{9}:{col}{t-1})` (dải động, không cố định hàng) |
| `K{t}` | `=IF((D{t}+G{t})>0,I{t}/(D{t}+G{t}),0)` |
| `M{t}` | `=COUNTIF(M{9}:M{t-1},"*{WARN_KEYWORD}*")&" {WARN_LABEL_COUNT}"&COUNTIF(M{9}:M{t-1},"*{CAUTION_KEYWORD}*")&" {CAUTION_LABEL_COUNT}"` (chuỗi từ `constants/status.rs`) |

E–H phải trỏ đúng dòng tổng thực tế `total_row` sau khi dựng `TimeSheet_<short>` (không dùng hằng 50 hay vị trí template). Nếu `leave = 0`, công thức vẫn giữ dạng `=$H$5*$C$5-0` (không bỏ vế trừ).

---

## 3. Sheet `TimeSheet_<short_name>` — tọa độ & hằng constants

### 3.1 Ô, hàng, cột, merge

| Hằng constant | Tọa độ / Giá trị | Vai trò | Hành vi khi export |
|---|---|---|---|
| `TIMESHEET_NOTE_ROW_1` / `TIMESHEET_NOTE_ROW_2` | `B1`, `B2` | Ghi chú hướng dẫn template | Giữ nguyên (hoặc giữ theo template) |
| `TIMESHEET_SECTION_CELL` | `A4` | Tiêu đề mục | Giữ nguyên |
| `TIMESHEET_SECTION_MERGE` | `A4:K4` | Merge tiêu đề | Giữ nguyên |
| `TIMESHEET_HEADER_ROW` | `5` | Hàng header (A5:M5) | Giữ nguyên |
| `TIMESHEET_COMMENT_HEADER_MERGE` | `J5:L5` | Merge header comment | Giữ nguyên |
| `TIMESHEET_FIRST_DAY_ROW` | `6` | Hàng ngày đầu tiên | Hàng ngày đầu tiên của tuần 1 |
| `TIMESHEET_TEMPLATE_WEEK_START_ROW` | `6` | Bắt đầu khối tuần mẫu | Chụp style hàng ngày mẫu trước khi xóa |
| `TIMESHEET_TEMPLATE_WEEK_END_ROW` | `10` | Kết thúc khối tuần mẫu | Vùng dữ liệu mẫu bị thay thế động |
| `TIMESHEET_TEMPLATE_TOTAL_ROW` | `11` | Hàng tổng mẫu | Chụp style tổng rồi dựng lại tại dòng tổng động |
| `TIMESHEET_TEMPLATE_DAY_STYLE_ROW` | `6` | Hàng style ngày mẫu | Clone style cho mọi hàng ngày |
| `TIMESHEET_TEMPLATE_TOTAL_STYLE_ROW` | `11` | Hàng style tổng mẫu | Clone style cho dòng tổng thực tế |
| `TIMESHEET_MAX_DAYS_PER_WEEK` | `5` | Số ngày tối đa/tuần (Thứ 2–Thứ 6) | Khối tuần tối đa 5 hàng |
| `TIMESHEET_MEMBER_MERGE_TEMPLATE` | `B6:B10` | Merge tên nhân viên theo tuần mẫu | Merge động `B{start}:B{end}` chỉ khi `end > start` |
| `TIMESHEET_TOTAL_LABEL_MERGE` | `A{t}:C{t}` (mẫu `A11:C11`) | Merge nhãn tổng | Merge động tại `t = firstDayRow + totalDays` |
| `TIMESHEET_TOTAL_LABEL_CELL` | `A{t}` | Nhãn `合計` | Ghi hằng nhãn tổng từ constant |
| `TIMESHEET_TOTAL_COMMENT_MERGE` | `J{t}:L{t}` (mẫu `J11:L11`) | Merge vùng comment dòng tổng | Merge động tại hàng tổng |
| `TIMESHEET_DAY_COMMENT_MERGE` | `J{r}:L{r}` | Merge comment từng hàng ngày | Merge mỗi hàng ngày (kể cả hàng lễ) |
| `TIMESHEET_HOLIDAY_FILL_COLUMNS` | `[A, C..M]` (index `[1, 3..=13]`) | Các cột tô xám ngày lễ | Tô từng ô thuộc các cột này; **bỏ cột B (member)** |
| `TIMESHEET_HOLIDAY_EXCLUDED_COL` | `B` (index `2`) | Cột merge tên viết tắt không tô xám | Không áp fill cho cột B |
| `TIMESHEET_HOLIDAY_FILL_ARGB` | `FFD9D9D9` | Màu nền xám ngày lễ | Fill solid |
| `TIMESHEET_HEADER_FILL`? | lấy từ template | Style header | Không hardcode màu khác ngoài constant nếu cần |

### 3.2 Cột A–M

| Hằng constant | Cột | Index | Header template | Nội dung ghi |
|---|---|---|---|---|
| `TIMESHEET_COL_NO` | A | 1 | `No.` | Số thứ tự trong tuần 1..k (reset theo tuần) |
| `TIMESHEET_COL_MEMBER` | B | 2 | `メンバー` | Tên viết tắt; merge theo tuần `B{start}:B{end}` (chỉ khi >1 ngày) |
| `TIMESHEET_COL_PERIOD` | C | 3 | `期間／週／日` | `Week<n> (<thứ JP> <MM/DD>)`, ví dụ `Week1 (月 11/02)` |
| `TIMESHEET_COL_MAIN` | D | 4 | `主業務時間 (h)` | Giờ `MAIN_WORK` trong ngày (0/blank nếu không có/ngày lễ) |
| `TIMESHEET_COL_SUPPORT` | E | 5 | `(h) Kiêm nhiệm/Hỗ trợ` | Giờ `SUPPORT` trong ngày |
| `TIMESHEET_COL_OT` | F | 6 | `OT時間 (h)` | Giờ `OVERTIME` trong ngày |
| `TIMESHEET_COL_WAITING` | G | 7 | `待ち (h) Rảnh / Chờ` | Giờ `WAITING` trong ngày |
| `TIMESHEET_COL_WORK` | H | 8 | `実質稼働 (h)` | Công thức `=D{r}+E{r}+F{r}` |
| `TIMESHEET_COL_TOTAL_RECORDED` | I | 9 | `合計記録 (h)` | Công thức `=D{r}+E{r}+F{r}+G{r}` |
| `TIMESHEET_COL_COMMENT_START` | J | 10 | `内容 Nội dung task...` | Comment nối `\n`, mỗi comment một dòng; merge `J{r}:L{r}` |
| `TIMESHEET_COL_COMMENT_END` | L | 12 | (tiếp theo J) | Ô cuối vùng merge comment |
| `TIMESHEET_COL_NOTE` | M | 13 | `メモ・ブロッカー` | Để trống/giữ theo template |

**Lưu ý thứ tự cột F/G**: Template chuẩn quy định `F = 残業 (OT)`, `G = 作業待ち (Wait)`; spec Assumptions ưu tiên template, do đó export dùng đúng thứ tự này dù mô tả ban đầu có nhắc khác.

### 3.3 Công thức & dòng tổng sheet `TimeSheet_<short>`

- Hàng ngày `r`: `H{r} = D{r}+E{r}+F{r}`, `I{r} = D{r}+E{r}+F{r}+G{r}`.
- Dòng tổng `t = 6 + tổng_số_ngày_lưới` (ngày đầu = 6; ngày cuối = `t-1`):
  - `D{t}`..`I{t}` = `=SUM({col}6:{col}{t-1})` (dải từ hàng ngày đầu đến hàng ngày cuối thực tế, không cố định hàng 50).
  - Merge `A{t}:C{t}`, ghi `合計`; áp style tổng; merge `J{t}:L{t}`.
- **Ngày lễ**: hàng vẫn tồn tại trong lưới; tô fill xám cho cột A và C–M (không tô B); D–G để trống/không ghi số (không cộng vào tổng), H/I vẫn có thể giữ công thức (giá trị 0) hoặc để trống theo style mẫu nhưng không đóng góp vào tổng; J:L để trống; vẫn ghi nhãn cột C để nhận diện ngày; không tính vào `working_days`/`leave_hours`.
- **Tuần ít hơn 5 ngày**: số hàng ngày đúng bằng số ngày Thứ 2–Thứ 6 trong tuần cắt theo kỳ (`1..5`); merge B chỉ khi ≥ 2 ngày; các tuần nối tiếp nhau không để hàng trống thừa; nếu tổng số ngày vượt vùng template hiện có thì chèn thêm hàng tại hàng 6 trước khi ghi.

---

## 4. Sheet `集計_Dashboard` — tọa độ, công thức & biểu đồ

### 4.1 Ô, hàng, cột, merge

| Hằng constant | Tọa độ / Giá trị | Vai trò | Hành vi khi export |
|---|---|---|---|
| `DASHBOARD_TITLE_CELL` | `A1` | Tiêu đề | Giữ nguyên |
| `DASHBOARD_TITLE_MERGE` | `A1:I1` | Merge tiêu đề | Giữ nguyên |
| `DASHBOARD_SUBTITLE_CELL` | `A2` | Phụ đề | Giữ nguyên |
| `DASHBOARD_SUBTITLE_MERGE` | `A2:I2` | Merge phụ đề | Giữ nguyên |
| `DASHBOARD_TEAM_SECTION_MERGE` | `A4:I4` | Tiêu đề mục tổng đội | Giữ nguyên |
| `DASHBOARD_TEAM_HEADER_ROW` | `5` | Header tổng đội (`A5:I5`) | Giữ nguyên |
| `DASHBOARD_TEAM_SUMMARY_ROW` | `6` | Dòng tổng đội (`A6:I6`) | Ghi công thức tham chiếu dòng tổng `実績稼働時間` |
| `DASHBOARD_MEMBER_SECTION_MERGE` | `A8:I8` | Tiêu đề mục thành viên | Giữ nguyên |
| `DASHBOARD_MEMBER_HEADER_ROW` | `9` | Header thành viên (`A9:I9`) | Giữ nguyên |
| `DASHBOARD_FIRST_MEMBER_ROW` | `10` | Dòng thành viên đầu tiên | Luôn bắt đầu hàng 10 |
| `DASHBOARD_TEMPLATE_MEMBER_STYLE_ROW` | `10` | Hàng style thành viên mẫu | Chụp style trước khi chèn dữ liệu |
| `DASHBOARD_MEMBER_LAST_ROW` | `9 + N` | Hàng thành viên cuối (`lastMemberRow`) | Động theo N |
| `DASHBOARD_CHART_INITIAL_ANCHOR_CELL` | `A12` | Neo biểu đồ ban đầu (0-based drawing `from.row = 11`, `col = 0`) | Cập nhật thành `A{lastMemberRow + 2}` |
| `DASHBOARD_CHART_SERIES_NAME_CELL` | `C9` | Ô tiêu đề series biểu đồ | Giữ nguyên |
| `DASHBOARD_CHART_SERIES_COL` | `C` | Cột dữ liệu series (giờ làm chính theo template) | Range động `C10:C{lastMemberRow}` |
| `DASHBOARD_CHART_CATEGORY_COL` | `A` | Cột category (tên thành viên) | Range động `A10:A{lastMemberRow}` |
| `DASHBOARD_CHART_INITIAL_SERIES_RANGE` | `C10:C10` | Range series ban đầu | Thay bằng `C10:C{lastMemberRow}` |
| `DASHBOARD_CHART_INITIAL_CATEGORY_RANGE` | `A10:A10` | Range category ban đầu | Thay bằng `A10:A{lastMemberRow}` |
| `DASHBOARD_MEMBER_COL_MEMBER` | A (1) | `メンバー` | Ref `実績稼働時間!B{r}` |
| `DASHBOARD_MEMBER_COL_ROLE` | B (2) | `役割` | Ref `実績稼働時間!C{r}` |
| `DASHBOARD_MEMBER_COL_MAIN` | C (3) | `主業務 (h)` | Ref `実績稼働時間!E{r}` |
| `DASHBOARD_MEMBER_COL_SUPPORT` | D (4) | `兼務・支援 (h)` | Ref `実績稼働時間!F{r}` |
| `DASHBOARD_MEMBER_COL_OT` | E (5) | `OT時間 (h)` | Ref `実績稼働時間!G{r}` |
| `DASHBOARD_MEMBER_COL_WAITING` | F (6) | `待機・手待ち (h)` | Ref `実績稼働時間!H{r}` |
| `DASHBOARD_MEMBER_COL_WORK` | G (7) | `実質稼働 (h)` | Ref `実績稼働時間!I{r}` |
| `DASHBOARD_MEMBER_COL_MD` | H (8) | `実質日数 (MD)` | Ref `実績稼働時間!J{r}` |
| `DASHBOARD_MEMBER_COL_RATE` | I (9) | `実質稼働率` | Ref `実績稼働時間!K{r}` |

### 4.2 Công thức `集計_Dashboard`

Với `t` = dòng tổng `実績稼働時間` (`9 + N`), `r_i = 9 + i` là hàng nhân sự thứ `i` (1..N) trong `実績稼働時間`, `d_i = 10 + (i-1)` là hàng thành viên thứ `i` trong Dashboard:

| Ô | Công thức |
|---|---|
| `A6` | `=実績稼働時間!D{t}` |
| `B6` | `=実績稼働時間!E{t}` |
| `C6` | `=実績稼働時間!F{t}` |
| `D6` | `=実績稼働時間!G{t}` |
| `E6` | `=実績稼働時間!H{t}` |
| `F6` | `=実績稼働時間!I{t}` |
| `G6` | `=実績稼働時間!J{t}` |
| `H6` | `=実績稼働時間!K{t}` |
| `I6` | `=COUNTIF(実績稼働時間!M9:M{t-1},"*{WARN_KEYWORD}*")` |
| `A{d_i}` | `=実績稼働時間!B{r_i}` |
| `B{d_i}` | `=実績稼働時間!C{r_i}` |
| `C{d_i}` | `=実績稼働時間!E{r_i}` |
| `D{d_i}` | `=実績稼働時間!F{r_i}` |
| `E{d_i}` | `=実績稼働時間!G{r_i}` |
| `F{d_i}` | `=実績稼働時間!H{r_i}` |
| `G{d_i}` | `=実績稼働時間!I{r_i}` |
| `H{d_i}` | `=実績稼働時間!J{r_i}` |
| `I{d_i}` | `=実績稼働時間!K{r_i}` |

(Các tham chiếu dùng cú pháp tên sheet được quote an toàn qua helper `sheet_ref`; tên sheet tiếng Nhật/underscore hợp lệ theo helper.)

### 4.3 Biểu đồ

- Giữ loại biểu đồ (BarChart), tiêu đề, style, legend, kích thước theo template.
- Neo `xdr:twoCellAnchor`/`oneCellAnchor` của drawing gắn với `集計_Dashboard` được dịch `from.row` (0-based) tới hàng 1-based `lastMemberRow + 2` (tức `from.row = lastMemberRow + 1`), `from.col = 0` (cột A). Ví dụ N=1 (`lastMemberRow=10`) → neo `A12` như template; N=3 (`lastMemberRow=12`) → neo `A14`.
- Series value reference: `集計_Dashboard!$C$10:$C${lastMemberRow}`; category reference: `集計_Dashboard!$A$10:$A${lastMemberRow}`; giữ nguyên tiêu đề series `$C$9` (hoặc cập nhật theo template nếu template đổi).
- Patch thực hiện trực tiếp trên XML drawing/chart (`xl/drawings/drawing*.xml`, `xl/charts/chart*.xml`) để không mất định dạng biểu đồ.

---

## 5. Bảng đối chiếu màu & giá trị template cần validate

| Thuộc tính | Vị trí / Hằng | Giá trị mặc định | Xử lý |
|---|---|---|---|
| Giờ/ngày chuẩn | `SUMMARY_DAILY_BASE_CELL` (`C5`) | `8` | Đọc từ template; validate số > 0 |
| Ngưỡng cảnh báo | `SUMMARY_WARNING_THRESHOLD_CELL` (`M5`) | `0.75` | Đọc từ template; validate số > 0 |
| Ngưỡng “要注意” | `constants::status::CAUTION_THRESHOLD` | `0.85` | Dùng trong công thức cột M |
| Fill ngày lễ | `TIMESHEET_HOLIDAY_FILL_ARGB` | `FFD9D9D9` | Fill solid trên cột A, C–M (trừ B) |
| Nhãn tuần | `constants::calendar::WEEK_LABEL_FORMAT` | `Week{n} ({weekday} {MM}/{DD})` | 2 chữ số tháng/ngày; thứ từ `JP_WEEKDAYS` |
| Kỳ báo cáo | `constants::calendar::PERIOD_FORMAT` | `YYYY/MM/DD->YYYY/MM/DD` | Ví dụ `2026/11/02->2026/12/15` |
| Quy mô | `constants::calendar::TEAM_SIZE_FORMAT` | `{n}名` | Ghi `L4` |
| Chuỗi trạng thái | `constants::status::{STATUS_WARNING, STATUS_CAUTION, STATUS_GOOD}` | `【要警戒 / Cảnh báo】`, `【要注意 / Lưu ý】`, `【健全 / Tốt】` | Dùng trong công thức M |

---

## 6. Hợp đồng đặt tên & ghi tệp (chống ghi đè)

1. **Dạng tên**: `{OUTPUT_BASE_STEM}-{export_date:%Y%m%d}.xlsx`.
2. **Thuật toán tìm tên**: tách stem/extension tại dấu chấm cuối cùng; thử `stem.ext`, `stem(1).ext`, `stem(2).ext`, ...; dừng ở tên đầu tiên chưa tồn tại và giữ chỗ nguyên tử (`create_new` hoặc hard-link tệp tạm) trước khi công bố tệp.
3. **Tên có nhiều dấu chấm**: chỉ nối `(n)` vào cuối stem, trước phần mở rộng cuối: `a.b.c.xlsx` → `a.b.c(1).xlsx` (không thành `a(1).b.c.xlsx`).
4. **Đã tồn tại `(1)`**: nếu `stem.ext` và `stem(1).ext` đều tồn tại → tạo `stem(2).ext`; không kiểm tra bằng regex “đuôi số” để tránh đè lên tên người dùng như `báo cáo(1)`. Luôn thử số tiếp theo từ 1 cho tới khi giữ chỗ được.
5. **An toàn**: không mở tệp đích hiện có ở chế độ ghi/truncate; không xóa tệp cũ; ghi tệp tạm cùng thư mục đích, công bố nguyên tử, xóa tệp tạm khi lỗi; nhiều luồng/tiến trình đồng thời phải tạo các tệp khác nhau, mỗi tệp giữ nội dung riêng.
6. **Template bất biến**: mọi thao tác trên bản sao/bộ nhớ; hash template nguồn không đổi trước/sau export.

---

## 7. Hợp đồng tính lại công thức

- Sau khi mọi writer hoàn tất, mọi ô có `<f>` phải được đánh giá lại theo đồ thị phụ thuộc cross-sheet; ghi giá trị kết quả vào cache `<v>` tương ứng (number/string/bool); giữ nguyên `<f>`.
- Bật `calcPr@fullCalcOnLoad="1"` trong `xl/workbook.xml`.
- Hàm/cú pháp được phép: `SUM`, `IF`, `OR`, `COUNTIF` (wildcard `*text*`), toán tử `+ - * /`, so sánh `< > =`, nối chuỗi `&`, tham chiếu ô/range (tuyệt đối/tương đối, chéo sheet, tên sheet tiếng Nhật/quote), hằng số và chuỗi tiếng Nhật.
- Không còn ô công thức nào chứa lỗi (`#REF!`, `#DIV/0!`, `#VALUE!`, `#NAME?`, `#N/A`) sau khi tính lại trong các kịch bản hợp lệ.
- Gặp hàm/cú pháp ngoài whitelist hoặc chu trình phụ thuộc → export thất bại (`FORMULA_UNSUPPORTED`/`RECALCULATION_FAILED`), không tạo tệp kết quả.
- Ô công thức sau khi đọc lại ở chế độ `data_only` phải trả về giá trị đã tính khớp tính toán độc lập (sai số cho phép ≤ `1e-9` với số).

---

## 8. Yêu cầu bảo toàn gói OOXML

Sau khi lưu file kết quả, các thành phần sau của template phải còn nguyên/đúng:
- Styles, font, border, fill, number format, column width, row height của vùng tiêu đề và vùng dữ liệu clone.
- Merged cells đúng như mô tả; không có merge chồng lấn hoặc merge mồ côi tại vùng dữ liệu cũ.
- Chart part + drawing part của `集計_Dashboard` hiện diện; anchor/series/category đúng công thức động; conditional formatting extension của template (nếu có) không bị mất.
- Không còn sheet mẫu `TimeSheet_` trong file kết quả; không còn dữ liệu mẫu của template (các dòng 9/10 Summary, hàng 6–11 TimeSheet mẫu) sót lại ngoài dữ liệu thực tế.
