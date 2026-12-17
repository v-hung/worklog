# Contract: Xuất Excel — tên file theo kỳ, H5, công thức tổng, template

**Feature**: `002-ui-settings-excel-upgrade` | **Plan**: [plan.md](../plan.md) | **Data model**: [data-model.md](../data-model.md)

Kế thừa [001 excel-template-contract.md](../../001-timelog-excel-report/contracts/excel-template-contract.md) cho tọa độ ô/sheet/merge/chart/recalc; tài liệu này ghi các quy tắc **thay thế/bổ sung** của 002 (tương ứng FR-026–FR-030). Mọi chuỗi/format/tọa độ phải lấy từ `src-tauri/src/constants/` (`export.rs`, `excel_layout/*`, `calendar.rs`, `sheets.rs`); không hardcode trong writer/exporter.

## 1. Tên file xuất (thay thế FR-021 của 001)

- Dạng: `実績稼働時間管理表_製造第二課-<YYYYMMDD bắt đầu>-<YYYYMMDD kết thúc>.xlsx`.
- `<YYYYMMDD bắt đầu>` = `config.period_start` định dạng `OUTPUT_DATE_CHRONO_FORMAT` (`%Y%m%d`, tức `OUTPUT_DATE_FORMAT = "YYYYMMDD"`).
- `<YYYYMMDD kết thúc>` = `config.period_end` cùng format.
- Dùng đúng khoảng ngày hiệu lực của kỳ đã chọn, kể cả khi người dùng đổi khoảng ngày; **không** dùng ngày hiện tại/`export_date`.
- Ví dụ: kỳ `2026-11-02` → `2026-12-15`: `実績稼働時間管理表_製造第二課-20261102-20261215.xlsx`.
- Nếu tệp đích đã tồn tại (kể cả đã có `(1)`, tên nhiều dấu chấm): thêm hậu tố `(1)`, `(2)`... ngay trước `.xlsx` qua `publish_unique_file`; ví dụ `...-20261102-20261215(1).xlsx`. Không bao giờ ghi đè; an toàn đồng thời; không dùng regex đuôi số.
- `MonthlyReportConfig` không còn trường `exportDate`/`standardDays`; `AppDefaults.exportDate` chỉ là gợi ý tháng mặc định cho UI, không tham gia đặt tên.

## 2. Ô H5 sheet `実績稼働時間` (thay thế FR-017 của 001)

- `H5 = ReportCalendar.working_days` — tổng số ngày làm việc thực tế của kỳ:
  - Chỉ đếm ngày Thứ 2–Thứ 6 nằm trong `[period_start, period_end]`.
  - Loại các ngày thuộc danh sách ngày lễ hiện hành từ Settings (`config.holidays`).
  - Ngày lễ rơi vào Thứ 7/Chủ nhật không bị trừ (không có ngày làm việc để trừ, không trừ hai lần).
  - Nhiều ngày lễ liên tiếp/trùng ngày lễ đã dedup vẫn chỉ trừ đúng một lần/ngày.
  - Toàn bộ kỳ là ngày nghỉ (cuối tuần + lễ) → `H5 = 0`, không âm.
  - Không dùng số ngày cố định của tháng, không dùng `standard_days`; **không còn** khả năng/ô ghi đè thủ công `H5`.
- `D{r}` giữ công thức `=$H$5*$C$5-<leaveHours>` (formula builder `summary_d_formula`), dùng giá trị `H5` tự tính; `leave_hours` vẫn tính bằng `standard_daily_hours` đồng bộ `C5` trên ngày làm việc (Thứ 2–Thứ 6, không lễ) có timelog.
- `H4` vẫn `YYYY/MM/DD->YYYY/MM/DD` theo `period_start`/`period_end`; `L4` vẫn `<N>名`; `C5` đồng bộ `standard_daily_hours`; `M5` giữ ngưỡng cảnh báo.

## 3. Công thức tổng hợp dạng đến dòng trên dòng hiện tại (thay thế FR-016/FR-019 của 001)

Quy tắc chung: với ô tổng ở dòng `N` (Summary total `t = 9 + N_employees`; TimeSheet total `t = 6 + số_ngày_lưới`), mọi công thức tổng `SUM` dùng dải:

```
=SUM(<cột><dòng_dữ_liệu_đầu_tiên>:<cột><N-1>)
```

