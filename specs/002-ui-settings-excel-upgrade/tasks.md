---
description: "Task list cho 002-ui-settings-excel-upgrade — nền tảng, Excel/naming/H5, Settings CSV, Timelog tích hợp & redesign UI"
---

# Tasks: Nâng cấp giao diện, Settings và xuất Excel (002)

**Input**: Design documents from `/specs/002-ui-settings-excel-upgrade/`

**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/`, `quickstart.md`

**Tests**: Bắt buộc theo Hiến pháp IV và yêu cầu người dùng — **mỗi phase đều có task viết test và task chạy test xác nhận pass**.

**Organization**: Phase 1 Setup → Phase 2 Foundational → Phase 3 `[US4]` Sửa xuất Excel → Phase 4 `[US2]` Settings + CSV → Phase 5 `[US1]` Timelog tích hợp export + carousel + xóa an toàn → Phase 6 `[US3]` Redesign UI + hoàn thiện/regression. Thứ tự phase theo đúng ưu tiên người dùng yêu cầu (`(1)` nền tảng + Excel → `(2)` Settings + CSV → `(3)` Timelog → `(4)` redesign/hoàn thiện); nhãn `[USx]` giữ nguyên theo `spec.md`.

**Ký hiệu**: `⚠️ Ảnh hưởng test 001` = task có sửa/viết lại/xóa test cũ của 001 (chi tiết ở bảng **Ma trận ảnh hưởng test 001** cuối tài liệu). Không sửa bất kỳ file nào trong `specs/001-timelog-excel-report/`.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Có thể chạy song song (khác file, không phụ thuộc task chưa hoàn tất)
- **[Story]**: User story tương ứng (`[US1]`, `[US2]`, `[US3]`, `[US4]`) — chỉ dùng ở phase user story
- Mọi task đều có đường dẫn file cụ thể
- Ràng buộc field được trích dẫn trực tiếp tới `data-model.md` (`Entity.field`)

## Path Conventions

- **Frontend React/TS**: `src/` tại repository root; test tại `tests/`
- **Backend Rust Tauri**: `src-tauri/src/`; integration test & fixture tại `src-tauri/tests/`
- **Docs 002**: `specs/002-ui-settings-excel-upgrade/`; **không sửa** `specs/001-timelog-excel-report/`

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Cài dependency UI carousel, tạo primitive shadcn/ui và chuẩn bị toàn bộ fixture test dùng cho các phase sau.

- [X] T001 Cài `embla-carousel-react` làm dependency trong `package.json` và cập nhật `package-lock.json` (không thêm thư viện filesystem phía frontend); xác nhận `npm install` chạy với React 19/Vite.
- [X] T002 Tạo primitive shadcn/ui `src/components/ui/carousel.tsx` dựa trên `embla-carousel-react` (`Carousel`, `CarouselContent`, `CarouselItem`, `CarouselPrevious`, `CarouselNext`), hỗ trợ `aria-label`/bàn phím, không chứa logic nghiệp vụ hay xóa; tái sử dụng `button.tsx` và `cn()` trong `src/lib/utils.ts` (phụ thuộc T001).
- [X] T003 [P] Tạo fixture `src-tauri/tests/fixtures/template_legacy_formulas.xlsx` (bản sao có chủ đích chứa `=SUM(D6:D28)`/`=SUM(D9:D28)` để test normalizer); giữ nguyên, không sửa `src-tauri/resources/templates/実績稼働時間管理表_製造第二課.xlsx` và `src-tauri/tests/fixtures/template_standard.xlsx`.
- [X] T004 [P] Tạo bộ fixture CSV/JSON cấu hình trong `src-tauri/tests/fixtures/`: `mappings_valid.csv`, `mappings_quoted_special.csv`, `mappings_invalid_header.csv`, `mappings_invalid_required.csv`, `mappings_invalid_duplicate.csv`, `holidays_valid.csv`, `holidays_invalid_date.csv`, `holidays_invalid_duplicate.csv`, `holidays_invalid_name.csv`, `holiday_config_v1.json`, `holiday_config_v2.json`, `holiday_config_corrupt.json`, `employee_mappings_legacy.json` — nội dung đúng `contracts/settings-csv-contract.md` và `data-model.md`.
- [X] T005 Viết test Phase 1: `src-tauri/tests/fixtures_sanity.rs` (template legacy đọc được, chứa công thức cố định cần normalize; template gốc/fixture chuẩn tồn tại, hash ghi nhận ban đầu) và `tests/unit/components/carousel.test.tsx` (primitive render slot, nút prev/next có accessible name, focus/keyboard được, không có hành vi xóa) — phụ thuộc T002–T004.
- [X] T006 Chạy test xác nhận Phase 1: `cargo test --manifest-path src-tauri/Cargo.toml --test fixtures_sanity`, `npm test`, `npx tsc --noEmit`; sửa lỗi tới khi tất cả pass.

**Checkpoint**: Dependency carousel, primitive UI và fixture sẵn sàng.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Constants, models, mã lỗi và kiểu IPC dùng chung cho mọi user story. Chỉ bổ sung kiểu mới, chưa đổi hành vi `MonthlyReportConfig`/`HolidayConfig` cũ để test 001 còn lại vẫn chạy được.

**⚠️ CRITICAL**: Không bắt đầu phase user story nào trước khi phase này hoàn tất và pass test.

### Tests for Foundational

- [X] T007 [P] ⚠️ Ảnh hưởng test 001 — Viết/cập nhật unit test Rust nền tảng trong `src-tauri/src/constants/settings_csv.rs`, `src-tauri/src/constants/holidays.rs`, `src-tauri/src/constants/export.rs` (helper tên file theo kỳ), `src-tauri/src/constants/excel_layout/formulas.rs` (`sum_above_formula` với nhiều `total_row`, không tạo range cố định), `src-tauri/src/models/holiday.rs` (`Holiday` serde ISO), `src-tauri/src/models/csv_transfer.rs`, `src-tauri/src/error.rs` (mã `CSV_IMPORT_INVALID`/`CSV_EXPORT_FAILED` SCREAMING_SNAKE_CASE); các test cũ trong `constants/export.rs` và `formulas.rs` phải tiếp tục pass sau cập nhật.
- [X] T008 [P] ⚠️ Ảnh hưởng test 001 — Cập nhật `tests/unit/constants/ui.test.ts` (thêm `CSV_IMPORT_INVALID`, `CSV_EXPORT_FAILED`, giữ guard không tên sheet/tọa độ Excel) và `tests/unit/services/errorMapper.test.ts` (map 2 mã mới + format chi tiết `CsvRowError[]` theo dòng/cột).

### Implementation for Foundational

- [X] T009 [P] Tạo `src-tauri/src/constants/settings_csv.rs` (`MAPPING_CSV_HEADER = ["short_name","full_name","role"]`, `HOLIDAY_CSV_HEADER = ["date","name"]`, hằng BOM UTF-8 `\u{FEFF}`, tên file CSV gợi ý, format thông điệp lỗi) và `src-tauri/src/constants/holidays.rs` (`HOLIDAY_CONFIG_VERSION = 2`, `LEGACY_HOLIDAY_NAME`); cập nhật `src-tauri/src/constants/mod.rs` theo `data-model.md` mục 9.
- [X] T010 [P] Bổ sung constants dùng chung: `src-tauri/src/constants/export.rs` thêm `OUTPUT_DATE_FORMAT`/helper `output_file_name(period_start, period_end)` sinh `<OUTPUT_BASE_STEM>-<YYYYMMDD>-<YYYYMMDD>.<OUTPUT_EXTENSION>` (dùng `OUTPUT_DATE_CHRONO_FORMAT`, không ngày hiện tại); `src-tauri/src/constants/excel_layout/formulas.rs` thêm `sum_above_formula(column, first_data_row, total_row)` → `=SUM({col}{first}:{col}{total_row-1})`; bổ sung hằng ô `H5` (`SUMMARY_STANDARD_DAYS_CELL`) trong `src-tauri/src/constants/excel_layout/summary.rs` nếu chưa có; giữ nguyên các builder cũ ở phase này.
- [X] T011 [P] Tạo `src-tauri/src/models/holiday.rs` với `Holiday { date: NaiveDate, name: String }` (serde camelCase, ngày ISO) và `src-tauri/src/models/csv_transfer.rs` với `CsvExportResult { path, file_name }`, `CsvRowError { line, column?, field?, reason }`; cập nhật `src-tauri/src/models/mod.rs`; tuân thủ `data-model.md` `Holiday.date`, `Holiday.name`, `CsvExportResult.path`, `CsvExportResult.file_name`, `CsvRowError.line`, `CsvRowError.column`, `CsvRowError.field`, `CsvRowError.reason`.
- [X] T012 [P] Cập nhật `src-tauri/src/error.rs`: thêm `AppErrorCode::CsvImportInvalid` (`CSV_IMPORT_INVALID`, details là `CsvRowError[]`) và `AppErrorCode::CsvExportFailed` (`CSV_EXPORT_FAILED`); sửa các match exhaustive nếu có; tuân thủ `data-model.md` `AppErrorCode.CSV_IMPORT_INVALID`, `AppErrorCode.CSV_EXPORT_FAILED`.
- [X] T013 [P] Cập nhật frontend nền tảng: `src/constants/ui.ts` (message tiếng Việt cho `CSV_IMPORT_INVALID`/`CSV_EXPORT_FAILED` + nhãn hiển thị lỗi dòng/cột), `src/models/ui.ts` (bổ sung additive `SettingsTabId = 'mapping' | 'holidays'`, `DateRange { start: string; end: string }`, `PersonnelTab { user: string; active: boolean }` — chưa đổi `UiTabId` cũ), `src/services/errorMapper.ts` (helper format `CsvRowError[]` thành danh sách "Dòng X, cột Y: reason").
- [X] T014 Sinh lại binding TypeScript bằng `npm run bindings:gen` vào `src/models/generated/bindings.ts` cho models/mã lỗi mới; cập nhật `src/services/ipc.ts` nếu kiểu bị ảnh hưởng; xác nhận `npx tsc --noEmit` và `npm run bindings:check` pass (phụ thuộc T009–T013).
- [X] T015 Chạy test xác nhận Phase 2: `cargo test --manifest-path src-tauri/Cargo.toml`, `npm test`, `npx tsc --noEmit`, `npm run bindings:check`; sửa lỗi tới khi tất cả pass.

**Checkpoint**: Constants/models/error codes/bindings nền tảng sẵn sàng cho US4, US2, US1.

---

## Phase 3: User Story 4 — Sửa xuất Excel (Priority group (1), Spec P4) [US4]

**Goal**: Sửa xuất Excel theo quy tắc mới: tên file theo khoảng ngày của kỳ, `H5` tự tính theo ngày làm việc thực tế, công thức tổng dạng `SUM(first:row-1)`, normalizer cho template cũ, template gốc bất biến, bỏ hoàn toàn `standard_days`/`export_date`.

**Independent Test**: Xuất báo cáo cho kỳ có cuối tuần + ngày lễ trong tuần + lễ rơi cuối tuần; kiểm tra tên file `<YYYYMMDD>-<YYYYMMDD>`, `H5`, `D9 = $H$5*$C$5-<leave>`, công thức tổng `SUM(...:t-1)`, không còn `D6:D28`; thêm/bớt dòng rồi recalc; xuất lần 2 ra `(1)`; hash template gốc không đổi.

### Tests for User Story 4

- [x] T016 [P] [US4] ⚠️ Ảnh hưởng test 001 — Cập nhật unit test `src-tauri/src/constants/export.rs` (tên file theo `period_start`/`period_end`, đổi kỳ đổi tên, `(1)`/`(2)`, nhiều dấu chấm) và `src-tauri/src/constants/excel_layout/formulas.rs` (Summary total `=SUM(D9:D{t-1})`, TimeSheet total `=SUM(D6:D{t-1})`, COUNTIF range kết thúc `t-1`, không còn `=SUM(D6:D28)`/`=SUM(D9:D28)`; `D{r}` giữ `=$H$5*$C$5-<leave>`).
- [x] T017 [P] [US4] ⚠️ Ảnh hưởng test 001 — Cập nhật unit test `src-tauri/src/models/report.rs` (`MonthlyReportConfig` không còn `standardDays`/`exportDate`, vẫn camelCase + ISO date; `AppDefaults.exportDate` chỉ còn là gợi ý UI) và `src-tauri/src/services/calendar.rs` (bỏ test/validate `standard_days`; `working_days` = Thứ 2–Thứ 6 trừ lễ theo `config.holidays`: cuối tuần, lễ trong tuần, lễ trùng cuối tuần không trừ hai lần, nhiều lễ, toàn kỳ nghỉ → 0; `holiday_days`); bám `data-model.md` `MonthlyReportConfig.year`, `MonthlyReportConfig.month`, `MonthlyReportConfig.period_start`, `MonthlyReportConfig.period_end`, `MonthlyReportConfig.standard_daily_hours`, `MonthlyReportConfig.holidays`, `ReportCalendar.working_days`, `ReportCalendar.holiday_days`, `ReportDay.is_holiday`.
- [x] T018 [P] [US4] Viết unit test mới trong `src-tauri/src/excel/formula_normalizer.rs` (quét sheet `実績稼働時間` + mọi `TimeSheet_*`, chuẩn hóa `SUM` tại dòng tổng `9+N`/`6+số_ngày` thành `SUM(col{first}:col{row-1})`, xử lý `$`, nhiều cột, giữ công thức ngoài dòng tổng) và bổ sung unit test `src-tauri/src/excel/summary_writer.rs` (`H5 = calendar.working_days` với 0/4/5, `D{r}` giữ `=$H$5*$C$5-<leave>`, không còn trường `standard_days`).
- [x] T019 [P] [US4] ⚠️ Ảnh hưởng test 001 — Viết/cập nhật integration test Rust: `src-tauri/tests/export_integration.rs` (tên file `...-20261214-20261218.xlsx`; `H5 = working_days` với kỳ có cuối tuần/lễ/lễ cuối tuần/toàn kỳ nghỉ; `D9`; dòng tổng `SUM(D9:D10)`/`SUM(D6:D10)`; thêm/bớt dòng rồi recalc; template hash không đổi; xuất lần 2 `(1)`; không ô lỗi), `src-tauri/tests/export_naming_integration.rs` (tên theo kỳ, `(1)`/`(2)`, nhiều dấu chấm, đồng thời, thư mục thiếu), `src-tauri/tests/calendar_holiday_integration.rs` (config không `standard_days`, `working_days`/`holiday_days`), `src-tauri/tests/recalculator_integration.rs` (SUM dải động, chèn/xóa dòng, cached value, tham chiếu chéo), `src-tauri/tests/app_flow_integration.rs` (config mới, tên theo kỳ, H5, lần 2 `(1)`), `src-tauri/tests/performance_integration.rs` (constructor config mới, giữ ngưỡng SC-002), `src-tauri/tests/constants_guard_integration.rs` (guard thêm tên file/format ngày không hardcode ngoài `constants/`); tạo mới `src-tauri/tests/formula_normalizer_integration.rs` dùng `template_legacy_formulas.xlsx` (xuất ra `SUM(D6:D{total-1})`, recalc đúng, không còn `D6:D28`, template gốc/fixture không đổi).
- [x] T020 [P] [US4] ⚠️ Ảnh hưởng test 001 — Cập nhật frontend tests bị đổi contract `MonthlyReportConfig`: `tests/unit/hooks/useReportConfig.test.ts` (bỏ `standardDays`/`exportDate`, validate `periodStart`/`periodEnd`, config gửi preview/export không còn 2 trường cũ), `tests/unit/components/report.test.tsx` (bỏ ô ghi đè số ngày chuẩn/ngày xuất; form kỳ/holidays), `tests/integration/export-flow.test.tsx` (config gửi đúng kỳ, không gửi `standardDays`/`exportDate`, hiển thị `fileName` theo kỳ + lỗi giữ state) — giữ flow trang Export tạm thời đến Phase 5.

### Implementation for User Story 4

- [X] T021 [US4] Cập nhật `src-tauri/src/models/report.rs`: bỏ `standard_days` và `export_date` khỏi `MonthlyReportConfig`; giữ `AppDefaults.export_date` làm gợi ý tháng mặc định; cập nhật imports/docs/tests caller; tuân thủ `data-model.md` `MonthlyReportConfig.year`, `MonthlyReportConfig.month`, `MonthlyReportConfig.period_start`, `MonthlyReportConfig.period_end`, `MonthlyReportConfig.standard_daily_hours`, `MonthlyReportConfig.holidays`, `MonthlyReportConfig.output_dir`, `MonthlyReportConfig.template_path`.
- [X] T022 [US4] Cập nhật `src-tauri/src/services/calendar.rs` và validation config (nơi kiểm tra kỳ/giờ chuẩn): bỏ kiểm tra `standard_days`; bảo đảm `ReportCalendar.working_days` (Thứ 2–Thứ 6 trừ ngày lễ, lễ cuối tuần không trừ, toàn kỳ nghỉ = 0) và `ReportCalendar.holiday_days`; giữ `ReportDay.is_holiday` cho ngày lễ trong tuần; trả `INVALID_REPORT_CONFIG` cho `year`/`month`/`period_start > period_end`/`standard_daily_hours <= 0` (đối chiếu `data-model.md` `MonthlyReportConfig.year`, `MonthlyReportConfig.month`, `MonthlyReportConfig.period_start`, `MonthlyReportConfig.period_end`, `MonthlyReportConfig.standard_daily_hours`, `MonthlyReportConfig.holidays`, `ReportCalendar.working_days`, `ReportCalendar.holiday_days`, `ReportDay.is_holiday`).
- [X] T023 [US4] Cập nhật `src-tauri/src/constants/excel_layout/formulas.rs` và các writer `src-tauri/src/excel/summary_writer.rs`, `src-tauri/src/excel/timesheet_writer.rs`, `src-tauri/src/excel/dashboard_writer.rs`: mọi công thức SUM/COUNTIF vùng tổng dùng `sum_above_formula(...)`/range kết thúc `total_row-1` (Summary `D9:D{t-1}`, TimeSheet `D6:D{t-1}`, Dashboard COUNTIF `M9:M{t-1}`), loại bỏ mọi hằng số range cố định; `summary_writer` ghi `H5 = calendar.working_days` tại hằng ô H5, bỏ hoàn toàn đọc/ghi `standard_days`; giữ `D{r} = $H$5*$C$5-<leave>`, `H4`, `L4`, `C5`, `M5`; tuân thủ `data-model.md` `ReportCalendar.working_days`, `MonthlyReportConfig.standard_daily_hours`, `EmployeePeriodSummary.leave_hours`.
- [X] T024 [P] [US4] Tạo `src-tauri/src/excel/formula_normalizer.rs` và đăng ký trong `src-tauri/src/excel/mod.rs`: quét bản sao bộ nhớ của workbook trên sheet `実績稼働時間` và mọi `TimeSheet_*`, viết lại các công thức `SUM(...)` tại dòng tổng theo `row-1` và chuẩn hóa tham chiếu cố định còn sót theo `contracts/excel-output-contract.md` §3; không đụng template gốc trên đĩa.
- [X] T025 [US4] Cập nhật `src-tauri/src/constants/export.rs` + `src-tauri/src/excel/exporter.rs`: dùng `output_file_name(period_start, period_end)` cho base name (`実績稼働時間管理表_製造第二課-<YYYYMMDD>-<YYYYMMDD>.xlsx`), bỏ hoàn toàn `export_date` khỏi tên; giữ `publish_unique_file` (`(1)`, `(2)` trước `.xlsx`, an toàn đồng thời/nhiều dấu chấm); gọi `formula_normalizer` trước `recalculate_workbook`; chỉ đọc template, ghi file mới; trả `ExportResult` đúng `data-model.md`.
- [X] T026 [P] [US4] Rà soát/cập nhật `src-tauri/src/excel/recalculator.rs` và `src-tauri/src/excel/xml_bridge.rs` (nếu cần) để SUM dải động + tham chiếu chéo sau chèn/xóa dòng được tính đúng, ghi cache `<v>` và giữ `calcPr@fullCalcOnLoad="1"`, lỗi `FORMULA_UNSUPPORTED`/`RECALCULATION_FAILED` không tạo file hỏng.
- [X] T027 [US4] Cập nhật command/caller dùng model mới: `src-tauri/src/commands/config_commands.rs` (`preview_report_calendar`, `get_app_defaults` vẫn trả `exportDate` gợi ý; holidays tạm đọc theo store cũ đến Phase 4) và `src-tauri/src/commands/export_commands.rs`; sửa các helper test dựng `MonthlyReportConfig` nếu còn.
- [X] T028 [US4] Sinh lại `src/models/generated/bindings.ts`; cập nhật `src/services/ipc.ts` type nếu cần; cập nhật `src/hooks/useReportConfig.ts` (bỏ `standardDays`/`exportDate`, suy ra `periodStart`/`periodEnd`, validate kỳ; tạm giữ `saveHolidays` legacy tới Phase 4), `src/components/report/ReportOverrideForm.tsx`, `src/components/report/MonthPeriodPicker.tsx`, `src/pages/ExportPage.tsx` để bỏ ô ghi đè số ngày chuẩn/ngày xuất; xác nhận `npx tsc --noEmit` pass (phụ thuộc T021–T027).
- [X] T029 [US4] Chạy test xác nhận Phase 3: `cargo test --manifest-path src-tauri/Cargo.toml` (toàn bộ unit + `export_integration`, `export_naming_integration`, `calendar_holiday_integration`, `recalculator_integration`, `app_flow_integration`, `performance_integration`, `formula_normalizer_integration`, `constants_guard_integration`), `npm test`, `npx tsc --noEmit`, `npm run bindings:check`; sửa lỗi tới khi tất cả pass.

**Checkpoint**: Xuất Excel đúng quy tắc mới (tên theo kỳ, H5 tự động, công thức động, normalizer, template bất biến); test 001 liên quan Excel đã cập nhật và pass.

---

## Phase 4: User Story 2 — Trang Settings: Mapping nhân sự, Ngày nghỉ lễ & CSV Import/Export (Priority group (2), Spec P2) [US2]

**Goal**: Trang `/settings` với sidebar trái + nội dung phải gồm 2 tab "Mapping nhân sự" và "Ngày nghỉ lễ"; thêm/sửa/xóa inline, Save bền vững, Export/Import CSV UTF-8 BOM (atomic replace, lỗi giữ nguyên dữ liệu); tương thích `employee_mappings.json` cũ và `holiday_config.json` v1 → v2 lazy; redirect `/employees` → `/settings/mapping`.

**Independent Test**: Mở Settings, thêm/sửa/xóa inline từng tab, Save, remount/khởi động lại thấy dữ liệu đúng; validate lỗi rỗng/trùng/date sai hiển thị tại dòng/cột và không gọi save; Export CSV rồi Import lại round-trip; Import lỗi báo dòng/cột và giữ nguyên dữ liệu cũ; đọc file holiday v1 legacy và mapping cũ hiển thị đúng.

### Tests for User Story 2

- [X] T030 [P] [US2] ⚠️ Ảnh hưởng test 001 — Cập nhật unit test `src-tauri/src/services/holiday_store.rs` (legacy v1 dates-only → `Holiday { name: LEGACY_HOLIDAY_NAME }`, sort/dedup, v2 round-trip, save v2 atomic không temp, CRUD add/update/delete: trùng date, đổi date trùng bản khác, không tồn tại, name rỗng, date sai, file hỏng không ghi đè) và `src-tauri/src/services/employee_store.rs` (giữ test cũ; thêm test shared validator + save thay thế toàn bộ atomic); bám `data-model.md` `Holiday.date`, `Holiday.name`, `HolidayConfig.version`, `HolidayConfig.holidays`, `EmployeeMapping.short_name`, `EmployeeMapping.full_name`, `EmployeeMapping.role`.
- [X] T031 [P] [US2] Viết unit test trong `src-tauri/src/services/settings_csv.rs`: mapping/holiday parse + export — UTF-8 BOM bytes `EF BB BF`, header đúng/sai thứ tự/thiếu/thừa, ô quoted có dấu phẩy/ngoặc kép/xuống dòng, dòng trống hoàn toàn bỏ qua (kể cả `,,`), required fields, `role` rỗng hợp lệ, trùng `short_name` không phân biệt hoa thường, trùng `date`, date strict `YYYY-MM-DD` + ngày không tồn tại, encoding UTF-8 lỗi, `CsvRowError` có `line` 1-based tính header/`column`/`field`/`reason`, thu thập nhiều lỗi, không ghi khi lỗi, export quote đúng + BOM + sort, `publish_unique_file` `(1)`/`(2)`, round-trip; bám `data-model.md` `EmployeeMapping.short_name`/`full_name`/`role`, `Holiday.date`/`name`, `CsvExportResult.path`/`file_name`, `AppErrorCode.CSV_IMPORT_INVALID`/`CSV_EXPORT_FAILED`.
- [X] T032 [P] [US2] Viết integration test mới `src-tauri/tests/settings_csv_integration.rs` (import/export mapping + holiday round-trip, kiểm tra bytes BOM/header, import thay thế toàn bộ, import lỗi giữ nguyên JSON đã lưu, export khi file đích tồn tại tạo `(1)` không ghi đè, CRUD holiday persist/reload) và `src-tauri/tests/legacy_config_integration.rs` (đọc `employee_mappings.json` camelCase cũ + `holiday_config.json` v1 dates-only; lưu lần kế tiếp nâng v2; JSON hỏng không ghi đè; dùng `tempfile::tempdir()`).
- [X] T033 [P] [US2] ⚠️ Ảnh hưởng test 001 — Cập nhật integration test Rust bị ảnh hưởng bởi `HolidayConfig` v2/command holiday mới: `src-tauri/tests/calendar_holiday_integration.rs` (lấy danh sách ngày từ `HolidayConfig` v2/`list_holidays`), `src-tauri/tests/app_flow_integration.rs` (save holiday v2), `src-tauri/tests/employee_store_integration.rs` (giữ behavior, cập nhật nếu đổi helper validate), `src-tauri/tests/constants_guard_integration.rs` (guard thêm header CSV/`LEGACY_HOLIDAY_NAME` không hardcode ngoài `constants/`).
- [X] T034 [P] [US2] ⚠️ Ảnh hưởng test 001 — Viết mới/viết lại unit test frontend: `tests/unit/hooks/useHolidays.test.ts` (load v2/v1 đã chuẩn hóa, inline add/update/delete, validate date/name/trùng, save, import/export CSV, lỗi giữ list), `tests/unit/hooks/useEmployeeMappings.test.ts` (viết lại: inline mutations, dirty, validate client, save, import/export CSV, lỗi backend per-field giữ list), `tests/unit/components/settings.test.tsx` (SettingsSidebar 2 tab/active, InlineMappingTable + InlineHolidayTable thêm/sửa/xóa inline + ConfirmDialog + `aria-invalid`/`role=alert`, CsvTransferButtons gọi dialog lấy path/loading/kết quả `(n)`), `tests/unit/services/ipc.test.ts` + `tests/unit/services/errorMapper.test.ts` (wrapper command CSV/holiday mới + details dòng/cột).
- [X] T035 [P] [US2] ⚠️ Ảnh hưởng test 001 — Viết lại `tests/integration/employees-flow.test.tsx` thành flow Settings > Mapping nhân sự (inline thêm/sửa/xóa + confirm + Save; validate rỗng/trùng/ký tự cấm; persist sau remount; Export CSV qua dialog save + kết quả tên có `(n)`; Import CSV hợp lệ thay thế toàn bộ list; Import CSV lỗi báo dòng/cột và giữ nguyên list/dữ liệu đã lưu) và tạo mới `tests/integration/settings-holidays-flow.test.tsx` (load v2/legacy, CRUD inline + confirm, Save, validate date/name/trùng, Export/Import CSV round-trip, lỗi giữ nguyên, chuyển tab không mất working list chưa Save).
- [X] T036 [P] [US2] ⚠️ Ảnh hưởng test 001 — Cập nhật `tests/integration/routing-flow.test.tsx` cho `/settings` → mặc định `/settings/mapping`, nested `/settings/holidays`, `/employees` → `/settings/mapping` (không render trang Nhân sự cũ), giữ `/export` tạm thời ở router đến Phase 5 để test export 001 chưa vỡ; cập nhật/viết lại `tests/unit/components/employees.test.tsx` theo component Settings inline (hoặc thay bằng test settings tương ứng, không giữ test dialog/page cũ).

### Implementation for User Story 2

- [X] T037 [US2] Hoàn thiện `src-tauri/src/models/holiday.rs`: thêm `HolidayConfig` canonical v2 `{ version: 2, holidays: Vec<Holiday> }` với custom `Deserialize` nhận cả v2 lẫn legacy v1 `{"holidays":["YYYY-MM-DD", ...]}` (map legacy → `Holiday { date, name: LEGACY_HOLIDAY_NAME }`, sort tăng dần, dedup theo date giữ bản đầu, version khác 1/2 → lỗi); serialize luôn v2 với `HOLIDAY_CONFIG_VERSION`; xóa/alias `HolidayConfig` cũ trong `src-tauri/src/models/report.rs` và cập nhật import toàn backend; tuân thủ `data-model.md` `Holiday.date`, `Holiday.name`, `HolidayConfig.version`, `HolidayConfig.holidays`.
- [X] T038 [US2] Viết lại `src-tauri/src/services/holiday_store.rs`: `load_holiday_config` đọc v1/v2 không tự ghi đè (file thiếu → v2 rỗng; file hỏng/ngày sai/name rỗng → `HOLIDAY_CONFIG_INVALID`/`CONFIG_IO_ERROR`), `save_holiday_config` validate toàn bộ + sort + ghi v2 atomic bằng `write_json_atomic`; thêm `add_holiday`, `update_holiday(original_date, holiday)`, `delete_holiday(date)` validate/atomic trả `HolidayConfig` mới; tuân thủ `data-model.md` `HolidayConfig.version`, `HolidayConfig.holidays`, `Holiday.date`, `Holiday.name`.
- [X] T039 [P] [US2] Cập nhật `src-tauri/src/services/employee_store.rs`: tách helper validate dùng chung (trim; `short_name`/`full_name` bắt buộc; `short_name` ≤ 21 ký tự, không chứa `\ / ? * [ ] :`, không bắt đầu/kết thúc `'`, duy nhất không phân biệt hoa thường; `role` rỗng hợp lệ) cho Save/Import/Export CSV; giữ nguyên format `employee_mappings.json` mảng camelCase và ghi atomic thay thế toàn bộ; bám `data-model.md` `EmployeeMapping.short_name`, `EmployeeMapping.full_name`, `EmployeeMapping.role`.
- [X] T040 [US2] Tạo `src-tauri/src/services/settings_csv.rs` (đăng ký `services/mod.rs`): parse CSV bằng crate `csv` + UTF-8/BOM (`constants/settings_csv.rs`), RFC4180 quoted comma/quote/newline, bỏ dòng trống hoàn toàn, header đúng tên/thứ tự, validate mapping (dùng helper chung `employee_store`) và holiday (date strict `YYYY-MM-DD` + ngày tồn tại thật, `name` bắt buộc, unique `date`), thu thập `CsvRowError { line, column?, field?, reason }` → `AppError { code: CSV_IMPORT_INVALID, details }`, **không mutate store khi có lỗi**; export validate trước, serialize UTF-8 BOM + header cố định + quote đúng, publish bằng `publish_unique_file` để không ghi đè, trả `CsvExportResult`, lỗi ghi → `CSV_EXPORT_FAILED`; bám `data-model.md` `CsvExportResult.path`, `CsvExportResult.file_name`, `CsvRowError.line`, `CsvRowError.column`, `CsvRowError.field`, `CsvRowError.reason`, `AppErrorCode.CSV_IMPORT_INVALID`, `AppErrorCode.CSV_EXPORT_FAILED`.
- [X] T041 [US2] Tạo `src-tauri/src/commands/holiday_commands.rs` (`list_holidays`, `save_holidays`, `add_holiday`, `update_holiday`, `delete_holiday`, `import_holidays_csv`, `export_holidays_csv`); cập nhật `src-tauri/src/commands/config_commands.rs` (`get_holiday_config`/`save_holiday_config` giữ tương thích kiểu v2, `get_app_defaults` trích mảng `NaiveDate` từ `HolidayConfig` v2); đăng ký command trong `src-tauri/src/commands/mod.rs` và `src-tauri/src/lib.rs` (phụ thuộc T038, T040).
- [X] T042 [US2] Cập nhật `src-tauri/src/commands/employee_commands.rs`: thêm `import_employee_mappings_csv(path)` (validate toàn bộ file → atomic replace `employee_mappings.json` → trả list chuẩn hóa; lỗi `CSV_IMPORT_INVALID` + details, giữ nguyên file cũ) và `export_employee_mappings_csv(path, mappings)` (validate → CSV UTF-8 BOM → `publish_unique_file` → `CsvExportResult`); đăng ký trong `src-tauri/src/lib.rs` (phụ thuộc T039, T040).
- [X] T043 [US2] ⚠️ Ảnh hưởng test 001 — Sinh lại `src/models/generated/bindings.ts`; bổ sung wrapper typed vào `src/services/ipc.ts` cho `listHolidays`, `saveHolidays`, `addHoliday`, `updateHoliday`, `deleteHoliday`, `importHolidaysCsv`, `exportHolidaysCsv`, `importEmployeeMappingsCsv`, `exportEmployeeMappingsCsv`; cập nhật `src/hooks/useReportConfig.ts` bỏ việc gọi `saveHolidayConfig` legacy (holidays chỉ đọc từ Settings/`getAppDefaults`), cập nhật tạm `src/components/report/HolidayEditor.tsx`/`ReportOverrideForm.tsx`/`src/pages/ExportPage.tsx` bỏ phần lưu holiday cũ (trang Export tạm giữ tới Phase 5); cập nhật `tests/unit/hooks/useReportConfig.test.ts`, `tests/unit/components/report.test.tsx`, `tests/integration/export-flow.test.tsx` tương ứng; xác nhận `npx tsc --noEmit` + `npm run bindings:check`.
- [X] T044 [US2] Tạo `src/constants/settings.ts` (nhãn tab/sidebar, placeholder, thông điệp validate/confirm/xóa/import thành công, tiêu đề dialog CSV, nhãn hiển thị header CSV — không tọa độ Excel/tên sheet) và cập nhật `src/constants/ui.ts`; viết lại `src/hooks/useEmployeeMappings.ts` (working list, dirty, inline add/update/remove, validate client dùng constants, save/import/export CSV qua `ipc.ts`, xử lý lỗi field/CSV details, loading) và tạo `src/hooks/useHolidays.ts` (load `listHolidays`, validate date strict/name/trùng, inline CRUD, save, import/export CSV, lỗi giữ nguyên list).
- [X] T045 [US2] Implement các component Settings: `src/components/settings/SettingsSidebar.tsx`, `MappingSettingsPanel.tsx`, `InlineMappingTable.tsx`, `HolidaySettingsPanel.tsx`, `InlineHolidayTable.tsx`, `CsvTransferButtons.tsx` — nhập liệu inline (`Input`/`Label` có accessible name, `aria-invalid` + `aria-describedby` khi lỗi, `role="alert"` cho lỗi), nút xóa tường minh + `ConfirmDialog` nêu tên/dòng, Save/Import/Export loading + toast/ErrorBanner chi tiết dòng/cột, empty/loading state, dùng primitive `src/components/ui/` và `src/components/common/ConfirmDialog`.
- [X] T046 [US2] Tạo `src/pages/SettingsPage.tsx`: bố cục sidebar trái + nội dung phải theo tab nested (`/settings/mapping`, `/settings/holidays`); giữ working list của 2 tab khi chuyển tab (lift state lên `SettingsPage` hoặc context cục bộ) và cảnh báo/confirm khi rời trang còn dirty (`useBlocker` hoặc cảnh báo inline theo research R3); hiển thị trạng thái loading/empty/error.
- [X] T047 [US2] Cập nhật `src/constants/routes.ts` (`APP_ROUTES` chỉ còn `timelog` + `settings`; thêm `SETTINGS_TABS`, `LEGACY_REDIRECTS` gồm `/employees` → `/settings/mapping`, `/export` → `/timelog`; helper `getSettingsTabPath`), `src/models/ui.ts` (`UiTabId = 'timelog' | 'settings'`), `src/routes/router.tsx` (nested `/settings` với index redirect `/settings/mapping` + 2 tab; redirect `/employees` → `/settings/mapping` bằng `<Navigate replace />`; giữ tạm route `/export` tới `ExportPage` đến Phase 5), `src/routes/AppLayout.tsx` (NavLink chỉ 2 mục Timelog/Settings, active state); xóa `src/pages/EmployeesPage.tsx` và `src/components/employees/*` (chức năng đã chuyển sang Settings); cập nhật test constants/routing đã chuẩn bị ở trên (phụ thuộc T046).
- [X] T048 [US2] Chạy test xác nhận Phase 4: `cargo test --manifest-path src-tauri/Cargo.toml` (unit + `settings_csv_integration`, `legacy_config_integration`, `calendar_holiday_integration`, `app_flow_integration`, `employee_store_integration`, `constants_guard_integration`), `npm test`, `npx tsc --noEmit`, `npm run bindings:check`; sửa lỗi tới khi tất cả pass.

