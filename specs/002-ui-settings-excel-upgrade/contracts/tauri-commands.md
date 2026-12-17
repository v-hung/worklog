# Contract: Tauri Commands / IPC (002)

**Feature**: `002-ui-settings-excel-upgrade` | **Plan**: [plan.md](../plan.md) | **Data model**: [data-model.md](../data-model.md)

Kế thừa toàn bộ nguyên tắc hợp đồng của [001 tauri-commands.md](../../001-timelog-excel-report/contracts/tauri-commands.md): frontend chỉ gọi `invoke()` qua `src/services/ipc.ts`; command trả `Result<T, AppError>`; kiểu sinh từ Rust bằng `tauri-specta`; không truy cập filesystem trực tiếp ở frontend (dialog chỉ lấy đường dẫn). Tài liệu này ghi các **thay đổi và bổ sung** cho 002; các command/kiểu không nhắc đến giữ nguyên theo 001.

## 1. Kiểu dữ liệu dùng chung

```ts
// Giữ nguyên
type EmployeeMapping = { shortName: string; fullName: string; role: string };
type HolidayConfigV2 = {
  version: 2;
  holidays: Holiday[];
};
type Holiday = { date: string; name: string }; // date ISO YYYY-MM-DD
type TimelogSessionView = {
  files: FileEntry[];
  warnings: RowWarning[];
  summaries: DailyUserSummary[];
};

// Cập nhật (bỏ standardDays, exportDate)
type MonthlyReportConfig = {
  year: number;
  month: number;                 // 1..12
  periodStart: string;           // ISO date, <= periodEnd
  periodEnd: string;             // ISO date
  standardDailyHours: number;    // > 0, mặc định 8
  holidays: string[];            // ISO dates hiệu lực từ Settings
  outputDir: string;
  templatePath: string | null;   // null = template mặc định
};

// Mới
type CsvExportResult = {
  path: string;                  // đường dẫn tệp CSV đã tạo (có thể có "(n)")
  fileName: string;              // tên tệp cuối cùng
};

type CsvRowError = {
  line: number;                  // 1-based, tính cả header; 0 = lỗi mức file
  column?: string;               // tên cột CSV nếu xác định được
  field?: string;                // trường logic: shortName|fullName|role|date|name
  reason: string;                // thông điệp tiếng Việt rõ ràng
};
```

`AppErrorCode` bổ sung:
- `CSV_IMPORT_INVALID` — import CSV cấu hình lỗi cấu trúc/encoding/validate; `details` là `CsvRowError[]`; không thay đổi dữ liệu đã lưu/working list.
- `CSV_EXPORT_FAILED` — lỗi ghi file CSV export; không để lại file hỏng, không ghi đè.

`AppError.details` cho `MAPPING_INVALID` vẫn giữ dạng `{ index, field, reason }[]` (Save/Export API); với import CSV có thể trả `{ line, column?, field?, reason }[]`.

## 2. Timelog session

### 2.1 Giữ nguyên (001)

- `import_timelog_files(paths: string[]) -> TimelogSessionView`
- `remove_timelog_file(fileId: string) -> TimelogSessionView`
- `clear_timelog_files() -> TimelogSessionView`
- `get_timelog_session() -> TimelogSessionView`

### 2.2 Mới: `remove_timelog_user(user: string) -> TimelogSessionView`

Loại nhân sự khỏi **phiên hiện tại**:

- Lọc bỏ mọi `TimelogRow` có `user == user` (chính xác chuỗi `User` gốc, trim biên như dữ liệu aggregate) khỏi tất cả `ParsedFile` trong `SessionStore`; giữ nguyên danh sách `files` (file CSV vẫn còn trong phiên, không xóa file trên đĩa), cập nhật `valid_row_count` theo rows còn trong phiên (hoặc giữ metadata đã thống nhất trong implementation; UI hiển thị nhất quán), tổng hợp lại `summaries`/`warnings`.
- Không sửa `employee_mappings.json`, không sửa `holiday_config.json`, không xóa file CSV gốc trên đĩa.
- Nạp lại CSV qua `import_timelog_files` đọc lại từ đĩa → rows/user xuất hiện lại; phiên mới cũng vậy.
- Nếu `user` không có trong phiên: trả snapshot hiện tại (idempotent) hoặc lỗi `FILE_NOT_FOUND`? Chọn **idempotent**: trả snapshot hiện tại không lỗi (UI đã confirm; tránh lỗi do race xóa file trước đó). Ghi rõ trong test.
- Không cần undo (FR-007).

