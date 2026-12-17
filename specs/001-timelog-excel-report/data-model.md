# Data Model: Tổng hợp Timelog CSV & Xuất Báo cáo Excel theo Template

**Feature**: `001-timelog-excel-report` | **Date**: 2026-12-17 | **Plan**: [plan.md](./plan.md) | **Spec**: [spec.md](./spec.md)

Tất cả model dưới đây được định nghĩa **một lần duy nhất bằng Rust** trong `src-tauri/src/models/`, serialize qua `serde` và sinh binding TypeScript bằng `tauri-specta` vào `src/models/generated/bindings.ts`. Frontend không tự định nghĩa lại field nghiệp vụ; `src/models/ui.ts` chỉ chứa view-model thuần UI.

Quy ước chung:
- Ngày tháng: `chrono::NaiveDate`, serialize JSON dạng ISO `YYYY-MM-DD`; giờ: `f64` hữu hạn (đơn vị giờ, cho phép 0, không âm, không NaN/Infinity); chuỗi được trim ở biên parse/validate.
- Enum serialize `SCREAMING_SNAKE_CASE` (ví dụ `MAIN_WORK`).
- Đường dẫn tệp: `String` UTF-8 tại biên IPC (backend chuyển sang `PathBuf` nội bộ).

---

## 1. `IssueCategory` (enum)

| Giá trị | Ý nghĩa nghiệp vụ | Nhãn tiếng Nhật (constant duy nhất) |
|---|---|---|
| `MAIN_WORK` | Giờ làm chính | `主業務` (`constants::categories::CATEGORY_MAIN_WORK_LABEL`) |
| `SUPPORT` | Giờ hỗ trợ | `サポート作業` (`CATEGORY_SUPPORT_LABEL`) |
| `WAITING` | Giờ rảnh / chờ | `作業待ち` (`CATEGORY_WAITING_LABEL`) |
| `OVERTIME` | Giờ OT | `残業` (`CATEGORY_OVERTIME_LABEL`) |

**Quy tắc phân loại** (chi tiết ở [contracts/csv-input-contract.md](./contracts/csv-input-contract.md)):
- Lấy phần sau mã task `#xxxx` trong cột `Issue`, bỏ mã task và khoảng trắng thừa.
- So khớp chính xác với đúng 4 nhãn tiếng Nhật trên; không suy luận theo mã task hay cột `Activity`/`Tracker`.
- Giá trị ngoài 4 nhãn hoặc không xác định được nhãn → **không gán loại**, sinh `RowWarning`, dòng bị loại khỏi tổng hợp.
- Chuỗi tiếng Nhật chỉ được định nghĩa trong `constants::categories`; lưu `IssueCategory` trong model và tra nhãn khi cần hiển thị/ghi Excel.

---

## 2. `TimelogRow`

Một dòng CSV hợp lệ đã được parse và phân loại.

| Field | Kiểu | Mô tả | Ràng buộc |
|---|---|---|---|
| `source_file_id` | `String` (UUID) | ID phiên của `FileEntry` nguồn | Khớp một `FileEntry.id` trong phiên |
| `source_file_name` | `String` | Tên tệp CSV nguồn | Không rỗng |
| `source_line` | `u32` | Số dòng bản ghi (1-based, tính cả header theo vị trí CSV) | ≥ 1 |
| `date` | `NaiveDate` | Ngày từ cột `Date` | Parse thành công theo format chấp nhận (`M/D/YYYY` như mẫu `12/17/2026`, `YYYY/MM/DD`, `YYYY-MM-DD`) |
| `user` | `String` | Giá trị cột `User` (tên thật nhân sự) | Không rỗng sau trim |
| `issue_raw` | `String` | Giá trị gốc cột `Issue` | Không rỗng; phục vụ truy vết/cảnh báo |
| `category` | `IssueCategory` | Loại công việc phân loại được | Một trong 4 giá trị enum |
| `comment` | `String` | Giá trị cột `Comment` (đã xử lý quoted multiline) | Được phép rỗng |
| `hours` | `f64` | Giá trị cột `Hours` | Hữu hạn, ≥ 0; giá trị lỗi không tạo `TimelogRow` mà sinh `RowWarning` |

**Không khử trùng**: hai `TimelogRow` giống hệt nhau cả 5 cột nguồn ở 2 tệp khác nhau vẫn tồn tại độc lập và đều được cộng dồn.