**Checkpoint**: Settings 2 tab hoạt động inline + Save + CSV import/export atomic + tương thích legacy; `/employees` đã redirect; toàn bộ test xanh.

---

## Phase 5: User Story 1 — Trang Timelog tích hợp xuất báo cáo, carousel nhân sự & xóa an toàn (Priority group (3), Spec P1) [US1]

**Goal**: Một trang `/timelog` duy nhất: toolbar gọn (chọn/kéo thả CSV, khoảng ngày `từ ngày`–`đến ngày`, nút Export), danh sách file CSV có nút xóa + xác nhận, carousel tab nhân sự kéo ngang mượt, bảng luôn dạng table cho nhân sự đang chọn, xóa nhân sự khỏi phiên bằng nút + xác nhận (không sửa mapping/không xóa CSV/không swipe), Export dùng đúng kỳ đã chọn và holidays hiện hành từ Settings; giữ nguyên state phiên khi chuyển `/timelog` ↔ `/settings`; `/export` redirect về `/timelog`, xóa trang Export riêng.

**Independent Test**: Nạp nhiều CSV, xóa file thấy bảng/carousel cập nhật ngay; 30+ nhân sự carousel cuộn trong khung, chọn tab hiển thị đúng bảng, kéo ngang không xóa; nút xóa nhân sự + confirm loại nhân sự khỏi phiên (không đổi mapping/dữ liệu lưu, nạp lại CSV thì xuất hiện lại); đặt khoảng ngày, Export ra đúng tên file/công thức theo kỳ; chuyển sang Settings và quay lại state còn nguyên; `/export` → `/timelog`.

