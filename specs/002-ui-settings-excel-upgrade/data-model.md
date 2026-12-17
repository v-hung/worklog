# Data Model: Nâng cấp giao diện, Settings và xuất Excel

**Feature**: `002-ui-settings-excel-upgrade` | **Date**: 2026-12-17 | **Plan**: [plan.md](./plan.md) | **Spec**: [spec.md](./spec.md)

Tài liệu mô tả các entity mới/cập nhật so với [001 data-model](../../001-timelog-excel-report/data-model.md). Các entity không được nhắc đến giữ nguyên theo 001 (`TimelogRow`, `DailyUserSummary`, `FileEntry`, `ParsedFile`, `RowWarning`, `ReportCalendar`, `ReportWeek`, `ReportDay`, `EmployeePeriodSummary`, `ExportResult`, `AppError`, `AppErrorCode` cũ). Rust vẫn là nguồn chân lý duy nhất; binding TypeScript sinh bằng `tauri-specta` vào `src/models/generated/bindings.ts` (không sửa tay).

Quy ước chung:
- Ngày: `chrono::NaiveDate`, JSON ISO `YYYY-MM-DD`; giờ: `f64` hữu hạn; chuỗi trim tại biên parse/validate.
- Enum `SCREAMING_SNAKE_CASE`; struct JSON `camelCase` (trừ file CSV có header snake_case cố định).
- Đường dẫn tệp: `String` UTF-8 tại biên IPC.

---

## 1. `EmployeeMapping` (giữ nguyên schema 001)

| Field | Kiểu | Mô tả | Ràng buộc |
|---|---|---|---|
| `short_name` | `String` (JSON `shortName`) | Tên viết tắt; cột B Summary, hậu tố `TimeSheet_`, cột A Dashboard | Trim không rỗng; ≤ 21 ký tự; không chứa `\ / ? * [ ] :`; không bắt đầu/kết thúc `'`; duy nhất không phân biệt hoa thường |
| `full_name` | `String` (JSON `fullName`) | Tên thật, khớp `User` gốc CSV khi export | Trim không rỗng; nếu trùng (khác hoa thường) áp dụng bản đầu tiên + cảnh báo |
| `role` | `String` (JSON `role`) | Vai trò; cột C Summary/cột B Dashboard | Trim; **được phép rỗng** |

**Persistence**: `employee_mappings.json` là mảng JSON `[ { "shortName": "...", "fullName": "...", "role": "..." } ]` — **không đổi format** để tương thích file cũ. Ghi bằng `write_json_atomic` (temp cùng thư mục + rename), validate toàn bộ trước khi ghi; lỗi `MAPPING_INVALID` với `details` mảng `{ index, field, reason }` (hoặc `{ line, column, field, reason }` khi import CSV).

**Validation dùng chung**: `employee_store::validate_mappings` (hoặc helper dùng chung với `settings_csv`) áp dụng cho Save, Import CSV, Export CSV.

---

## 2. `Holiday` (mới)

Một ngày nghỉ lễ có tên/mô tả, lưu trong `holiday_config.json`.

| Field | Kiểu | Mô tả | Ràng buộc |
|---|---|---|---|
| `date` | `NaiveDate` (JSON `date`) | Ngày nghỉ | Bắt buộc; strict `YYYY-MM-DD` khi parse CSV; ngày dương lịch hợp lệ; duy nhất trong danh sách |
| `name` | `String` (JSON `name`) | Tên/mô tả ngày lễ | Bắt buộc; trim không rỗng sau trim; không giới hạn độ dài cứng ngoài kích thước hợp lý của UI/JSON |

**Quan hệ**: danh sách `Holiday` là nguồn cho `HolidayConfig`; khi export Excel, chỉ các `date` được chuyển thành `MonthlyReportConfig.holidays` (`Vec<NaiveDate>`) để tính ngày làm việc thực tế/`H5` và lưới TimeSheet (ngày lễ vẫn có hàng, tô xám, không cộng giờ). `name` chỉ dùng hiển thị/cấu hình, không ghi vào workbook.

---