---

## 3. `DailyUserSummary`

Kết quả tổng hợp theo khóa `(user, date)` từ toàn bộ các `TimelogRow` hợp lệ trong phiên.

| Field | Kiểu | Mô tả | Ràng buộc |
|---|---|---|---|
| `user` | `String` | Nguyên giá trị `User` gốc trong CSV (dùng cho tổng hợp và hiển thị log) | Không rỗng; MUST NOT bị thay bằng `short_name`/`role`; ánh xạ map nhân sự chỉ áp dụng khi xuất báo cáo |
| `date` | `NaiveDate` | Ngày làm việc | Hợp lệ |
| `main_work_hours` | `f64` | Tổng giờ `MAIN_WORK` | ≥ 0 |
| `support_hours` | `f64` | Tổng giờ `SUPPORT` | ≥ 0 |
| `waiting_hours` | `f64` | Tổng giờ `WAITING` | ≥ 0 |
| `overtime_hours` | `f64` | Tổng giờ `OVERTIME` | ≥ 0 |
| `total_hours` | `f64` | Tổng 4 loại | `= main + support + waiting + overtime`; ≥ 0 |
| `comments` | `Vec<String>` | Danh sách comment theo thứ tự nạp file/dòng | Mỗi comment rỗng bị bỏ qua; giữ nguyên nội dung gồm cả xuống dòng nội tại; khi xuất Excel nối bằng `\n`, mỗi comment một dòng |

**Quy tắc tổng hợp**:
- Khóa nhóm là `(user, date)` trên toàn bộ các tệp còn trong phiên; thứ tự cộng hưởng theo thứ tự nạp tệp (`FileEntry.loaded_order`) và thứ tự dòng trong tệp.
- Comment nối theo đúng thứ tự nạp; comment rỗng không tạo dòng trống thừa; comment có nhiều dòng bên trong được giữ nguyên.
- Khi xóa/thêm tệp, backend tổng hợp lại toàn bộ từ các tệp còn lại; không lưu cache sai lệch.
- Danh sách `DailyUserSummary` trả về sắp xếp ổn định: theo `user` tăng dần (theo thứ tự xuất hiện/map khi hiển thị, backend có thể trả sort theo `user` rồi `date`), rồi `date` tăng dần.

---

## 4. `EmployeeMapping`

Ánh xạ nhân sự, lưu bền vững trong `employee_mappings.json`.

| Field | Kiểu | Mô tả | Ràng buộc |
|---|---|---|---|
| `short_name` | `String` | Tên viết tắt, dùng làm hậu tố sheet `TimeSheet_<short_name>` và cột B sheet tổng hợp | Trim không rỗng; duy nhất không phân biệt hoa thường; chỉ gồm ký tự hợp lệ cho tên sheet Excel (không chứa `\ / ? * [ ] :`); độ dài ≤ 21 ký tự để `TimeSheet_` (10) + `short_name` ≤ 31 ký tự; không bắt đầu/kết thúc bằng `'` |
| `full_name` | `String` | Tên thật, dùng ánh xạ với cột `User` trong CSV | Trim không rỗng; nên duy nhất không phân biệt hoa thường (nếu trùng, áp dụng bản ghi khớp đầu tiên và cảnh báo) |
| `role` | `String` | Vai trò hiển thị ở cột C sheet `実績稼働時間` và cột B `集計_Dashboard` | Trim; được phép rỗng (khi chưa có thông tin) |

**Quy tắc ánh xạ & fallback**:
- `TimelogRow.user` và `DailyUserSummary.user` MUST giữ nguyên `User` gốc từ CSV trong suốt quá trình tổng hợp và hiển thị log; không ánh xạ nhân sự ở các bước này (FR-013).
- Ánh xạ `EmployeeMapping` MUST chỉ áp dụng khi xuất báo cáo: tra cứu theo `full_name == TimelogRow.user` gốc (trim, so khớp chính xác; chuẩn hóa khoảng trắng biên), sau đó dùng `short_name` để đặt tên sheet `TimeSheet_<short_name>` và điền tên viết tắt (cột B sheet `実績稼働時間`, tên nhân sự ở sheet liên quan), dùng `role` để điền cột vai trò (cột C sheet `実績稼働時間`, cột B `集計_Dashboard` và nơi hiển thị vai trò trong báo cáo).
- Nhân sự có dữ liệu CSV nhưng chưa có map vẫn được xuất báo cáo: `short_name` tạm = `sanitize_sheet_name(user)` (thay ký tự cấm bằng `_`, cắt ≤ 21 ký tự, thêm hậu tố số nếu trùng tên viết tắt đã dùng), `role` rỗng; sinh cảnh báo trong `ExportResult.warnings`.
- Chỉ nhân sự có **ít nhất một `TimelogRow` hợp lệ trong kỳ báo cáo** mới được đưa vào báo cáo Excel.