### Tests for User Story 1

- [X] T049 [P] [US1] ⚠️ Ảnh hưởng test 001 — Cập nhật/viết lại `tests/integration/routing-flow.test.tsx`: `/` → `/timelog`; header chỉ có NavLink Timelog/Settings; `/settings` → `/settings/mapping` mặc định và chuyển `/settings/holidays`; `/employees` → `/settings/mapping`; `/export` → `/timelog` (không render trang Export cũ); route lạ → `/timelog`; nạp CSV + chọn khoảng ngày + chọn nhân sự ở `/timelog` → sang Settings → quay lại thấy nguyên files/warnings/summaries/dateRange/selectedUser, `getTimelogSession` chỉ gọi rehydrate 1 lần.
- [X] T050 [P] [US1] ⚠️ Ảnh hưởng test 001 — Viết lại `tests/integration/timelog-flow.test.tsx`: toolbar gọn đủ 3 nhóm CSV + Từ ngày–Đến ngày + Export; nạp nhiều CSV → danh sách file hiển thị ngay, nút xóa accessible + ConfirmDialog → `removeTimelogFile` và bảng/carousel cập nhật; xóa hết → empty state + Export bị chặn rõ ràng; carousel 30+ user cuộn/ẩn gọn không tràn, chọn tab đánh dấu active và bảng đúng dữ liệu user đó, bảng luôn `table`; xóa nhân sự bằng nút + confirm nêu tên: hủy không đổi, xác nhận gọi `removeTimelogUser`, user biến mất khỏi carousel/bảng, không gọi sửa mapping; nạp lại CSV (mock snapshot) → user xuất hiện lại; kéo ngang carousel không gọi xóa; bàn phím ArrowLeft/ArrowRight/Home/End chuyển tab; khoảng ngày sai (trống, from > to, ngày không tồn tại) chặn Export + báo lỗi.
- [X] T051 [P] [US1] ⚠️ Ảnh hưởng test 001 — Viết lại `tests/integration/export-flow.test.tsx` cho export tích hợp trên `/timelog`: nạp CSV + chọn kỳ + Export thành công hiển thị `ExportResultPanel` (fileName theo kỳ/có `(n)`, sheets, employees, recalculatedCells, warnings `UNMAPPED_EMPLOYEE`/`SHORT_NAME_COLLISION`); export gửi đúng `periodStart`/`periodEnd` + `holidays` mới nhất từ Settings (`listHolidays`), không gửi `standardDays`/`exportDate`; lỗi `NO_EMPLOYEES_IN_PERIOD`/`INVALID_REPORT_CONFIG` hiển thị lỗi và giữ nguyên state phiên (files/dateRange/selectedUser); không còn route/page Export riêng (`/export` chuyển `/timelog`).
- [X] T052 [P] [US1] ⚠️ Ảnh hưởng test 001 — Cập nhật/viết lại unit test frontend: `tests/unit/hooks/useTimelogFiles.test.ts` (thêm `removeUser`, lỗi IPC, snapshot mới, không reset state khác), `tests/unit/hooks/useReportConfig.test.ts` (nhận `dateRange` từ session, dựng config không `standardDays`/`exportDate`, holidays từ Settings, preview/export, lỗi giữ state), `tests/unit/components/report.test.tsx` (viết lại test `ExportResultPanel`/toolbar/date range theo 002 thay cho form ExportPage cũ), `tests/unit/components/timelog.test.tsx` (mới: `TimelogToolbar` disable/loading/validation, `DateRangeFields`, `PersonnelCarousel`/`PersonnelTab` active/aria/keyboard/confirm xóa/không xóa khi kéo, `DailySummaryTable` chỉ user đang chọn + empty, `src/hooks/useTimelogSessionState.ts` nếu tách hook), cập nhật `tests/unit/constants/ui.test.ts` cho routes cuối + nhãn Timelog; `tests/unit/services/ipc.test.ts` thêm `removeTimelogUser`.
- [X] T053 [P] [US1] ⚠️ Ảnh hưởng test 001 — Cập nhật unit test `src-tauri/src/services/session_store.rs` và integration `src-tauri/tests/timelog_session_integration.rs` cho `remove_user`: loại rows của user khỏi summaries/tổng hợp, giữ danh sách file + warnings của user khác, cập nhật `valid_row_count` theo rows còn lại, idempotent khi user không tồn tại/đã bị xóa, xóa hết user → summaries rỗng, nạp lại CSV → user xuất hiện lại, không sửa mapping/file CSV; kiểm tra export sau `remove_user` không chứa user đã xóa; bám `data-model.md` `TimelogSessionView.files`, `TimelogSessionView.warnings`, `TimelogSessionView.summaries`.

