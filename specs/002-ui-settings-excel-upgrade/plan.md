# Implementation Plan: Nâng cấp giao diện, Settings và xuất Excel

**Branch**: `002-ui-settings-excel-upgrade` | **Date**: 2026-12-17 | **Spec**: [spec.md](./spec.md)

**Note**: Kế hoạch kỹ thuật cho đợt nâng cấp của ứng dụng desktop **Tauri v2 (Rust) + ReactJS/TypeScript**. Tài liệu tuân thủ [constitution.md](../../.specify/memory/constitution.md) v1.3.0 và **không sửa bất kỳ tài liệu nào của 001** (`specs/001-timelog-excel-report/`).

## Supersedes / Amends 001

Spec 002 là spec thay đổi so với `specs/001-timelog-excel-report/spec.md` (**001**). Quan hệ thay thế được ghi nhận tại mục **"Supersedes / Amends 001"** của [spec.md](./spec.md) và tiếp tục được áp dụng xuyên suốt kế hoạch này:

- **Bỏ trang riêng**: `/employees` và `/export` chỉ còn là redirect tương thích; không còn `EmployeesPage`/`ExportPage` độc lập. Mapping nhân sự chuyển vào Settings; chọn kỳ + Export tích hợp vào Timelog.
- **FR của 001 bị thay thế**: FR-011, FR-014, FR-016, FR-017, FR-019, FR-021 (theo bảng trong spec 002).
- **FR của 001 vẫn hiệu lực**: đọc/tổng hợp CSV, giữ nguyên `User` gốc khi tổng hợp/hiển thị, ánh xạ chỉ khi export, cấu trúc sheet/template, ngày lễ trong TimeSheet, chart/dashboard, recalc, không ghi đè file cũ, test bắt buộc và các ràng buộc còn lại không bị liệt kê trong bảng thay thế.
- **Không sửa 001**: không tạo/sửa/xóa file nào trong `specs/001-timelog-excel-report/` hay các tài liệu `docs/` gắn với 001. Mọi tài liệu mới của đợt này nằm trong `specs/002-ui-settings-excel-upgrade/`.

## Summary

Nâng cấp ứng dụng WorkLog từ 3 màn hình (Timelog/Nhân sự/Xuất báo cáo) về đúng 2 màn hình chính:

1. **`/timelog`** — một trang làm việc tích hợp: toolbar gọn (chọn/kéo thả CSV, chọn khoảng ngày `từ ngày–đến ngày`, nút Export), danh sách file CSV có nút xóa + xác nhận, carousel tab nhân sự kéo ngang, bảng dữ liệu dạng table luôn hiển thị cho nhân sự đang chọn, xóa nhân sự khỏi phiên bằng nút tường minh + xác nhận (không sửa mapping, không xóa CSV, không swipe-to-delete), giữ toàn bộ state phiên khi chuyển sang Settings.
2. **`/settings`** — sidebar trái + nội dung phải với 2 tab: **Mapping nhân sự** (`short_name`, `full_name`, `role`) và **Ngày nghỉ lễ** (`date`, `name`); thêm/sửa/xóa inline, Save, Export/Import CSV (UTF-8 BOM, header cố định, validate toàn bộ, atomic replace, lỗi giữ nguyên dữ liệu cũ).

Đồng thời sửa xuất Excel theo 4 quy tắc mới:

- Tên file theo khoảng ngày kỳ: `実績稼働時間管理表_製造第二課-<YYYYMMDD bắt đầu>-<YYYYMMDD kết thúc>.xlsx` + hậu tố `(n)` trước `.xlsx` nếu trùng.
- `H5` sheet `実績稼働時間` luôn tự tính = số ngày Thứ 2–Thứ 6 trong kỳ trừ ngày lễ hiện hành; bỏ hoàn toàn ghi đè `standard_days`.
- Công thức tổng dùng dải từ dòng dữ liệu đầu tiên đến dòng ngay trên dòng hiện tại (`=SUM(D6:D{N-1})`, `=SUM(D9:D{t-1})`), tự đúng sau khi thêm/bớt dòng; chuẩn hóa mọi công thức còn sót từ template trên bản sao bộ nhớ.
- Template gốc `実績稼働時間管理表_製造第二課.xlsx` và fixture chuẩn vẫn bất biến; recalc trước khi lưu; không ghi đè file cũ.

Cách tiếp cận kỹ thuật: **tái sử dụng tối đa 001** (models/bindings Rust là nguồn chân lý, `services/session_store.rs`, `csv_parser`, `aggregator`, `calendar`, `employee_store`, `holiday_store`, `output_naming`, `excel/*`, `TimelogSessionProvider`, `CsvDropzone`, `ImportedFileList`, `DataTable`, `ConfirmDialog`, shadcn/ui + Tailwind), chỉ mở rộng/bổ sung phần thiếu và gộp các trang cũ về 2 route mới.

## Technical Context

**Language/Version**: Rust stable (edition 2021, Tauri v2) + TypeScript 5.7 / React 19 (Vite) + Tailwind CSS v4 + shadcn/ui (Radix UI) + React Router v7 hash router.

**Primary Dependencies**:
- Frontend hiện có: `react`, `react-dom`, `react-router-dom`, `tailwindcss` v4 + `@tailwindcss/vite`, `radix-ui`, `class-variance-authority`, `clsx`, `tailwind-merge`, `lucide-react`, `sonner`, `@tauri-apps/api`, `@tauri-apps/plugin-dialog`, `vitest`, `@testing-library/react`, `@testing-library/user-event`, `jsdom`.
- Bổ sung frontend dự kiến: `embla-carousel-react` cho primitive shadcn/ui `carousel.tsx` (hỗ trợ kéo ngang mượt, không dùng gesture để xóa); các primitive còn thiếu trong `src/components/ui/` (ví dụ `carousel.tsx`, nếu cần `form.tsx`) được thêm theo chuẩn shadcn. Không thêm thư viện đọc/ghi filesystem ở frontend.
- Backend hiện có (tái sử dụng): `tauri` v2, `tauri-plugin-dialog`, `serde`/`serde_json`, `specta` + `tauri-specta`, `csv`, `encoding_rs`, `chrono`, `uuid`, `thiserror`, `umya-spreadsheet`, `zip`, `quick-xml`, `tempfile`.

**Storage**:
- Thư mục app config Tauri (`app_config_dir()`):
  - `employee_mappings.json`: **giữ nguyên format hiện tại** (mảng JSON camelCase `{ shortName, fullName, role }`) để file cũ đọc được ngay, không migration bắt buộc.
  - `holiday_config.json`: mở rộng từ v1 `{ "holidays": ["YYYY-MM-DD", ...] }` sang v2 `{ "version": 2, "holidays": [{ "date": "YYYY-MM-DD", "name": "..." }] }`. Reader phải đọc được cả v1 và v2; v1 được nâng cấp trong bộ nhớ với tên mặc định lấy từ constant và được ghi v2 atomically ở lần Save/CRUD/Import kế tiếp.
- Phiên timelog trong bộ nhớ backend `AppState.session: Mutex<SessionStore>` (files, rows, warnings, tổng hợp); không lưu bền vững qua lần chạy mới.
- State UI phiên Timelog (files/warnings/summaries từ backend + `dateRange`, `selectedUser`) giữ ở `TimelogSessionContext` đặt trên router trong `App.tsx`; không nằm trong state cục bộ của page bị unmount.
- Template Excel: chỉ đọc, không ghi đè; thao tác trên bản sao trong bộ nhớ.

**Testing**:
- Rust: `cargo test` (unit trong module + integration `src-tauri/tests/`), `tempfile`, fixture CSV/template. Bổ sung fixture template có công thức cũ và fixture CSV cấu hình.
- Frontend: `vitest` + `@testing-library/react` + mock `@/services/ipc` và `@tauri-apps/plugin-dialog`; test hook, component, integration flow theo hash router.
- Binding check: `npm run bindings:gen` sau khi đổi Rust models/commands, `npm run bindings:check` và `npx tsc --noEmit` phải pass.
- Cổng chất lượng Hiến pháp IV: toàn bộ `cargo test` + `npm test` pass trước khi kết thúc mỗi phase.