### 2.3 Export Excel dùng session hiện tại

`export_excel_report(config)` (cập nhật) đọc `state.session.snapshot().summaries` đã loại user bị xóa và lọc theo `[periodStart, periodEnd]` như 001. `config.holidays` là danh sách ngày lễ hiệu lực UI lấy từ Settings ngay trước khi export (đảm bảo thay đổi cấu hình sau khi mở app được áp dụng).

## 3. Employee mappings

### 3.1 Giữ nguyên (001)

- `list_employee_mappings() -> EmployeeMapping[]` — đọc `employee_mappings.json` (format cũ vẫn đọc được); chưa có file → `[]`; file hỏng → `CONFIG_IO_ERROR`, không ghi đè.
- `save_employee_mappings(mappings: EmployeeMapping[]) -> EmployeeMapping[]` — validate toàn bộ, trim, ghi atomic toàn bộ mảng (thay thế), trả list đã lưu; lỗi `MAPPING_INVALID` + `{index, field, reason}`[]; không ghi file khi lỗi.

### 3.2 Mới: `import_employee_mappings_csv(path: string) -> EmployeeMapping[]`

- Đọc file CSV tại `path` (UTF-8/BOM), validate **toàn bộ** theo [settings-csv-contract.md](./settings-csv-contract.md).
- Hợp lệ: **atomic replace** `employee_mappings.json` bằng danh sách vừa parse (validate + chuẩn hóa trim, giữ thứ tự dòng) qua `write_json_atomic`; trả danh sách đã lưu (camelCase).
- Có bất kỳ lỗi nào: trả `AppError` (`CSV_IMPORT_INVALID` kèm `details` mảng `CsvRowError`, hoặc `MAPPING_INVALID` nếu muốn thống nhất) và **không thay đổi** file JSON/dữ liệu hiện có; không tạo trạng thái ghi dở.
- Lỗi đọc/encoding/IO file CSV → `CSV_IMPORT_INVALID` (line 0) hoặc `CONFIG_IO_ERROR` cho lỗi ghi config; thông điệp rõ ràng.
- Không merge từng phần: danh sách cũ bị thay hoàn toàn.

### 3.3 Mới: `export_employee_mappings_csv(path: string, mappings: EmployeeMapping[]) -> CsvExportResult`

- `path` do dialog `save` trả về; `mappings` là working list hiện tại trên UI (có thể chứa thay đổi chưa Save).
- Validate `mappings` cùng rule như Save (nếu lỗi → `MAPPING_INVALID` + details, không ghi file).
- Ghi CSV UTF-8 **có BOM**, header `short_name,full_name,role`, dữ liệu round-trip được với import (quote đúng chuẩn cho dấu phẩy/ngoặc kép/xuống dòng; role rỗng ghi ô rỗng).
- Nếu tệp đích đã tồn tại: **không ghi đè**; dùng `publish_unique_file` tại thư mục đích để thêm hậu tố `(1)`, `(2)`... trước phần mở rộng `.csv`; trả `path`/`fileName` thực tế.
- Lỗi ghi → `CSV_EXPORT_FAILED`/`OUTPUT_DIR_NOT_WRITABLE` (không để rác/tệp tạm).

## 4. Holidays (mới/cập nhật)

### 4.1 Models & legacy

- `Holiday = { date: string; name: string }`.
- `HolidayConfig` (v2) = `{ version: 2; holidays: Holiday[] }`; JSON đọc chấp nhận v1 `{ holidays: string[] }` → map tên mặc định từ `constants::holidays::LEGACY_HOLIDAY_NAME`; ghi luôn v2.
- `get_holiday_config() -> HolidayConfig` (001) được giữ tương thích: trả config đã chuẩn hóa dạng v2; `save_holiday_config(config)` validate + ghi v2 atomic (tương thích nếu còn nơi gọi cũ).

### 4.2 Đọc/Save batch cho Settings

- `list_holidays() -> HolidayConfig` — đọc legacy v1 hoặc v2, trim name, sort tăng dần theo date, dedup legacy; file chưa có → `{ version: 2, holidays: [] }`; lỗi parse/ngày/name rỗng → `HOLIDAY_CONFIG_INVALID`/`CONFIG_IO_ERROR`, không ghi đè.
- `save_holidays(config: HolidayConfig) -> HolidayConfig` — validate toàn bộ (ngày hợp lệ, không trùng date, name không rỗng), sort, ghi v2 atomic, trả config chuẩn hóa; lỗi `HOLIDAY_CONFIG_INVALID` (có thể kèm details theo index/field) và không ghi file.

