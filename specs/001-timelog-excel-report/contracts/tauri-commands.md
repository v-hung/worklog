# Contract: Tauri Commands / IPC

**Feature**: `001-timelog-excel-report` | **Plan**: [plan.md](../plan.md) | **Data model**: [data-model.md](../data-model.md)

## 1. Nguyên tắc chung

- Frontend **chỉ** gọi backend qua các lệnh Tauri trong hợp đồng này, thông qua một adapter duy nhất `src/services/ipc.ts`; không dùng plugin fs hay API WebView để đọc/ghi tệp nghiệp vụ.
- Chọn tệp CSV / thư mục đích / kéo-thả dùng cơ chế Tauri (`@tauri-apps/plugin-dialog` và sự kiện drag-drop của cửa sổ Tauri) để lấy **đường dẫn**; backend Rust đọc/ghi nội dung tệp.
- Mọi command trả `Result<T, AppError>`; kiểu dữ liệu được sinh binding TypeScript từ Rust bằng `specta` + `tauri-specta` (`src/models/generated/bindings.ts`). Không định nghĩa tay payload field nghiệp vụ trong frontend.
- Enum serialize `SCREAMING_SNAKE_CASE`; `NaiveDate` serialize ISO `YYYY-MM-DD`; path là `String` UTF-8.
- Trạng thái phiên CSV nằm trong `AppState` backend (`Mutex<SessionStore>`); map nhân sự và ngày lễ lưu JSON trong app config dir.

### `AppError` (lỗi trả về cho mọi command)

```ts
type AppError = {
  code: AppErrorCode;
  message: string;              // thông điệp tiếng Việt cho người dùng
  details?: unknown;            // thông tin bổ sung có cấu trúc (ví dụ danh sách field lỗi mapping)
};

type AppErrorCode =
  | "CSV_READ_FAILED"
  | "CSV_MISSING_COLUMNS"
  | "MAPPING_INVALID"
  | "CONFIG_IO_ERROR"
  | "HOLIDAY_CONFIG_INVALID"
  | "INVALID_REPORT_CONFIG"
  | "TEMPLATE_NOT_FOUND"
  | "TEMPLATE_INVALID"
  | "NO_EMPLOYEES_IN_PERIOD"
  | "OUTPUT_DIR_NOT_WRITABLE"
  | "OUTPUT_WRITE_FAILED"
  | "FORMULA_UNSUPPORTED"
  | "RECALCULATION_FAILED"
  | "SHEET_NAME_INVALID"
  | "FILE_NOT_FOUND"
  | "INTERNAL_ERROR";
```

Lỗi cấp dòng/tệp CSV (dòng hỏng, thiếu cột một tệp, nhân sự chưa map) **không** làm command thất bại nếu vẫn còn dữ liệu hợp lệ; chúng được trả trong danh sách `warnings` dạng `RowWarning`. Lỗi hệ thống/template/cấu hình/ghi tệp mới trả `AppError`.

---

## 2. Danh sách commands

### 2.1 `get_app_defaults() -> AppDefaults`

Lấy giá trị mặc định cho UI lần đầu mở trang xuất báo cáo (không nhận tham số).

```ts
type AppDefaults = {
  templatePath: string;          // đường dẫn template mặc định (resource hoặc cấu hình)
  defaultOutputDir: string;      // thư mục gợi ý (ví dụ Downloads/Documents của người dùng)
  exportDate: string;            // ISO date, ngày local hiện tại
  standardDailyHours: number;    // mặc định 8.0 (khớp template C5)
  holidays: string[];            // ISO dates từ holiday_config.json (sort, dedup)
  defaultMappingsCount: number;
};
```

Lỗi: `CONFIG_IO_ERROR` nếu đọc cấu hình lỗi nghiêm trọng; `TEMPLATE_NOT_FOUND` chỉ cảnh báo ở bước export, không chặn lấy defaults (trả đường dẫn dự kiến).

### 2.2 `import_timelog_files(args: { paths: string[] }) -> TimelogSessionView`