**Target Platform**: Desktop offline Windows 10/11 (WebView2), Tauri v2; không phụ thuộc Excel/LibreOffice/mạng.

**Project Type**: Desktop app hai tầng trong một repo (`src/` frontend + `src-tauri/` backend).

**Performance Goals**:
- Thêm/xóa file CSV cập nhật tổng hợp/bảng trong < 2 giây với bộ dữ liệu mẫu 10 nhân sự × 3 file (SC-002).
- Carousel 30+ nhân sự cuộn mượt, không vỡ layout, không tràn ngang ngoài khung (SC-003/SC-009).
- Export Excel hoàn tất trong vài giây, recalc in-process.

**Constraints**:
- Hiến pháp I: xử lý CSV/Excel/IO ở Rust; frontend chỉ gọi `invoke` qua `src/services/ipc.ts`; hash router trong `src/routes/`; chỉ 2 màn hình `/timelog` và `/settings`; giữ state phiên khi chuyển trang.
- Hiến pháp II: không hardcode chuỗi nghiệp vụ/tên sheet/tọa độ Excel/header CSV/nhãn route/UI ngoài `src-tauri/src/constants/` và `src/constants/`; primitive shadcn ở `src/components/ui/` không chứa logic nghiệp vụ.
- Hiến pháp III: không ghi đè file Excel/CSV export; hậu tố `(1)`, `(2)`... trước phần mở rộng; an toàn đồng thời; template gốc bất biến.
- Hiến pháp IV: test bắt buộc cho export/import CSV cấu hình (valid/atomic replace/lỗi giữ dữ liệu cũ), quy tắc tên file theo kỳ, dải công thức tổng, `H5`, recalc, template bất biến.
- Hiến pháp V: accessibility (keyboard, focus visible, ARIA, tương phản), trạng thái empty/loading/error/warning rõ ràng; xóa luôn có nút tường minh + xác nhận, không swipe-to-delete; carousel chỉ để chọn nhân sự.
- Hiến pháp VI: import CSV thay thế toàn bộ, validate trước, atomic; lỗi giữ nguyên dữ liệu cũ và báo lỗi theo dòng/cột khi xác định được.
- Tương thích dữ liệu cũ: đọc được `employee_mappings.json` hiện tại và `holiday_config.json` v1.

**Scale/Scope**: 2 màn hình chính + 2 redirect tương thích; settings 2 tab; hàng chục nhân sự, nhiều file CSV, kỳ báo cáo 1 ngày đến nhiều tháng; template nhiều tuần/nhiều nhân sự vượt khung.

### Quyết định làm rõ (giải quyết Open Questions trong spec 002)

1. **Template gốc vs workbook xuất**: **Không sửa template gốc** `実績稼働時間管理表_製造第二課.xlsx` (và không sửa fixture chuẩn) trong runtime lẫn trong kế hoạch này. Mọi chuẩn hóa công thức động được thực hiện trên **bản sao trong bộ nhớ** bằng writer + pass `formula_normalizer` trước recalc. Test xác nhận hash/nội dung template không đổi. Nếu muốn làm sạch template gốc một lần, cần thay đổi phạm vi/backup riêng ngoài plan này.
2. **Import CSV chưa Save**: Import CSV validate toàn bộ file rồi **atomically thay thế danh sách đã lưu** và trả danh sách chuẩn hóa; UI thay working list bằng kết quả và xóa cờ dirty. Chỉnh sửa inline thủ công vẫn cần bấm Save (ghi atomic toàn bộ danh sách). Vì vậy không có trạng thái "đã import nhưng chưa lưu" gây mất dữ liệu khi đóng ứng dụng; lỗi import không đổi cả working list lẫn file đã lưu.
3. **H5**: Bỏ trường `standardDays` khỏi `MonthlyReportConfig` và bỏ ô ghi đè trên UI; `H5 = ReportCalendar.working_days` (Thứ 2–Thứ 6 trong kỳ trừ ngày lễ, ngày lễ cuối tuần không bị trừ trùng, toàn kỳ nghỉ → 0). `D9` giữ `=$H$5*$C$5-<leave>`.
4. **Tên file xuất**: Dùng `period_start` và `period_end` thực tế của lần xuất (`OUTPUT_DATE_CHRONO_FORMAT`), bỏ `exportDate` khỏi `MonthlyReportConfig`. `AppDefaults.exportDate` vẫn có thể dùng để gợi ý tháng mặc định trên UI nhưng không tham gia đặt tên.
5. **Xóa nhân sự khỏi phiên**: Backend `SessionStore::remove_user(user)` loại các dòng của user khỏi phiên hiện tại (memory) để tổng hợp/bảng/export đều loại trừ; không sửa mapping, không xóa file CSV gốc. Nạp lại CSV (parser đọc lại từ đĩa) hoặc phiên mới sẽ đưa user trở lại tự nhiên.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Nguyên tắc / Cổng | Yêu cầu | Cách đáp ứng trong kế hoạch | Trước Phase 0 | Sau Phase 1 |
|---|---|---|---|---|
| I. Tauri + ReactJS/TypeScript (NON-NEGOTIABLE) | Tauri Rust + React/TS + Tailwind/shadcn; CSV/Excel/IO ở Rust; typed Tauri commands; frontend không fs trực tiếp; hash router trong `src/routes/`; chỉ `/timelog`, `/settings`; giữ state phiên | Tái sử dụng toàn bộ backend Rust 001; mọi command mới bổ sung vào `commands/` + `ipc.ts` + sinh binding `tauri-specta`; Router hash còn 2 route chính + redirect cũ; `TimelogSessionProvider` giữ state phiên và mở rộng thêm `dateRange`/`selectedUser`; dialog chỉ lấy path | PASS | PASS |
| II. Kiến trúc Modular & Nguồn chân lý Duy nhất | Tách models/constants/services/excel/routes/pages/components/ui; không hardcode chuỗi nghiệp vụ/tên sheet/tọa độ/header CSV | Constants Rust mở rộng cho header CSV cấu hình, format tên file theo kỳ, tên lễ legacy; constants frontend `routes.ts`, `ui.ts`, `settings.ts`, `timelog.ts`; primitive mới ở `src/components/ui/`; component nghiệp vụ ở `components/{timelog,settings,files,common}`; validation/UI message tập trung; guard test mở rộng | PASS | PASS |
| III. An toàn File Xuất Excel | Không ghi đè; hậu tố `(n)` trước extension; an toàn đồng thời/nhiều dấu chấm; template bất biến; tên theo kỳ | Tái sử dụng `output_naming.rs` + `publish_unique_file`; đổi base name trong `exporter.rs` sang `<start>-<end>`; dùng cùng cơ chế cho export CSV cấu hình; test template fingerprint, `(1)`, nhiều dấu chấm, đồng thời | PASS | PASS |
| IV. Kiểm thử Bắt buộc | Unit/integration cho tính toán, tổng hợp, Excel, naming, H5, dải công thức, CSV settings (valid/lỗi/atomic replace); toàn bộ test pass mỗi phase | Ma trận test cập nhật 001 + test mới cho settings CSV, legacy JSON, H5, naming, formulas, row insertion, carousel/delete/session state; cổng `cargo test` + `npm test` + `tsc` + `bindings:check` | PASS | PASS |
| V. UI/UX Hiện đại, Nhất quán & Accessible | Tailwind/shadcn; loading/empty/error/disabled; keyboard/focus/ARIA/tương phản; xóa có nút + xác nhận, không swipe-to-delete; carousel chỉ chọn | Thiết kế lại `AppLayout`, `TimelogPage`, `SettingsPage`; `ConfirmDialog` dùng chung cho mọi xóa; carousel dùng tab/button + Embla (không gắn xóa vào kéo); form inline có label/aria-invalid/role=alert; toast + ErrorBanner; test keyboard/aria | PASS | PASS |
| VI. Cấu hình An toàn & Toàn vẹn | Export/import CSV mapping + holidays; import thay thế toàn bộ, validate đầy đủ, atomic; export round-trip | `settings_csv` service + commands validate toàn file (UTF-8 BOM, header cố định, required, format ngày, trùng, dòng trống bỏ qua); lỗi trả `CSV_IMPORT_INVALID` kèm line/column; thành công ghi atomic bằng `write_json_atomic`; export dùng `publish_unique_file` UTF-8 BOM | PASS | PASS |

