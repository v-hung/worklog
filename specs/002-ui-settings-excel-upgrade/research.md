# Phase 0 Research: Nâng cấp giao diện, Settings và xuất Excel

**Feature**: `002-ui-settings-excel-upgrade` | **Date**: 2026-12-17 | **Plan**: [plan.md](./plan.md) | **Spec**: [spec.md](./spec.md)

Tài liệu ghi lại các quyết định kỹ thuật để giải quyết toàn bộ điểm chưa rõ trong Technical Context, Open Questions của spec 002 và ràng buộc Hiến pháp v1.3.0. Không còn mục `NEEDS CLARIFICATION`.

---

## R1. Điều hướng 2 màn hình, redirect cũ và bảo toàn session state

**Decision**:
- `src/constants/routes.ts` là nguồn duy nhất: `APP_ROUTES` chỉ còn `timelog` (`/timelog`) và `settings` (`/settings`). `SETTINGS_TABS` gồm `mapping` (`/settings/mapping`) và `holidays` (`/settings/holidays`); `/settings` redirect mặc định sang `/settings/mapping`.
- `src/routes/router.tsx` dùng `createHashRouter` (tái sử dụng 001): thêm route redirect `/employees` → `/settings/mapping`, `/export` → `/timelog`; xóa route/page riêng `EmployeesPage`, `ExportPage` (không còn link trên header). Wildcard → `/timelog`.
- `src/routes/AppLayout.tsx` chỉ render `NavLink` cho 2 route chính; header gọn, error boundary giữ nguyên.
- `TimelogSessionProvider` tiếp tục bọc `RouterProvider` trong `App.tsx` (đã có). Mở rộng context value thêm `dateRange` (`start`, `end` ISO) và `selectedUser`; các action `setDateRange`, `setSelectedUser` nằm trong provider để không mất khi route con unmount.
- Khi user đang chọn bị xóa (do xóa file CSV hoặc xóa nhân sự), `selectedUser` tự fallback sang user còn lại đầu tiên hoặc `null`; `DailySummaryTable` luôn render dạng table với empty row/empty state.

**Rationale**:
- Đáp ứng Hiến pháp I (hash router, chỉ 2 màn hình, giữ state phiên) và FR-009/FR-011/SC-007.
- Redirect route chỉ là `<Navigate replace>` nên không tồn tại màn hình riêng (SC-001) nhưng vẫn tương thích URL cũ (FR-011).

**Alternatives considered**:
- *Dùng query `?tab=` cho Settings*: đơn giản nhưng path con `/settings/mapping` rõ ràng hơn cho redirect từ `/employees` và test deep-link; vẫn có thể dùng `Outlet`. Chọn path con.
- *Lưu session vào localStorage để giữ khi reload*: không bắt buộc (spec chỉ yêu cầu khi chuyển trang); backend `SessionStore` đã rehydrate files/summaries khi WebView reload. Tránh thêm đồng bộ phức tạp.
- *Giữ EmployeesPage/ExportPage nhưng ẩn*: vi phạm yêu cầu bỏ trang riêng/SC-001; bị loại.

---

## R2. Carousel tab nhân sự & xóa an toàn (không swipe-to-delete)