### Implementation for User Story 1

- [X] T054 [US1] Cập nhật `src-tauri/src/services/session_store.rs`: thêm `remove_user(user: &str) -> TimelogSessionView` lọc `TimelogRow` theo user (chuẩn hóa trim như aggregate) khỏi mọi `ParsedFile`, giữ nguyên metadata file/warnings, cập nhật `valid_row_count` theo rows còn lại, tổng hợp lại summaries; thêm command `remove_timelog_user(user: String) -> TimelogSessionView` trong `src-tauri/src/commands/timelog_commands.rs` và đăng ký `src-tauri/src/lib.rs`; idempotent, không sửa mapping/không xóa file CSV; bám `data-model.md` `TimelogSessionView.files`, `TimelogSessionView.warnings`, `TimelogSessionView.summaries`.
- [X] T055 [US1] Sinh lại `src/models/generated/bindings.ts`; thêm wrapper `removeTimelogUser(user)` vào `src/services/ipc.ts`; cập nhật `src/hooks/useTimelogFiles.ts` thêm `removeUser` gọi IPC, cập nhật state files/warnings/summaries từ snapshot trả về, xử lý lỗi; giữ rehydrate `getTimelogSession` một lần; bám `data-model.md` `TimelogUiSession.removeUser`.
- [X] T056 [US1] Mở rộng `src/context/TimelogSessionContext.tsx` (đặt provider ngoài router trong `src/App.tsx`) thêm state/actions `dateRange`, `selectedUser`, `setDateRange`, `setSelectedUser`, `removeUser`; tự fallback `selectedUser` sang user còn lại đầu tiên hoặc `null` khi user đang chọn biến mất do xóa file/xóa nhân sự; cập nhật `src/models/ui.ts` (`DateRange`, `PersonnelTab`); tuân thủ `data-model.md` `TimelogUiSession.files`, `TimelogUiSession.warnings`, `TimelogUiSession.summaries`, `TimelogUiSession.dateRange`, `TimelogUiSession.selectedUser`, `TimelogUiSession.setDateRange`, `TimelogUiSession.setSelectedUser`, `TimelogUiSession.removeUser`.
- [X] T057 [P] [US1] Tạo `src/constants/timelog.ts` (nhãn toolbar, trường ngày, thông điệp validate khoảng ngày, nhãn carousel/nút xóa nhân sự/confirm, empty/loading/export disabled/error, không chứa tọa độ Excel/tên sheet) và cập nhật `src/constants/ui.ts` cho thông điệp Timelog mới.
- [X] T058 [P] [US1] Implement `src/components/timelog/TimelogToolbar.tsx` (gộp `CsvDropzone` + `DateRangeFields` + nút Export; disable khi loading/exporting/chưa có file/chưa có nhân sự/khoảng ngày không hợp lệ, `aria-describedby` helper) và `src/components/timelog/DateRangeFields.tsx` (2 input `type="date"` cho Từ ngày/Đến ngày, validate bắt buộc/ISO/`start <= end`, lỗi tại field với `aria-invalid`/`aria-describedby`/`role="alert"`), dùng constants từ T057.
- [X] T059 [P] [US1] Implement `src/components/timelog/PersonnelCarousel.tsx` và `PersonnelTab.tsx` compose từ `src/components/ui/carousel.tsx` + `button.tsx`: suy ra danh sách user unique từ `summaries` giữ nguyên `User` gốc, `role="tablist"`/`role="tab"`/`aria-selected`/`aria-controls`, điều hướng ArrowLeft/ArrowRight/Home/End, prev/next có `aria-label`, active `scrollIntoView({ inline: 'nearest' })`; nút xóa riêng `type="button"` với accessible name `Xóa <tên>`, `stopPropagation` để không chọn tab, mở `ConfirmDialog` nêu tên → hủy không đổi / xác nhận gọi `removeUser`; không gắn bất kỳ gesture kéo/vuốt nào với xóa; 30+ user cuộn trong khung không tràn trang.
- [X] T060 [P] [US1] Cập nhật `src/components/timelog/DailySummaryTable.tsx` chỉ render dữ liệu `selectedUser`, luôn dùng `Table` (kể cả empty state bên trong/trên khung bảng), sort ngày tăng dần, giữ cột 4 loại giờ/tổng/comment; cập nhật `src/components/files/ImportedFileList.tsx` (nút xóa accessible + confirm), `FileWarningList.tsx`, `CsvDropzone.tsx` (loading/empty/error, không đổi logic IPC).
- [X] T061 [P] [US1] Cập nhật `src/hooks/useReportConfig.ts`: nhận `dateRange` từ `TimelogSessionContext`, dựng `MonthlyReportConfig` từ `getAppDefaults` + `listHolidays` (chỉ lấy `date` hiện hành tại thời điểm export), validate period/standardDailyHours/outputDir, gọi `previewReportCalendar`/`exportExcelReport`, bỏ hoàn toàn `standardDays`/`exportDate`/`saveHolidays`; loading/error/result giữ state khi lỗi.
- [X] T062 [US1] Viết lại `src/pages/TimelogPage.tsx` tích hợp toolbar + danh sách file CSV + carousel nhân sự + bảng + warnings + `ExportResultPanel` (giữ `src/components/report/ExportResultPanel.tsx` hoặc chuyển sang `components/timelog/`), đầy đủ empty/loading/error/warning; xóa `src/pages/ExportPage.tsx`, `src/components/report/MonthPeriodPicker.tsx`, `ReportOverrideForm.tsx`, `HolidayEditor.tsx` và các import cũ; cập nhật `src/routes/router.tsx` thêm redirect `/export` → `<Navigate to="/timelog" replace />` và bỏ route ExportPage; xác nhận `APP_ROUTES` chỉ còn 2 mục; chạy `npx tsc --noEmit` (phụ thuộc T054–T061).
- [X] T063 [US1] Chạy test xác nhận Phase 5: `cargo test --manifest-path src-tauri/Cargo.toml` (toàn bộ, đặc biệt `timelog_session_integration`, `export_integration`, `export_naming_integration`), `npm test`, `npx tsc --noEmit`, `npm run bindings:check`; sửa lỗi tới khi tất cả pass.