**Kết luận cổng**: Không có vi phạm Hiến pháp I–VI; không cần bảng miễn trừ. Không sửa tài liệu 001.

## Project Structure

### Documentation (this feature)

```text
specs/002-ui-settings-excel-upgrade/
├── plan.md                          # Tài liệu này
├── research.md                      # Phase 0: quyết định kỹ thuật & phương án thay thế
├── data-model.md                    # Phase 1: entities, validation, migration, quan hệ
├── quickstart.md                    # Phase 1: hướng dẫn chạy test & kịch bản xác minh
├── contracts/
│   ├── tauri-commands.md            # Hợp đồng IPC commands/models/error codes mới & cập nhật
│   ├── settings-csv-contract.md     # Hợp đồng CSV mapping/holidays, validate, atomic replace
│   └── excel-output-contract.md     # Hợp đồng tên file theo kỳ, H5, công thức tổng, template
├── checklists/requirements.md       # Checklist spec hiện có (không sửa)
└── tasks.md                         # Phase 2 output (/speckit.tasks — chưa tạo)
```

### Source Code (repository root — trạng thái sau khi triển khai)

```text
src/
├── main.tsx
├── App.tsx                          # TimelogSessionProvider + RouterProvider + Toaster/Tooltip
├── routes/
│   ├── router.tsx                   # createHashRouter: /timelog, /settings (+ tab con), redirect /employees → /settings/mapping, /export → /timelog, wildcard
│   └── AppLayout.tsx                # Header gọn + NavLink chỉ Timelog/Settings + Outlet + ErrorBoundary
├── pages/
│   ├── TimelogPage.tsx              # Trang làm việc tích hợp: toolbar, file list, carousel nhân sự, bảng, export result
│   └── SettingsPage.tsx             # Sidebar trái + panel phải theo tab Mapping nhân sự / Ngày nghỉ lễ
│   (EmployeesPage.tsx, ExportPage.tsx bị xóa — thay bằng redirect)
├── components/
│   ├── ui/                          # shadcn/ui primitives: hiện có + thêm carousel.tsx (và primitive cần thiết); không logic nghiệp vụ
│   ├── common/                      # DataTable, ConfirmDialog, EmptyState, ErrorBanner, Button (tái sử dụng/cập nhật)
│   ├── files/                       # CsvDropzone, ImportedFileList, FileWarningList (tái sử dụng, chỉnh UI/aria)
│   ├── timelog/
│   │   ├── TimelogToolbar.tsx       # Mới: chọn/kéo thả CSV + khoảng ngày từ–đến + nút Export + loading/disable
│   │   ├── PersonnelCarousel.tsx    # Mới: carousel tab nhân sự dạng shadcn Carousel/Tab, nút xóa riêng
│   │   ├── PersonnelTab.tsx         # Mới: tab item (tên, active, aria-selected, nút xóa accessible)
│   │   ├── DateRangeFields.tsx      # Mới: input từ ngày/đến ngày + validate hiển thị
│   │   ├── DailySummaryTable.tsx    # Cập nhật: chỉ dữ liệu nhân sự đang chọn, vẫn luôn dạng table
│   │   ├── CategoryHoursCell.tsx
│   │   └── CommentCell.tsx
│   ├── settings/
│   │   ├── SettingsSidebar.tsx      # Mới: menu/tab trái 2 mục
│   │   ├── MappingSettingsPanel.tsx # Mới: bảng inline mapping + Save + Export/Import CSV
│   │   ├── InlineMappingTable.tsx   # Mới: dòng input inline short_name/full_name/role, thêm/xóa/xác nhận
│   │   ├── HolidaySettingsPanel.tsx # Mới: bảng inline holidays + Save + Export/Import CSV
│   │   ├── InlineHolidayTable.tsx   # Mới: dòng date + name inline, thêm/xóa/xác nhận
│   │   └── CsvTransferButtons.tsx   # Mới: Export CSV/Import CSV dùng dialog lấy đường dẫn
│   ├── report/                      # Chỉ giữ phần tái sử dụng chuyển sang timelog/common (ExportResultPanel); bỏ MonthPeriodPicker/ReportOverrideForm/HolidayEditor cũ
│   └── employees/                   # Bỏ form dialog cũ; logic inline chuyển sang components/settings/
├── context/
│   └── TimelogSessionContext.tsx    # Mở rộng state phiên: files/warnings/summaries + dateRange + selectedUser + removeUser
├── hooks/
│   ├── useTimelogFiles.ts           # Bổ sung removeUser; giữ import/remove/clear/refresh; state có thể đồng bộ với backend
│   ├── useTimelogSessionState.ts    # Mới (hoặc gộp context): dateRange, selectedUser, fallback khi user bị xóa
│   ├── useEmployeeMappings.ts       # Cập nhật cho inline table: validate client dùng constants, import/export CSV, save
│   ├── useHolidays.ts               # Mới: load/validate CRUD inline/save/import/export CSV
│   ├── useReportConfig.ts           # Cập nhật config mới (không standardDays/exportDate), export dùng period từ Timelog
│   └── useTauriCommand.ts           # Tái sử dụng
├── models/
│   ├── generated/bindings.ts        # Sinh lại bằng `npm run bindings:gen`
│   └── ui.ts                        # UiTabId = 'timelog' | 'settings'; SettingsTabId; DateRange
├── constants/
│   ├── routes.ts                    # APP_ROUTES 2 mục, SETTINGS_TABS, LEGACY_REDIRECTS, helper path
│   ├── ui.ts                        # Toàn bộ nhãn/thông điệp/error mapping (kể cả mã lỗi CSV mới)
│   ├── settings.ts                  # Mới: nhãn tab, header CSV hiển thị, placeholder, tên file gợi ý (không tọa độ Excel)
│   └── timelog.ts                   # Mới: nhãn toolbar, nhãn xóa nhân sự, thông điệp xác nhận
├── services/
│   ├── ipc.ts                       # Thêm wrapper typed cho các command mới
│   └── errorMapper.ts               # Map AppErrorCode mới
├── lib/utils.ts
└── styles/app.css                   # Cập nhật token/layer components cho layout mới (không inline style/màu cứng)

tests/
├── setup.ts
├── unit/
│   ├── components/                  # timelog components mới, settings components mới; cập nhật/loại bỏ test EmployeesPage/ExportPage cũ
│   ├── constants/ui.test.ts         # Cập nhật routes 2 mục, error code mới, không hardcode
│   ├── hooks/                       # useTimelogFiles, useEmployeeMappings, useReportConfig, useHolidays
│   └── services/                    # ipc, errorMapper cập nhật
└── integration/
    ├── routing-flow.test.tsx        # Cập nhật: /timelog, /settings, legacy redirect, giữ state
    ├── timelog-flow.test.tsx        # Cập nhật: toolbar, file list, carousel, xóa user, table theo user, date range, export
    ├── employees-flow.test.tsx      # Viết lại thành Settings > Mapping inline + save + CSV
    ├── settings-holidays-flow.test.tsx # Mới: CRUD ngày nghỉ inline, save, CSV, lỗi giữ dữ liệu
    └── export-flow.test.tsx         # Viết lại: export tích hợp trên Timelog, tên file/kỳ/result/warnings

src-tauri/
├── Cargo.toml
├── tauri.conf.json
├── resources/templates/実績稼働時間管理表_製造第二課.xlsx  # Bất biến, chỉ đọc
├── src/
│   ├── lib.rs                       # Đăng ký commands & typ mới; state session
│   ├── error.rs                     # Thêm AppErrorCode CSV_IMPORT_INVALID / CSV_EXPORT_FAILED; chi tiết lỗi CSV
│   ├── models/
│   │   ├── employee.rs              # EmployeeMapping giữ nguyên format JSON
│   │   ├── holiday.rs               # Mới: Holiday { date, name }, HolidayConfig v2 + legacy deserialize
│   │   ├── report.rs                # Cập nhật MonthlyReportConfig (bỏ standard_days, export_date), AppDefaults
│   │   ├── csv_transfer.rs          # Mới: CsvExportResult, CsvImportRowError/chi tiết lỗi
│   │   └── file.rs / timelog.rs / export.rs
│   ├── constants/
│   │   ├── export.rs                # Tên file theo 2 mốc ngày kỳ; format/gợi ý
│   │   ├── settings_csv.rs          # Mới: header short_name,full_name,role / date,name; encoding BOM; tên file gợi ý; lỗi
│   │   ├── holidays.rs              # Mới: LEGACY_HOLIDAY_NAME, version v2
│   │   ├── calendar.rs              # weekday constants, format
│   │   └── excel_layout/{summary,timesheet,dashboard,formulas}.rs # Helper SUM dải trên dòng hiện tại dùng chung
│   ├── services/
│   │   ├── holiday_store.rs         # Đọc v1/v2, CRUD add/update/delete, save validate + atomic, migration
│   │   ├── employee_store.rs        # Giữ validate/load/save; dùng chung cho CSV
│   │   ├── settings_csv.rs          # Mới: parse/validate/export CSV mapping & holiday (BOM, header, quotes/newlines, blank lines, duplicate)
│   │   ├── session_store.rs         # Thêm remove_user(user) lọc rows khỏi phiên; giữ remove_file/clear
│   │   ├── calendar.rs              # working_days là nguồn H5; bỏ validate standard_days
│   │   ├── output_naming.rs         # Tái sử dụng publish_unique_file cho Excel + CSV export
│   │   └── calendar/aggregator/csv_parser/employee_resolver/atomic_file
│   ├── excel/
│   │   ├── exporter.rs              # Base name theo period_start/end; truyền working_days; normalizer trước recalc
│   │   ├── summary_writer.rs        # H5 = calendar.working_days; bỏ config.standard_days
│   │   ├── formula_normalizer.rs    # Mới: chuẩn hóa công thức SUM trên bản sao workbook trước recalc
│   │   ├── timesheet_writer.rs / dashboard_writer.rs / recalculator.rs / xml_bridge.rs / chart_patcher.rs / template_validator.rs / workbook_utils.rs / formula_ast.rs
│   └── commands/
│       ├── timelog_commands.rs      # Thêm remove_timelog_user
│       ├── employee_commands.rs     # Thêm import_employee_mappings_csv / export_employee_mappings_csv
│       ├── holiday_commands.rs      # Mới: list/save/add/update/delete + import/export CSV
│       ├── config_commands.rs       # Giữ defaults/preview; alias get_holiday_config đọc qua holiday_store v1/v2
│       └── export_commands.rs
└── tests/
    ├── fixtures/                    # Giữ fixture cũ; thêm template_legacy_formulas.xlsx, CSV cấu hình mẫu/lỗi
    └── ... integration cập nhật + mới settings_csv_integration.rs, legacy_config_integration.rs
```