## 3. `HolidayConfig` (mở rộng v2, tương thích v1)

### 3.1 Canonical v2 (ghi ra file)

```json
{
  "version": 2,
  "holidays": [
    { "date": "2026-11-03", "name": "文化の日" },
    { "date": "2026-11-23", "name": "勤労感謝の日" }
  ]
}
```

| Field | Kiểu | Mô tả | Ràng buộc |
|---|---|---|---|
| `version` | `u32` | Phiên bản schema | Khi ghi luôn `2` (hằng `HOLIDAY_CONFIG_VERSION`); khi đọc thiếu → coi như v2 nếu phần tử là object, v1 nếu phần tử là string; giá trị khác 1/2 → `HOLIDAY_CONFIG_INVALID` |
| `holidays` | `Vec<Holiday>` | Danh sách ngày nghỉ | Sort tăng dần theo `date`; không trùng `date`; `name` không rỗng |

### 3.2 Legacy v1 (đọc được, không ghi lại cho tới lần save/CRUD/import kế tiếp)

```json
{ "holidays": ["2026-11-03", "2026-11-23"] }
```

- Deserializer tùy biến (`#[serde(untagged)]` helper hoặc custom `Deserialize`) chấp nhận mảng chuỗi ISO date.
- Mỗi chuỗi → `Holiday { date, name: LEGACY_HOLIDAY_NAME }` với hằng `LEGACY_HOLIDAY_NAME` trong `src-tauri/src/constants/holidays.rs` (ví dụ `"Ngày lễ"`).
- Sort tăng dần, dedup theo `date` (giữ phần tử đầu tiên); ngày sai định dạng/không tồn tại → `HOLIDAY_CONFIG_INVALID`, **không ghi đè file**.
- Load legacy chỉ đọc (không auto-write); Save/CRUD/Import kế tiếp ghi v2 atomic (migration lazy).

### 3.3 CRUD & persistence

- `load_holiday_config(path)` → `HolidayConfig` v2 đã chuẩn hóa (từ v1 hoặc v2); file chưa có → `{ version: 2, holidays: [] }`; file hỏng/ngày lỗi → `HOLIDAY_CONFIG_INVALID` / `CONFIG_IO_ERROR`.
- `save_holiday_config(path, config)` → validate toàn bộ (ngày hợp lệ, unique, name không rỗng), sort, ghi v2 atomic.
- `add_holiday(path_or_state, holiday)` → thêm nếu `date` chưa tồn tại, ghi atomic, trả config mới; trùng ngày → lỗi `HOLIDAY_CONFIG_INVALID` với chi tiết.
- `update_holiday(path, original_date, holiday)` → tìm bản ghi theo `original_date`; không tồn tại → lỗi; nếu đổi `date` phải không trùng ngày khác; ghi atomic.
- `delete_holiday(path, date)` → xóa bản ghi; không tồn tại → lỗi; ghi atomic.
- Mọi lỗi validate/ghi giữ nguyên file cũ; không để lại file tạm.

---

## 4. `MonthlyReportConfig` (cập nhật so với 001)

Bỏ `standard_days` (H5 tự tính) và `export_date` (tên file theo kỳ).

| Field | Kiểu | Mô tả | Mặc định / Ràng buộc |
|---|---|---|---|
| `year` | `i32` | Năm báo cáo | `2000..=9999` (dùng cho metadata/UI, có thể suy ra từ `period_start`) |
| `month` | `u8` | Tháng báo cáo | `1..=12` |
| `period_start` | `NaiveDate` | Ngày bắt đầu kỳ hiệu lực | Bắt buộc; `≤ period_end` |
| `period_end` | `NaiveDate` | Ngày kết thúc kỳ hiệu lực | Bắt buộc; `≥ period_start` |
| `standard_daily_hours` | `f64` | Giờ chuẩn/ngày dùng cho `leave_hours` và công thức `D = $H$5*$C$5-<leave>`; đồng bộ `C5` | `> 0`, hữu hạn; mặc định `DEFAULT_STANDARD_DAILY_HOURS = 8.0` |
| `holidays` | `Vec<NaiveDate>` | Ngày lễ hiệu lực (từ Settings tại thời điểm export) | Sort + dedup; rỗng hợp lệ; ngày ngoài kỳ không ảnh hưởng |
| `output_dir` | `String` | Thư mục đích | Không rỗng; tồn tại và ghi được |
| `template_path` | `Option<String>` | Template; `None` dùng resource mặc định | Nếu `Some` phải tồn tại/đọc được/đủ sheet & neo |