**Validation lỗi** (FR-012): trả `AppError` mã `MAPPING_INVALID` kèm danh sách lỗi theo chỉ số bản ghi/trường; không ghi tệp cấu hình nếu có bất kỳ lỗi nào.

---

## 5. `MonthlyReportConfig`

Cấu hình một lần xuất báo cáo, do UI dựng (mặc định từ tháng/năm + holiday config, cho phép ghi đè trước khi xuất).

| Field | Kiểu | Mô tả | Mặc định / Ràng buộc |
|---|---|---|---|
| `year` | `i32` | Năm báo cáo | Hợp lệ (ví dụ 2000..=9999) |
| `month` | `u8` | Tháng báo cáo | 1..=12 |
| `period_start` | `NaiveDate` | Ngày bắt đầu kỳ (ghi đè được) | Mặc định ngày 1 của tháng; `≤ period_end` |
| `period_end` | `NaiveDate` | Ngày kết thúc kỳ (ghi đè được) | Mặc định ngày cuối tháng; `≥ period_start` |
| `standard_days` | `u32` | Số ngày chuẩn ghi vào `H5` (ghi đè được) | ≥ 1; mặc định = số ngày của tháng đã chọn (`days_in_month(year, month)`) |
| `standard_daily_hours` | `f64` | Chuẩn giờ/ngày dùng chung cho tính `leave_hours` (`max(0, standard_daily_hours - tổng_giờ_ngày)`) và công thức cột D (`=$H$5*$C$5-{leaveHours}`) | > 0 (lỗi `INVALID_REPORT_CONFIG` nếu ≤ 0); mặc định 8.0 (hằng `DEFAULT_STANDARD_DAILY_HOURS`); MUST đồng bộ với ô `C5` template nếu có: nếu template có `C5` hợp lệ > 0 thì dùng giá trị đó làm chuẩn, ngược lại ghi `standard_daily_hours` vào `C5` |
| `holidays` | `Vec<NaiveDate>` | Danh sách ngày lễ hiệu lực (đã ghi đè hoặc lấy từ holiday config) | Chuẩn hóa sort tăng dần + dedup; ngày ngoài kỳ không ảnh hưởng; rỗng hợp lệ |
| `output_dir` | `String` | Thư mục đích ghi tệp Excel | Không rỗng; tồn tại và ghi được (kiểm tra trước khi xuất) |
| `template_path` | `Option<String>` | Đường dẫn template; `None` dùng template mặc định trong resource | Nếu `Some` phải tồn tại, đọc được, đủ sheet bắt buộc |
| `export_date` | `NaiveDate` | Ngày dùng cho tên tệp `...-{YYYYMMDD}.xlsx` | Mặc định ngày local hiện tại do backend đề xuất; hợp lệ |

**Quan hệ**: `MonthlyReportConfig` + toàn bộ `DailyUserSummary` của phiên + `EmployeeMapping` + template tạo ra `ExportResult`. `preview_report_calendar(config)` trả `ReportCalendar` để UI xem trước tuần/ngày/ngày lễ.

**Validation lỗi**: `INVALID_REPORT_CONFIG` (start > end, tháng sai, ngày chuẩn < 1, giờ chuẩn ≤ 0); `TEMPLATE_NOT_FOUND`/`TEMPLATE_INVALID`; `OUTPUT_DIR_NOT_WRITABLE`; `NO_EMPLOYEES_IN_PERIOD`.

---

## 6. `FileEntry`

Đại diện một tệp CSV đã nạp trong phiên làm việc (FR-001/FR-002/FR-008).