**Structure Decision**: Giữ nguyên mô hình hai tầng Tauri + React trong một repo. Frontend chỉ còn `pages/TimelogPage.tsx` và `pages/SettingsPage.tsx` (2 route chính), các trang cũ thay bằng redirect trong `routes/router.tsx`. Backend mở rộng thêm `models/holiday.rs`, `services/settings_csv.rs`, `excel/formula_normalizer.rs`, `commands/holiday_commands.rs`; toàn bộ constants nghiệp vụ (kể cả header CSV, format tên xuất, legacy holiday name) tập trung ở `src-tauri/src/constants/`; constants UI/route ở `src/constants/`.

## Kiến trúc & luồng dữ liệu

### 1. Điều hướng, layout & bảo toàn session state

- `routes/router.tsx` dùng `createHashRouter`:
  - `/` → redirect `/timelog`.
  - `/timelog` → `TimelogPage`.
  - `/settings` → `SettingsPage` với nested/redirect mặc định `/settings/mapping`; `/settings/mapping` và `/settings/holidays` hiển thị nội dung tab tương ứng (hoặc dùng query `?tab=`; chọn path con để deep-link rõ ràng).
  - `/employees` → `<Navigate to="/settings/mapping" replace />`; `/export` → `<Navigate to="/timelog" replace />`. Đây chỉ là route redirect, không render page cũ, không xuất hiện trên navigation.
  - `*` → `/timelog`.
- `constants/routes.ts` là nguồn duy nhất: `APP_ROUTES` chỉ gồm `{id:'timelog'}` và `{id:'settings'}`; `SETTINGS_TABS` gồm `mapping`, `holidays`; `LEGACY_REDIRECTS` gồm `/employees` → settings mapping, `/export` → timelog; helper `getRoutePath`/`getSettingsTabPath`.
- `AppLayout` header gọn với brand + `NavLink` 2 mục (icon + text, active state), `<Outlet />`, error boundary. Không còn link Nhân sự/Xuất báo cáo.
- **Session state**:
  - `TimelogSessionProvider` bọc `RouterProvider` trong `App.tsx` (đã có). Mở rộng value:
    - backend view: `files`, `warnings`, `summaries` (từ `useTimelogFiles`);
    - UI session: `dateRange: { start: string; end: string }` (ISO `YYYY-MM-DD`), `selectedUser: string | null`.
  - `TimelogPage` và `SettingsPage` đọc context chung; khi unmount route con, provider không unmount nên quay lại vẫn còn file/khoảng ngày/nhân sự đang chọn và dữ liệu tổng hợp.
  - Không lưu state vào localStorage bắt buộc; `get_timelog_session` chỉ rehydrate files/summaries như hiện tại; nếu WebView reload, backend session vẫn còn files/summaries, UI khôi phục; dateRange có thể khôi phục mặc định tháng hiện tại nếu chưa có.
  - Khi selectedUser không còn trong danh sách sau xóa file/xóa nhân sự → tự chọn user đầu tiên còn lại hoặc `null` → bảng hiển thị empty state rõ ràng (bảng vẫn render dạng table).

### 2. Trang Timelog (`/timelog`)

- **Toolbar tích hợp** (`TimelogToolbar`):
  - Tái sử dụng `CsvDropzone` (dialog chọn nhiều CSV + nghe `tauri://drag-drop`) đặt trong toolbar.
  - `DateRangeFields`: hai input `type="date"` (Từ ngày/Đến ngày), value lấy từ session context; validate client: bắt buộc, ISO hợp lệ, `start <= end`; lỗi hiển thị gần field + chặn Export (và có thể gọi backend `preview_report_calendar`/export để backend cũng validate `INVALID_REPORT_CONFIG`).
  - Nút Export: disabled khi đang tải/đang export/chưa có file hoặc chưa có nhân sự (hoặc bật và báo lỗi rõ ràng nếu bấm; ưu tiên disable kèm helper text/aria-describedby và kiểm tra lại trong handler). Loading state ngăn bấm lặp.
  - Export handler: đọc defaults (`getAppDefaults`), lấy holidays hiện hành từ `getHolidayConfig`/context (backend đọc Settings), dựng `MonthlyReportConfig` mới (không `standardDays`, không `exportDate`): `year/month` suy ra từ `periodStart` (hoặc giữ trong context nếu có), `periodStart`, `periodEnd`, `standardDailyHours`, `holidays`, `outputDir`, `templatePath`; gọi `previewReportCalendar` (có thể để validate/preview) rồi `exportExcelReport`. Hiển thị `ExportResultPanel` (tái sử dụng) với fileName/path/sheets/employees/recalculated/warnings. Lỗi giữ nguyên state phiên + hiện `ErrorBanner`.
  - Có thể bổ sung popover/nút phụ "Tùy chọn xuất" cho thư mục đích/template nếu cần, nhưng toolbar chính chỉ gồm đúng 3 nhóm: CSV, khoảng ngày, Export theo FR-001.