**Checkpoint**: Ứng dụng chỉ còn 2 màn hình `/timelog` và `/settings`; toàn bộ luồng Timelog tích hợp hoạt động, xóa an toàn, state phiên được bảo toàn.

---

## Phase 6: User Story 3 — Redesign giao diện, accessibility, hoàn thiện & regression (Priority group (4), Spec P3) [US3]

**Goal**: Giao diện đẹp, hiện đại, nhất quán trên Tailwind + shadcn/ui; accessibility đầy đủ (keyboard, focus visible, ARIA, tương phản); trạng thái empty/loading/error/warning rõ ràng không chỉ bằng màu; layout bền ở cửa sổ desktop nhỏ/lớn; hoàn tất rà soát Hiến pháp và regression toàn bộ.

**Independent Test**: Đi qua Timelog và Settings với dữ liệu rỗng/loading/lỗi/cảnh báo/đầy đủ; thao tác toàn bộ control chính chỉ bằng bàn phím (Tab/Shift+Tab/Enter/Escape/Arrow/Home/End); kiểm tra focus visible, accessible name, `aria-invalid`/`role=alert`; kiểm tra 30+ user/nhiều file ở cửa sổ nhỏ không tràn ngang; xác nhận mọi xóa có nút + confirm, không swipe-to-delete.