| Field | Kiểu | Mô tả | Ràng buộc |
|---|---|---|---|
| `id` | `String` (UUID) | ID duy nhất trong phiên | Không rỗng, duy nhất |
| `file_name` | `String` | Tên tệp hiển thị (không gồm thư mục) | Không rỗng |
| `path` | `String` | Đường dẫn tệp người dùng đã chọn/kéo thả | Không rỗng; backend đã kiểm tra khi nạp |
| `loaded_order` | `u32` | Thứ tự nạp (0-based tăng dần) | Duy nhất trong phiên; quyết định thứ tự comment |
| `row_count` | `u32` | Tổng số dòng dữ liệu CSV đã đọc (không tính header) | ≥ 0 |
| `valid_row_count` | `u32` | Số dòng tạo thành `TimelogRow` hợp lệ | ≤ `row_count` |
| `warning_count` | `u32` | Số cảnh báo của tệp (dòng lỗi + lỗi mức file nếu có) | ≥ 0 |
| `status` | `FileStatus` | Trạng thái nạp tệp | `OK` (không cảnh báo), `WITH_WARNINGS` (có dòng/cảnh báo bị bỏ qua), `FAILED` (không đọc được hoặc thiếu cột bắt buộc; không có dòng hợp lệ) |

**Enum `FileStatus`**: `OK`, `WITH_WARNINGS`, `FAILED`.

**Quy tắc vòng đời**:
- `import_timelog_files(paths)` thêm các `FileEntry` theo thứ tự đường dẫn truyền vào; tệp `FAILED` vẫn xuất hiện trong danh sách kèm cảnh báo mức file để người dùng biết và có thể xóa.
- `remove_timelog_file(file_id)` xóa entry tương ứng và toàn bộ `TimelogRow` của nó, sau đó tổng hợp lại; xóa hết trả danh sách/tổng hợp rỗng.
- `clear_timelog_files()` xóa toàn bộ phiên.
- Không có trạng thái lưu bền vững qua lần chạy ứng dụng (phiên làm việc trong bộ nhớ); map nhân sự và holiday config mới lưu bền vững.

---

## 7. Supporting models

### `RowWarning`
| Field | Kiểu | Mô tả |
|---|---|---|
| `file_id` | `Option<String>` | ID tệp liên quan (nếu có) |
| `file_name` | `String` | Tên tệp hiển thị |
| `line` | `u32` | Số dòng CSV (0 nếu lỗi mức file) |
| `field` | `Option<String>` | Tên cột liên quan (`Date`, `Hours`, `Issue`..., nếu có) |
| `code` | `WarningCode` | Mã cảnh báo có kiểu |
| `message` | `String` | Thông điệp tiếng Việt rõ ràng cho người dùng |

`WarningCode`: `CSV_READ_ERROR`, `CSV_MISSING_COLUMNS`, `CSV_INVALID_ENCODING`, `CSV_INVALID_DATE`, `CSV_INVALID_HOURS`, `CSV_UNKNOWN_ISSUE_CATEGORY`, `CSV_MISSING_TASK_CODE`, `CSV_EMPTY_USER`, `UNMAPPED_EMPLOYEE`, `SHORT_NAME_COLLISION` (và các mã mở rộng có thể thêm nhưng phải giữ enum có kiểu).

### `ParsedFile` (nội bộ backend, không gửi toàn bộ qua IPC)
| Field | Kiểu | Mô tả |
|---|---|---|
| `entry` | `FileEntry` | Metadata hiển thị |
| `rows` | `Vec<TimelogRow>` | Các dòng hợp lệ theo thứ tự đọc |
| `warnings` | `Vec<RowWarning>` | Cảnh báo của tệp |

### `HolidayConfig`
| Field | Kiểu | Mô tả |
|---|---|---|
| `holidays` | `Vec<NaiveDate>` | Danh sách ngày lễ lưu bền vững trong `holiday_config.json`; sort + dedup khi lưu/đọc |