- **Danh sách file CSV** (`ImportedFileList`): tái sử dụng; mỗi file có tên, thống kê dòng/cảnh báo, badge trạng thái, nút xóa tường minh có accessible name; xóa qua `ConfirmDialog` rồi gọi `removeFile(fileId)` → backend tổng hợp lại → UI cập nhật ngay. Có nút "Xóa tất cả" qua `ConfirmDialog` như hiện tại; nếu xóa hết → empty state rỗng và Export bị vô hiệu hóa/báo lỗi.
- **Carousel nhân sự** (`PersonnelCarousel`, `PersonnelTab`):
  - Danh sách user suy ra unique từ `summaries` (giữ nguyên `User` gốc) theo thứ tự ổn định; chọn tab đặt `selectedUser` trong session context.
  - Dùng primitive shadcn/ui `carousel.tsx` (Embla) + `role="tablist"`/`role="tab"`/`aria-selected`/`aria-controls` hoặc nút tab ngữ nghĩa; hỗ trợ kéo ngang bằng chuột/cảm ứng/pad, cuộn ngang gọn trong khung (`overflow-hidden`/scroll container cố định chiều cao), nút prev/next có aria-label, bàn phím ArrowLeft/ArrowRight/Home/End chuyển tab; không có gesture swipe-to-delete.
  - Mỗi tab hiển thị tên nhân sự + nút xóa riêng (icon Trash2 + text/aria-label `Xóa <tên>`) — click nút xóa không kích hoạt chọn tab (stopPropagation), mở `ConfirmDialog` nêu rõ tên nhân sự; hủy không đổi gì; xác nhận gọi IPC `removeTimelogUser(user)` → backend lọc rows khỏi session và trả snapshot mới → UI cập nhật, chọn lại tab hợp lệ/nếu hết thì empty state. Không sửa mapping Settings, không xóa file CSV trên đĩa; nạp lại CSV/user mới xuất hiện lại.
  - Với 30+ nhân sự: carousel cuộn/ẩn gọn, không làm vỡ layout/tràn ngang trang; tab active được `scrollIntoView({ inline: 'nearest' })` (hoặc API Embla) để luôn nhìn thấy.
- **Bảng dữ liệu** (`DailySummaryTable`): luôn hiển thị dạng table (dùng `DataTable`/shadcn `Table`); lọc `summaries.filter(s => s.user === selectedUser)`; cột Ngày, 4 loại giờ, Tổng giờ, Ghi chú; sắp xếp ngày tăng dần; empty state khi không có user/không có dòng; giữ header/table semantics, `aria-label`. Không bị ẩn sau bước điều hướng.
- **Cảnh báo** (`FileWarningList`): giữ hiển thị theo file/line/field; thêm loading skeleton, nút dismiss lỗi, thông báo trạng thái rỗng/đang tải.

### 3. Trang Settings (`/settings`) & sidebar

- `SettingsPage` layout 2 cột desktop: sidebar trái (`SettingsSidebar`, `nav`/`tablist` ngữ nghĩa) gồm đúng 2 mục "Mapping nhân sự" (`/settings/mapping`) và "Ngày nghỉ lễ" (`/settings/holidays`), active state; cột phải render panel tương ứng qua `<Outlet />` hoặc route con. Màn hình hẹp hơn: sidebar co/gọn thành thanh trên nhưng vẫn là sidebar menu + nội dung; không vỡ layout.
- **Tab Mapping nhân sự** (`MappingSettingsPanel` + `InlineMappingTable`):
  - Load `listEmployeeMappings` khi mount panel; hiển thị loading skeleton/empty state.
  - Bảng inline: mỗi dòng gồm input `short_name`, `full_name`, `role` (label/aria-label theo dòng, `aria-invalid` khi lỗi); nút "+ Thêm dòng" thêm dòng trống cuối bảng; sửa trực tiếp mọi ô không popup/page mới; nút Xóa mỗi dòng mở `ConfirmDialog` tên nhân sự, xác nhận mới bỏ khỏi working list (chưa lưu bền vững tới khi Save); có thể thêm nút Hoàn tác thay đổi? Không bắt buộc.
  - Nút Save: validate client dùng `validateMappingsClient` (tập trung message constants) → nếu lỗi hiển thị per-cell + tổng hợp, không gọi IPC; nếu hợp lệ gọi `saveEmployeeMappings` (backend validate lại, trả list đã trim), cập nhật working list, xóa dirty, toast thành công; lỗi backend map theo `AppError` và giữ dữ liệu.
  - Export CSV / Import CSV (`CsvTransferButtons`): dùng `@tauri-apps/plugin-dialog` `save`/`open` chỉ để lấy đường dẫn; gọi IPC export/import; hiển thị kết quả (đường dẫn tên file có thể bị thêm `(n)`), lỗi import chi tiết dòng/cột, không thay đổi working list khi lỗi; khi import thành công thay thế toàn bộ list bằng kết quả backend chuẩn hóa, dirty=false, toast; hỏi xác nhận trước khi import nếu list hiện có thay đổi? Không bắt buộc nhưng có thể thêm cảnh báo rõ "Import sẽ thay thế toàn bộ danh sách".
  - Dirty indicator và cảnh báo khi rời trang nếu có thay đổi chưa Save (dùng `useBlocker` hoặc cảnh báo inline; quyết định trong research R3).
- **Tab Ngày nghỉ lễ** (`HolidaySettingsPanel` + `InlineHolidayTable`):
  - Load danh sách đã chuẩn hóa (v1 legacy được map sang `{date, name}` với tên mặc định); bảng inline gồm input ngày (`YYYY-MM-DD`/date input), input tên/mô tả; thêm dòng, sửa inline, xóa có `ConfirmDialog`; nút Save validate/ghi atomic qua `saveHolidays`.
  - Validation: `date` bắt buộc, đúng `YYYY-MM-DD` và ngày hợp lệ, không trùng `date`; `name` bắt buộc sau trim; lỗi per-row hiển thị rõ; backend validate lại trả `HOLIDAY_CONFIG_INVALID` kèm chi tiết nếu có.
  - Export/Import CSV với header `date,name`, cùng luồng atomic; import thay thế toàn bộ danh sách.
- **Không hardcode**: mọi label, thông điệp validation/lỗi/thành công, tên tab, placeholder, nhãn nút, tên file gợi ý nằm trong `src/constants/{ui,settings,timelog}.ts`; header CSV/format ngày/legacy name nằm trong Rust `constants/`.

### 4. Backend Tauri: models, services, commands

- **Models/bindings** (Rust là nguồn duy nhất; sinh lại `src/models/generated/bindings.ts`):
  - `EmployeeMapping` giữ nguyên `{ shortName, fullName, role }`.
  - `Holiday { date: NaiveDate, name: String }` (camelCase JSON).
  - `HolidayConfig` v2: `{ version: u32, holidays: Vec<Holiday> }`, deserializer tùy biến chấp nhận legacy `{ holidays: Vec<NaiveDate|String> }` (version mặc định 1) và v2; serialize luôn v2 (`version = 2`). Dùng `constants::holidays::{HOLIDAY_CONFIG_VERSION, LEGACY_HOLIDAY_NAME}`.
  - `MonthlyReportConfig`: bỏ `standard_days` và `export_date`; còn `year`, `month`, `period_start`, `period_end`, `standard_daily_hours`, `holidays: Vec<NaiveDate>` (hoặc danh sách ngày từ Settings), `output_dir`, `template_path`. `validate_report_config` bỏ kiểm tra `standard_days`.
  - `CsvExportResult { path: String, file_name: String }`.
  - `AppErrorCode` thêm `CSV_IMPORT_INVALID` (details là mảng `{ line, column?, field?, reason }`) và `CSV_EXPORT_FAILED`; `errorMapper.ts` + `constants/ui.ts` cập nhật đầy đủ.