**Decision**:
- Thêm primitive shadcn/ui `src/components/ui/carousel.tsx` dùng `embla-carousel-react` (đúng chuẩn shadcn Carousel, hỗ trợ kéo ngang chuột/cảm ứng/pad mượt, không chứa logic nghiệp vụ). Component nghiệp vụ `components/timelog/PersonnelCarousel.tsx` + `PersonnelTab.tsx` compose từ `carousel.tsx`, `button.tsx`, `badge.tsx`, `tooltip.tsx`.
- Danh sách nhân sự suy ra từ `summaries` unique theo `user` (giữ `User` gốc, không map sang `shortName`). Tab có `role="tab"`, `aria-selected`, `aria-controls`, `id`; container `role="tablist"`; hỗ trợ ArrowLeft/ArrowRight/Home/End; nút prev/next có `aria-label`; tab active được đưa vào vùng nhìn thấy (`scrollIntoView({ inline: 'nearest', block: 'nearest' })` hoặc Embla `scrollTo`).
- Xóa nhân sự: nút riêng trên từng tab (icon `Trash2` + text hoặc `aria-label="Xóa <tên>"`), `type="button"`, `onClick` dừng propagation để không chọn tab; mở `ConfirmDialog` nêu rõ tên nhân sự; hủy không đổi gì; xác nhận gọi `removeTimelogUser(user)` backend.
- Backend `SessionStore::remove_user(user)` lọc bỏ `TimelogRow` của user khỏi mọi file trong phiên (in-memory), tính lại snapshot; không sửa file CSV gốc, không sửa mapping. Nạp lại CSV (đọc lại từ đĩa) hoặc phiên mới sẽ có lại rows/user. `FileEntry.valid_row_count` cập nhật theo số rows còn lại trong phiên (giữ `row_count`/warning metadata).
- Carousel chỉ dùng để chọn/chuyển nhân sự; không có gesture vuốt/kéo nào gắn với xóa. Kéo chỉ cuộn.

**Rationale**:
- Đúng Hiến pháp V (xóa có nút tường minh + xác nhận, cấm swipe-to-delete; carousel chỉ chọn), FR-005/006/007, edge cases 30+ nhân sự và kéo ngang không xóa nhầm.
- Embla là nền tảng shadcn Carousel chuẩn, xử lý drag/touch mượt và layout overflow tốt; tránh tự viết logic kéo phức tạp.

**Alternatives considered**:
- *CSS scroll-snap thuần*: không cần dependency nhưng drag bằng chuột desktop và quản lý snap/scrollbar kém mượt hơn; Embla đã chuẩn shadcn.
- *Swipe-to-delete trên tab*: vi phạm FR-007/FR-025; bị loại.
- *Xóa user chỉ ở frontend (lọc summaries)*: export backend vẫn dùng session đầy đủ nên user bị xóa vẫn xuất hiện trong Excel; không đáp ứng FR-007. Bị loại.

---

## R3. Settings inline, Save, Import/Export CSV & hành vi chưa Save

**Decision**:
- `SettingsPage` dùng layout sidebar trái + nội dung phải; sidebar dùng `NavLink`/`tablist` với 2 mục Mapping nhân sự và Ngày nghỉ lễ.
- Mỗi panel quản lý **working list** cục bộ trong hook (`useEmployeeMappings` refactor, `useHolidays` mới): thêm dòng tạo dòng trống cuối bảng, sửa trực tiếp input inline, xóa mở `ConfirmDialog` rồi mới bỏ khỏi working list; dirty flag bật khi thay đổi. Không dùng dialog/page phụ để thêm/sửa (FR-012/FR-016).
- **Save**: validate client trước (message từ constants; mapping: shortName/fullName không rỗng, shortName ≤21 ký tự, không ký tự cấm `\ / ? * [ ] :`, không bắt đầu/kết thúc `'`, không trùng không phân biệt hoa thường; role rỗng được phép; holiday: date strict `YYYY-MM-DD` hợp lệ, name không rỗng, date không trùng) → gọi IPC `saveEmployeeMappings` / `saveHolidays` (backend validate lại, chuẩn hóa sort/trim, ghi atomic) → cập nhật working list từ kết quả backend, dirty=false, toast thành công; lỗi giữ dữ liệu và hiển thị lỗi per-field/ErrorBanner.
- **Export CSV**: nút gọi `save` dialog của `@tauri-apps/plugin-dialog` để lấy đường dẫn (chỉ path, không fs frontend) → gọi IPC `exportEmployeeMappingsCsv(path, workingMappings)` / `exportHolidaysCsv(path, workingHolidays)`. Backend validate cùng rule, serialize UTF-8 BOM + header cố định, dùng `publish_unique_file` tại thư mục đích để không ghi đè (thêm `(1)`... nếu trùng), trả `path/fileName` thực tế; UI hiển thị toast/thông báo kèm tên file thực tế.
- **Import CSV**: nút gọi `open` dialog chọn file CSV → gọi IPC `importEmployeeMappingsCsv(path)` / `importHolidaysCsv(path)`. Backend đọc & validate **toàn bộ file** trước; nếu lỗi → `CSV_IMPORT_INVALID` kèm details `{line, column?, field?, reason}` (và/hoặc `MAPPING_INVALID`/`HOLIDAY_CONFIG_INVALID`), **không ghi store**, UI hiển thị lỗi theo dòng/cột và giữ nguyên working list + dữ liệu đã lưu. Nếu hợp lệ → backend ghi atomic replace file JSON đã lưu (temp cùng thư mục + rename) và trả danh sách chuẩn hóa; UI thay working list bằng danh sách đó, dirty=false, toast kết quả.
- **Quyết định Open Question #2**: Import hợp lệ được **áp dụng bền vững ngay (atomic replace)**, không cần Save thêm; nút Save dùng cho chỉnh sửa inline thủ công. Vì vậy không có trạng thái "import xong chưa lưu" gây mất dữ liệu khi đóng app. Nếu người dùng có chỉnh sửa inline chưa Save rồi Import, Import thay thế toàn bộ working list (nên hiển thị cảnh báo/confirm trước khi import khi dirty để tránh mất thay đổi tay; tùy chọn dùng `ConfirmDialog`).
- **Rời trang khi dirty**: hiển thị cảnh báo/confirm bằng `useBlocker` (react-router v7) khi chuyển route khỏi Settings nếu còn thay đổi chưa Save; ít nhất cảnh báo rõ ràng trên UI. Việc chuyển giữa 2 tab Settings không làm mất working list nếu giữ state panel ở cấp SettingsPage (hoặc lift state lên context/settings page); chọn giữ state working list ở `SettingsPage` (truyền xuống panel) để chuyển tab không mất chỉnh sửa chưa Save.