- Summary total row `t`: cột D–J dùng `=SUM({col}9:{col}{t-1})` (ví dụ `t=12`, `=SUM(D9:D11)`). Không dùng `=SUM(D9:D28)` hay `=SUM(D9:D50)` cố định.
- TimeSheet total row `t`: cột D–I dùng `=SUM({col}6:{col}{t-1})` (ví dụ `t=30`, `=SUM(D6:D29)`). Không dùng `=SUM(D6:D28)`/`D6:D49` cố định.
- Các công thức đếm trạng thái dùng range kết thúc `t-1`: `summary_total_m_formula` `COUNTIF(M9:M{t-1},...)`; Dashboard `I6` `COUNTIF(実績稼働時間!M9:M{t-1},"*要警戒*")`.
- Helper nguồn duy nhất trong `constants/excel_layout/formulas.rs`: `sum_above_formula(column, first_data_row, total_row)` → `=SUM(col{first}:col{total_row.saturating_sub(1)})`; các builder khác gọi helper thay vì tự ghép range.
- **Template normalization**: sau khi writers dựng workbook (trên bản sao bộ nhớ), `excel/formula_normalizer.rs` quét các ô công thức trên sheet `実績稼働時間` và mọi `TimeSheet_*`:
  - Nếu ô nằm ở dòng tổng và chứa `SUM(<cột>X:<cột>Y)` với `X/Y` cố định → viết lại `X = first_data_row`, `Y = row - 1`.
  - Chuẩn hóa tham chiếu cố định trong template nếu còn (ví dụ Summary/Cột D–J, TimeSheet D–I) theo cùng quy tắc; không để công thức trỏ dòng tổng/template cũ (`$D$50`, `D22`...) ngoài phạm vi do writer kiểm soát.
  - Chạy trước `recalculate_workbook`; recalc vẫn ghi `<v>` cache + `calcPr@fullCalcOnLoad="1"`.
- **Thêm/bớt dòng**: worksheet công thức phải tự cập nhật khi chèn/xóa dòng dữ liệu phía trên dòng tổng; test mô phỏng chèn thêm dòng dữ liệu (và chèn phần tử vào vùng dữ liệu) rồi recalc: công thức/tham chiếu tổng và giá trị cache phản ánh đúng dữ liệu mới, không cần sửa tay.
- Không còn công thức lỗi (`#REF!`, `#DIV/0!`, `#VALUE!`, `#NAME?`, `#N/A`) sau recalc trong kịch bản hợp lệ; gặp hàm/cú pháp ngoài whitelist hoặc chu trình → `FORMULA_UNSUPPORTED`/`RECALCULATION_FAILED`, không tạo file.

## 4. Template gốc & fixture

- **Bất biến**: `src-tauri/resources/templates/実績稼働時間管理表_製造第二課.xlsx` và fixture `src-tauri/tests/fixtures/template_standard.xlsx` MUST NOT bị ghi/đổi; exporter chỉ đọc bytes, thao tác trên `Workbook` trong bộ nhớ; test so sánh hash/nội dung trước–sau.
- Không cần sửa template gốc để có công thức động: writers ghi công thức dynamic + normalizer chuẩn hóa trên bản sao. Nếu người dùng cung cấp `template_path` khác có công thức cũ, normalizer vẫn xử lý.
- **Fixture**:
  - Giữ `template_standard.xlsx` làm chuẩn compatibility (có thể chứa công thức mẫu cũ ở vùng sẽ bị writer ghi đè/normalizer xử lý).
  - Thêm `template_legacy_formulas.xlsx` chứa `=SUM(D6:D28)`/`=SUM(D9:D28)` và tham chiếu cố định để test normalizer.
  - Giữ CSV timelog fixtures; thêm fixture CSV/JSON cấu hình cho settings; mọi test dùng `tempfile::tempdir()`.
- `template_validator` tiếp tục kiểm tra tồn tại, sheet bắt buộc `実績稼働時間`, `集計_Dashboard`, `TimeSheet_`, ô neo `H4/H5/L4/C5/M5`, `C5 > 0`, `M5 > 0`; không yêu cầu nội dung công thức mẫu.

## 5. Hợp đồng kiểm thử bắt buộc

- **Tên file**: đúng `<start>-<end>` cho nhiều kỳ/đổi khoảng ngày; không dùng ngày hiện tại; lần 2 → `(1)`, có `(1)` → `(2)`; tên nhiều dấu chấm; đồng thời; không ghi đè file cũ.
- **H5**: kỳ có cuối tuần + lễ trong tuần; lễ trùng cuối tuần; nhiều lễ; toàn kỳ nghỉ → 0; thay đổi holidays hiện hành áp dụng ngay lần xuất kế tiếp; không còn `standard_days`.
- **Công thức**: Summary total & TimeSheet total đúng `=SUM(first:N-1)`; không còn `=SUM(D6:D28)`/range cố định; chèn/xóa dòng + recalc đúng; COUNTIF range `...:M{t-1}`; `D9` giữ `=$H$5*$C$5-<leave>`; cached value khớp tính độc lập.
- **Template**: hash template gốc/fixture không đổi; fixture legacy formulas được normalize; recalc không lỗi; `fullCalcOnLoad=1`; chart/conditional formatting preservation giữ như 001.