Thêm các tệp CSV theo đúng thứ tự `paths` vào phiên hiện tại, parse từng tệp, rồi **tổng hợp lại toàn bộ phiên** và trả snapshot mới để UI cập nhật ngay (FR-001/FR-003/FR-004/FR-006/FR-007/FR-008).

- Mỗi tệp tạo một `FileEntry` với `id` UUID, `loaded_order` tăng dần; tệp lỗi đọc/thiếu cột bắt buộc vẫn tạo entry `status = FAILED` kèm `RowWarning` mức file (`line = 0`) và không có `TimelogRow`.
- Tệp có dòng lỗi nhưng còn dòng hợp lệ: `status = WITH_WARNINGS`, các dòng hợp lệ vẫn tham gia tổng hợp.
- `paths` rỗng là hợp lệ → trả snapshot hiện tại không đổi.
- Lỗi command: `CSV_READ_FAILED`/`CSV_MISSING_COLUMNS` chỉ dùng khi không thể xử lý cả lô (ví dụ lỗi nội bộ); lỗi từng tệp được phản ánh trong `warnings` để không chặn các tệp khác.

```ts
type TimelogSessionView = {
  files: FileEntry[];            // theo loaded_order tăng dần
  warnings: RowWarning[];        // cảnh báo của tất cả tệp trong phiên, theo thứ tự nạp
  summaries: DailyUserSummary[]; // kết quả tổng hợp toàn phiên (sắp xếp ổn định user, date)
};
```

### 2.3 `remove_timelog_file(args: { fileId: string }) -> TimelogSessionView`

Xóa tệp có `fileId` khỏi phiên, xóa toàn bộ dòng/cảnh báo của tệp, tổng hợp lại các tệp còn lại và trả snapshot mới (FR-002/FR-003). Xóa hết → `files = []`, `warnings = []`, `summaries = []`.

Lỗi: `FILE_NOT_FOUND` nếu `fileId` không có trong phiên.

### 2.4 `clear_timelog_files() -> TimelogSessionView`

Xóa toàn bộ tệp khỏi phiên; trả snapshot rỗng (`files=[]`, `warnings=[]`, `summaries=[]`). Luôn thành công nếu state khóa được; lỗi nội bộ → `INTERNAL_ERROR`.

### 2.5 `get_timelog_session() -> TimelogSessionView`

Đọc snapshot hiện tại của phiên (dùng khi mount lại trang hoặc đồng bộ lại UI).

### 2.6 `list_employee_mappings() -> EmployeeMapping[]`

Đọc `employee_mappings.json` từ app config dir. Chưa có tệp → `[]`. Tệp hỏng/không đọc được → `CONFIG_IO_ERROR` (không tự ghi đè mất dữ liệu).

### 2.7 `save_employee_mappings(args: { mappings: EmployeeMapping[] }) -> EmployeeMapping[]`

Validate toàn bộ danh sách (FR-010..FR-012):
- `short_name`, `full_name` không rỗng sau trim;
- `short_name` duy nhất không phân biệt hoa thường;
- `short_name` hợp lệ làm tên sheet (`TimeSheet_` + short ≤ 31 ký tự, không chứa `\ / ? * [ ] :`, không bắt đầu/kết thúc bằng `'`);
- `role` trim (được phép rỗng).

Nếu có lỗi: trả `MAPPING_INVALID` với `details` là danh sách `{ index, field, reason }`; **không ghi tệp**. Nếu hợp lệ: chuẩn hóa trim, ghi nguyên tử JSON (tệp tạm cùng thư mục → rename) và trả danh sách đã lưu. Lỗi IO → `CONFIG_IO_ERROR`.

```ts
type EmployeeMapping = {
  shortName: string;   // tên viết tắt, ví dụ "HungNV"
  fullName: string;    // tên thật, ví dụ "Nguyen Viet Hung"
  role: string;        // vai trò, ví dụ "SE" (có thể rỗng)
};
```

### 2.8 `get_holiday_config() -> HolidayConfig`