### Tests for User Story 3

- [X] T064 [P] [US3] Viết test accessibility/UI states mới (hoặc bổ sung vào `tests/unit/components/timelog.test.tsx`, `tests/unit/components/settings.test.tsx`): keyboard Tab/Enter/Escape/Arrow trong form inline Settings, ConfirmDialog (Escape hủy, Enter xác nhận), focus visible/accessible name cho icon button, `aria-invalid` + `aria-describedby` + `role=alert` cho lỗi field, trạng thái empty/loading/error/warning có text/icon kèm (không chỉ màu), carousel 30+ user và nhiều file có container cuộn/overflow gọn; tạo `tests/unit/components/a11y.test.tsx` nếu cần.
- [X] T065 [P] [US3] ⚠️ Ảnh hưởng test 001 — Bổ sung/hoàn thiện integration tests UI: `tests/integration/timelog-flow.test.tsx` (trạng thái rỗng/loading/lỗi/cảnh báo, keyboard toàn luồng, kéo ngang carousel 100 lần không gọi `removeTimelogUser`, 30+ user), `tests/integration/routing-flow.test.tsx` (giữ state khi đổi route, legacy redirect), `tests/integration/employees-flow.test.tsx` + `tests/integration/settings-holidays-flow.test.tsx` (keyboard/focus/ARIA, dirty warning khi rời trang, đổi tab không mất dữ liệu), `tests/integration/export-flow.test.tsx` (lỗi export giữ state + hiển thị warnings rõ ràng).
- [X] T066 [P] [US3] ⚠️ Ảnh hưởng test 001 — Bổ sung/hoàn thiện Rust regression tests: `src-tauri/tests/constants_guard_integration.rs` (guard đầy đủ header CSV, `LEGACY_HOLIDAY_NAME`, format tên file, công thức không range cố định ngoài `constants/`; frontend constants không tên sheet/tọa độ qua `tests/unit/constants/ui.test.ts`), `src-tauri/tests/export_integration.rs` (H5 biên: toàn kỳ nghỉ, lễ cuối tuần không trừ, nhiều lễ, đổi cấu hình lễ giữa các lần xuất; template hash gốc/fixture chuẩn không đổi trước–sau), `src-tauri/tests/settings_csv_integration.rs` (biên encoding/quote/multiline/atomic replace/lỗi giữ dữ liệu cũ), `src-tauri/tests/formula_normalizer_integration.rs` (fixture legacy normalize + thêm/bớt dòng), `src-tauri/tests/performance_integration.rs` (10 nhân sự × 3 file < 2s SC-002, export hoàn tất).