**Rationale**:
- Đáp ứng FR-012–FR-021, Hiến pháp V/VI, SC-005/SC-006; UX inline nhanh, atomic và rõ ràng.
- Import áp dụng ngay giúp trạng thái bền vững luôn nhất quán với dữ liệu hiển thị, tránh câu hỏi treo trong spec.

**Alternatives considered**:
- *Import chỉ thay working list, chờ Save*: phù hợp assumption cũ nhưng dễ mất dữ liệu khi đóng app và không đáp ứng tốt yêu cầu "validate + atomic replace" ở tầng command; đã cân nhắc và chọn atomic persist ngay.
- *Lưu từng dòng bằng command CRUD riêng khi sửa*: phức tạp undo/lỗi từng dòng, không khớp mô hình nút Save toàn bộ; backend vẫn có CRUD commands cho ngày nghỉ để đáp ứng hợp đồng nhưng UI dùng working list + Save batch.

---

## R4. Tương thích dữ liệu cũ (JSON mapping/holidays) & migration

**Decision**:
- **Mapping**: `employee_mappings.json` hiện tại là mảng JSON camelCase `[{shortName, fullName, role}]` (do `#[serde(rename_all = "camelCase")]` của `EmployeeMapping`). Giữ nguyên struct/serde/file name; không migration. `load_mappings` vẫn trim fields khi đọc; save validate + `write_json_atomic` (thay thế toàn bộ mảng).
- **Holidays**: hiện tại `holiday_config.json` là `{"holidays":["2026-11-03", ...]}` (chỉ ngày). Model mới:
  - `Holiday { date: NaiveDate, name: String }` (camelCase JSON).
  - `HolidayConfig` serialize v2: `{"version":2,"holidays":[{"date":"2026-11-03","name":"..."}]}`.
  - Deserialization tùy biến chấp nhận:
    - v2: `holidays` là mảng object `{date, name}` (name bắt buộc không rỗng sau trim; version mặc định 2 nếu thiếu, nhưng nếu `version` khác 1/2 → lỗi).
    - v1/legacy: `holidays` là mảng chuỗi ISO date (hoặc object chỉ có date? không cần; chỉ string như file hiện tại) → map thành `Holiday { date, name: LEGACY_HOLIDAY_NAME }` với hằng số `LEGACY_HOLIDAY_NAME = "Ngày lễ"` trong `constants/holidays.rs`. Sort tăng dần, dedup ngày (giữ bản ghi đầu).
  - Load legacy **không tự ghi đè** file (read-only); lần ghi kế tiếp (Save/CRUD/Import) ghi v2 atomic. Test xác nhận đọc v1, rồi save → v2, reload đúng; file v1 còn nguyên nếu chưa ghi.
  - File JSON hỏng/ngày sai/`name` rỗng trong v2 → `HOLIDAY_CONFIG_INVALID`/`CONFIG_IO_ERROR`, không ghi đè.