- **Holiday store & CRUD** (`services/holiday_store.rs`):
  - `load_holiday_config` đọc v1/v2, trim name, sort theo date, validate ngày; legacy date → `Holiday { date, name: LEGACY_HOLIDAY_NAME }`; trùng date trong legacy dedup (giữ đầu); ngày lỗi/JSON hỏng → `HOLIDAY_CONFIG_INVALID` không ghi đè.
  - `save_holiday_config(path, config)` validate toàn bộ (date unique, name không rỗng, ngày hợp lệ), chuẩn hóa sort, ghi JSON v2 atomic (`write_json_atomic`).
  - CRUD: `add_holiday`, `update_holiday(original_date, holiday)`, `delete_holiday(date)` thao tác trên dữ liệu đã load, validate (update có thể đổi ngày nhưng không trùng ngày khác; delete không tồn tại → lỗi rõ ràng), ghi atomic toàn bộ; trả `HolidayConfig` mới.
  - Commands (`commands/holiday_commands.rs`): `list_holidays` (và giữ alias `get_holiday_config`), `save_holidays` (và alias `save_holiday_config` nếu muốn tương thích nội bộ), `add_holiday`, `update_holiday`, `delete_holiday`, `import_holidays_csv`, `export_holidays_csv`.
- **Settings CSV service** (`services/settings_csv.rs`):
  - Dùng crate `csv` + đọc bytes UTF-8 (chấp nhận BOM UTF-8; loại BOM khỏi header; UTF-8 không hợp lệ → lỗi). Header bắt buộc đúng thứ tự/đúng tên: mapping `short_name,full_name,role`; holidays `date,name`; sai/thiếu/thừa cột → lỗi kèm dòng/cột.
  - Parse theo RFC4180 (quoted comma/quote/newline); bỏ qua dòng trống hoàn toàn (mọi ô rỗng/whitespace); trim giá trị; mapping: `short_name`/`full_name` bắt buộc, `role` được rỗng, `short_name` không trùng không phân biệt hoa thường, validate tên sheet như `employee_store::validate_mappings`; holidays: `date` đúng strict `YYYY-MM-DD` + ngày tồn tại thật, `name` bắt buộc, `date` không trùng; mọi lỗi thu thập đầy đủ (hoặc fail-fast có line/column rõ ràng — chọn thu thập tối đa để UX tốt) → `CSV_IMPORT_INVALID` with details, không ghi store.
  - Import command: đọc file → validate toàn bộ → nếu hợp lệ **atomic replace** file JSON đã lưu bằng `write_json_atomic` (v2 cho holidays, giữ nguyên format mapping hiện tại) → trả danh sách chuẩn hóa. Mọi lỗi giữ nguyên dữ liệu cũ trên đĩa.
  - Export command: nhận danh sách hiện tại từ UI (`mappings`/`holidays`), validate cùng rule (không hợp lệ → `MAPPING_INVALID`/`HOLIDAY_CONFIG_INVALID`), serialize CSV UTF-8 **có BOM** (`\u{FEFF}` + bytes), header cố định, quote đúng chuẩn (kể cả newline/quote), dùng `publish_unique_file` tại thư mục đích của path người dùng chọn để không ghi đè (thêm `(1)`... nếu trùng), trả `CsvExportResult`.
  - Commands: `import_employee_mappings_csv(path)`, `export_employee_mappings_csv(path, mappings)`, `import_holidays_csv(path)`, `export_holidays_csv(path, holidays)`.
- **Timelog session**:
  - `SessionStore::remove_user(user: &str) -> TimelogSessionView`: lọc bỏ các `TimelogRow` có `user == user` khỏi mọi `ParsedFile.rows`, cập nhật lại `FileEntry.valid_row_count`/`row_count`? Giữ `row_count`/metadata file nhưng valid_row_count phải phản ánh số dòng còn trong phiên (hoặc giữ nguyên metadata gốc và tổng hợp dựa trên rows — cần thống nhất: cập nhật `valid_row_count` theo rows còn lại để UI không hiển thị sai); giữ danh sách file; build snapshot tổng hợp lại. Nạp lại CSV tạo rows mới nên user xuất hiện lại.
  - Command `remove_timelog_user(user: String) -> TimelogSessionView`; export command đọc snapshot backend nên tự động loại user đã xóa.
  - `export_excel_report` đọc mapping + holidays: hiện tại frontend gửi `config.holidays` (nguồn từ Settings); giữ contract này, đảm bảo Timelog lấy holidays mới nhất từ Settings trước khi export (đọc `get_holiday_config`) để FR-020/Edge case "thay đổi sau khi mở ứng dụng" đúng.
- **Employee store**: giữ nguyên `employee_mappings.json` array camelCase; dùng chung validate; thêm command CSV gọi `settings_csv`.

### 5. Xuất Excel: tên file, H5, công thức, template & fixture

- **Tên file theo khoảng ngày kỳ** (`excel/exporter.rs`, `constants/export.rs`):
  - Thêm hằng/helper `output_file_name(period_start, period_end)` tạo `{OUTPUT_BASE_STEM}-{start:%Y%m%d}-{end:%Y%m%d}.{OUTPUT_EXTENSION}` (dùng `OUTPUT_DATE_CHRONO_FORMAT`), ví dụ `実績稼働時間管理表_製造第二課-20261214-20261218.xlsx`.
  - `publish_unique_file` giữ nguyên thuật toán hậu tố `(1)`, `(2)`... trước `.xlsx`, chống ghi đè/đồng thời/nhiều dấu chấm.
  - Bỏ `export_date` khỏi `MonthlyReportConfig`; không còn ngày hiện tại trong tên file.
- **H5 theo ngày làm việc thật** (`summary_writer.rs`, `calendar.rs`):
  - `write_summary` nhận `calendar` (hoặc `working_days`) và ghi `H5 = calendar.working_days` (số Thứ 2–Thứ 6 trong kỳ trừ ngày lễ; ngày lễ cuối tuần không trừ hai lần vì calendar chỉ đếm ngày Thứ 2–Thứ 6; mọi ngày đều nghỉ → 0).
  - Bỏ hoàn toàn `standard_days` khỏi model/validate/UI; không còn đường ghi đè `H5`. `D{r}` vẫn `=$H$5*$C$5-<leave>` (`summary_d_formula` giữ nguyên), `leave_hours` vẫn tính theo `standard_daily_hours` đồng bộ `C5`.
- **Công thức tổng dạng đến dòng trên dòng hiện tại**:
  - Trong `constants/excel_layout/formulas.rs`, chuẩn hóa helper dùng chung: `sum_above_formula(column, first_data_row, total_row)` → `=SUM({col}{first}:{col}{total_row-1})`; `summary_total_sum_formula` dùng `SUMMARY_FIRST_EMPLOYEE_ROW`; `timesheet_total_sum_formula` dùng `TIMESHEET_FIRST_DAY_ROW`; `summary_total_m_formula`/`dashboard_team_alert_formula` dùng range kết thúc `total_row-1`. Không có dải cố định kiểu `=SUM(D6:D28)` hay `D6:D49` trong mã sinh công thức.
  - Thêm `excel/formula_normalizer.rs`: sau khi writers dựng workbook (trên bản sao bộ nhớ), quét các sheet `実績稼働時間` và `TimeSheet_*`; với các ô công thức `SUM(...)` nằm ở dòng tổng (Summary total row `9+N`, TimeSheet total row `6+số ngày`), parse range và viết lại thành `SUM(col{firstData}:col{row-1})`; đồng thời chuẩn hóa các tham chiếu cố định sót lại trong template (nếu có) tại các vùng do template kiểm soát; chạy trước `recalculate_workbook`. Với template hiện tại, writers đã ghi đè các ô chính, normalizer là lớp bảo đảm bổ sung.
  - `recalculator` đã hỗ trợ `SUM` range động và cross-sheet; bổ sung test xác nhận sau khi chèn thêm/bớt dòng dữ liệu (mô phỏng workbook/range mở rộng) giá trị tổng đúng và không có ô lỗi; giữ `calcPr@fullCalcOnLoad="1"` và ghi cache `<v>`.