Đọc `holiday_config.json`; chưa có tệp → `{ holidays: [] }`. Tệp hỏng/ngày sai định dạng → `HOLIDAY_CONFIG_INVALID`/`CONFIG_IO_ERROR`.

```ts
type HolidayConfig = { holidays: string[] }; // ISO dates, sort tăng dần, dedup
```

### 2.9 `save_holiday_config(args: { config: HolidayConfig }) -> HolidayConfig`

Validate mỗi ngày là ISO date hợp lệ, sort + dedup, ghi nguyên tử vào app config dir, trả cấu hình đã chuẩn hóa. Ngày lỗi → `HOLIDAY_CONFIG_INVALID`; lỗi IO → `CONFIG_IO_ERROR`.

### 2.10 `preview_report_calendar(args: { config: MonthlyReportConfig }) -> ReportCalendar`

Hàm thuần backend (không ghi tệp) dùng cùng logic `services/calendar.rs` với exporter:
- Validate nhẹ kỳ/ngày chuẩn/giờ chuẩn (`INVALID_REPORT_CONFIG`); không yêu cầu template/thư mục đích tồn tại/không yêu cầu có dữ liệu nhân sự.
- Trả `ReportCalendar` gồm các tuần `Week1`.. cắt theo kỳ, từng `ReportDay` (chỉ Thứ 2–Thứ 6; ngày lễ có `dayType = HOLIDAY`, `isHoliday = true`), đếm `workingDays`, `holidayDays`, kỳ hiệu lực.
- UI dùng command này để hiển thị trước lưới tuần/ngày lễ và kiểm tra override trước khi export.

### 2.11 `export_excel_report(args: { config: MonthlyReportConfig }) -> ExportResult`

Quy trình backend (FR-014..FR-022):

1. Validate `config` (`INVALID_REPORT_CONFIG`), template tồn tại/đủ 3 sheet/cấu trúc neo (`TEMPLATE_NOT_FOUND`, `TEMPLATE_INVALID`), thư mục đích ghi được (`OUTPUT_DIR_NOT_WRITABLE`).
2. Đọc `employee_mappings.json` (nếu tệp chưa có coi như danh sách rỗng; tệp hỏng → `CONFIG_IO_ERROR`) và dùng `config.holidays` làm danh sách ngày lễ hiệu lực (UI đã gửi giá trị đã ghi đè hoặc lấy từ holiday config).
3. Lọc các `DailyUserSummary` thuộc `[period_start, period_end]`; nhóm theo `user`; nếu không có nhân sự nào có dòng hợp lệ trong kỳ → `NO_EMPLOYEES_IN_PERIOD` (không tạo file).
4. Resolve `EmployeeMapping` theo `full_name`; nhân sự chưa map dùng fallback tên viết tắt tối ưu tên sheet + vai trò rỗng + cảnh báo `UNMAPPED_EMPLOYEE`; trùng tên viết tắt tạm → hậu tố + cảnh báo `SHORT_NAME_COLLISION`.
5. Thao tác trên template/bộ nhớ (không sửa template gốc): tạo `TimeSheet_<shortName>` cho từng nhân sự, ghi `実績稼働時間`, ghi `集計_Dashboard`, cập nhật chart anchor/series, xóa sheet mẫu `TimeSheet_`.
6. Tính lại toàn bộ công thức (whitelist hàm template; lỗi → `FORMULA_UNSUPPORTED`/`RECALCULATION_FAILED`), ghi cached value + `calcPr@fullCalcOnLoad`.
7. Đặt tên duy nhất không ghi đè (`実績稼働時間管理表_製造第二課-{YYYYMMDD}.xlsx`, thêm `(1)`, `(2)`... trước `.xlsx`) và công bố tệp nguyên tử. Lỗi ghi → `OUTPUT_WRITE_FAILED`, không để lại tệp hỏng/không làm đổi tệp cũ.
8. Trả `ExportResult`.