- `get_app_defaults()` vẫn trả `holidays` dạng ngày (calendar dùng) hoặc UI đọc `listHolidays`; giữ tương thích command cũ `get_holiday_config`/`save_holiday_config` bằng alias/wrapper nếu cần, nhưng frontend mới dùng `listHolidays`/`saveHolidays` + CRUD + CSV commands.

**Rationale**:
- Đáp ứng yêu cầu tương thích dữ liệu cũ của người dùng, không làm mất mapping/ngày lễ đã cấu hình; nguyên tắc VI atomic.
- Không cần migration phá hủy/backup phức tạp: lazy upgrade khi save là đủ và an toàn.

**Alternatives considered**:
- *Đổi file holidays sang `holidays_v2.json`*: bỏ rơi cấu hình cũ hoặc phải migrate; không cần.
- *Tự động ghi đè file v1 ngay khi load*: có rủi ro ghi khi chỉ mở app/đọc lỗi; chọn lazy upgrade.
- *Giữ mảng ngày, lưu tên ở file khác*: phức tạp, khó atomic; bị loại.

---

## R5. Chiến lược template gốc, công thức tổng, H5, tên file xuất

**Decision**:
- **Template gốc bất biến**: `src-tauri/resources/templates/実績稼働時間管理表_製造第二課.xlsx` và fixture `src-tauri/tests/fixtures/template_standard.xlsx` không bị sửa trong runtime cũng như trong plan này. Exporter đọc bytes, `load_and_validate_template` mở `Workbook` trong bộ nhớ, mọi thay đổi trên bản sao; publish file mới bằng `publish_unique_file`. Test fingerprint/hash trước–sau.
- **Quyết định Open Question #1**: Không sửa template gốc một lần; mọi chuẩn hóa công thức chạy trên workbook xuất. Lý do: Hiến pháp III/FR-029 "template gốc MUST NOT bị ghi đè", người dùng có thể dùng template tùy chỉnh; sửa binary template trong repo cần quy trình riêng ngoài phạm vi.
- **Công thức tổng**: helper duy nhất `sum_above_formula(column, first_data_row, total_row) = =SUM(col{first}:col{total-1})` dùng cho Summary total (`SUMMARY_FIRST_EMPLOYEE_ROW = 9`) và TimeSheet total (`TIMESHEET_FIRST_DAY_ROW = 6`), các COUNTIF dải trạng thái cũng dùng `total_row-1`. Thêm pass `excel/formula_normalizer.rs` trên workbook copy sau writers, trước recalc: quét các ô công thức `SUM(...)` ở dòng tổng (Summary total `9+N`, từng TimeSheet total `6+số ngày`) và viết lại range kết thúc bằng `row-1`, bắt đầu bằng dòng dữ liệu đầu tiên; xử lý cả trường hợp template chứa dải cố định (`=SUM(D6:D28)`, `=SUM(D9:D28)`). Writers hiện tại đã sinh động; normalizer là lớp bảo đảm + test với fixture legacy.
- **Fixture/test**: giữ `template_standard.xlsx` làm fixture chuẩn; thêm `template_legacy_formulas.xlsx` chứa công thức cố định/tham chiếu cũ để test normalizer; test thêm/bớt dòng (chèn dòng dữ liệu mới phía trên dòng tổng, recalc) xác nhận dải công thức và giá trị tổng cập nhật; test không còn `D6:D28` trong workbook xuất.
- **H5**: bỏ `standardDays` khỏi `MonthlyReportConfig`, bỏ validate/ô ghi đè; `summary_writer` nhận `calendar.working_days` và ghi `H5`. Calendar đã định nghĩa `working_days` = số Thứ 2–Thứ 6 trong kỳ không phải ngày lễ; ngày lễ cuối tuần không ảnh hưởng; toàn kỳ nghỉ → 0. `D{r}` giữ `=$H$5*$C$5-<leave>`; `C5` vẫn đồng bộ `standard_daily_hours`.
- **Tên file**: bỏ `exportDate` khỏi `MonthlyReportConfig`; `exporter` đặt base name `実績稼働時間管理表_製造第二課-{period_start:%Y%m%d}-{period_end:%Y%m%d}.xlsx`. Hậu tố `(1)`, `(2)`... vẫn qua `publish_unique_file` trước `.xlsx`; nhiều dấu chấm/đồng thời giữ nguyên test. `AppDefaults.exportDate` vẫn có thể dùng gợi ý tháng mặc định trên UI, không dùng đặt tên.