- **Template gốc & fixture**:
  - **Không ghi/không sửa** `src-tauri/resources/templates/実績稼働時間管理表_製造第二課.xlsx` và `src-tauri/tests/fixtures/template_standard.xlsx`; exporter chỉ đọc bytes, thao tác trên `Workbook` trong bộ nhớ, publish file mới. Test fingerprint/template hash trước–sau.
  - Thêm fixture `src-tauri/tests/fixtures/template_legacy_formulas.xlsx` (bản sao có cố tình chứa `=SUM(D6:D28)`/`=SUM(D9:D28)` và tham chiếu cũ) để test `formula_normalizer` và chứng minh template lỗi thời vẫn xuất ra công thức động đúng. Giữ fixture CSV cũ; thêm CSV cấu hình test (`mappings_valid.csv`, `mappings_invalid_*.csv`, `holidays_valid.csv`, legacy/new JSON fixtures).
  - Giữ cơ chế `template_validator` kiểm tra sheet/ô neo/`C5>0`/`M5>0`; không phụ thuộc nội dung công thức mẫu trong template.

### 6. Tương thích dữ liệu cũ & migration

| Dữ liệu cũ | Hiện tại | Kế hoạch |
|---|---|---|
| `employee_mappings.json` | Mảng JSON camelCase `[{shortName, fullName, role}]` | Giữ nguyên schema; `load_mappings` đọc trực tiếp; không cần migration; save vẫn ghi cùng format atomic |
| `holiday_config.json` v1 | `{"holidays":["2026-11-03", ...]}` | Reader nhận cả string và object; string → `Holiday { date, name: LEGACY_HOLIDAY_NAME }`; sort/dedup; lần ghi kế tiếp (Save/CRUD/Import) tự nâng lên v2 `{version:2, holidays:[{date,name}]}` atomic; không ghi tự động khi chỉ đọc để tránh mất dữ liệu |
| `settings` CSV cũ (nếu có) | Chưa có | Schema mới cố định; round-trip export/import; không hỗ trợ parse CSV legacy khác header (báo lỗi rõ ràng) |
| Dữ liệu phiên | Trong bộ nhớ | Không cần migration; state UI mở rộng; backend session vẫn tương thích `TimelogSessionView` (thêm command remove user) |

Không migration phá hủy: mọi lỗi đọc file cũ/hỏng trả `CONFIG_IO_ERROR`/`HOLIDAY_CONFIG_INVALID` và **không ghi đè** file.

## Chiến lược kiểm thử (bắt buộc theo Hiến pháp IV)

Toàn bộ test hiện có của 001 phải tiếp tục pass sau khi cập nhật kỳ vọng do thay đổi spec (không xóa test hợp lệ, không skip không lý do).

### A. Rust unit tests (colocated trong module)

- `constants/export.rs`: tên file theo `period_start`/`period_end` (`YYYYMMDD-YYYYMMDD`), format ngày; không còn dùng `exportDate`.
- `constants/excel_layout/formulas.rs`: `summary_total_sum_formula`/`timesheet_total_sum_formula` dùng `first..total-1` cho nhiều `N`; helper mới; test không chứa range cố định; `H5`/`D` formula builders giữ nguyên; `D9` `=$H$5*$C$5-<leave>`.
- `services/calendar.rs`: bỏ test `standard_days`; `working_days` là nguồn `H5` (kỳ có cuối tuần, lễ trong tuần, lễ trùng cuối tuần, nhiều lễ, toàn kỳ nghỉ → 0); `build_calendar` vẫn giữ ngày lễ trong lưới TimeSheet.
- `services/holiday_store.rs`: đọc legacy v1 (dates only) → entries tên mặc định, sort/dedup; đọc v2 round-trip; save chuẩn hóa/validate/atomic không để lại temp; CRUD add/update/delete (thành công, trùng ngày, rỗng tên, ngày sai, xóa không tồn tại); file hỏng không bị ghi đè.
- `services/settings_csv.rs`: parse/export mapping & holiday: UTF-8 BOM, header đúng/sai/thứ tự, thiếu/thừa cột, quoted comma/quote/newline, dòng trống bỏ qua, required fields, `role` rỗng, trùng `short_name` không phân biệt hoa thường, trùng `date`, ngày sai format/không tồn tại, encoding lỗi; lỗi `CSV_IMPORT_INVALID` kèm line/column; export round-trip; export không ghi đè (dùng `publish_unique_file`).
- `services/employee_store.rs`: giữ toàn bộ test cũ; thêm test save atomic/replace toàn bộ và validate không đổi.
- `services/session_store.rs`: `remove_user` loại rows của user khỏi tổng hợp, file list giữ nguyên, user khác không đổi, xóa hết user → summaries rỗng; import lại file có user → xuất hiện lại; `remove_file`/clear không đổi hành vi.
- `excel/summary_writer.rs`/`exporter.rs`/`formula_normalizer.rs`/`recalculator.rs`: H5 ghi `working_days`; formula normalizer viết lại `=SUM(D6:D28)` → `=SUM(D6:D{total-1})`; recalc giá trị đúng; template không đổi.

### B. Rust integration tests (`src-tauri/tests/`)

- **Cập nhật test 001 bị ảnh hưởng**:
  - `export_integration.rs`: tên file `...-20261214-20261218.xlsx`; `H5` = 4 khi kỳ 12/14–12/18 có lễ 12/16, = 5 khi không lễ; bỏ `standard_days`; `D9 = $H$5*$C$5-6`; dòng tổng `SUM(D9:D10)`/`SUM(D6:D10)`; test chèn thêm dòng/vượt khung vẫn dynamic; template fingerprint không đổi; test fixture nhiều nhân sự (`H5` = working_days, tên file theo kỳ); xuất lần 2 ra `...-20261214-20261218(1).xlsx`.
  - `app_flow_integration.rs`: cập nhật config (không `standard_days`/`export_date`), tên file theo kỳ, H5 = `calendar.working_days` (4 khi có lễ 12/16), xuất lần 2 `(1)`.
  - `export_naming_integration.rs`: tên mẫu theo khoảng ngày; vẫn test `(1)`, `(2)`, nhiều dấu chấm, concurrent, thư mục thiếu.
  - `calendar_holiday_integration.rs`: cập nhật config bỏ `standard_days`; xác nhận `working_days`/`holiday_days`; H5 mapping.
  - `performance_integration.rs`: cập nhật config; vẫn đo import/aggregate/export.
  - `recalculator_integration.rs`: bổ sung/khẳng định công thức `SUM` dải động, H5, thêm/bớt dòng, giá trị cache đúng, không ô lỗi.
  - `constants_guard_integration.rs`: mở rộng chuỗi cấm kiểm tra header CSV cấu hình/tên file/format ngày không hardcode ngoài `constants/`.
- **Test mới**:
  - `settings_csv_integration.rs`: import/export mapping + holiday hợp lệ (round-trip, UTF-8 BOM kiểm tra bytes, header), import thay thế toàn bộ list, import lỗi (sai header, thiếu field, trùng, date sai, quoted multiline) giữ nguyên file JSON & danh sách cũ; export khi file đích tồn tại tạo `(1)` không ghi đè; CRUD holiday persist/reload.
  - `legacy_config_integration.rs`: đọc `employee_mappings.json` format cũ + `holiday_config.json` v1 dates-only; hiển thị đúng; sau save → v2; lỗi JSON hỏng không ghi đè.
  - `formula_normalizer_integration.rs` (hoặc trong export_integration): fixture `template_legacy_formulas.xlsx` chứa range cố định; xuất ra công thức dạng `SUM(D6:D{total-1})`, recalc đúng, không còn `D6:D28`.
  - `template_immutability_test`: hash `resources/templates/...` và fixture `template_standard.xlsx` trước/sau export trùng nhau.