**Validation**: `validate_report_config` kiểm tra `year`/`month`/`period_start ≤ period_end`/`standard_daily_hours > 0`; **không còn** kiểm tra `standard_days`; lỗi → `INVALID_REPORT_CONFIG`.

**Quan hệ**: `MonthlyReportConfig` + summaries phiên + mappings + template → `ReportCalendar` (có `working_days`) → `ExportResult`. `H5 = ReportCalendar.working_days`; tên file dùng `period_start`/`period_end`; `H5` và `H4` không phụ thuộc `AppDefaults.exportDate`.

**`AppDefaults`** (giữ phần lớn): `templatePath`, `defaultOutputDir`, `exportDate` (gợi ý tháng hiện tại trên UI), `standardDailyHours`, `holidays` (ngày từ config đã chuẩn hóa), `defaultMappingsCount`.

---

## 5. `ReportCalendar` / `working_days` (định nghĩa H5)

Giữ nguyên model 001; nhấn mạnh quy tắc sử dụng:
- `working_days` = số ngày **Thứ 2–Thứ 6** trong `[period_start, period_end]` không thuộc `holidays`.
- Ngày lễ rơi Thứ 7/Chủ nhật không được đếm/trừ (không có `ReportDay` cho cuối tuần) → không trừ trùng.
- Ngày lễ rơi Thứ 2–Thứ 6 vẫn có `ReportDay`/hàng TimeSheet với `is_holiday=true`, tô xám, giờ/comment trống, không tính `leave_hours`/tổng nhưng **không** tính vào `working_days`.
- Toàn bộ kỳ là ngày nghỉ → `working_days = 0`; `H5 = 0`; không âm.
- `holiday_days` = số ngày lễ rơi Thứ 2–Thứ 6 trong kỳ (phục vụ preview UI).

`H5` sheet `実績稼働時間` = `working_days` (số, không phải công thức); `D{r}` = `=$H$5*$C$5-<leave>`; `H4` = `YYYY/MM/DD->YYYY/MM/DD`; `L4` = `<N>名`.

---

## 6. Thực thể phiên UI Timelog (frontend, không qua IPC lưu bền vững)

### 6.1 `TimelogSessionView` (backend, giữ nguyên)

`{ files: FileEntry[], warnings: RowWarning[], summaries: DailyUserSummary[] }`.

### 6.2 `TimelogUiSession` (context/provider frontend)

| Field / Action | Kiểu | Mô tả | Quy tắc |
|---|---|---|---|
| `files` | `FileEntry[]` | Danh sách file đã nạp | Từ backend; xóa file gọi IPC và cập nhật snapshot |
| `warnings` | `RowWarning[]` | Cảnh báo toàn phiên | Từ backend |
| `summaries` | `DailyUserSummary[]` | Tổng hợp theo user gốc/ngày | Từ backend; user đã xóa khỏi phiên không còn trong summaries |
| `dateRange` | `{ start: string; end: string }` (ISO `YYYY-MM-DD`) | Khoảng ngày báo cáo người dùng chọn trên toolbar | Bắt buộc trước khi Export; `start <= end`, ngày hợp lệ; giữ nguyên khi chuyển `/timelog` ↔ `/settings` |
| `selectedUser` | `string \| null` | Nhân sự đang chọn trên carousel | Mặc định user đầu tiên khi có dữ liệu; nếu user biến mất → chọn user hợp lệ còn lại hoặc `null` |
| `setDateRange`, `setSelectedUser` | actions | Cập nhật state phiên | Giữ ở provider trên router, không lưu state cục bộ page |
| `removeUser(user)` | async action | Gọi `remove_timelog_user` backend | Loại user khỏi phiên hiện tại (bảng/tổng hợp/export); không sửa mapping/CSV; nạp lại CSV → user quay lại |