### 4.3 CRUD commands

| Command | Input | Output / Hành vi | Lỗi |
|---|---|---|---|
| `add_holiday(holiday: Holiday)` | `Holiday` | Đọc config hiện tại, thêm nếu date chưa có, validate + ghi v2 atomic, trả `HolidayConfig` mới | `HOLIDAY_CONFIG_INVALID` nếu date trùng/không hợp lệ/name rỗng; `CONFIG_IO_ERROR` |
| `update_holiday(originalDate: string, holiday: Holiday)` | ngày gốc + `Holiday` mới | Tìm theo `originalDate` (strict ISO), thay bằng `holiday`; nếu đổi date không được trùng bản khác; validate + ghi atomic, trả config mới | `HOLIDAY_CONFIG_INVALID` (không tìm thấy/trùng/không hợp lệ), `CONFIG_IO_ERROR` |
| `delete_holiday(date: string)` | ISO date | Xóa bản ghi theo date; validate tồn tại; ghi atomic, trả config mới | `HOLIDAY_CONFIG_INVALID` nếu không tồn tại/date sai; `CONFIG_IO_ERROR` |

Ghi chú: UI Settings dùng working list + `save_holidays` khi bấm Save (và `import_holidays_csv` khi Import); các CRUD commands đều ghi bền vững atomic và được test ở service/integration để đáp ứng yêu cầu "CRUD ngày nghỉ" ở backend.

### 4.4 CSV commands

- `import_holidays_csv(path: string) -> HolidayConfig` (hoặc trả `Holiday[]` theo binding thống nhất — chọn trả `HolidayConfig` v2 chuẩn hóa):
  - Validate toàn bộ file theo header `date,name`; thành công → atomic replace `holiday_config.json` (v2), trả config mới; lỗi → `CSV_IMPORT_INVALID` + `details` `CsvRowError[]`, **giữ nguyên** file/dữ liệu cũ.
- `export_holidays_csv(path: string, holidays: Holiday[]) -> CsvExportResult`:
  - Validate danh sách hiện tại (date hợp lệ/unique, name không rỗng); serialize UTF-8 BOM + header `date,name` (sort theo date? giữ thứ tự UI hoặc sort chuẩn hóa — chọn sort tăng dần theo date để ổn định round-trip), quote đúng; không ghi đè bằng `publish_unique_file`; trả `path`/`fileName` thực tế.

## 5. Report/Export commands (cập nhật)

- `get_app_defaults() -> AppDefaults` — vẫn trả `templatePath`, `defaultOutputDir`, `exportDate` (gợi ý tháng mặc định), `standardDailyHours`, `holidays` (ngày từ config v1/v2), `defaultMappingsCount`.
- `preview_report_calendar(config)` — nhận config mới (không `standardDays`/`exportDate`); trả `ReportCalendar` với `workingDays = H5`.
- `export_excel_report(config)` — validate config mới; tên file theo `periodStart`/`periodEnd`; `H5 = calendar.working_days`; formulas dynamic; template immutable; recalc; publish unique; trả `ExportResult`.
- `get_app_defaults`/`export` không cần tham số ngày xuất.

## 6. Kiểu lỗi & UI mapping

- `src/services/ipc.ts`: thêm wrapper typed cho tất cả command mới (`removeTimelogUser`, `importEmployeeMappingsCsv`, `exportEmployeeMappingsCsv`, `listHolidays`, `saveHolidays`, `addHoliday`, `updateHoliday`, `deleteHoliday`, `importHolidaysCsv`, `exportHolidaysCsv`), cập nhật `MonthlyReportConfig`/`AppDefaults` theo binding sinh lại.
- `src/services/errorMapper.ts` + `src/constants/ui.ts`: thêm message cho `CSV_IMPORT_INVALID`, `CSV_EXPORT_FAILED`; UI hiển thị `details` dạng danh sách lỗi theo dòng/cột (không chỉ JSON thô) cho import CSV.
- Test IPC: binding TS build `tsc --noEmit` pass; Rust integration gọi trực tiếp service/command logic không cần cửa sổ Tauri; frontend mock `invoke` qua `ipc.ts`.