### C. Frontend unit tests (Vitest)

- `tests/unit/constants/ui.test.ts`: cập nhật `APP_ROUTES` chỉ 2 mục, route cũ chỉ là redirect; mọi `AppErrorCode`/`WarningCode` mới có message; constants frontend không chứa tên sheet/tọa độ Excel; header CSV không hardcode ngoài constants (nếu định nghĩa label hiển thị).
- Hooks: `useTimelogFiles` (import/remove/clear/refresh/removeUser, lỗi IPC, fallback), `useEmployeeMappings` (inline mutations, save validate client, lỗi backend, import/export CSV state), `useHolidays` (mới: load legacy/new, inline add/update/delete, validate date/trùng/rỗng, save, import/export, lỗi giữ list), `useReportConfig` (config không `standardDays`/`exportDate`, validate period, gọi preview/export).
- Components: `TimelogToolbar` (date validation/disable/loading), `PersonnelCarousel` (render nhiều tab, chọn tab, xóa mở confirm, không xóa khi kéo/keyboard, aria), `DailySummaryTable` (chỉ user đang chọn, empty), `InlineMappingTable` / `InlineHolidayTable` (inline edit/add/delete confirm, field errors, accessibility), `SettingsSidebar` (2 tab, active), `CsvTransferButtons` (gọi dialog lấy path, hiển thị lỗi/kết quả).
- `services/ipc.test.ts`, `errorMapper.test.ts`: wrapper command mới, mã lỗi mới.

### D. Frontend integration tests (hash router + mock IPC)

- `routing-flow.test.tsx` (cập nhật):
  - `/` → `/timelog`; NavLink chỉ Timelog/Settings (không còn link Nhân sự/Xuất báo cáo); `/settings` → tab Mapping mặc định; chuyển `/timelog` ↔ `/settings/mapping` ↔ `/settings/holidays`.
  - `/employees` → `/settings/mapping` (không render EmployeesPage cũ); `/export` → `/timelog` (không render ExportPage cũ); unknown → `/timelog`.
  - Nạp CSV ở `/timelog`, chọn khoảng ngày, chọn nhân sự → sang Settings rồi quay lại → danh sách file, cảnh báo, tổng hợp, khoảng ngày, tab nhân sự vẫn còn; `getTimelogSession` không bị gọi lại/reset ngoài rehydrate lần đầu.
- `timelog-flow.test.tsx` (cập nhật): toolbar gọn (CSV/date range/Export), nạp nhiều CSV, danh sách file có nút xóa + confirm xóa → gọi `removeTimelogFile` và bảng cập nhật; xóa hết → empty + Export disabled; carousel 30+ user không vỡ layout, chọn tab cập nhật bảng đúng user; nút xóa nhân sự + confirm gọi `removeTimelogUser`, hủy không đổi; nạp lại CSV sau khi xóa user → user xuất hiện lại (mock snapshot); kéo ngang không gọi xóa; keyboard chuyển tab; date range không hợp lệ chặn Export và hiển thị lỗi; Export gửi đúng `periodStart`/`periodEnd`, không gửi `standardDays`/`exportDate`, hiển thị fileName `(n)` + warnings.
- `employees-flow.test.tsx` (viết lại): `/settings/mapping` inline thêm/sửa/xóa + confirm + Save → `saveEmployeeMappings` được gọi với list trim, persist sau remount; validation lỗi rỗng/trùng/ký tự sheet hiển thị tại dòng/cột, không gọi save; Export CSV gọi dialog save + IPC, hiển thị tên file có `(n)`; Import CSV hợp lệ thay thế toàn bộ list; Import lỗi báo chi tiết dòng/cột, giữ nguyên list cũ.
- `settings-holidays-flow.test.tsx` (mới): `/settings/holidays` load danh sách (mock v2/legacy), thêm/sửa inline, xóa confirm, Save; validation date/name/trùng; Export/Import CSV round-trip, lỗi giữ nguyên; chuyển tab không mất dữ liệu chưa Save? (tùy behavior chốt trong research — test đúng hành vi đã chọn).
- `export-flow.test.tsx` (viết lại): không còn `/export`; trên `/timelog` sau khi nạp CSV + chọn kỳ + Export thành công, hiển thị `ExportResultPanel` (fileName, sheets, employees, recalculatedCells, warning `UNMAPPED_EMPLOYEE`), lỗi `NO_EMPLOYEES_IN_PERIOD`/`INVALID_REPORT_CONFIG` giữ state phiên, kiểm tra export dùng đúng kỳ đã chọn và không có trang riêng.

### E. Ma trận đối chiếu test 001 bị ảnh hưởng

| Nhóm test 001 | Ảnh hưởng | Hành động |
|---|---|---|
| Routing/state (`routing-flow.test.tsx`, `timelog-flow.test.tsx`) | Bỏ `/employees`, `/export`; còn `/timelog`, `/settings`; state mở rộng | Cập nhật kỳ vọng route/redirect/session; thêm carousel/remove user/date range |
| Employees (`employees-flow.test.tsx`, `employees.test.tsx`, `useEmployeeMappings.test.ts`) | Chuyển thành tab Settings inline, bỏ dialog/page cũ | Viết lại flow/component test; giữ test validate/save/persist và bổ sung CSV |
| Export (`export-flow.test.tsx`, `report.test.tsx`, `useReportConfig.test.ts`) | Chuyển vào Timelog; bỏ `standardDays`/`exportDate`; thêm output theo kỳ | Viết lại integration + unit hook/component |
| Export naming (`export_naming_integration.rs`, unit `output_naming`, `export_integration`, `app_flow_integration`) | Tên file đổi sang `<start>-<end>` | Cập nhật assertions; giữ test `(1)`, nhiều dấu chấm, concurrent |
| H5 (`export_integration`, `calendar_holiday_integration`, calendar unit) | Bỏ override `standard_days`; H5 = working_days | Cập nhật tests + thêm lễ cuối tuần/toàn kỳ nghỉ |
| Formulas (`formulas.rs` unit, `export_integration`, `recalculator_integration`) | Đảm bảo dạng `SUM(first:row-1)`, thêm normalizer | Giữ/cập nhật test dải động + thêm row insert/bớt dòng & fixture legacy |
| Models/constants (`models/report.rs`, `constants/export.rs`, `constants_guard`) | Đổi config, thêm constants mới | Cập nhật unit tests và guard |
| Performance (`performance_integration`) | Config đổi | Cập nhật constructor; giữ ngưỡng SC-002 |

**Cổng chất lượng theo phase**: mỗi phase chỉ hoàn tất khi unit + integration test liên quan đã viết, chạy và pass (`cargo test`, `npm test`, `npx tsc --noEmit`, `npm run bindings:check`); không bỏ qua test không có lý do ghi nhận.

## Phase 0 & Phase 1 Outputs

- **Phase 0** — [research.md](./research.md): chốt các quyết định về routing/session, carousel & UI accessible, inline settings + hành vi Save/Import/Export CSV, legacy JSON compatibility/migration, chiến lược template/fixture/formula normalizer, H5/naming, testing. Không còn `NEEDS CLARIFICATION`.
- **Phase 1** — [data-model.md](./data-model.md): entities/fields/validation/state/migration mới (Holiday, HolidayConfig v1/v2, MonthlyReportConfig cập nhật, `CsvExportResult`, session UI, validation rules); [contracts/tauri-commands.md](./contracts/tauri-commands.md), [contracts/settings-csv-contract.md](./contracts/settings-csv-contract.md), [contracts/excel-output-contract.md](./contracts/excel-output-contract.md): hợp đồng IPC, CSV cấu hình và Excel xuất; [quickstart.md](./quickstart.md): hướng dẫn chạy test và kịch bản xác minh đầu-cuối 002.

## Complexity Tracking

Không có vi phạm hiến pháp cần miễn trừ.

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| (không có) | — | — |