### 6.3 `PersonnelTab` (view-model suy ra)

- Danh sách unique `user` từ `summaries` theo thứ tự ổn định (ví dụ thứ tự xuất hiện/sort backend); mỗi tab hiển thị `user`, active nếu `selectedUser === user`; nút xóa tường minh (`Xóa <user>`) mở confirm; không có gesture xóa.

---

## 7. `CsvExportResult` / lỗi CSV cấu hình (mới)

### `CsvExportResult`

| Field | Kiểu | Mô tả |
|---|---|---|
| `path` | `String` (JSON `path`) | Đường dẫn tuyệt đối/tương đối hiển thị của tệp CSV đã tạo (có thể có `(n)`) |
| `file_name` | `String` (JSON `fileName`) | Tên tệp cuối cùng (đã thêm `(1)`, `(2)`... nếu trùng) |

### Chi tiết lỗi CSV (`AppError.details` cho `CSV_IMPORT_INVALID`)

Mảng các object:

| Field | Kiểu | Mô tả |
|---|---|---|
| `line` | `u32` | Số dòng 1-based trong tệp (tính cả header); `0` nếu lỗi mức file (encoding/không đọc được) |
| `column` | `Option<String>` | Tên cột liên quan (ví dụ `short_name`, `date`) nếu xác định được |
| `field` | `Option<String>` | Trường logic (`shortName`/`fullName`/`role`/`date`/`name`) nếu cần map UI |
| `reason` | `String` | Thông điệp tiếng Việt rõ ràng cho người dùng |

Ví dụ: `{ "line": 3, "column": "short_name", "field": "shortName", "reason": "short_name bị trùng với dòng 2 (không phân biệt hoa thường)." }`.

### `AppErrorCode` mở rộng

Thêm:
- `CSV_IMPORT_INVALID` — lỗi cấu trúc/encoding/validate khi import CSV mapping hoặc holiday; `details` là mảng lỗi trên; **không** ghi dữ liệu.
- `CSV_EXPORT_FAILED` — lỗi ghi file CSV export (ví dụ thư mục không ghi được); không tạo file hỏng/không ghi đè.

Tái sử dụng: `MAPPING_INVALID` (validate mapping từ API/CSV nếu muốn phân biệt), `HOLIDAY_CONFIG_INVALID` (validate holiday từ API/CSV/JSON), `CONFIG_IO_ERROR` (lỗi đọc/ghi file JSON config), `OUTPUT_DIR_NOT_WRITABLE`/`OUTPUT_WRITE_FAILED` (Excel), `INVALID_REPORT_CONFIG`, `TEMPLATE_*`, `NO_EMPLOYEES_IN_PERIOD`, `FORMULA_UNSUPPORTED`, `RECALCULATION_FAILED`.

---

## 8. Quan hệ & luồng dữ liệu

```text
CSV timelog ──import──> SessionStore (files/rows/warnings) ──aggregate──> summaries (User gốc)
                                 │ remove_user(user): lọc rows của user                                 │
                                 │ remove_file(file_id): xóa file + aggregate lại                        │
                                 ▼                                                                        ▼
                        TimelogSessionContext (UI: files, warnings, summaries, dateRange, selectedUser)
                                 │                                                                        │
                                 ├── /timelog: toolbar (dateRange) + file list + carousel (selectedUser) + table
                                 │        └─ Export ──> MonthlyReportConfig(periodStart,periodEnd, holidays từ Settings, outputDir, template, standardDailyHours)
                                 │                              └─> calendar.working_days ──> H5
                                 │                              └─> exporter base name <start>-<end>, formulas dynamic, recalc, publish_unique_file
                                 └── /settings: working list inline
                                          ├─ Save ──> saveEmployeeMappings/saveHolidays ──atomic──> JSON config
                                          ├─ Export CSV ──> validate + UTF-8 BOM + publish_unique_file ──> CsvExportResult
                                          └─ Import CSV ──> validate toàn file ──ok──> atomic replace config (JSON) ──> list chuẩn hóa
                                                              └─ lỗi ──> CSV_IMPORT_INVALID(details) + giữ nguyên dữ liệu

holiday_config.json: v1 {holidays:[date]} ──load──> Holiday{date, name=LEGACY_HOLIDAY_NAME} ──(save/CRUD/import)──> v2 {version:2, holidays:[{date,name}]}
employee_mappings.json: giữ nguyên array camelCase
```