**Rationale**:
- Đáp ứng FR-026–FR-030, SC-010–SC-013; giữ an toàn template và khả năng test offline deterministic.
- Normalizer xử lý được template do người dùng cung cấp có công thức cũ mà không cần sửa file nguồn.

**Alternatives considered**:
- *Sửa file template gốc một lần trong repo*: vi phạm bất biến template/không xử lý template tùy chỉnh; cần phê duyệt riêng; bị loại.
- *Chỉ dựa vào writers, không normalizer*: rủi ro template có công thức ngoài vùng writers hoặc template khác; thêm normalizer rẻ và test được.
- *Giữ `standardDays` nhưng bỏ qua khi ghi*: binding/UI vẫn cho người dùng ghi đè gây hiểu nhầm; bỏ hẳn khỏi contract.

---

## R6. CSV cấu hình: parse/validate/atomic/export

**Decision**:
- Dùng crate `csv` + `encoding_rs`/UTF-8 validation đã có ở backend. Header cố định duy nhất từ `constants/settings_csv.rs`:
  - Mapping: `short_name,full_name,role`
  - Holidays: `date,name`
- Import yêu cầu đúng header, đúng thứ tự, không thừa/thiếu cột; đọc UTF-8 (chấp nhận BOM UTF-8, bỏ BOM trước khi so header; UTF-8 lỗi → `CSV_IMPORT_INVALID`). RFC4180: hỗ trợ quoted comma/quote/newline. Bỏ qua dòng trống hoàn toàn (tất cả ô trim rỗng). Trim mọi giá trị.
- Validate mapping: `short_name`/`full_name` bắt buộc sau trim; `role` được rỗng; `short_name` ≤21 ký tự, không chứa `\ / ? * [ ] :`, không bắt đầu/kết thúc `'`, duy nhất không phân biệt hoa thường. Dùng chung logic với `employee_store::validate_mappings` (refactor helper dùng chung, không lặp rule).
- Validate holiday: `date` strict `YYYY-MM-DD` (`NaiveDate::parse_from_str` với `%Y-%m-%d`, reject chuỗi lạ), `name` bắt buộc sau trim, `date` duy nhất trong file; sort theo date khi chuẩn hóa.
- Lỗi: trả `AppError` `CSV_IMPORT_INVALID` với `details` là mảng các lỗi `{ line, column?, field?, reason }` (line = số dòng vật lý 1-based tính cả header; column = tên cột nếu xác định được, reason tiếng Việt rõ ràng). Có thể thu thập nhiều lỗi thay vì dừng đầu tiên. Không ghi file/dữ liệu khi có bất kỳ lỗi nào.
- Atomic replace: validate toàn bộ xong → `write_json_atomic` ghi file config (temp cùng thư mục + flush + persist/rename) thay thế toàn bộ → trả danh sách chuẩn hóa. Lỗi ghi → `CONFIG_IO_ERROR`, file cũ không đổi.
- Export: validate danh sách hiện tại cùng rule; serialize bằng crate `csv` (quote đúng) với tiền tố BOM UTF-8 `\u{FEFF}`; header cố định; đường dẫn người dùng chọn → tách `(dir, file_name)`, dùng `publish_unique_file` để không ghi đè (thêm `(1)`... nếu đã tồn tại); trả `CsvExportResult { path, fileName }`. Lỗi ghi → `CSV_EXPORT_FAILED`.