### `ReportCalendar` / `ReportWeek` / `ReportDay`
| Model | Field | Kiểu | Mô tả |
|---|---|---|---|
| `ReportCalendar` | `period_start`, `period_end` | `NaiveDate` | Kỳ hiệu lực |
| | `weeks` | `Vec<ReportWeek>` | Các tuần có ngày Thứ 2–Thứ 6 trong kỳ, đánh số liên tục từ 1 |
| | `working_days` | `u32` | Số ngày làm việc thực tế (Thứ 2–Thứ 6, không phải lễ) |
| | `holiday_days` | `u32` | Số ngày lễ rơi vào Thứ 2–Thứ 6 trong kỳ (vẫn có dòng trong bảng, tô màu nền phân biệt, không tính là ngày làm việc) |
| `ReportWeek` | `index` | `u32` | 1-based (`Week1`...) |
| | `start`, `end` | `NaiveDate` | Khoảng Thứ 2–Chủ nhật đã cắt theo kỳ |
| | `days` | `Vec<ReportDay>` | Tối đa 5 ngày Thứ 2–Thứ 6 trong kỳ, tăng dần; bao gồm cả ngày lễ rơi vào Thứ 2–Thứ 6 (đánh dấu `is_holiday=true`) |
| `ReportDay` | `date` | `NaiveDate` | Ngày |
| | `day_type` | `ReportDayType` | `WORKDAY` hoặc `HOLIDAY` (chỉ sinh cho Thứ 2–Thứ 6) |
| | `weekday_label` | `String` | Nhãn thứ tiếng Nhật từ constant (`月`…`金`) |
| | `week_label` | `String` | `Week<n> (<thứ> MM/DD)` dựng từ constant format |
| | `is_holiday` | `bool` | `day_type == HOLIDAY`; ngày lễ vẫn giữ dòng trong bảng TimeSheet (`is_holiday=true`), được tô màu nền phân biệt, nhưng MUST bị loại khỏi ngày làm việc, khỏi `leave_hours` và khỏi các ô tổng (kể cả khi CSV có dữ liệu giờ ngày đó) |

Không có `ReportDay` cho Thứ 7/Chủ nhật (bị bỏ khỏi lưới nhưng vẫn tính vào biên tuần để cắt kỳ). Ngày lễ rơi vào Thứ 7/Chủ nhật không tạo `ReportDay`/dòng trong bảng.

### `EmployeePeriodSummary` (nội bộ exporter / có thể phơi ra preview)
| Field | Kiểu | Mô tả |
|---|---|---|
| `mapping` | `EmployeeMapping` | Map hiệu lực tra theo `User` gốc từ CSV khi export (kể cả fallback cho nhân sự chưa map) |
| `is_unmapped` | `bool` | `true` nếu dùng tên viết tắt tạm |
| `sheet_name` | `String` | `TimeSheet_<short_name>` |
| `days` | `Vec<TimeSheetDayData>` | Dữ liệu từng ngày Thứ 2–Thứ 6 trong kỳ (kể cả ngày lễ được giữ dòng với `is_holiday=true`); ngày lễ không có giờ/comment và không được cộng vào tổng |
| `leave_hours` | `f64` | Tổng `max(0, standard_daily_hours - daily_total)` trên ngày làm (Thứ 2–Thứ 6, `is_holiday=false`) có timelog; dùng đúng `MonthlyReportConfig.standard_daily_hours` đã đồng bộ với `C5`; bỏ qua ngày lễ (kể cả khi có dữ liệu), cuối tuần và ngày không có timelog |
| `totals` | `CategoryTotals` | Tổng từng loại của các dòng ngày làm việc để đối chiếu/kiểm thử; loại trừ dòng ngày lễ (`is_holiday=true`) |
| `total_row` | `u32` | Hàng tổng thực tế trong `TimeSheet_<short_name>` sau khi dựng |

`CategoryTotals { main_work, support, waiting, overtime, total }`.

### `ExportResult`
| Field | Kiểu | Mô tả |
|---|---|---|
| `output_path` | `String` | Đường dẫn tuyệt đối tệp Excel đã tạo |
| `file_name` | `String` | Tên tệp cuối cùng (có thể có `(n)`) |
| `sheet_names` | `Vec<String>` | Danh sách sheet trong tệp kết quả theo thứ tự |
| `employees_exported` | `u32` | Số nhân sự có dữ liệu trong kỳ được xuất |
| `recalculated_cells` | `u32` | Số ô công thức đã tính lại và ghi cache |
| `warnings` | `Vec<RowWarning>` | Cảnh báo (ví dụ `UNMAPPED_EMPLOYEE`, `SHORT_NAME_COLLISION`) |