**Ràng buộc toàn cục**:
- `DailyUserSummary.user`/log vẫn giữ `User` gốc từ CSV; mapping chỉ dùng khi export Excel.
- Xóa nhân sự trên carousel chỉ ảnh hưởng phiên hiện tại (rows trong SessionStore), không sửa config/mapping/CSV gốc; nạp lại CSV hoặc phiên mới → xuất hiện lại.
- `H5 = ReportCalendar.working_days`; không có trường ghi đè `standard_days`; `D` formula giữ `=$H$5*$C$5-<leave>`.
- Công thức tổng Summary/TimeSheet/COUNTIF range dùng `firstDataRow .. currentRow-1`; không còn hằng số dải cố định trong mã sinh công thức; normalizer xử lý template có sẵn dải cố định trên bản sao.
- Tên file xuất Excel dùng `period_start`/`period_end` dạng `YYYYMMDD`; hậu tố `(n)` trước `.xlsx`; không ghi đè.
- Mọi chuỗi header CSV, tên file, legacy name, tọa độ Excel nằm trong `src-tauri/src/constants/`; nhãn UI/label trong `src/constants/`.

---

## 9. Hằng số mới/cập nhật (tóm tắt)

| Module | Nội dung |
|---|---|
| `src-tauri/src/constants/export.rs` | `OUTPUT_BASE_STEM`, `OUTPUT_EXTENSION`; helper/format tên `<stem>-<start>-<end>.<ext>` dùng `OUTPUT_DATE_CHRONO_FORMAT`; `OUTPUT_SUFFIX_TEMPLATE` giữ nguyên |
| `src-tauri/src/constants/settings_csv.rs` | `MAPPING_CSV_HEADER = ["short_name","full_name","role"]`, `HOLIDAY_CSV_HEADER = ["date","name"]`, `CSV_ENCODING_BOM`, tên file gợi ý export, mã lỗi/format dòng |
| `src-tauri/src/constants/holidays.rs` | `HOLIDAY_CONFIG_VERSION = 2`, `LEGACY_HOLIDAY_NAME` |
| `src-tauri/src/constants/excel_layout/summary.rs`/`timesheet.rs` | `SUMMARY_FIRST_EMPLOYEE_ROW`, `TIMESHEET_FIRST_DAY_ROW`, `SUMMARY_STANDARD_DAYS_CELL` = `H5` (ghi từ `working_days`) |
| `src-tauri/src/constants/excel_layout/formulas.rs` | `sum_above_formula(column, first_data_row, total_row)` và các builder dùng nó; COUNTIF ranges `...:...(total-1)` |
| `src-tauri/src/constants/calendar.rs` | `DATE_DISPLAY_FORMAT`, `OUTPUT_DATE_CHRONO_FORMAT` (hoặc export.rs), ngày trong tuần; giữ `DEFAULT_STANDARD_DAILY_HOURS` |
| `src/constants/routes.ts` | `APP_ROUTES` (`timelog`, `settings`), `SETTINGS_TABS` (`mapping`, `holidays`), `LEGACY_REDIRECTS`, helper path |
| `src/constants/ui.ts` | Nhãn/thông điệp mới, `APP_ERROR_MESSAGES` thêm `CSV_IMPORT_INVALID`/`CSV_EXPORT_FAILED`, thông điệp validate inline |
| `src/constants/timelog.ts` / `settings.ts` | Nhãn toolbar/carousel/xóa nhân sự; nhãn tab/sidebar/placeholder/confirm CSV; giữ tách biệt khỏi tọa độ Excel |