**Rationale**:
- Tái sử dụng validator/store/atomic writer/output naming của 001; đảm bảo Hiến pháp VI và SC-006. Header/encoding tập trung constants, tránh hardcode.

**Alternatives considered**:
- *Parse CSV bằng JavaScript*: vi phạm Hiến pháp I (IO/parse nặng ở Rust); bị loại.
- *Import merge từng phần*: vi phạm yêu cầu thay thế toàn bộ/atomic; bị loại.
- *Export ghi đè file đã chọn*: vi phạm quy tắc an toàn file; dùng `publish_unique_file` giữ hậu tố `(n)`.

---

## R7. UI/UX, accessibility và không hardcode

**Decision**:
- Tiếp tục nền Tailwind v4 (`src/styles/app.css`) + shadcn/ui primitives; cập nhật token/layout layer components dùng chung; không inline style/màu cứng. Thêm `carousel.tsx` (Embla) vào `src/components/ui/`. Các primitive hiện có (button, input, label, dialog/alert-dialog, table, card, badge, tabs, sonner, tooltip, alert, skeleton, scroll-area) tái sử dụng.
- Component nghiệp vụ đặt ngoài `ui/`: `components/timelog/*` (toolbar, carousel, date range, table, export result), `components/settings/*` (sidebar, panels, inline tables, CSV buttons), `components/common/*`, `components/files/*`.
- Trạng thái rỗng/loading/error/disabled và toast rõ ràng trên mọi màn hình; thông báo không chỉ dựa vào màu (icon + text, role=alert/status).
- Accessibility: `aria-label` cho icon button, `aria-invalid` + `aria-describedby` cho field lỗi, focus visible mặc định Radix, dialog xác nhận hỗ trợ Escape/Enter qua Radix Dialog, bảng có header scope, carousel keyboard như R2; test bằng `@testing-library/user-event`/role queries.
- Không hardcode: thêm `src/constants/timelog.ts`, `src/constants/settings.ts`; gom toàn bộ message/validation string vào constants; backend constants cho CSV header/legacy name/output naming.

**Rationale**:
- Đáp ứng Hiến pháp II/V, US3, SC-008/SC-009; giữ nhất quán với code 001.

**Alternatives considered**:
- *Viết CSS tùy biến mới*: vi phạm quy chuẩn Tailwind/shadcn; bị loại.
- *Dùng thư viện carousel khác ngoài chuẩn shadcn*: `embla-carousel-react` chính là nền tảng shadcn Carousel; giữ đúng chuẩn.

---

## R8. Chiến lược test & cập nhật test 001

**Decision**:
- Giữ toàn bộ test 001, cập nhật assertions bị ảnh hưởng (routes, naming, H5, formulas, employees/export flow) và thêm test mới (CSV settings, legacy JSON, CRUD holidays, remove user, carousel/settings inline, H5 biên, row insertion, normalizer, template immutability).
- Chạy bắt buộc mỗi phase: `cargo test --manifest-path src-tauri/Cargo.toml`, `npm test`, `npx tsc --noEmit`, `npm run bindings:gen`/`bindings:check` khi đổi model/command.
- Fixture: giữ `template_standard.xlsx` và CSV cũ; thêm fixture legacy template + CSV settings valid/invalid + JSON v1/v2. Dùng `tempfile::tempdir()` cho mọi test IO.
- Frontend mock `@/services/ipc` + dialog; test hash router thật với `window.history.replaceState` (như 001).

**Rationale**:
- Hiến pháp IV yêu cầu test cho mọi quy tắc mới và toàn bộ bộ test pass trước khi hoàn tất phase; ma trận chi tiết ở `plan.md` mục Chiến lược kiểm thử.

**Alternatives considered**:
- *Xóa test cũ liên quan trang cũ thay vì viết lại*: không chấp nhận vì mất coverage validate/save/persist/export; viết lại theo flow 002.