### Implementation for User Story 3

- [X] T067 [US3] Redesign nền tảng style/layout: cập nhật `src/styles/app.css` (theme Tailwind v4 tập trung token typography/spacing/màu semantic/radius/focus-visible ring/trạng thái hover-disabled; bỏ CSS tùy biến trùng lặp/inline style ngoài giá trị động thực sự cần), `src/routes/AppLayout.tsx` (header gọn, brand + NavLink 2 mục có icon lucide + text + active state, responsive desktop nhỏ/lớn, giữ error boundary + `<Outlet />`); giữ `components.json`/alias hiện có.
- [X] T068 [US3] Redesign/polish toàn bộ component nghiệp vụ: `src/components/timelog/TimelogToolbar.tsx`, `DateRangeFields.tsx`, `PersonnelCarousel.tsx`, `PersonnelTab.tsx`, `DailySummaryTable.tsx`, `CategoryHoursCell.tsx`, `CommentCell.tsx`; `src/components/files/CsvDropzone.tsx`, `ImportedFileList.tsx`, `FileWarningList.tsx`; `src/components/settings/SettingsSidebar.tsx`, `MappingSettingsPanel.tsx`, `InlineMappingTable.tsx`, `HolidaySettingsPanel.tsx`, `InlineHolidayTable.tsx`, `CsvTransferButtons.tsx`; `src/components/report/ExportResultPanel.tsx`; `src/components/common/ConfirmDialog.tsx`, `ErrorBanner.tsx`, `EmptyState.tsx` — thống nhất Card/spacing/typography/icon+text, thêm đầy đủ trạng thái empty/loading skeleton/error/warning (role=`status`/`alert`, không chỉ màu), xử lý overflow ngang/scroll gọn cho 30+ user/nhiều file/nhiều dòng comment ở cửa sổ desktop nhỏ.
- [X] T069 [US3] Rà soát accessibility & trạng thái toàn ứng dụng: mọi control có label/accessible name, focus visible theo token, tab order hợp lý, icon-only có `aria-label`; field lỗi có `aria-invalid` + `aria-describedby` + `role="alert"`; dialog xác nhận hỗ trợ Escape/Enter/focus trap (Radix), nút xóa tường minh + xác nhận trên mọi danh sách, không swipe/kéo để xóa; bổ sung/sửa test còn thiếu trong `tests/unit/components/*` và integration nếu phát hiện; xác nhận không hardcode màu ngoài token.
- [X] T070 [US3] Rà soát tuân thủ Hiến pháp & dọn code: kiểm tra không hardcode nhãn/tên sheet/tọa độ/header CSV/tên file ngoài `constants/` (Rust + frontend), frontend không truy cập filesystem ngoài dialog lấy path + `ipc.ts`, chỉ 2 route chính `/timelog`,`/settings` + legacy redirect `/employees`,`/export`; xóa code/test/component chết cũ (`components/employees`, `components/report/*` không dùng, test cũ đã thay), cập nhật `docs/verification.md`/`README.md` nếu cần (không sửa `specs/001-timelog-excel-report/`), đối chiếu kịch bản quickstart A–D.
- [X] T071 [US3] Chạy test regression toàn bộ (cổng chất lượng cuối): `cargo test --manifest-path src-tauri/Cargo.toml`, `npm test`, `npx tsc --noEmit`, `npm run bindings:check`, `npm run build` (nếu môi trường cho phép); xác nhận 100% pass, không có test bị skip không lý do; đối chiếu `specs/002-ui-settings-excel-upgrade/quickstart.md` mục 5 và sửa mọi lỗi phát hiện.

**Checkpoint**: Giao diện hoàn thiện, accessible, toàn bộ test unit + integration + build pass.

---

## Ma trận ảnh hưởng test 001

| Nhóm test 001 | Task ảnh hưởng | Hành động |
|---|---|---|
| Constants/formulas/export unit (`constants/export.rs`, `constants/excel_layout/formulas.rs`, `models/report.rs`, `services/calendar.rs`) | T007, T016, T017 | Cập nhật kỳ vọng tên file theo kỳ, bỏ `standard_days`/`export_date`, công thức SUM động, giữ `(1)`/`(2)`/nhiều dấu chấm |
| Excel integration (`export_integration`, `export_naming_integration`, `calendar_holiday_integration`, `recalculator_integration`, `app_flow_integration`, `performance_integration`, `constants_guard_integration`) | T019, T033, T066 | Cập nhật constructor config, tên file `(start)-(end)`, H5=`working_days`, formula normalizer/row insert, guard constants; giữ ngưỡng hiệu năng |
| Holiday/employee store (`services/holiday_store.rs`, `services/employee_store.rs`, `employee_store_integration`) | T030, T033 | Cập nhật holiday v2/legacy v1, CRUD/atomic; giữ test validate/save cũ, thêm test CSV |
| Frontend hooks/services (`useReportConfig.test.ts`, `useEmployeeMappings.test.ts`, `useTimelogFiles.test.ts`, `ipc.test.ts`, `errorMapper.test.ts`, `constants/ui.test.ts`) | T008, T020, T034, T043, T052 | Cập nhật contract config/holiday v2, wrapper mới, mã lỗi mới, routes cuối; giữ coverage validate/save/persist |
| Frontend components (`employees.test.tsx`, `report.test.tsx`) | T020, T036, T043, T052 | Viết lại theo component Settings inline + Timelog toolbar/carousel/table/ExportResult; bỏ test dialog/page Export/Nhân sự cũ |
| Frontend integration routing/timelog/employees/export (`routing-flow`, `timelog-flow`, `employees-flow`, `export-flow`) | T020, T035, T036, T043, T049, T050, T051, T065 | Viết lại theo 2 route `/timelog`,`/settings` + redirect; thêm carousel/xóa user/dateRange/giữ state/CSV Settings; bổ sung a11y/regression |
| Rust session test (`services/session_store.rs`, `timelog_session_integration`) | T053 | Giữ test cũ, bổ sung `remove_user`, idempotent, re-import |

**Lưu ý**: Không xóa test hợp lệ của 001 nếu không có test thay thế tương đương; không sửa file trong `specs/001-timelog-excel-report/`.

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: Không phụ thuộc — bắt đầu ngay.
- **Phase 2 (Foundational)**: Phụ thuộc Phase 1 hoàn tất — **blocks toàn bộ user story**.
- **Phase 3 (US4 — Excel/naming/H5)**: Phụ thuộc Phase 1 + Phase 2; triển khai trước theo ưu tiên người dùng `(1)`.
- **Phase 4 (US2 — Settings/CSV)**: Phụ thuộc Phase 1 + Phase 2; triển khai sau Phase 3 theo ưu tiên `(2)`; có thể dùng lại constants/models/error của Phase 2; không phụ thuộc code Excel của Phase 3.
- **Phase 5 (US1 — Timelog tích hợp)**: Phụ thuộc Phase 1–4 (đặc biệt exporter US4, holidays/mappings Settings US2, constants/model nền tảng); triển khai theo ưu tiên `(3)`.
- **Phase 6 (US3 — Redesign/Polish)**: Phụ thuộc toàn bộ Phase 1–5 hoàn tất; triển khai theo ưu tiên `(4)`.