### `AppError` / `AppErrorCode`
`AppError { code: AppErrorCode, message: String, details: Option<serde_json::Value> }`.

`AppErrorCode`: `CSV_READ_FAILED`, `CSV_MISSING_COLUMNS`, `MAPPING_INVALID`, `CONFIG_IO_ERROR`, `HOLIDAY_CONFIG_INVALID`, `INVALID_REPORT_CONFIG`, `TEMPLATE_NOT_FOUND`, `TEMPLATE_INVALID`, `NO_EMPLOYEES_IN_PERIOD`, `OUTPUT_DIR_NOT_WRITABLE`, `OUTPUT_WRITE_FAILED`, `FORMULA_UNSUPPORTED`, `RECALCULATION_FAILED`, `SHEET_NAME_INVALID`, `FILE_NOT_FOUND`, `INTERNAL_ERROR`.

---

## 8. Quan hệ & luồng dữ liệu

```text
CSV files ──parse──> TimelogRow* ──group by (user, date)──> DailyUserSummary*
   │                      │
   └──> FileEntry*        └── + EmployeeMapping ──resolve──> EmployeePeriodSummary*
                                    │                              │
MonthlyReportConfig ──calendar/holiday──> ReportCalendar           │
                                    │                              ▼
                                    └──────────────> Excel exporter (template)
                                                             │
                                                             ├─ TimeSheet_<short>* (weeks/days/formulas)
                                                             ├─ 実績稼働時間 (summary rows/totals/formulas)
                                                             ├─ 集計_Dashboard (summary rows/chart)
                                                             ├─ recalculator (cached values)
                                                             └─ output_naming (atomic unique file)
                                                             ▼
                                                        ExportResult
```

**Ràng buộc toàn cục**:
- Mọi giá trị giờ trong model là số không âm; tổng ngày = tổng 4 loại; tổng kỳ = tổng các ngày làm việc có dữ liệu (không gồm ngày lễ).
- `leave_hours` và công thức cột D dùng chung một giá trị `standard_daily_hours` hiệu lực đã đồng bộ với ô `C5` của template; không hardcode số 8 trong tính toán.
- `DailyUserSummary.user` (và log hiển thị) giữ nguyên `User` gốc từ CSV; `EmployeeMapping` chỉ được áp dụng khi xuất báo cáo để lấy `short_name`/`role`.
- Mọi phép cộng dồn phục vụ kiểm thử so sánh với sai số ≤ `1e-9`.
- Không có chuỗi tên sheet/nhãn loại/trạng thái/tọa độ Excel nào ngoài `src-tauri/src/constants/`.

---

## 9. Hằng số & tọa độ Excel (tóm tắt; đầy đủ tại contract)

Các module constants (Rust, `src-tauri/src/constants/`):

- `sheets.rs`: `SHEET_SUMMARY = "実績稼働時間"`, `SHEET_DASHBOARD = "集計_Dashboard"`, `SHEET_TIMESHEET_PREFIX = "TimeSheet_"`, `REQUIRED_TEMPLATE_SHEETS`.
- `categories.rs`: 4 nhãn `主業務`, `サポート作業`, `作業待ち`, `残業`, bảng ánh xạ `IssueCategory ↔ label`.
- `status.rs`: 3 chuỗi trạng thái đánh giá, từ khóa `要警戒`/`要注意`, ngưỡng `0.85` (ngưỡng cảnh báo chính `M5` đọc từ template).
- `csv_schema.rs`: `Date`, `User`, `Issue`, `Comment`, `Hours`.
- `calendar.rs`: `JP_WEEKDAYS = ["月","火","水","木","金","土","日"]`, format nhãn tuần/kỳ/quy mô, `DEFAULT_STANDARD_DAILY_HOURS = 8.0` (giá trị mặc định/fallback của `standard_daily_hours`, dùng chung cho `leave_hours`, công thức cột D và đồng bộ `C5`).
- `export.rs`: template name, output stem, extension `xlsx`, suffix pattern `({n})`, date format `YYYYMMDD`.
- `excel_layout/summary.rs`, `dashboard.rs`, `timesheet.rs`, `formulas.rs`: toàn bộ tọa độ ô/hàng/cột/merge/chart/formula template. Bảng đối chiếu 1-1 với [contracts/excel-template-contract.md](./contracts/excel-template-contract.md).