```ts
type MonthlyReportConfig = {
  year: number;
  month: number;                 // 1..12
  periodStart: string;           // ISO date
  periodEnd: string;             // ISO date
  standardDays: number;          // ghi H5, >= 1
  standardDailyHours: number;    // > 0, mặc định 8
  holidays: string[];            // ISO dates hiệu lực (đã ghi đè)
  outputDir: string;
  templatePath: string | null;   // null = dùng template mặc định
  exportDate: string;            // ISO date dùng cho tên file
};

type ExportResult = {
  outputPath: string;            // đường dẫn tuyệt đối file đã tạo
  fileName: string;              // tên file cuối cùng (có thể có "(n)")
  sheetNames: string[];          // ["実績稼働時間","集計_Dashboard","TimeSheet_..."] theo thứ tự
  employeesExported: number;
  recalculatedCells: number;
  warnings: RowWarning[];        // UNMAPPED_EMPLOYEE, SHORT_NAME_COLLISION, ...
};
```

---

## 3. Kiểu dữ liệu dùng chung (tóm tắt; đầy đủ ở data-model.md)

```ts
type IssueCategory = "MAIN_WORK" | "SUPPORT" | "WAITING" | "OVERTIME";

type TimelogRow = {
  sourceFileId: string;
  sourceFileName: string;
  sourceLine: number;
  date: string;                  // ISO date
  user: string;
  issueRaw: string;
  category: IssueCategory;
  comment: string;
  hours: number;
};

type DailyUserSummary = {
  user: string;
  date: string;                  // ISO date
  mainWorkHours: number;
  supportHours: number;
  waitingHours: number;
  overtimeHours: number;
  totalHours: number;
  comments: string[];
};

type FileEntry = {
  id: string;
  fileName: string;
  path: string;
  loadedOrder: number;
  rowCount: number;
  validRowCount: number;
  warningCount: number;
  status: "OK" | "WITH_WARNINGS" | "FAILED";
};

type RowWarning = {
  fileId?: string;
  fileName: string;
  line: number;                  // 0 = lỗi mức file
  field?: string;
  code: string;                  // WarningCode enum đầy đủ từ Rust
  message: string;
};

type ReportDay = {
  date: string;
  dayType: "WORKDAY" | "HOLIDAY";
  weekdayLabel: string;
  weekLabel: string;
  isHoliday: boolean;
};

type ReportWeek = {
  index: number;
  start: string;
  end: string;
  days: ReportDay[];
};

type ReportCalendar = {
  periodStart: string;
  periodEnd: string;
  weeks: ReportWeek[];
  workingDays: number;
  holidayDays: number;
};
```

---

## 4. Hợp đồng lỗi & hành vi UI

- Mọi lỗi `AppError` được map qua `src/services/errorMapper.ts`; UI hiển thị `message` và có thể hiển thị chi tiết theo `details` (ví dụ lỗi từng trường mapping).
- Khi thêm/xóa tệp, UI cập nhật ngay từ `TimelogSessionView` trả về; không tự tính tổng hợp ở frontend.
- Khi lưu map nhân sự/ngày lễ thành công, UI cập nhật state từ giá trị backend trả về (đã trim/sort/dedup).
- Khi export thất bại, UI giữ nguyên danh sách tệp/cấu hình và hiển thị lỗi; không giả định có tệp mới được tạo.
- Khi export thành công, UI hiển thị `fileName`, `outputPath`, `sheetNames`, `employeesExported`, `recalculatedCells` và danh sách `warnings` (đặc biệt cảnh báo nhân sự chưa map).

## 5. Hợp đồng kiểm thử IPC

- Binding TS sinh từ Rust phải build không lỗi kiểu (`tsc --noEmit`).
- Test tích hợp (Rust) gọi trực tiếp các hàm command/service (không cần cửa sổ Tauri) để kiểm tra chuỗi: import → remove → aggregate; save/load mapping; save/load holiday; preview calendar; export result & lỗi.
- Test frontend mock `invoke` qua `ipc.ts` để kiểm tra state/hiển thị lỗi/warnings; không gọi filesystem trong test frontend.