### User Story Dependencies

- **US4 (Excel, Phase 3)**: Độc lập sau nền tảng; không phụ thuộc UI Settings/Timelog (frontend chỉ cập nhật tối thiểu để giữ tsc/test 001 pass).
- **US2 (Settings, Phase 4)**: Độc lập sau nền tảng; không phụ thuộc code Excel; cung cấp `listHolidays`/`HolidayConfig` v2 cho US1 lấy holidays khi export.
- **US1 (Timelog, Phase 5)**: Phụ thuộc US4 (exporter naming/H5/formulas cũ→mới) và US2 (holidays/mappings Settings, `listHolidays`, route Settings); phụ thuộc Phase 1 carousel primitive.
- **US3 (Redesign, Phase 6)**: Phụ thuộc US1 + US2 + US4 (cần đủ 2 màn hình/chức năng để redesign và regression).

### Within Each Phase

- Viết test trước implementation tương ứng của phase; chạy test thấy fail (hoặc test cập nhật 001 fail do contract mới) trước khi sửa code.
- Models/constants → services → commands/IPC → bindings → hooks → components/pages.
- Cuối mỗi phase là task chạy test xác nhận pass (T006, T015, T029, T048, T063, T071).
- Task đánh dấu `⚠️ Ảnh hưởng test 001` phải cập nhật test cũ trong cùng phase để cổng chất lượng phase đó xanh.

### Parallel Opportunities

- **Phase 1**: T003, T004 song song; T002 sau T001; T005 sau T002–T004.
- **Phase 2**: T007–T013 phần lớn song song theo file khác nhau; T014 sau T009–T013; T015 cuối phase.
- **Phase 3**: T016–T020 (tests) song song; T024 và T026 song song với T023/T025 sau T021–T022; T028 sau T027; T029 cuối phase.
- **Phase 4**: T030–T036 (tests) song song; T038 và T039 song song sau T037; T040 sau T037/T039; T041/T042 sau T038–T040 (chú ý cùng sửa `lib.rs` nên tuần tự); T043 sau T041/T042; T044 → T045 → T046 → T047; T048 cuối phase.
- **Phase 5**: T049–T053 (tests) song song; T057 song song với T054; T058–T061 song song sau T056/T057 (khác file); T062 sau T058–T061; T063 cuối phase.
- **Phase 6**: T064–T066 (tests) song song; T067 → T068 → T069 → T070; T071 cuối phase.

---

## Parallel Example: User Story 4 (Excel)

```bash
# Viết test song song trước khi sửa code:
Task: "Cập nhật unit test constants/export + formulas"                # T016
Task: "Cập nhật unit test models/report + services/calendar"          # T017
Task: "Viết unit test formula_normalizer + summary_writer"            # T018
Task: "Cập nhật integration tests export/naming/calendar/recalc/..."  # T019
Task: "Cập nhật frontend tests useReportConfig/report/export-flow"   # T020

# Sau khi models/calendar xong, một số phần song song:
Task: "Tạo excel/formula_normalizer.rs"                               # T024
Task: "Rà soát recalculator/xml_bridge"                               # T026
```

## Parallel Example: User Story 2 (Settings)

```bash
# Tests song song:
Task: "Unit test holiday_store + employee_store"                      # T030
Task: "Unit test settings_csv"                                        # T031
Task: "Integration test settings_csv + legacy_config"                 # T032
Task: "Cập nhật integration Rust calendar/app_flow/employee/guard"    # T033
Task: "Unit test frontend hooks/settings components/ipc"              # T034
Task: "Viết lại employees-flow + tạo settings-holidays-flow"          # T035
Task: "Cập nhật routing-flow + employees component test"              # T036

# Implementation song song sau model HolidayConfig:
Task: "Viết lại services/holiday_store.rs"                            # T038
Task: "Cập nhật services/employee_store.rs (shared validator)"        # T039
```

## Parallel Example: User Story 1 (Timelog)

```bash
# Tests song song:
Task: "Viết lại routing-flow.test.tsx"                                # T049
Task: "Viết lại timelog-flow.test.tsx"                                # T050
Task: "Viết lại export-flow.test.tsx"                                 # T051
Task: "Cập nhật unit test hooks/components frontend"                  # T052
Task: "Unit + integration test session_store remove_user"             # T053

# Components/hooks song song sau context/constants:
Task: "TimelogToolbar + DateRangeFields"                              # T058
Task: "PersonnelCarousel + PersonnelTab"                              # T059
Task: "DailySummaryTable + file components"                           # T060
Task: "useReportConfig tích hợp dateRange + listHolidays"             # T061
```

## Parallel Example: User Story 3 (Redesign/Polish)

```bash
# Tests song song:
Task: "Test accessibility/UI states"                                  # T064
Task: "Bổ sung integration tests UI/regression"                       # T065
Task: "Bổ sung Rust regression tests + guard"                         # T066

# Sau style/layout, polish component rồi audit:
Task: "styles/app.css + AppLayout"                                    # T067
Task: "Redesign component Timelog/Settings/files/common"              # T068
Task: "Rà soát accessibility & trạng thái"                            # T069
Task: "Rà soát Hiến pháp & dọn code/docs"                             # T070
```

---

## Implementation Strategy

### MVP First (theo đúng thứ tự ưu tiên người dùng)

1. Hoàn tất Phase 1 + Phase 2: nền tảng (dependency carousel, fixtures, constants/models/error codes/bindings) — chạy T015 pass.
2. Hoàn tất Phase 3 (US4): xuất Excel đúng quy tắc mới (tên theo kỳ, H5, công thức động, template bất biến) — chạy T029 pass; đây là mốc hoàn tất nhóm ưu tiên `(1)`.
3. Hoàn tất Phase 4 (US2): Settings 2 tab inline + CSV import/export atomic + legacy compatibility — chạy T048 pass; mốc nhóm `(2)`.
4. Hoàn tất Phase 5 (US1): Timelog tích hợp export + carousel + xóa an toàn + session state + chỉ còn 2 route — chạy T063 pass; mốc MVP chính nhóm `(3)`.
5. Hoàn tất Phase 6 (US3): redesign UI, accessibility, trạng thái, rà soát Hiến pháp & regression toàn bộ — chạy T071 pass; bàn giao nhóm `(4)`.

### Incremental Delivery

- Mỗi phase là một increment độc lập có test riêng; không chuyển phase khi cổng chất lượng phase hiện tại chưa xanh (`cargo test` + `npm test` + `npx tsc --noEmit` + `npm run bindings:check`).
- Trong các phase trung gian, giữ tạm route `/export` cũ (không đưa vào `APP_ROUTES`/header sau Phase 4) đến Phase 5 để không làm vỡ test export 001 trước khi Timelog tích hợp hoàn tất; Phase 5 chuyển hẳn `/export` → `/timelog` và xóa `ExportPage`.
- Không sửa `specs/001-timelog-excel-report/`; mọi thay đổi test 001 được thực hiện trong `tests/` và `src-tauri/src/**` / `src-tauri/tests/**`.

---

## Notes

- Task đánh dấu `[P]` = khác file, không phụ thuộc task chưa xong tại thời điểm chạy.
- Task `⚠️ Ảnh hưởng test 001` phải được cập nhật cùng phase để giữ cổng chất lượng xanh; đối chiếu bảng **Ma trận ảnh hưởng test 001**.
- `data-model.md` là nguồn chân lý cho `Entity.field`; các task implementation đã trích dẫn field có ràng buộc (`EmployeeMapping.*`, `Holiday.*`, `HolidayConfig.*`, `MonthlyReportConfig.*`, `ReportCalendar.*`, `TimelogSessionView.*`, `TimelogUiSession.*`, `CsvExportResult.*`, `CsvRowError.*`, `AppErrorCode.*`).
- Constants tập trung tại `src-tauri/src/constants/` và `src/constants/`; không hardcode tên sheet/tọa độ Excel/header CSV/tên file/thông điệp nghiệp vụ ngoài constants.
- Mọi test IO dùng `tempfile::tempdir()`; test frontend mock `@/services/ipc` và dialog `@tauri-apps/plugin-dialog`.
- Commit theo từng task hoặc nhóm logic; không skip test không lý do.
