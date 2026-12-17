---
description: "Task list for Tổng hợp Timelog CSV & Xuất Báo cáo Excel theo Template"
---

# Tasks: Tổng hợp Timelog CSV & Xuất Báo cáo Excel theo Template

**Input**: Design documents from `/specs/001-timelog-excel-report/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/

**Tests**: Bắt buộc theo yêu cầu người dùng và Hiến pháp IV — mỗi phase đều có task viết test và task chạy test xác nhận pass.

**Organization**: Tasks chia theo 5 phase yêu cầu; các phase triển khai gắn với user story tương ứng (`US1` = Phase 2, `US2` = Phase 3, `US3` = Phase 4).

**Bổ sung React Router**: Phase 1 đã hoàn tất (giữ nguyên các task `[x]`). Các task cài đặt React Router, tạo layout, định tuyến trang và giữ state phiên CSV khi chuyển trang là T098–T101 đặt trong Phase 2 (phase UI đầu tiên); T046/T058/T067/T084/T087 được điều chỉnh để gắn trang với layout/router và provider dùng chung.

**Bổ sung Tailwind CSS + shadcn/ui**: Phase 1 đã hoàn tất và giữ nguyên các task `[x]` (kể cả T004, T024, T025). Các task cài đặt Tailwind CSS v4, khởi tạo shadcn/ui, thêm primitive vào `src/components/ui/` và refactor component dùng chung là T102–T106 đặt trong Phase 2; các task UI T044/T045/T046/T057/T058/T083/T084/T087 được điều chỉnh để ưu tiên dùng component shadcn/ui có sẵn trước khi tự viết. T099/T087 được cập nhật đường dẫn router/layout theo `src/routes/`.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Có thể chạy song song (khác file, không phụ thuộc task chưa xong)
- **[Story]**: User story tương ứng (`[US1]`, `[US2]`, `[US3]`) — chỉ dùng ở phase user story
- Mô tả luôn kèm đường dẫn file chính xác
- Ràng buộc field được trích dẫn trực tiếp tới `data-model.md` (`Entity.field`)

## Path Conventions

- **Frontend React/TS**: `src/` tại repository root; test tại `tests/`
- **Backend Rust Tauri**: `src-tauri/src/`; integration test và fixture tại `src-tauri/tests/`

---

## Phase 1: Setup (Dự án Tauri + ReactJS, cấu trúc thư mục, models, constants)

**Purpose**: Khởi tạo dự án, cấu trúc thư mục, toàn bộ domain models, constants tập trung (tọa độ Excel, loại công việc, tên sheet) và binding IPC.

- [x] T001 Khởi tạo khung dự án Tauri v2 + React/TypeScript (Vite) theo cấu trúc plan: `package.json`, `vite.config.ts`, `tsconfig.json`, `index.html`, `src/main.tsx`, `src/App.tsx`, `src-tauri/Cargo.toml`, `src-tauri/build.rs`, `src-tauri/tauri.conf.json`, `.gitignore`
- [x] T002 Cấu hình dependencies và scripts frontend trong `package.json` (`react`, `react-dom`, `@tauri-apps/api`, `@tauri-apps/plugin-dialog`; dev deps `vite`, `typescript`, `vitest`, `@testing-library/react`, `@testing-library/jest-dom`, `jsdom`; scripts `dev`, `build`, `test`, `tauri`)
- [x] T003 [P] Cấu hình dependencies Rust trong `src-tauri/Cargo.toml` (`tauri` v2, `serde`, `serde_json`, `specta`, `tauri-specta`, `csv`, `encoding_rs`, `chrono`, `uuid`, `thiserror`, `umya-spreadsheet`, `zip`, `quick-xml`, `tempfile`; dev-dependencies cho test)
- [x] T004 [P] Tạo cây thư mục frontend và file placeholder theo plan: `src/components/{common,files,timelog,employees,report}/`, `src/pages/`, `src/hooks/`, `src/models/ui.ts`, `src/models/generated/`, `src/constants/{routes.ts,ui.ts}`, `src/services/{ipc.ts,errorMapper.ts}`, `src/styles/app.css`
- [x] T005 [P] Tạo skeleton module backend: `src-tauri/src/main.rs`, `src-tauri/src/lib.rs` (Tauri builder, `AppState` placeholder, plugin dialog, xuất bindings specta), các file `mod.rs` cho `models`, `constants`, `services`, `excel`, `commands`, và `src-tauri/src/error.rs` rỗng
- [x] T006 [P] Cấu hình Vitest (`vitest.config.ts` hoặc trong `vite.config.ts`) môi trường jsdom, `tests/setup.ts`, alias và `tsconfig.json` types cho test
- [x] T007 [P] Cấu hình capabilities/permissions tối thiểu (dialog, window) trong `src-tauri/capabilities/default.json` và khai báo resource template trong `src-tauri/tauri.conf.json`
- [x] T008 Tạo `src-tauri/src/constants/sheets.rs`: `SHEET_SUMMARY`, `SHEET_DASHBOARD`, `SHEET_TIMESHEET_PREFIX`, `SHEET_TIMESHEET_TEMPLATE`, `REQUIRED_TEMPLATE_SHEETS` đúng contract `contracts/excel-template-contract.md` mục 1
- [x] T009 [P] Tạo `src-tauri/src/constants/categories.rs`: 4 nhãn tiếng Nhật, ánh xạ `IssueCategory ↔ label`, bảng tra cứu phân loại dùng chung cho parser/exporter
- [x] T010 [P] Tạo `src-tauri/src/constants/status.rs`: chuỗi trạng thái đánh giá, từ khóa COUNTIF, `CAUTION_THRESHOLD`, nhãn đếm cảnh báo theo contract mục 2.3/5
- [x] T011 [P] Tạo `src-tauri/src/constants/csv_schema.rs`: `CSV_COL_DATE`, `CSV_COL_USER`, `CSV_COL_ISSUE`, `CSV_COL_COMMENT`, `CSV_COL_HOURS`
- [x] T012 [P] Tạo `src-tauri/src/constants/calendar.rs`: `JP_WEEKDAYS`, `WEEK_LABEL_FORMAT`, `PERIOD_FORMAT`, `TEAM_SIZE_FORMAT`, `DEFAULT_STANDARD_DAILY_HOURS` và format ngày/giờ dùng chung
- [x] T013 [P] Tạo `src-tauri/src/constants/export.rs`: `TEMPLATE_FILE_NAME`, `OUTPUT_BASE_STEM`, `OUTPUT_EXTENSION`, `OUTPUT_DATE_FORMAT`, `OUTPUT_SUFFIX_TEMPLATE`, `DEFAULT_TEMPLATE_RESOURCE`
- [x] T014 [P] Tạo `src-tauri/src/constants/excel_layout/summary.rs`: toàn bộ hằng ô/hàng/cột/merge/header sheet `実績稼働時間` đối chiếu 1-1 với contract mục 2.1–2.2
- [x] T015 [P] Tạo `src-tauri/src/constants/excel_layout/timesheet.rs`: toàn bộ hằng ô/hàng/cột/merge/màu xám/cột tô lễ sheet `TimeSheet_` đối chiếu 1-1 với contract mục 3.1–3.2
- [x] T016 [P] Tạo `src-tauri/src/constants/excel_layout/dashboard.rs`: toàn bộ hằng ô/hàng/cột/merge/chart anchor/series/category sheet `集計_Dashboard` đối chiếu 1-1 với contract mục 4.1
- [x] T017 Tạo `src-tauri/src/constants/excel_layout/formulas.rs`: formula builders cho Summary D–M & dòng tổng, TimeSheet H/I/tổng SUM, Dashboard A6:I6 & hàng nhân sự, `sheet_ref` an toàn, chỉ tham chiếu hằng ở T014–T016 (phụ thuộc T014–T016)
- [x] T018 Tạo `src-tauri/src/error.rs`: `AppError { code, message, details }`, enum `AppErrorCode`, enum `WarningCode` theo `data-model.md` `AppError.code`/`AppError.message`/`AppError.details`, `AppErrorCode`, `WarningCode`
- [x] T019 [P] Tạo `src-tauri/src/models/timelog.rs`: enum `IssueCategory` (serde `SCREAMING_SNAKE_CASE`), `TimelogRow`, `DailyUserSummary`, `CategoryTotals` theo `data-model.md` `IssueCategory`, `TimelogRow.source_file_id`/`TimelogRow.source_file_name`/`TimelogRow.source_line`/`TimelogRow.date`/`TimelogRow.user`/`TimelogRow.issue_raw`/`TimelogRow.category`/`TimelogRow.comment`/`TimelogRow.hours`, `DailyUserSummary.user`/`DailyUserSummary.date`/`DailyUserSummary.main_work_hours`/`DailyUserSummary.support_hours`/`DailyUserSummary.waiting_hours`/`DailyUserSummary.overtime_hours`/`DailyUserSummary.total_hours`/`DailyUserSummary.comments`, `CategoryTotals.main_work`/`CategoryTotals.support`/`CategoryTotals.waiting`/`CategoryTotals.overtime`/`CategoryTotals.total`
- [x] T020 [P] Tạo `src-tauri/src/models/employee.rs`: `EmployeeMapping` theo `data-model.md` `EmployeeMapping.short_name`, `EmployeeMapping.full_name`, `EmployeeMapping.role`
- [x] T021 [P] Tạo `src-tauri/src/models/file.rs`: `FileEntry`, `FileStatus`, `RowWarning`, `ParsedFile` theo `data-model.md` `FileEntry.id`/`FileEntry.file_name`/`FileEntry.path`/`FileEntry.loaded_order`/`FileEntry.row_count`/`FileEntry.valid_row_count`/`FileEntry.warning_count`/`FileEntry.status`, `RowWarning.file_id`/`RowWarning.file_name`/`RowWarning.line`/`RowWarning.field`/`RowWarning.code`/`RowWarning.message`, `ParsedFile.entry`/`ParsedFile.rows`/`ParsedFile.warnings`
- [x] T022 [P] Tạo `src-tauri/src/models/report.rs`: `MonthlyReportConfig`, `HolidayConfig`, `ReportCalendar`, `ReportWeek`, `ReportDay`, `ReportDayType`, `EmployeePeriodSummary`, `TimeSheetDayData` theo `data-model.md` `MonthlyReportConfig.year`/`MonthlyReportConfig.month`/`MonthlyReportConfig.period_start`/`MonthlyReportConfig.period_end`/`MonthlyReportConfig.standard_days`/`MonthlyReportConfig.standard_daily_hours`/`MonthlyReportConfig.holidays`/`MonthlyReportConfig.output_dir`/`MonthlyReportConfig.template_path`/`MonthlyReportConfig.export_date`, `HolidayConfig.holidays`, `ReportCalendar.period_start`/`ReportCalendar.period_end`/`ReportCalendar.weeks`/`ReportCalendar.working_days`/`ReportCalendar.holiday_days`, `ReportWeek.index`/`ReportWeek.start`/`ReportWeek.end`/`ReportWeek.days`, `ReportDay.date`/`ReportDay.day_type`/`ReportDay.weekday_label`/`ReportDay.week_label`/`ReportDay.is_holiday`, `EmployeePeriodSummary.mapping`/`EmployeePeriodSummary.is_unmapped`/`EmployeePeriodSummary.sheet_name`/`EmployeePeriodSummary.days`/`EmployeePeriodSummary.leave_hours`/`EmployeePeriodSummary.totals`/`EmployeePeriodSummary.total_row`
- [x] T023 [P] Tạo `src-tauri/src/models/export.rs`: `ExportResult` theo `data-model.md` `ExportResult.output_path`/`ExportResult.file_name`/`ExportResult.sheet_names`/`ExportResult.employees_exported`/`ExportResult.recalculated_cells`/`ExportResult.warnings`
- [x] T024 [P] Tạo hằng/model thuần UI frontend: `src/models/ui.ts`, `src/constants/routes.ts`, `src/constants/ui.ts` (map đầy đủ `AppErrorCode` → thông điệp tiếng Việt, nhãn trạng thái; không chứa tọa độ Excel/tên sheet nghiệp vụ), `src/styles/app.css` nền tảng
- [x] T025 Tạo bộ component dùng chung `src/components/common/{Button,DataTable,ErrorBanner,EmptyState,ConfirmDialog}.tsx` và khung `src/App.tsx` với 3 tab Timelog / Nhân sự / Xuất báo cáo (placeholder pages)
- [x] T026 Cấu hình xuất binding TypeScript bằng `tauri-specta` vào `src/models/generated/bindings.ts` và bổ sung script kiểm tra sinh binding trong `package.json`
- [X] T027 [P] Viết unit test Rust trong các module `src-tauri/src/constants/**` và `src-tauri/src/models/**`: kiểm tra hằng sheet/category/status/calendar/export, chuỗi formula builders (kể cả hàng động, tham chiếu chéo, quote tên sheet), serde round-trip `IssueCategory`, `TimelogRow`, `EmployeeMapping`, `MonthlyReportConfig` theo `data-model.md` `IssueCategory`, `EmployeeMapping.short_name`/`EmployeeMapping.full_name`/`EmployeeMapping.role`, `MonthlyReportConfig.period_start`/`MonthlyReportConfig.period_end`
- [X] T028 [P] Viết test frontend `tests/unit/constants/ui.test.ts`: mọi `AppErrorCode`/`WarningCode` có thông điệp, route hợp lệ, không xuất hiện chuỗi tọa độ Excel hoặc tên sheet nghiệp vụ trong constants frontend
- [X] T029 Chạy test xác nhận Phase 1 pass: `cargo test --manifest-path src-tauri/Cargo.toml`, `npm test`, `npx tsc --noEmit`; sửa lỗi cho tới khi tất cả pass

**Checkpoint**: Nền tảng dự án, models, constants và binding IPC sẵn sàng — bắt đầu Phase 2.

---

## Phase 2: User Story 1 — Đọc & tổng hợp nhiều file timelog.csv (Priority: P1) 🎯 MVP

**Goal**: Người dùng nạp/xóa nhiều file CSV, backend parse + phân loại theo tên tiếng Nhật + tổng hợp theo `(User, Date)` với cộng dồn giờ và nối comment; UI cập nhật ngay.

**Independent Test**: Nạp 2–3 file CSV mẫu (có dòng trùng lặp, BOM, tiếng Nhật, comment quoted nhiều dòng, dòng lỗi), kiểm tra danh sách file, số giờ 4 loại, comment nối đúng thứ tự; xóa một file → tổng hợp tính lại; xóa hết → rỗng.

### Tests for User Story 1

- [x] T030 [P] [US1] Viết unit test cho CSV parser trong `src-tauri/src/services/csv_parser.rs`: UTF-8/BOM/tiếng Nhật, quoted comma/newline/escaped quote, CRLF/LF, header theo tên không phụ thuộc thứ tự, thiếu cột → file `FAILED`, phân loại sau mã `#xxxx` (kể cả `#9999`) đúng 4 nhãn, thiếu mã task/loại lạ cảnh báo, các định dạng ngày, `Hours` lỗi/âm/NaN/0, không khử trùng; kiểm tra cảnh báo theo `data-model.md` `RowWarning.file_id`/`RowWarning.file_name`/`RowWarning.line`/`RowWarning.field`/`RowWarning.code`/`RowWarning.message`, `TimelogRow.source_file_id`/`TimelogRow.source_file_name`/`TimelogRow.source_line`/`TimelogRow.date`/`TimelogRow.user`/`TimelogRow.issue_raw`/`TimelogRow.category`/`TimelogRow.comment`/`TimelogRow.hours`
- [x] T031 [P] [US1] Viết unit test cho aggregator trong `src-tauri/src/services/aggregator.rs`: gom theo `(user, date)`, cộng 4 loại, `total_hours` bằng tổng 4 loại, comment nối theo `loaded_order`/thứ tự dòng, bỏ comment rỗng, giữ newline nội tại, dòng giống hệt vẫn cộng dồn, sort ổn định user/date, phiên rỗng; bám `data-model.md` `DailyUserSummary.user`/`DailyUserSummary.date`/`DailyUserSummary.main_work_hours`/`DailyUserSummary.support_hours`/`DailyUserSummary.waiting_hours`/`DailyUserSummary.overtime_hours`/`DailyUserSummary.total_hours`/`DailyUserSummary.comments`
- [x] T032 [P] [US1] Viết unit test cho session store trong `src-tauri/src/services/session_store.rs`: thêm file theo thứ tự, `loaded_order`, đếm dòng/cảnh báo/status, file `FAILED` vẫn có entry, xóa file rồi tổng hợp lại từ đầu, xóa file không tồn tại → `FILE_NOT_FOUND`, xóa hết → rỗng, snapshot `files`/`warnings`/`summaries`; bám `data-model.md` `FileEntry.id`/`FileEntry.file_name`/`FileEntry.path`/`FileEntry.loaded_order`/`FileEntry.row_count`/`FileEntry.valid_row_count`/`FileEntry.warning_count`/`FileEntry.status`, `ParsedFile.entry`/`ParsedFile.rows`/`ParsedFile.warnings`
- [x] T033 [P] [US1] Tạo fixture CSV trong `src-tauri/tests/fixtures/` (`timelog_multi_users.csv`, `timelog_quoted_multiline.csv`, `timelog_bom_japanese.csv`, `timelog_invalid_rows.csv`) và viết integration test `src-tauri/tests/csv_parser_integration.rs` với giá trị kỳ vọng tính tay độc lập cho tổng hợp/phân loại/comment
- [x] T034 [P] [US1] Viết unit test frontend `tests/unit/services/ipc.test.ts`, `tests/unit/services/errorMapper.test.ts`, `tests/unit/hooks/useTimelogFiles.test.ts` (mock `invoke` qua `ipc.ts`: rỗng ban đầu, import thêm file + summaries + warnings, xóa cập nhật, clear, map lỗi IPC, hiển thị `RowWarning.code`/`RowWarning.message`)
- [x] T035 [P] [US1] Viết integration test frontend `tests/integration/timelog-flow.test.tsx`: render `TimelogPage`, chọn/kéo-thả nhiều file, bảng tổng hợp cập nhật, xóa file tính lại, xóa hết rỗng, hiển thị cảnh báo file/dòng
- [x] T036 [P] [US1] Viết integration test Rust `src-tauri/tests/timelog_session_integration.rs` kiểm tra chuỗi command-level (không cần cửa sổ Tauri): import nhiều file → snapshot → remove → recompute → clear, xử lý file lỗi không phá dữ liệu hợp lệ

### Implementation for User Story 1

- [x] T037 [US1] Implement `src-tauri/src/services/csv_parser.rs`: đọc UTF-8/BOM bằng `encoding_rs` + `csv`, so khớp header theo hằng `constants/csv_schema.rs`, parse ngày theo `chrono`, bỏ mã task và so khớp nhãn qua `constants/categories.rs`, validate `Hours`, sinh `RowWarning` đúng `WarningCode`, không dedup; tuân thủ ràng buộc tại `data-model.md` `TimelogRow.source_file_id`/`TimelogRow.source_file_name`/`TimelogRow.source_line`/`TimelogRow.date`/`TimelogRow.user`/`TimelogRow.issue_raw`/`TimelogRow.category`/`TimelogRow.comment`/`TimelogRow.hours`
- [x] T038 [US1] Implement `src-tauri/src/services/aggregator.rs`: gom toàn bộ `TimelogRow` theo `(user, date)` với thứ tự file/dòng, tính tổng 4 loại + `total_hours`, nối comment, sắp xếp ổn định; tuân thủ `data-model.md` `DailyUserSummary.user`/`DailyUserSummary.date`/`DailyUserSummary.main_work_hours`/`DailyUserSummary.support_hours`/`DailyUserSummary.waiting_hours`/`DailyUserSummary.overtime_hours`/`DailyUserSummary.total_hours`/`DailyUserSummary.comments`
- [x] T039 [US1] Implement `src-tauri/src/services/session_store.rs`: quản lý `ParsedFile` theo `loaded_order`, UUID id, add/remove/clear/get, tổng hợp lại toàn bộ sau mỗi thay đổi, dựng `TimelogSessionView`; tuân thủ `data-model.md` `FileEntry.id`/`FileEntry.file_name`/`FileEntry.path`/`FileEntry.loaded_order`/`FileEntry.row_count`/`FileEntry.valid_row_count`/`FileEntry.warning_count`/`FileEntry.status`, `ParsedFile.entry`/`ParsedFile.rows`/`ParsedFile.warnings`
- [x] T040 [US1] Implement `src-tauri/src/commands/timelog_commands.rs` (`import_timelog_files`, `remove_timelog_file`, `clear_timelog_files`, `get_timelog_session`) và nối `AppState` (`Mutex<SessionStore>`) + đăng ký command trong `src-tauri/src/lib.rs` theo `contracts/tauri-commands.md` mục 2.2–2.5
- [x] T041 [US1] Sinh lại `src/models/generated/bindings.ts` từ Rust (tauri-specta) cho các model và command Timelog; xác nhận binding khớp contract mục 3
- [x] T042 [P] [US1] Implement `src/services/ipc.ts` (điểm duy nhất gọi `invoke()` cho command Timelog) và `src/services/errorMapper.ts` (map `AppError` sang thông điệp từ `src/constants/ui.ts`)
- [x] T043 [P] [US1] Implement `src/hooks/useTauriCommand.ts` (loading/error wrapper) và `src/hooks/useTimelogFiles.ts` (state files/warnings/summaries, importPaths, removeFile, clearFiles, xử lý lỗi IPC)
- [x] T044 [P] [US1] Implement `src/components/files/CsvDropzone.tsx` (chọn nhiều file qua Tauri dialog + nhận đường dẫn drag-drop của cửa sổ), `ImportedFileList.tsx` (tên file, số dòng/cảnh báo, trạng thái, nút xóa), `FileWarningList.tsx` (cảnh báo theo file/dòng/cột); ưu tiên dùng shadcn/ui có sẵn trong `src/components/ui/` (`Button`, `Badge`, `Alert`, `Table`, `ScrollArea`...) trước khi tự viết
- [x] T045 [P] [US1] Implement `src/components/timelog/DailySummaryTable.tsx` (bảng tổng hợp theo nhân sự/ngày, 4 loại giờ, tổng giờ, comment), `CategoryHoursCell.tsx`, `CommentCell.tsx` (hiển thị comment theo dòng); dùng shadcn/ui `Table`, `ScrollArea`, `Badge`... trong `src/components/ui/` thay vì tự dựng table/badge, chỉ tự viết phần cell đặc thù nghiệp vụ
- [x] T046 [US1] Implement `src/pages/TimelogPage.tsx`: kết nối dropzone/dialog, danh sách file, xóa từng file/xóa tất cả có xác nhận, cảnh báo, bảng tổng hợp, trạng thái rỗng/loading/lỗi; đọc/ghi state phiên qua `useTimelogSession()` (context dùng chung) thay vì state cục bộ để không mất danh sách CSV khi chuyển trang; ưu tiên shadcn/ui `Card`, `Button`, `AlertDialog`/`Dialog`, `Alert`, `Skeleton` (hoặc `Spinner` tự viết nếu shadcn chưa có) từ `src/components/ui/`
- [x] T098 [US1] Cài đặt `react-router-dom` (v7, tương thích React 19) làm dependency trong `package.json`/`package-lock.json` (không phải devDependency) và xác nhận hoạt động với Vite, TypeScript và Tauri WebView
- [x] T099 [US1] Tạo layout & định tuyến React Router hash cho Tauri: mở rộng `src/constants/routes.ts` với `path`/metadata cho `/timelog` (mặc định), `/employees`, `/export` và helper lấy path; tạo `src/routes/AppLayout.tsx` (header, nav `NavLink` có trạng thái active dùng shadcn/ui `Button`/`Badge` nếu phù hợp, `<Outlet />`, error boundary) và `src/routes/router.tsx` dùng `createHashRouter` (root route `AppLayout`, index redirect về `/timelog`, wildcard fallback); cập nhật `src/App.tsx` bỏ tab state cục bộ để render provider + `RouterProvider` (giữ `src/main.tsx` render `<App />`)
- [x] T100 [US1] Tạo `src/context/TimelogSessionContext.tsx` bọc `useTimelogFiles` ở cấp ứng dụng (provider đặt ngoài `RouterProvider` trong `src/App.tsx`) cung cấp `files`/`warnings`/`summaries`/trạng thái và các action `importPaths`/`removeFile`/`clearFiles` qua hook `useTimelogSession()`; rehydrate phiên từ `get_timelog_session` khi khởi tạo để đồng bộ backend `SessionStore`, bảo đảm danh sách file CSV đã nạp còn nguyên khi chuyển giữa các route
- [x] T101 [US1] Viết integration test frontend `tests/integration/routing-flow.test.tsx`: render ứng dụng với hash router, kiểm tra route mặc định `/timelog`, điều hướng `NavLink` qua `/timelog` → `/employees` → `/export`, active state, index/wildcard fallback; nạp CSV ở `/timelog` → chuyển sang `/employees` → quay lại `/timelog` thấy nguyên danh sách file/cảnh báo/tổng hợp và `ExportPage` dùng cùng phiên dữ liệu; bổ sung assert path/label trong `tests/unit/constants/ui.test.ts` và cập nhật cách render `tests/integration/timelog-flow.test.tsx` theo provider/router

### Setup Tailwind CSS & shadcn/ui (Phase 2 — UI foundation)

- [x] T102 [US1] Cài đặt Tailwind CSS v4 + plugin Vite `@tailwindcss/vite` trong `package.json`/`package-lock.json`; cấu hình `vite.config.ts` và entry `src/styles/app.css` (`@import "tailwindcss"`, CSS variables/theme token cho màu, radius, typography, layout nền) theo `plan.md`; xác nhận Tailwind biên dịch trong Vite/Tauri WebView
- [x] T103 [US1] Khởi tạo shadcn/ui: cấu hình alias `@/*` → `src/*` trong `tsconfig.json` và `vite.config.ts`, tạo `components.json` trỏ Tailwind CSS `src/styles/app.css`, aliases `components` (`@/components`), `ui` (`@/components/ui`), `utils` (`@/lib/utils`); cài `class-variance-authority`, `clsx`, `tailwind-merge`, `lucide-react` (và Radix packages theo component được add) và tạo `src/lib/utils.ts` với `cn()`; dùng CSS variables semantic token, không hardcode màu
- [x] T104 [P] [US1] Thêm các shadcn/ui primitive cần dùng vào `src/components/ui/` bằng CLI (`button`, `input`, `label`, `textarea`, `select`, `table`, `card`, `badge`, `dialog`, `alert-dialog`, `alert`, `tabs`, `separator`, `scroll-area`, `tooltip`, `skeleton`, `sonner`/`toast`, `checkbox`, `popover`/`calendar` nếu dùng cho chọn kỳ/ngày lễ); ưu tiên add component shadcn có sẵn trước khi tự viết, không thêm logic nghiệp vụ vào `components/ui/`
- [x] T105 [US1] Refactor các component dùng chung từ T025 (`src/components/common/{Button,ConfirmDialog,DataTable,ErrorBanner,EmptyState}.tsx`) và UI placeholder hiện có để compose từ primitive `src/components/ui/` (hoặc thay bằng wrapper mỏng/pattern shadcn); quy tắc bắt buộc: ưu tiên dùng component shadcn/ui có sẵn, chỉ tự viết component mới khi shadcn chưa có hoặc cần logic nghiệp vụ đặc thù; giữ accessibility (keyboard/focus/ARIA) theo Radix
- [x] T106 [US1] Xác nhận nền tảng UI: chạy `npx tsc --noEmit`, `npm test`, `npm run build`; kiểm tra class Tailwind được sinh trong bundle, `components/ui/` chỉ chứa primitive shadcn, component nghiệp vụ dùng primitive từ `components/ui/` và theme/token tập trung ở `src/styles/app.css`; rà soát không còn CSS/inline style tùy ý trùng lặp ngoài giá trị động cần thiết

**Checkpoint**: User Story 1 hoạt động độc lập và test được — đây là MVP.

- [x] T047 Chạy test xác nhận Phase 2 pass: `cargo test --manifest-path src-tauri/Cargo.toml` (unit csv_parser/aggregator/session_store + `csv_parser_integration` + `timelog_session_integration`), `npm test`, `npx tsc --noEmit`; sửa lỗi tới khi tất cả pass

---

## Phase 3: User Story 2 — Quản lý map nhân sự và vai trò (Priority: P2)

**Goal**: Trang Nhân sự cho phép xem/thêm/sửa/xóa/lưu map `short_name`/`full_name`/`role`; validate và lưu bền vững vào `employee_mappings.json`; resolver ánh xạ nhân sự cho báo cáo.

**Independent Test**: Thêm nhân sự mới, sửa vai trò, xóa nhân sự, lưu rồi đọc lại từ file cấu hình (mô phỏng khởi động lại) thấy đúng dữ liệu; nhập `short_name` trùng/rỗng bị từ chối với lỗi rõ ràng và không ghi file.

### Tests for User Story 2

- [x] T048 [P] [US2] Viết unit test cho `src-tauri/src/services/employee_store.rs`: chưa có file → `[]`; lưu chuẩn hóa trim; từ chối rỗng/trùng tên viết tắt không phân biệt hoa thường/ký tự cấm/độ dài vượt giới hạn tên sheet/dấu nháy đầu cuối; `role` rỗng hợp lệ; ghi nguyên tử; file hỏng → `CONFIG_IO_ERROR` không tự ghi đè; tuân thủ ràng buộc tại `data-model.md` `EmployeeMapping.short_name`, `EmployeeMapping.full_name`, `EmployeeMapping.role`, `AppErrorCode`
- [x] T049 [P] [US2] Viết integration test Rust `src-tauri/tests/employee_store_integration.rs`: lưu → đọc lại từ thư mục tạm (`tempfile`), `MAPPING_INVALID` kèm `details` theo `{index, field, reason}` và không ghi đè file hợp lệ cũ; dữ liệu bám `data-model.md` `EmployeeMapping.short_name`/`EmployeeMapping.full_name`/`EmployeeMapping.role`
- [x] T050 [P] [US2] Viết unit test cho `src-tauri/src/services/employee_resolver.rs`: khớp `full_name` sau trim, bản ghi đầu tiên khi trùng, fallback sanitize tên viết tắt hợp lệ tên sheet + cắt độ dài + hậu tố chống trùng + role rỗng + cảnh báo `UNMAPPED_EMPLOYEE`/`SHORT_NAME_COLLISION`, tên sheet `TimeSheet_<short>`; tuân thủ `data-model.md` `EmployeeMapping.short_name`/`EmployeeMapping.full_name`/`EmployeeMapping.role`, `RowWarning.code`/`RowWarning.message`
- [x] T051 [P] [US2] Viết unit test frontend `tests/unit/hooks/useEmployeeMappings.test.ts` và test component `tests/unit/components/employees.test.tsx`: load danh sách, validate client rỗng/trùng trước khi gọi save, role rỗng hợp lệ, hiển thị lỗi backend `MAPPING_INVALID` theo field, lưu thành công cập nhật state từ giá trị backend trả về
- [x] T052 [P] [US2] Viết integration test frontend `tests/integration/employees-flow.test.tsx`: thêm/sửa/xóa trên `EmployeesPage`, bấm lưu, mô phỏng mở lại trang đọc lại dữ liệu đã lưu, hiển thị lỗi validate

### Implementation for User Story 2

- [x] T053 [US2] Implement `src-tauri/src/services/employee_store.rs`: đường dẫn `employee_mappings.json` trong app config dir, đọc/ghi JSON nguyên tử (tệp tạm + rename), validate toàn bộ danh sách trả `MAPPING_INVALID` kèm `details`; tuân thủ `data-model.md` `EmployeeMapping.short_name`/`EmployeeMapping.full_name`/`EmployeeMapping.role`
- [x] T054 [US2] Implement `src-tauri/src/services/employee_resolver.rs`: resolve `EmployeeMapping` theo `full_name`, fallback an toàn tên sheet + role rỗng + warning cho nhân sự chưa map/trùng tên; tuân thủ `data-model.md` `EmployeeMapping.short_name`/`EmployeeMapping.full_name`/`EmployeeMapping.role`, `EmployeePeriodSummary.mapping`/`EmployeePeriodSummary.is_unmapped`/`EmployeePeriodSummary.sheet_name`
- [x] T055 [US2] Implement `src-tauri/src/commands/employee_commands.rs` (`list_employee_mappings`, `save_employee_mappings`) và đăng ký vào `src-tauri/src/lib.rs` theo `contracts/tauri-commands.md` mục 2.6–2.7; sinh lại `src/models/generated/bindings.ts`
- [x] T056 [US2] Implement `src/hooks/useEmployeeMappings.ts`: state danh sách, dirty state, validate client, gọi list/save qua `ipc.ts`, xử lý lỗi field backend
- [x] T057 [P] [US2] Implement `src/components/employees/EmployeeMappingTable.tsx` (cột tên viết tắt/tên thật/vai trò, thao tác sửa/xóa, xác nhận xóa) và `EmployeeMappingForm.tsx` (thêm/sửa, lỗi inline theo trường, trường bắt buộc); ưu tiên dùng shadcn/ui có sẵn trong `src/components/ui/` (`Table`, `Input`, `Label`, `Form`/field error, `Select`, `Button`, `Dialog`, `AlertDialog`, `Sonner`) trước khi tự viết
- [x] T058 [US2] Implement `src/pages/EmployeesPage.tsx`: tải danh sách, thêm/sửa/xóa, nút lưu, thông báo thành công/lỗi, trạng thái rỗng/loading; là trang con của `AppLayout` tại route `/employees` (không tự dựng header/nav, không reset `TimelogSessionProvider` khi mở trang); dùng shadcn/ui `Card`, `Button`, `Alert`, `Skeleton`, `Sonner`... từ `src/components/ui/` trước khi tự viết
- [x] T059 [US2] Bổ sung wrapper `listEmployeeMappings`/`saveEmployeeMappings` vào `src/services/ipc.ts` và kiểm tra binding sau sinh lại

**Checkpoint**: User Story 2 hoạt động độc lập với US1 và test được.

- [x] T060 Chạy test xác nhận Phase 3 pass: `cargo test --manifest-path src-tauri/Cargo.toml` (unit employee_store/employee_resolver + `employee_store_integration`), `npm test`, `npx tsc --noEmit`; sửa lỗi tới khi tất cả pass

---

## Phase 4: User Story 3 — Xuất Excel theo template (Priority: P3)

**Goal**: Chọn kỳ báo cáo, ghi đè khoảng ngày/số ngày chuẩn/ngày lễ, xuất file Excel theo template với `TimeSheet_<short>` cho từng nhân sự, `実績稼働時間`, `集計_Dashboard`, công thức được tính lại trước khi lưu và đặt tên không ghi đè.

**Independent Test**: Với fixture CSV + map nhân sự + `template_standard.xlsx`, xuất báo cáo và mở lại kiểm tra: đủ sheet đúng tên, tọa độ/merge/nhãn/công thức/tham chiếu chéo, tô xám ngày lễ, chart anchor + series/category, cached values khớp tính tay, template gốc không đổi, xuất lần 2 tạo `(1)`.

### Tests for User Story 3

- [x] T061 [P] [US3] Viết unit test cho `src-tauri/src/services/calendar.rs`: kỳ mặc định theo tháng/năm, override khoảng ngày + lỗi `start > end`, tuần Thứ 2–Chủ nhật cắt kỳ, lưới chỉ Thứ 2–Thứ 6, đánh số `Week1`… liên tục, nhãn `Week1 (月 11/02)`, tháng 5/6 tuần, tuần đầu/cuối ngắn, tuần chỉ cuối tuần bị bỏ, ngày lễ Thứ 2–Thứ 6 giữ hàng `HOLIDAY`/`is_holiday`, lễ ngoài kỳ bị bỏ, chuẩn hóa sort/dedup, đếm `working_days`/`holiday_days`, tháng không có ngày làm việc; giờ nghỉ thiếu chỉ tính ngày Thứ 2–Thứ 6 không lễ có timelog, bỏ cuối tuần/lễ/ngày không dữ liệu; bám `data-model.md` `MonthlyReportConfig.year`/`MonthlyReportConfig.month`/`MonthlyReportConfig.period_start`/`MonthlyReportConfig.period_end`/`MonthlyReportConfig.standard_days`/`MonthlyReportConfig.standard_daily_hours`/`MonthlyReportConfig.holidays`, `ReportCalendar.period_start`/`ReportCalendar.period_end`/`ReportCalendar.weeks`/`ReportCalendar.working_days`/`ReportCalendar.holiday_days`, `ReportWeek.index`/`ReportWeek.start`/`ReportWeek.end`/`ReportWeek.days`, `ReportDay.date`/`ReportDay.day_type`/`ReportDay.weekday_label`/`ReportDay.week_label`/`ReportDay.is_holiday`, `EmployeePeriodSummary.leave_hours`
- [x] T062 [P] [US3] Viết unit test cho `src-tauri/src/services/holiday_store.rs` (chưa có file → rỗng, lưu sort/dedup, ngày sai → `HOLIDAY_CONFIG_INVALID`, ghi nguyên tử; bám `data-model.md` `HolidayConfig.holidays`) và `src-tauri/src/services/output_naming.rs` (`stem.ext`, đã có → `(1)`, đã có `(1)` → `(2)`, tên nhiều dấu chấm `a.b.c.xlsx` → `a.b.c(1).xlsx`, nhiều luồng đồng thời không trùng/không ghi đè, dọn tệp tạm khi lỗi; bám `data-model.md` `ExportResult.output_path`/`ExportResult.file_name`)
- [x] T063 [P] [US3] Viết unit test cho `src-tauri/src/constants/excel_layout/formulas.rs` (công thức Summary D–M, dòng tổng động, ref chéo đúng `total_row`, TimeSheet H/I/SUM động, Dashboard refs, quote tên sheet), `excel/template_validator.rs`, `excel/workbook_utils.rs` (safe_merge/safe_unmerge, tuần 1 ngày không merge B), `excel/formula_ast.rs` + `excel/recalculator.rs` (SUM/IF/OR/COUNTIF wildcard/`&`/so sánh/chéo sheet/chu trình/hàm ngoài whitelist/kiểu cached value); bám `data-model.md` `EmployeePeriodSummary.sheet_name`/`EmployeePeriodSummary.total_row`, `ExportResult.recalculated_cells`
- [x] T064 [P] [US3] Viết integration test Rust `src-tauri/tests/calendar_holiday_integration.rs`, `export_naming_integration.rs`, `recalculator_integration.rs`, `export_integration.rs`: đủ sheet, `H4`/`H5`/`L4`, hàng nhân sự/dòng tổng động, ref chéo `$D$<totalRow>` thực tế, TimeSheet tuần/merge/comment/tô xám trừ B/tổng SUM, vượt khung template tự chèn hàng, Dashboard A6:I6 + hàng nhân sự + chart anchor `A<last+2>`/series/category + conditional formatting giữ nguyên, cached values khớp tính tay, template hash không đổi, lỗi template/thư mục/nhân sự rỗng, naming `(n)` và đa luồng; bám `data-model.md` `ExportResult.output_path`/`ExportResult.file_name`/`ExportResult.sheet_names`/`ExportResult.employees_exported`/`ExportResult.recalculated_cells`/`ExportResult.warnings`, `EmployeePeriodSummary.mapping`/`EmployeePeriodSummary.is_unmapped`/`EmployeePeriodSummary.sheet_name`/`EmployeePeriodSummary.days`/`EmployeePeriodSummary.leave_hours`/`EmployeePeriodSummary.totals`/`EmployeePeriodSummary.total_row`
- [x] T065 [US3] Tạo fixture `src-tauri/tests/fixtures/template_standard.xlsx` (bản sao cố định của template chuẩn) và helper `src-tauri/tests/support/xlsx_assertions.rs` để đọc sheet/ô/merge/style/formula/chart XML/hash
- [x] T066 [P] [US3] Viết unit test frontend `tests/unit/hooks/useReportConfig.test.ts` và `tests/unit/components/report.test.tsx`: load defaults, chọn tháng cập nhật kỳ mặc định, ghi đè khoảng ngày/số ngày chuẩn/danh sách lễ, validate lỗi config, gọi preview calendar, gọi export và hiển thị `fileName` có `(n)`/danh sách sheet/số nhân sự/số ô recalc/warnings, lỗi export giữ nguyên state
- [x] T067 [P] [US3] Viết integration test frontend `tests/integration/export-flow.test.tsx`: render `ExportPage` trong router/provider (route `/export`), chọn tháng, ghi đè period/holidays, chọn thư mục đích, xuất báo cáo, hiển thị kết quả và cảnh báo nhân sự chưa map; trường hợp lỗi hiển thị thông điệp từ `errorMapper`; kiểm tra phiên CSV đã nạp từ `/timelog` vẫn còn khi sang `/export`

### Implementation for User Story 3

- [x] T068 [US3] Implement `src-tauri/src/services/calendar.rs`: dựng kỳ/tuần/ngày theo lịch, đánh dấu ngày lễ, nhãn tuần/tổng kết, tính giờ nghỉ thiếu; tuân thủ `data-model.md` `MonthlyReportConfig.year`/`MonthlyReportConfig.month`/`MonthlyReportConfig.period_start`/`MonthlyReportConfig.period_end`/`MonthlyReportConfig.standard_days`/`MonthlyReportConfig.standard_daily_hours`/`MonthlyReportConfig.holidays`, `ReportCalendar.period_start`/`ReportCalendar.period_end`/`ReportCalendar.weeks`/`ReportCalendar.working_days`/`ReportCalendar.holiday_days`, `ReportWeek.index`/`ReportWeek.start`/`ReportWeek.end`/`ReportWeek.days`, `ReportDay.date`/`ReportDay.day_type`/`ReportDay.weekday_label`/`ReportDay.week_label`/`ReportDay.is_holiday`, `EmployeePeriodSummary.leave_hours`
- [x] T069 [US3] Implement `src-tauri/src/services/holiday_store.rs`: đọc/ghi `holiday_config.json` nguyên tử, validate ISO + sort + dedup; tuân thủ `data-model.md` `HolidayConfig.holidays`
- [x] T070 [US3] Implement `src-tauri/src/services/output_naming.rs`: tách stem/extension tại dấu chấm cuối, tìm hậu tố `(n)` chưa tồn tại, giữ chỗ nguyên tử (`OpenOptions::create_new` hoặc `hard_link` từ tệp tạm cùng thư mục), không ghi đè, dọn tệp tạm khi lỗi
- [x] T071 [US3] Implement `src-tauri/src/excel/template_validator.rs`: kiểm tra tồn tại/đọc được, đủ `REQUIRED_TEMPLATE_SHEETS`, các ô/merge neo tồn tại, `C5`/`M5` là số > 0, không sửa template gốc; trả `TEMPLATE_NOT_FOUND`/`TEMPLATE_INVALID`
- [x] T072 [US3] Implement `src-tauri/src/excel/workbook_utils.rs`: `safe_unmerge_overlapping`, `safe_merge` (không chồng lấn, chỉ merge vùng ≥ 2 ô), clone style hàng (font/border/fill/number format/row height), chèn/xóa hàng an toàn
- [x] T073 [US3] Implement `src-tauri/src/excel/formula_ast.rs`: parser công thức (ô/range tuyệt đối–tương đối, tên sheet tiếng Nhật/quote, toán tử + - * /, so sánh, `&`, hàm lồng) và whitelist `SUM`, `IF`, `OR`, `COUNTIF` wildcard
- [x] T074 [US3] Implement `src-tauri/src/excel/recalculator.rs`: thu thập ô công thức, dựng đồ thị phụ thuộc cross-sheet, sắp xếp topo, đánh giá theo ngữ nghĩa Excel (chia 0 theo nhánh `IF`, ô trống), phát hiện chu trình/hàm ngoài whitelist → `FORMULA_UNSUPPORTED`/`RECALCULATION_FAILED`, trả map giá trị cached
- [x] T075 [US3] Implement `src-tauri/src/excel/xml_bridge.rs`: thao tác ZIP/quick-xml bảo toàn part ngoài, inject `<v>` cached đúng kiểu vào ô công thức (giữ `<f>`), bật `calcPr@fullCalcOnLoad="1"`, giữ conditional formatting extension
- [x] T076 [US3] Implement `src-tauri/src/excel/chart_patcher.rs`: patch anchor drawing `from` → `A{lastMemberRow + 2}` (`from.row = lastMemberRow + 1`, `from.col = 0`), series value `$C$10:$C${lastMemberRow}`, category `$A$10:$A${lastMemberRow}`, giữ title/style/chart type
- [x] T077 [US3] Implement `src-tauri/src/excel/timesheet_writer.rs`: nhân bản sheet mẫu `TimeSheet_` thành `TimeSheet_<short>`, chụp style rồi xóa vùng dữ liệu mẫu, chèn hàng nếu thiếu, dựng lưới tuần/ngày (No, merge B theo tuần chỉ khi >1 ngày, nhãn C), ghi D–G theo `constants/categories.rs` (D=主業務, E=サポート作業, F=残業, G=作業待ち), công thức H/I, comment merge J:L, tô xám ngày lễ cột A + C:M (bỏ B), dòng tổng SUM động + merge; bám `data-model.md` `EmployeePeriodSummary.sheet_name`/`EmployeePeriodSummary.days`/`EmployeePeriodSummary.totals`/`EmployeePeriodSummary.total_row`
- [x] T078 [US3] Implement `src-tauri/src/excel/summary_writer.rs`: ghi `H4`/`H5`/`L4`, xóa dữ liệu mẫu, dựng hàng nhân sự từ hàng 9 (No, tên viết tắt, vai trò), công thức D `=$H$5*$C$5-{leave}`, E–H ref tuyệt đối tới đúng dòng tổng thực tế từng `TimeSheet_*`, I/J/K/M theo constants, dòng tổng `t = 9 + N` với `SUM` dải động `9..t-1` và `COUNTIF` trạng thái; bám `data-model.md` `MonthlyReportConfig.standard_days`/`MonthlyReportConfig.standard_daily_hours`, `EmployeePeriodSummary.mapping`/`EmployeePeriodSummary.is_unmapped`/`EmployeePeriodSummary.leave_hours`/`EmployeePeriodSummary.total_row`
- [x] T079 [US3] Implement `src-tauri/src/excel/dashboard_writer.rs`: `A6:I6` tham chiếu dòng tổng thực tế `実績稼働時間`, hàng thành viên từ hàng 10 tham chiếu từng hàng nhân sự, `I6` COUNTIF động, giữ style/merge template
- [x] T080 [US3] Implement `src-tauri/src/excel/exporter.rs`: orchestrator validate config (`MonthlyReportConfig.period_start`/`MonthlyReportConfig.period_end`/`MonthlyReportConfig.standard_days`/`MonthlyReportConfig.standard_daily_hours`/`MonthlyReportConfig.holidays`/`MonthlyReportConfig.output_dir`/`MonthlyReportConfig.template_path`/`MonthlyReportConfig.export_date` vẫn theo `data-model.md`), validate template/output dir, lọc nhân sự có ≥ 1 dòng hợp lệ trong kỳ (nếu không → `NO_EMPLOYEES_IN_PERIOD`), resolve map, thao tác trên bản sao trong bộ nhớ, chạy writers, xóa sheet mẫu `TimeSheet_`, patch chart, recalc, xml bridge, ghi tệp tên duy nhất không ghi đè, trả `ExportResult` theo `data-model.md` `ExportResult.output_path`/`ExportResult.file_name`/`ExportResult.sheet_names`/`ExportResult.employees_exported`/`ExportResult.recalculated_cells`/`ExportResult.warnings`
- [x] T081 [US3] Implement `src-tauri/src/commands/config_commands.rs` (`get_app_defaults`, `get_holiday_config`, `save_holiday_config`, `preview_report_calendar`) và `src-tauri/src/commands/export_commands.rs` (`export_excel_report`), đăng ký vào `src-tauri/src/lib.rs`, sinh lại `src/models/generated/bindings.ts` theo `contracts/tauri-commands.md` mục 2.1, 2.8–2.11
- [x] T082 [US3] Implement `src/hooks/useReportConfig.ts`: state cấu hình kỳ, tải defaults, xử lý đổi tháng/năm, override khoảng ngày/ngày chuẩn/ngày lễ, gọi preview/export qua `ipc.ts`, quản lý loading/error/result
- [x] T083 [P] [US3] Implement `src/components/report/MonthPeriodPicker.tsx`, `ReportOverrideForm.tsx`, `HolidayEditor.tsx`, `ExportResultPanel.tsx` (hiển thị file kết quả, sheets, số nhân sự, số ô recalc, warnings); ưu tiên dùng shadcn/ui có sẵn trong `src/components/ui/` (`Select`, `Popover`/`Calendar`, `Input`, `Label`, `Checkbox`, `Button`, `Card`, `Alert`, `Badge`, `Table`, `ScrollArea`, `Separator`) trước khi tự viết, chỉ tự viết phần đặc thù nghiệp vụ
- [x] T084 [US3] Implement `src/pages/ExportPage.tsx`: chọn thư mục đích/template qua Tauri dialog lấy đường dẫn, hiển thị preview tuần/ngày/ngày lễ, form override, nút xuất, panel kết quả/lỗi; là trang con của `AppLayout` tại route `/export`, dùng chung phiên CSV đã nạp từ `useTimelogSession()` (không tự giữ bản sao state cục bộ); dùng shadcn/ui `Card`, `Button`, `Alert`, `Dialog`, `Sonner`... từ `src/components/ui/` trước khi tự viết
- [x] T085 [US3] Bổ sung wrapper `getAppDefaults`/`getHolidayConfig`/`saveHolidayConfig`/`previewReportCalendar`/`exportExcelReport` vào `src/services/ipc.ts` và kiểm tra binding sau sinh lại

**Checkpoint**: Cả 3 user story hoạt động độc lập; xuất Excel đầy đủ theo template, công thức đã tính lại, không ghi đè.

- [x] T086 Chạy test xác nhận Phase 4 pass: `cargo test --manifest-path src-tauri/Cargo.toml` (toàn bộ unit + `calendar_holiday_integration`, `export_naming_integration`, `recalculator_integration`, `export_integration`), `npm test`, `npx tsc --noEmit`; sửa lỗi tới khi tất cả pass

---

## Phase 5: Polish & Cross-Cutting (giao diện hoàn chỉnh, xử lý lỗi, kiểm thử tổng thể, hướng dẫn chạy)

**Purpose**: Hoàn thiện UI/UX, rà soát tuân thủ hiến pháp, kiểm thử tổng thể đầu-cuối, kiểm tra hiệu năng và tài liệu chạy thực tế.

- [x] T087 [P] Hoàn thiện layout & định tuyến: `src/routes/AppLayout.tsx` (header, nav `NavLink` 3 mục Timelog/Nhân sự/Xuất báo cáo với trạng thái active, accessibility, `<Outlet />`, error boundary; dùng shadcn/ui primitive như `Button`/`Badge` trước khi tự viết), `src/routes/router.tsx` (hash router, index/wildcard fallback) và hoàn thiện styling Tailwind/shadcn dùng token tập trung ở `src/styles/app.css` (layout, bảng, form, banner, trạng thái rỗng/loading nhất quán trên cả 3 trang; rà soát không còn CSS/inline style tùy ý trùng lặp)
- [x] T088 [P] Rà soát và hoàn thiện xử lý lỗi UI: bảo đảm mọi `AppErrorCode` có thông điệp trong `src/constants/ui.ts` và `src/services/errorMapper.ts`; hiển thị chi tiết lỗi field của `MAPPING_INVALID`; hiển thị cảnh báo `UNMAPPED_EMPLOYEE`/`SHORT_NAME_COLLISION` trong `ExportResultPanel`; export lỗi không làm mất state hiện tại
- [x] T089 [P] Rà soát tuân thủ Hiến pháp II/III: không hardcode nhãn tiếng Nhật/tên sheet/tọa độ Excel ngoài `src-tauri/src/constants/`; frontend không truy cập filesystem ngoài `src/services/ipc.ts` và dialog lấy đường dẫn; ghi kết quả rà soát vào `docs/compliance.md`
- [x] T090 [P] Viết test bảo vệ hằng số: `src-tauri/tests/constants_guard_integration.rs` quét mã nguồn service/excel tìm chuỗi cấm hardcode; bổ sung `tests/unit/constants/ui.test.ts` kiểm tra đủ thông điệp cho toàn bộ `AppErrorCode`/`WarningCode`
- [x] T091 [P] Viết integration test đầu-cuối Rust `src-tauri/tests/app_flow_integration.rs`: import CSV → save mappings → save holiday → preview calendar → export Excel → đọc lại file kiểm tra `ExportResult`, tên file `(1)` khi xuất lần 2, cảnh báo nhân sự chưa map
- [x] T092 [P] Viết test hiệu năng `src-tauri/tests/performance_integration.rs`: 10 nhân sự, ≥ 3 file CSV trong tháng, đo import + tổng hợp đáp ứng SC-001 (< 2 giây) và export hoàn tất trong ngưỡng hợp lý
- [x] T093 [P] Cập nhật `README.md`: điều kiện tiên quyết (Windows + WebView2, Node/ npm, Rust MSVC, Tauri CLI v2), cài đặt, lệnh chạy test, chạy dev `npm run tauri dev`, build `npm run tauri build`, vị trí file mẫu và xử lý lỗi thường gặp
- [x] T094 [P] Tạo `docs/verification.md`: bảng đối chiếu kịch bản quickstart A–D với kết quả mong đợi, ghi nhận chạy xác minh thủ công bằng `timelog.csv` + template (kiểm tra hash template không đổi, file xuất `(n)`), các điểm cần lưu ý khi chạy thực tế
- [x] T095 Chạy toàn bộ bộ test tổng thể: `cargo test --manifest-path src-tauri/Cargo.toml`, `npm test`, `npx tsc --noEmit`; xác nhận 100% pass, không có test bị bỏ qua không lý do; sửa mọi lỗi phát hiện
- [x] T096 Kiểm tra build smoke: `npm run build` và `cargo check --manifest-path src-tauri/Cargo.toml` (hoặc `npm run tauri build` nếu môi trường cho phép); ghi nhận kết quả và ràng buộc môi trường nếu có
- [x] T097 Rà soát cuối: dọn code chết/placeholder, đối chiếu `tasks.md` với `quickstart.md`, kiểm tra không còn sheet mẫu `TimeSheet_` trong file xuất, hoàn tất bàn giao

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: Không phụ thuộc — bắt đầu ngay.
- **Phase 2 (US1)**: Phụ thuộc Phase 1 hoàn tất (models/constants/binding/scaffold). Bao gồm cài đặt React Router, layout/định tuyến hash và context giữ state phiên CSV (T098–T101); cài đặt Tailwind CSS + shadcn/ui, thêm primitive vào `src/components/ui/` và refactor component dùng chung (T102–T106).
- **Phase 3 (US2)**: Phụ thuộc Phase 1 (models EmployeeMapping, IPC adapter); có thể chạy song song với Phase 2 nếu tách nhánh, nhưng thứ tự khuyến nghị P1 → P2.
- **Phase 4 (US3)**: Phụ thuộc Phase 1 + Phase 2 (aggregator/session) + Phase 3 (employee_store/employee_resolver).
- **Phase 5 (Polish)**: Phụ thuộc tất cả phase trước hoàn tất.

### User Story Dependencies

- **US1 (P1, Phase 2)**: Độc lập sau Phase 1 — MVP.
- **US2 (P2, Phase 3)**: Độc lập sau Phase 1; resolver ở Phase 3 được Phase 4 dùng lại.
- **US3 (P3, Phase 4)**: Phụ thuộc dữ liệu tổng hợp US1 và map nhân sự US2.

### Within Each Phase

- Task viết test đặt trước task implementation tương ứng (viết test → chạy thấy fail trước khi implement nếu khả thi).
- Models/constants trước services; services trước commands/IPC; hooks trước pages.
- React Router: T098 (cài dependency) → T099 (layout/router hash) → T100 (provider giữ state phiên CSV, cần T043 `useTimelogFiles` và wrapper `get_timelog_session` từ T042) → T101 (test routing/state, sau T046 + T100); T099–T100 có thể chạy song song với các task component T044–T045 sau T098.
- Tailwind CSS & shadcn/ui: T102 (Tailwind + Vite plugin + `app.css`) → T103 (khởi tạo shadcn/ui, alias, `components.json`, `cn()`) → T104 (thêm primitives vào `src/components/ui/`) → T105 (refactor component dùng chung từ T025) → T106 (xác nhận build/theme). T102–T104 phải xong trước khi implement UI T044–T046/T057/T058/T083/T084/T087 để ưu tiên dùng shadcn/ui có sẵn trước khi tự viết; T105 có thể chạy song song với T098–T099 sau T104.
- Cuối mỗi phase là task chạy test xác nhận pass (T029, T047, T060, T086, T095).

### Parallel Opportunities

- Phase 1: T003–T007, T009–T016, T019–T024, T027–T028 có thể chạy song song (T017 phụ thuộc T014–T016).
- Phase 2: T030–T036 (viết test) chạy song song; T102–T103 là chuỗi tuần tự nền tảng UI, sau đó T104 chạy song song với T098–T099 và T042–T045 (T044–T045 dùng primitive từ T104); T100 sau T042/T043/T099, T101 sau T046/T100; T105 sau T104, T106 sau T102–T105 và T044–T046.
- Phase 3: T048–T052 chạy song song; T057 song song với T056/T058.
- Phase 4: T061–T067 chạy song song; sau khi services/constants xong, các writer T077–T079 có thể tách song song; T083 song song với T082/T084.
- Phase 5: T087–T094 chạy song song; T095–T096 là cổng xác nhận cuối.

---

## Parallel Example: User Story 1

```bash
# Viết test song song trước khi implement:
Task: "Viết unit test CSV parser trong src-tauri/src/services/csv_parser.rs"        # T030
Task: "Viết unit test aggregator trong src-tauri/src/services/aggregator.rs"        # T031
Task: "Viết unit test session store trong src-tauri/src/services/session_store.rs"  # T032
Task: "Tạo fixture CSV và integration test csv_parser_integration.rs"               # T033

# Song song phần frontend sau khi IPC commands/bindings xong:
Task: "Implement src/services/ipc.ts và src/services/errorMapper.ts"                # T042
Task: "Implement src/hooks/useTimelogFiles.ts"                                      # T043
Task: "Implement src/components/files/* và src/components/timelog/*"                # T044, T045
```

## Parallel Example: User Story 3

```bash
# Các nhóm viết test độc lập:
Task: "Unit test calendar + leave hours"                                            # T061
Task: "Unit test holiday_store + output_naming"                                     # T062
Task: "Unit test formulas + validator + workbook_utils + recalculator"              # T063
Task: "Integration tests export/naming/recalc/calendar"                             # T064

# Sau khi constants/excel utils sẵn sàng:
Task: "Implement excel/timesheet_writer.rs"                                         # T077
Task: "Implement excel/summary_writer.rs"                                           # T078
Task: "Implement excel/dashboard_writer.rs"                                         # T079
```

---

## Implementation Strategy

### MVP First (Phase 1 + Phase 2 / US1)

1. Hoàn tất Phase 1: Setup + models + constants.
2. Hoàn tất Phase 2: US1 nạp/xóa CSV, phân loại, tổng hợp, UI Timelog.
3. **STOP và VALIDATE**: chạy T047, xác minh kịch bản A trong quickstart.
4. Có thể demo MVP nạp CSV và xem tổng hợp.

### Incremental Delivery

1. Phase 1 → nền tảng pass test (T029).
2. Phase 2 (US1) → test độc lập pass (T047) → demo MVP.
3. Phase 3 (US2) → test độc lập pass (T060) → map nhân sự bền vững.
4. Phase 4 (US3) → test độc lập pass (T086) → xuất Excel hoàn chỉnh.
5. Phase 5 → kiểm thử tổng thể, build smoke, tài liệu chạy thực tế (T095–T097).

### Parallel Team Strategy

- Sau Phase 1: một người làm US1 (Phase 2), một người làm US2 (Phase 3) song song.
- Khi US1 + US2 xong: chia nhóm làm calendar/holiday, excel writers, recalculator/chart, frontend ExportPage trong Phase 4.
- Phase 5 rà soát chéo và chạy cổng test tổng thể.

---

## Notes

- `[P]` = khác file, không phụ thuộc task chưa xong; vẫn cần đảm bảo phase trước đã hoàn tất.
- `[Story]` chỉ gắn ở Phase 2–4; Phase 1 (Setup) và Phase 5 (Polish) không gắn.
- Mỗi phase kết thúc bằng task chạy test xác nhận pass (`cargo test`, `npm test`, `npx tsc --noEmit`).
- Không hardcode tên sheet/nhãn tiếng Nhật/tọa độ Excel ngoài `src-tauri/src/constants/`.
- Không ghi đè tệp Excel đã tồn tại; mọi ghi tệp xuất đi qua `output_naming` nguyên tử.
- Định tuyến frontend dùng React Router hash (`createHashRouter`/`HashRouter`) hợp với Tauri WebView; router/layout ở `src/routes/` (`routes/router.tsx`, `routes/AppLayout.tsx`); đường dẫn tập trung ở `src/constants/routes.ts`; state danh sách file CSV đã nạp nằm trong `TimelogSessionProvider` ngoài router để không mất khi chuyển trang.
- Styling dùng Tailwind CSS làm mặc định (token/theme tập trung ở `src/styles/app.css`); UI primitive chuẩn dùng shadcn/ui tách riêng tại `src/components/ui/` (không chứa logic nghiệp vụ). Ưu tiên dùng component shadcn/ui có sẵn trước khi tự viết; chỉ tự viết khi shadcn chưa có hoặc cần logic nghiệp vụ đặc thù. Component nghiệp vụ compose từ primitive, giữ accessibility theo Radix.
- Các task Phase 1 đã đánh dấu `[x]` được giữ nguyên; thay đổi định tuyến được thực hiện qua các task Phase 2 T098–T101; cài đặt Tailwind CSS + shadcn/ui và refactor component dùng chung qua T102–T106; các task UI được điều chỉnh để ưu tiên shadcn/ui.
