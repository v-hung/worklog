# Implementation Plan: Tổng hợp Timelog CSV & Xuất Báo cáo Excel theo Template

**Branch**: `001-timelog-excel-report` | **Date**: 2026-12-17 | **Spec**: [spec.md](./spec.md)

**Note**: Kế hoạch kỹ thuật chi tiết cho ứng dụng desktop **Tauri v2 (Rust backend) + ReactJS/TypeScript (frontend)**. Mọi quyết định kỹ thuật trong tài liệu này tuân thủ [constitution.md](../../.specify/memory/constitution.md) v1.2.0.

## Summary

Ứng dụng cho phép người dùng nạp nhiều tệp `timelog.csv`, tổng hợp giờ làm theo từng nhân sự/ngày/4 loại công việc (`主業務`, `サポート作業`, `作業待ち`, `残業`), quản lý map nhân sự (tên viết tắt, tên thật, vai trò) và xuất báo cáo Excel theo tháng từ template `実績稼働時間管理表_製造第二課.xlsx`.

Cách tiếp cận kỹ thuật:

- **Backend Rust (`src-tauri/`)** chịu trách nhiệm đọc/ghi tệp, parse CSV, tổng hợp dữ liệu, tính lịch làm việc/ngày lễ, dựng và tính lại công thức Excel, ghi tệp an toàn. Frontend chỉ hiển thị, quản lý trạng thái UI và gọi Tauri commands đã có kiểu dữ liệu.
- **Một nguồn chân lý duy nhất** cho model/enum/constant nằm ở Rust (`src-tauri/src/models`, `src-tauri/src/constants`). Hợp đồng TypeScript cho frontend được sinh tự động từ Rust, không sao chép chuỗi nghiệp vụ hay tọa độ Excel sang frontend.
- **Biến đổi template theo hướng bảo toàn**: dùng thư viện đọc/ghi XLSX kết hợp lớp vá gói OOXML (`zip` + `quick-xml`) để giữ nguyên style, merge, conditional formatting và đặc biệt là biểu đồ trên `集計_Dashboard`; mọi thao tác chèn dòng, merge, tô xám và cập nhật công thức đi qua các helper an toàn.
- **Tính lại công thức trong tiến trình (in-process)**: dựng đồ thị phụ thuộc giữa `TimeSheet_*` → `実績稼働時間` → `集計_Dashboard`, đánh giá công thức theo whitelist hàm của template, ghi giá trị cache vào tệp, bật cờ `fullCalcOnLoad` và từ chối xuất nếu gặp công thức không hỗ trợ.
- **Không bao giờ ghi đè**: đặt tên hậu tố `(1)`, `(2)`, ... với cơ chế giữ chỗ tệp nguyên tử (`create_new`/hard-link), kiểm thử cả tên nhiều dấu chấm, đã tồn tại `(1)` và xuất đồng thời.
- **Điều hướng SPA trong Tauri WebView**: dùng `react-router-dom` (React Router v7) với hash router (`createHashRouter`/`HashRouter`) thay cho BrowserRouter/History API vì Tauri phục vụ frontend qua custom protocol, không có server fallback khi tải lại hoặc mở route sâu. Router và layout route đặt trong `src/routes/` (`routes/router.tsx`, `routes/AppLayout.tsx`); root layout `AppLayout` chứa header, điều hướng `NavLink` và `<Outlet />`; danh sách file CSV đã nạp, cảnh báo và kết quả tổng hợp được giữ trong `TimelogSessionProvider` đặt ở cấp trên router (và backend `SessionStore` vẫn là nguồn chân lý để rehydrate), nên chuyển qua lại giữa màn hình Timelog/Nhân sự/Xuất báo cáo không làm mất phiên làm việc.
- **Styling & UI components chuẩn**: dùng **Tailwind CSS** (v4, entry `src/styles/app.css` + plugin Vite `@tailwindcss/vite`) làm hệ thống styling mặc định và **shadcn/ui** (Radix UI primitives + `cva` + `cn()` từ `src/lib/utils.ts`, cấu hình `components.json`) cho UI primitive. Các primitive chuẩn (Button, Input, Label, Select, Dialog, Table, Card, Badge, Tabs, Toast/Sonner...) đặt tách riêng tại `src/components/ui/`, không chứa logic nghiệp vụ; component nghiệp vụ ở `src/components/*` và `src/pages/*` compose từ các primitive này. Theme/token tập trung bằng CSS variables trong `src/styles/app.css`.

## Technical Context

**Language/Version**: Rust stable (edition 2021, MSRV theo Tauri v2) cho backend; TypeScript 5.x + React 18/19 (Vite) cho frontend.

**Primary Dependencies**:
- Frontend: `react`, `react-dom`, `react-router-dom` (v7, dùng `createHashRouter`/`HashRouter` cho Tauri WebView), `tailwindcss` v4 + `@tailwindcss/vite`, shadcn/ui (CLI khởi tạo primitive, Radix UI, `class-variance-authority`, `clsx`, `tailwind-merge`, `lucide-react`), `@tauri-apps/api`, `@tauri-apps/plugin-dialog`, `@tauri-apps/plugin-fs` **không dùng để đọc/ghi trực tiếp tệp nghiệp vụ**, `vite`, `typescript`, `vitest`, `@testing-library/react`.
- Backend (Rust): `tauri` v2, `serde`/`serde_json`, `specta` + `tauri-specta` (sinh binding TypeScript có kiểu), `csv`, `encoding_rs`, `chrono`, `uuid`, `thiserror`, `umya-spreadsheet` (thao tác workbook), `zip` + `quick-xml` (vá OOXML cho chart/drawing và giá trị cache công thức), `formulas` hoặc parser công thức nội bộ cho whitelist hàm template, `tempfile` (test và ghi tệp tạm).

**Storage**:
- Tệp cấu hình JSON trong thư mục app config của Tauri (`app_config_dir()`): `employee_mappings.json` (map nhân sự) và `holiday_config.json` (danh sách ngày lễ). Ghi nguyên tử qua tệp tạm + đổi tên.
- Phiên làm việc (danh sách tệp CSV đã nạp, dữ liệu parse, kết quả tổng hợp) lưu trong bộ nhớ backend (`AppState` với `Mutex`), không cần cơ sở dữ liệu.
- Template Excel nằm ngoài ứng dụng hoặc trong resource mặc định; **chỉ đọc**, không bao giờ sửa đổi.

**Testing**:
- Rust: `cargo test` (unit test trong module + integration test trong `src-tauri/tests/`) với fixture CSV, fixture template Excel, thư mục tạm `tempfile`.
- Frontend: `vitest` + `@testing-library/react` cho hooks/validation/IPC adapter (mock `invoke`).
- Kiểm thử bắt buộc theo Hiến pháp IV: parser CSV, aggregator, calendar/holiday, exporter, quy tắc hậu tố tên tệp, recalculator.

**Target Platform**: Desktop offline trên Windows 10/11 (WebView2), kiến trúc Tauri v2; không phụ thuộc Microsoft Excel hay LibreOffice khi chạy hoặc khi test.

**Project Type**: Desktop application (Tauri + ReactJS/TypeScript), backend Rust + frontend React trong cùng repository.

**Performance Goals**: Đáp ứng SC-001: với 10 nhân sự và ≥3 tệp CSV trong tháng, thao tác thêm/xóa tệp cập nhật tổng hợp trên UI trong < 2 giây; xuất báo cáo Excel hoàn tất trong vài giây trên máy deskstop thông thường.

**Constraints**:
- Offline hoàn toàn, không gọi mạng; không ghi đè hoặc xóa tệp đã tồn tại trong mọi trường hợp (kể cả đồng thời, tên nhiều dấu chấm).
- Frontend không truy cập filesystem trực tiếp ngoài cơ chế Tauri (dialog/drag-drop lấy đường dẫn, backend đọc/ghi).
- Không hardcode chuỗi trạng thái, tên loại công việc, tên sheet, tọa độ hàng/cột/ô Excel ngoài module `constants/`.
- Mọi công thức phải được tính lại trước khi lưu; không để lại lỗi công thức hoặc tham chiếu sai.
- Cấu trúc code modular rõ ràng: models/types, constants/enums, services/parsers, excel/exporter, routes, pages, components/ui (primitive shadcn/ui), components nghiệp vụ, hooks, context và lib.
- Định tuyến dùng React Router hash-based (`createHashRouter`/`HashRouter`) phù hợp Tauri WebView; router/layout route đặt ở `src/routes/`, path/label tập trung ở `src/constants/routes.ts`; state phiên CSV đã nạp phải tồn tại xuyên suốt khi chuyển trang (không phụ thuộc state cục bộ của page bị unmount).
- Styling dùng Tailwind CSS làm mặc định (token/theme tập trung ở `src/styles/app.css`); UI primitive chuẩn dùng shadcn/ui tách riêng tại `src/components/ui/` (không chứa logic nghiệp vụ), component nghiệp vụ compose từ primitive; hạn chế CSS tùy biến/inline style ngoài giá trị động thực sự cần thiết; giữ accessibility theo Radix (keyboard, focus, ARIA).
- Xử lý được tiếng Nhật, UTF-8/UTF-8 BOM, dấu phẩy/xuống dòng trong ô CSV có ngoặc kép.

**Scale/Scope**: Báo cáo tháng/kỳ tùy chỉnh (28–31 ngày, có thể 5–6 tuần), hàng chục nhân sự trở lên (vượt số dòng mẫu phải chèn thêm dòng), nhiều tệp CSV trong một phiên; 3 trang UI chính được định tuyến bằng React Router hash (`/timelog` mặc định, `/employees`, `/export`) trong layout chung và các component dùng chung.

**Quyết định làm rõ quan trọng về lịch/hiển thị ngày lễ**: Template `TimeSheet_` có tối đa 5 ngày/tuần (Thứ 2–Thứ 6). Kế hoạch chốt: lưới ngày của mỗi tuần gồm các ngày **Thứ 2–Thứ 6** trong kỳ (bỏ Thứ 7/Chủ nhật); ngày lễ rơi vào Thứ 2–Thứ 6 vẫn có hàng trong lưới cho đáp ứng FR-016, được đánh dấu `is_holiday=true`, tô màu nền phân biệt `A:M` trừ cột `B`, để trống giờ/comment (kể cả khi CSV có dữ liệu ngày đó), **không tính vào ngày làm việc, không tính giờ nghỉ thiếu và không cộng vào các ô tổng**. Quyết định này được ghi rõ trong [research.md](./research.md) (R6).

**Quyết định làm rõ quan trọng về giờ/ngày chuẩn (I2)**: `standard_daily_hours` (mặc định `8.0`, bắt buộc `> 0`) là chuẩn duy nhất dùng cho cả tính `leave_hours` (`max(0, standard_daily_hours - tổng_giờ_ngày)`) lẫn công thức cột D (`=$H$5*$C$5-{leaveHours}`); khi xuất, giá trị này MUST đồng bộ với ô `C5` của template nếu có (dùng `C5` hợp lệ hoặc ghi `standard_daily_hours` vào `C5`) để công thức Excel và phép tính trong backend cùng một chuẩn.

**Quyết định làm rõ quan trọng về ánh xạ nhân sự (I3)**: Khi tổng hợp và hiển thị log, backend/UI MUST giữ nguyên `User` gốc từ CSV (không thay bằng `short_name`/`role`). Việc tra cứu `EmployeeMapping` theo `User` gốc chỉ thực hiện khi xuất báo cáo để lấy `short_name` (tên sheet `TimeSheet_<short_name>`, ô tên nhân sự) và `role` (cột vai trò/C).

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Nguyên tắc / Cổng | Yêu cầu | Cách đáp ứng trong kế hoạch | Trạng thái trước Phase 0 | Trạng thái sau Phase 1 |
|---|---|---|---|---|
| I. Tauri + ReactJS/TypeScript (NON-NEGOTIABLE) | Tauri backend Rust + frontend React/TS + Tailwind CSS/shadcn UI; xử lý CSV/Excel nặng và file IO ở Rust; giao tiếp qua typed Tauri commands; frontend không đọc/ghi fs trực tiếp; định tuyến React Router hash trong `src/routes/` và giữ state phiên CSV khi chuyển trang | Toàn bộ parser/aggregator/calendar/exporter/recalculator nằm ở `src-tauri/src`; frontend chỉ gọi `invoke` qua `src/services/ipc.ts`; kiểu hợp đồng sinh từ Rust bằng `tauri-specta`, một nguồn duy nhất; `routes/router.tsx` dùng `createHashRouter` + `routes/AppLayout.tsx` điều hướng 3 màn hình, `TimelogSessionProvider` giữ state file CSV/cảnh báo/tổng hợp ở cấp trên router và rehydrate từ `get_timelog_session`; styling bằng Tailwind, primitive shadcn/ui ở `src/components/ui/` | PASS | PASS |
| II. Kiến trúc Modular & Nguồn chân lý Duy nhất | Tách models/types, constants/enums, services/parsers, excel/exporter, routes, pages, components/ui (primitive shadcn/ui); không hardcode chuỗi trạng thái/loại việc/tên sheet/tọa độ | Cây thư mục chi tiết ở phần dưới; `src-tauri/src/constants/` là nơi duy nhất chứa tên sheet, nhãn 4 loại tiếng Nhật, tên trạng thái, tọa độ ô/hàng/cột/merge/chart/formula builders; frontend chỉ có UI constants; đường dẫn route tập trung ở `src/constants/routes.ts`, router/layout ở `src/routes/`, primitive UI ở `src/components/ui/`, state phiên ở `src/context/`; theme/token Tailwind tập trung ở `src/styles/app.css` | PASS | PASS |
| III. An toàn File Xuất Excel | Không ghi đè; hậu tố `(1)`, `(2)`... trước phần mở rộng; an toàn cả khi đồng thời/nhiều dấu chấm | `services/output_naming.rs` + `excel/exporter.rs` dùng thuật toán giữ chỗ nguyên tử `create_new`/hard-link trong thư mục đích; kiểm thử riêng cho `(1)` sẵn có, tên nhiều dấu chấm, đa luồng | PASS | PASS |
| IV. Kiểm thử Bắt buộc | Unit/integration test cho tính toán, tổng hợp, xuất Excel, quy tắc hậu tố; toàn bộ test pass trước khi xong phase | Ma trận kiểm thử chi tiết cho CSV parser, aggregator, calendar/holiday, Excel exporter, recalculator, output naming; fixture template Excel và CSV; cổng chất lượng mỗi phase | PASS | PASS |

**Kết luận cổng**: Không có vi phạm hiến pháp; không cần bảng miễn trừ (Complexity Tracking để trống).

## Project Structure

### Documentation (this feature)

```text
specs/001-timelog-excel-report/
├── plan.md                          # Tài liệu này
├── research.md                      # Phase 0: quyết định kỹ thuật & phương án thay thế
├── data-model.md                    # Phase 1: entities, fields, validation, quan hệ
├── quickstart.md                    # Phase 1: hướng dẫn chạy & kịch bản xác minh
├── contracts/
│   ├── tauri-commands.md            # Hợp đồng Tauri IPC commands + kiểu dữ liệu + mã lỗi
│   ├── csv-input-contract.md        # Hợp đồng CSV đầu vào & phân loại/tổng hợp
│   └── excel-template-contract.md   # Hợp đồng template, tọa độ ô, công thức, chart, đặt tên
├── checklists/
│   └── requirements.md              # Checklist chất lượng spec hiện có
└── tasks.md                         # Phase 2 output (/speckit.tasks - chưa tạo)
```

### Source Code (repository root)

```text
src/                                   # Frontend ReactJS + TypeScript (Vite)
├── main.tsx                           # Mount React root, render <App />
├── App.tsx                            # Bọc TimelogSessionProvider + render RouterProvider (từ routes/router.tsx)
├── routes/
│   ├── router.tsx                     # createHashRouter: AppLayout + 3 route, index redirect, wildcard fallback
│   └── AppLayout.tsx                  # Layout route: header, NavLink, <Outlet />, error boundary
├── pages/                             # Component cấp trang gắn với route
│   ├── TimelogPage.tsx                # Route /timelog: nạp/xóa CSV, xem tổng hợp theo nhân sự/ngày, cảnh báo
│   ├── EmployeesPage.tsx              # Route /employees: CRUD map nhân sự & lưu
│   └── ExportPage.tsx                 # Route /export: chọn kỳ, ghi đè ngày/ngày chuẩn/ngày lễ, xuất Excel
├── components/
│   ├── ui/                            # shadcn/ui primitives (button.tsx, input.tsx, dialog.tsx, table.tsx, select.tsx, ...); không chứa logic nghiệp vụ
│   ├── common/                        # Component dùng chung compose từ ui/: DataTable, ErrorBanner, EmptyState, ConfirmDialog
│   ├── files/                         # CsvDropzone, ImportedFileList, FileWarningList
│   ├── timelog/                       # DailySummaryTable, CategoryHoursCell, CommentCell
│   ├── employees/                     # EmployeeMappingTable, EmployeeMappingForm
│   └── report/                        # MonthPeriodPicker, ReportOverrideForm, HolidayEditor, ExportResultPanel
├── context/
│   └── TimelogSessionContext.tsx      # Provider giữ state phiên CSV (files/warnings/summaries) xuyên suốt route
├── hooks/
│   ├── useTimelogFiles.ts             # State phiên nạp file + gọi IPC + cập nhật tổng hợp (dùng bởi context provider)
│   ├── useEmployeeMappings.ts         # CRUD/validation client-side trước khi lưu
│   ├── useReportConfig.ts             # Cấu hình kỳ báo cáo + preview calendar + export
│   └── useTauriCommand.ts             # loading/error wrapper cho IPC
├── lib/
│   └── utils.ts                       # cn() = clsx + tailwind-merge và tiện ích UI dùng chung
├── models/
│   ├── generated/bindings.ts          # Sinh tự động từ Rust (tauri-specta); không sửa tay
│   └── ui.ts                          # Kiểu view-model thuần UI (không chứa luật nghiệp vụ)
├── constants/
│   ├── routes.ts                      # Nguồn duy nhất cho path/label 3 route (timelog, employees, export)
│   └── ui.ts                          # Nhãn hiển thị, mã lỗi→thông điệp, cấu hình UI; KHÔNG chứa tọa độ Excel
├── services/
│   ├── ipc.ts                         # Nơi duy nhất gọi invoke(); wrapper có kiểu cho từng command
│   └── errorMapper.ts                 # Map AppError code sang thông điệp người dùng
└── styles/
    └── app.css                        # Entry Tailwind v4 (@import "tailwindcss"), CSS variables/theme token, style nền toàn cục

tests/                                 # Frontend tests (vitest + @testing-library/react)
├── unit/
│   ├── hooks/useTimelogFiles.test.ts
│   ├── hooks/useEmployeeMappings.test.ts
│   └── constants/ui.test.ts
└── integration/
    ├── timelog-flow.test.tsx
    └── routing-flow.test.tsx          # Điều hướng HashRouter + giữ state file CSV khi chuyển trang

src-tauri/                             # Backend Rust (Tauri v2)
├── Cargo.toml
├── tauri.conf.json
├── capabilities/default.json          # Quyền tối thiểu (dialog, window)
├── resources/templates/
│   └── 実績稼働時間管理表_製造第二課.xlsx  # Bản mặc định (chỉ đọc; không sửa khi export)
├── src/
│   ├── main.rs
│   ├── lib.rs                         # Khởi tạo builder, state, plugin, đăng ký commands
│   ├── error.rs                       # AppError, AppErrorCode, serialize lỗi
│   ├── models/
│   │   ├── mod.rs
│   │   ├── timelog.rs                 # TimelogRow, IssueCategory, DailyUserSummary
│   │   ├── employee.rs                # EmployeeMapping
│   │   ├── file.rs                    # FileEntry, ParsedFile, FileStatus, RowWarning
│   │   ├── report.rs                  # MonthlyReportConfig, HolidayConfig, ReportCalendar, ReportWeek, ReportDay
│   │   └── export.rs                  # ExportResult, ExportSummary, RecalcStats
│   ├── constants/
│   │   ├── mod.rs
│   │   ├── sheets.rs                  # 実績稼働時間, 集計_Dashboard, TimeSheet_
│   │   ├── categories.rs              # 主業務, サポート作業, 作業待ち, 残業 + mapping IssueCategory
│   │   ├── status.rs                  # Chuỗi trạng thái đánh giá + ngưỡng cảnh báo
│   │   ├── csv_schema.rs              # Date, User, Issue, Comment, Hours
│   │   ├── calendar.rs                # Nhãn thứ tiếng Nhật, format tuần/kỳ/quy mô, số giờ/ngày mặc định
│   │   ├── export.rs                  # Tên template, đuôi file, format ngày, hậu tố (n)
│   │   └── excel_layout/
│   │       ├── mod.rs
│   │       ├── summary.rs             # Toàn bộ tọa độ/merge/cột sheet 実績稼働時間
│   │       ├── dashboard.rs           # Toàn bộ tọa độ/merge/chart sheet 集計_Dashboard
│   │       ├── timesheet.rs           # Toàn bộ tọa độ/merge/màu xám sheet TimeSheet_
│   │       └── formulas.rs            # Formula builders dùng tọa độ từ 3 module trên
│   ├── services/
│   │   ├── mod.rs
│   │   ├── csv_parser.rs              # Đọc UTF-8/BOM, header, phân loại Issue, cảnh báo dòng lỗi
│   │   ├── aggregator.rs              # Gom theo (User, Date), cộng giờ 4 loại, nối comment
│   │   ├── calendar.rs                # Chia tuần T2–CN cắt kỳ, ngày lễ, tuần làm việc, giờ nghỉ thiếu
│   │   ├── employee_store.rs          # Đọc/ghi/validate employee_mappings.json
│   │   ├── holiday_store.rs           # Đọc/ghi/validate holiday_config.json
│   │   ├── session_store.rs           # Quản lý phiên file đã nạp + tổng hợp lại khi thêm/xóa
│   │   ├── employee_resolver.rs       # Map User→EmployeeMapping, fallback tên viết tắt hợp lệ sheet
│   │   └── output_naming.rs           # Tên duy nhất + giữ chỗ nguyên tử không ghi đè
│   ├── excel/
│   │   ├── mod.rs
│   │   ├── template_validator.rs      # Kiểm tra tồn tại, sheet bắt buộc, cấu trúc neo
│   │   ├── workbook_utils.rs          # safe_merge, unmerge, copy style, chèn/xóa dòng an toàn
│   │   ├── timesheet_writer.rs        # Dựng lưới tuần/ngày, merge B, tô xám lễ, công thức, tổng
│   │   ├── summary_writer.rs          # Ghi H4/H5/L4, dòng nhân sự, công thức D–M, dòng tổng động
│   │   ├── dashboard_writer.rs        # Dòng tổng hợp A6:I6, dòng nhân sự A10:I..., công thức
│   │   ├── chart_patcher.rs           # Vá XML drawing/chart: neo + series/category ranges
│   │   ├── xml_bridge.rs              # zip/quick-xml: bảo toàn part ngoài, inject cached <v>, calcPr
│   │   ├── recalculator.rs            # Đồ thị phụ thuộc + evaluate whitelist hàm + ghi giá trị cache
│   │   ├── formula_ast.rs             # AST/parser công thức, tham chiếu sheet/cell/range
│   │   └── exporter.rs                # Orchestrator: validate → copy template → writers → chart → recalc → save
│   └── commands/
│       ├── mod.rs
│       ├── timelog_commands.rs
│       ├── employee_commands.rs
│       ├── config_commands.rs
│       └── export_commands.rs
└── tests/
    ├── csv_parser_integration.rs
    ├── calendar_holiday_integration.rs
    ├── export_integration.rs
    ├── export_naming_integration.rs
    ├── recalculator_integration.rs
    ├── fixtures/
    │   ├── template_standard.xlsx     # Bản sao cố định của template chuẩn
    │   ├── timelog_multi_users.csv
    │   ├── timelog_quoted_multiline.csv
    │   ├── timelog_bom_japanese.csv
    │   └── timelog_invalid_rows.csv
    └── support/
        └── xlsx_assertions.rs
```

**Structure Decision**: Chọn mô hình **desktop app hai tầng trong một repository** (`src/` React/TS + `src-tauri/` Rust), không tách workspace thừa. Backend Rust giữ toàn bộ domain models, constants nghiệp vụ/Excel, parser, aggregator, calendar, exporter, recalculator và persistence; frontend chỉ chứa routes/pages/components/hooks, models sinh tự động từ Rust, constants hiển thị UI, context giữ phiên UI và adapter IPC duy nhất; điều hướng do `react-router-dom` hash router đặt tại `src/routes/` + `AppLayout` đảm nhiệm; styling dùng Tailwind CSS (token tập trung ở `src/styles/app.css`) và UI primitive chuẩn shadcn/ui tách riêng tại `src/components/ui/` (cấu hình `components.json` ở root frontend, tiện ích `cn()` ở `src/lib/utils.ts`). Constants tọa độ Excel chỉ tồn tại ở `src-tauri/src/constants/excel_layout/`.

## Kiến trúc & luồng dữ liệu

0. **Điều hướng & bảo toàn trạng thái phiên UI**: `main.tsx` render `App`; `App.tsx` bọc `TimelogSessionProvider` (dùng `useTimelogFiles` một lần ở cấp ứng dụng, giữ `files`/`warnings`/`summaries` và các action) quanh `RouterProvider` của `routes/router.tsx`. Router dùng `createHashRouter` (tương thích Tauri WebView, không cần server fallback cho History API) với root route `routes/AppLayout.tsx` (header + `NavLink` cho `/timelog`, `/employees`, `/export` + `<Outlet />` + error boundary), index redirect về `/timelog`, wildcard fallback về route mặc định. Layout, nút, bảng, dialog... dùng primitive từ `src/components/ui/` (shadcn/ui) và class Tailwind theo token ở `src/styles/app.css`. Vì provider nằm ngoài router và `AppLayout` không unmount khi đổi route con, người dùng nạp CSV ở `/timelog`, mở `/employees` rồi quay lại `/timelog` hay sang `/export` vẫn thấy nguyên danh sách file, cảnh báo và tổng hợp; nếu WebView tải lại, provider có thể rehydrate từ `get_timelog_session` (backend `SessionStore` là nguồn chân lý). `TimelogPage` và `ExportPage` đọc state phiên qua `useTimelogSession()` thay vì tự giữ state cục bộ.
1. **Nạp CSV**: UI gọi dialog/drag-drop của Tauri để lấy đường dẫn → `ipc.ts` gọi `import_timelog_files(paths)` → `csv_parser` đọc tệp, trả `ParsedFile` (dòng hợp lệ + cảnh báo) → `session_store` thêm vào phiên theo thứ tự nạp → `aggregator` tổng hợp lại toàn bộ theo `User` gốc từ CSV (không ánh xạ map nhân sự) → trả `TimelogSessionView { files, warnings, summaries }` để UI hiển thị log với đúng `User` gốc.
2. **Xóa CSV**: UI gọi `remove_timelog_file(fileId)` → backend xóa khỏi phiên → tổng hợp lại từ các file còn lại → trả snapshot mới; không cần thao tác thủ công khác.
3. **Map nhân sự**: UI gọi `list_employee_mappings` / `save_employee_mappings`; backend validate (rỗng/trùng/tên sheet hợp lệ) rồi ghi JSON nguyên tử vào app config dir. Bước tổng hợp/hiển thị log không dùng map; chỉ khi export, `employee_resolver` mới tra cứu `EmployeeMapping` theo `User` gốc từ CSV để lấy `short_name` (tên sheet/cột B/tên nhân sự) và `role` (cột C/vai trò báo cáo); nhân sự chưa map dùng tên viết tắt tạm hợp lệ + vai trò rỗng và sinh cảnh báo trong `ExportResult`.
4. **Xuất Excel**: UI dựng `MonthlyReportConfig` (mặc định từ tháng/năm + holiday config, cho ghi đè `periodStart`, `periodEnd`, `standardDays`, `holidays`; `standardDailyHours` mặc định 8.0, >0 và được đồng bộ với ô `C5` template nếu có) → có thể gọi `preview_report_calendar` để xem trước tuần/ngày → gọi `export_excel_report(config)` → backend validate template/config, lọc nhân sự có ít nhất 1 dòng hợp lệ trong kỳ, dựng toàn bộ workbook, tính lại công thức, ghi tệp tên duy nhất không ghi đè → trả `ExportResult { outputPath, fileName, sheetNames, recalculatedCells, warnings }`.

## Models & Constants bắt buộc

### Domain models (Rust là nguồn chân lý, TS sinh tự động)

| Model / Enum | Trường chính | Quy tắc kiểm soát |
|---|---|---|
| `IssueCategory` | `MAIN_WORK`, `SUPPORT`, `WAITING`, `OVERTIME` (serde `SCREAMING_SNAKE_CASE`) | Nhãn tiếng Nhật chỉ tra qua constant `constants::categories`; không hardcode chuỗi ở parser/aggregator/exporter |
| `TimelogRow` | `source_file_id`, `source_file_name`, `source_line`, `date`, `user`, `issue_raw`, `category`, `comment`, `hours` | Chỉ chứa dòng hợp lệ; `hours` hữu hạn ≥ 0; ngày đã parse; category thuộc đúng 4 loại |
| `DailyUserSummary` | `user`, `date`, `main_work_hours`, `support_hours`, `waiting_hours`, `overtime_hours`, `total_hours`, `comments: Vec<String>` | Khóa `(user, date)`; `user` MUST giữ nguyên `User` gốc từ CSV khi tổng hợp/hiển thị log (không ánh xạ sang `short_name`/`role`); mỗi loại ≥ 0; `total_hours` = tổng 4 loại; comments theo thứ tự nạp, mỗi comment một phần tử, bỏ comment rỗng |
| `EmployeeMapping` | `short_name`, `full_name`, `role` | `short_name`/`full_name` không rỗng sau trim; `short_name` duy nhất không phân biệt hoa thường; `short_name` an toàn làm tên sheet (`TimeSheet_` + chuỗi ≤ 31 ký tự, không chứa `\ / ? * [ ] :`); map chỉ áp dụng khi xuất báo cáo (tra theo `User` gốc từ CSV) |
| `MonthlyReportConfig` | `year`, `month`, `period_start`, `period_end`, `standard_days`, `standard_daily_hours`, `holidays`, `output_dir`, `template_path`, `export_date` | `period_start ≤ period_end`; `standard_days ≥ 1`; `standard_daily_hours > 0` (mặc định 8.0, đồng bộ với ô `C5` template nếu có, dùng chung cho `leave_hours` và công thức cột D); `holidays` chuẩn hóa sort/dedup; thiếu kỳ lễ thì chỉ trừ Thứ 7/CN |
| `FileEntry` | `id`, `file_name`, `path`, `loaded_order`, `row_count`, `valid_row_count`, `warning_count`, `status` (`OK`/`WITH_WARNINGS`/`FAILED`) | File lỗi toàn bộ vẫn có entry trạng thái `FAILED` + cảnh báo mức file; không làm mất dữ liệu file hợp lệ khác |

Model hỗ trợ (chi tiết ở [data-model.md](./data-model.md)): `RowWarning`, `ParsedFile`, `HolidayConfig`, `ReportCalendar`, `ReportWeek`, `ReportDay`, `ReportDayType`, `ExportResult`, `ExportSummary`, `AppError`, `AppErrorCode`.

### Constants bắt buộc (tập trung duy nhất)

| Module | Nội dung | Ví dụ giá trị |
|---|---|---|
| `constants/sheets.rs` | Tên sheet & prefix | `SHEET_SUMMARY = "実績稼働時間"`, `SHEET_DASHBOARD = "集計_Dashboard"`, `SHEET_TIMESHEET_PREFIX = "TimeSheet_"` |
| `constants/categories.rs` | 4 nhãn tiếng Nhật + ánh xạ enum/parser | `主業務`, `サポート作業`, `作業待ち`, `残業` |
| `constants/status.rs` | Chuỗi đánh giá, từ khóa COUNTIF, ngưỡng cảnh báo | `【要警戒 / Cảnh báo】`, `【要注意 / Lưu ý】`, `【健全 / Tốt】`, `0.85` |
| `constants/csv_schema.rs` | Tiêu đề cột CSV bắt buộc | `Date`, `User`, `Issue`, `Comment`, `Hours` |
| `constants/calendar.rs` | Thứ tiếng Nhật, format nhãn tuần/kỳ/quy mô, giờ chuẩn mặc định (`standard_daily_hours`) | `月`…`日`, `Week{n} ({weekday} {MM}/{DD})`, `YYYY/MM/DD->YYYY/MM/DD`, `{n}名`, `DEFAULT_STANDARD_DAILY_HOURS = 8.0` |
| `constants/export.rs` | Tên template, base name, phần mở rộng, format ngày, hậu tố | `実績稼働時間管理表_製造第二課.xlsx`, `実績稼働時間管理表_製造第二課`, `xlsx`, `({n})` |
| `constants/excel_layout/summary.rs` | Toàn bộ ô/hàng/cột/merge/cột dữ liệu sheet `実績稼働時間` | `H4`, `H5`, `L4`, `C5`, `M5`, hàng header 8, hàng nhân sự đầu 9, hàng tổng mẫu 10, cột A–M |
| `constants/excel_layout/timesheet.rs` | Toàn bộ ô/hàng/cột/merge/màu xám sheet `TimeSheet_` | hàng header 5, hàng ngày đầu 6, khối tuần mẫu 6–10, hàng tổng mẫu 11, cột A–M, màu xám `FFD9D9D9` |
| `constants/excel_layout/dashboard.rs` | Toàn bộ ô/hàng/cột/merge/chart sheet `集計_Dashboard` | hàng tổng hợp 6, hàng header thành viên 9, hàng thành viên đầu 10, neo chart ban đầu `A12`, cột series `C`, cột category `A` |
| `constants/excel_layout/formulas.rs` | Formula builder dùng hằng tọa độ ở trên | công thức D/I/J/K/M, `SUM` động, ref chéo `TimeSheet_<short>!$D$<totalRow>`, công thức Dashboard |

Bảng tọa độ đầy đủ theo từng ô/hàng/cột/merge/chart nằm trong [contracts/excel-template-contract.md](./contracts/excel-template-contract.md) và phải khớp 1-1 với các hằng trong `constants/excel_layout/`.

## Chiến lược xử lý Excel & tính lại công thức

### 1. Kiểm tra & sao chép template an toàn

- `template_validator` kiểm tra: tệp tồn tại, đọc được, có đủ 3 sheet bắt buộc `実績稼働時間`, `集計_Dashboard`, `TimeSheet_`; các ô/merge neo quan trọng tồn tại; file không bị khóa/không ghi đè.
- Không mở/sửa trực tiếp template gốc. Luôn nạp template vào bộ nhớ (hoặc sao chép sang tệp tạm trong thư mục đích), thao tác trên bản làm việc, chỉ ghi ra tệp kết quả mới. Test xác nhận hash template trước/sau không đổi.
- Nếu template thiếu/không hợp lệ, dữ liệu không có nhân sự nào trong kỳ, hoặc thư mục đích không ghi được → trả `AppError` rõ ràng (`TEMPLATE_NOT_FOUND`, `TEMPLATE_INVALID`, `NO_EMPLOYEES_IN_PERIOD`, `OUTPUT_DIR_NOT_WRITABLE`) và không tạo tệp hỏng.

### 2. Nhân bản/xóa sheet & chèn dòng động

- **`TimeSheet_<shortName>`**: với mỗi nhân sự có dữ liệu hợp lệ trong kỳ, nhân bản sheet `TimeSheet_` thành `TimeSheet_<shortName>` (đặt tên theo constant prefix; kiểm tra trùng tên sheet). Xóa/clear vùng dữ liệu mẫu của bản sao (từ hàng 6 trở xuống) sau khi đã chụp style của hàng ngày mẫu (hàng 6) và hàng tổng mẫu (hàng 11); giữ nguyên vùng tiêu đề hàng 1–5, độ rộng cột, định dạng, ghi chú B1/B2. Cuối cùng xóa sheet mẫu `TimeSheet_` khỏi tệp kết quả.
- **Số dòng cần dựng**: `TimeSheet` cần `N_days + 1` dòng (ngày + tổng); nếu vượt số dòng mẫu hiện có (chỉ có 1 khối 5 ngày), chèn thêm dòng tại vị trí hàng 6 với số lượng `max(0, requiredRows - existingDataRows)`; copy style từ hàng ngày mẫu cho mỗi dòng ngày, style từ hàng tổng mẫu cho dòng tổng; cập nhật chiều cao dòng/merge. Với tháng/kỳ nhiều tuần, mỗi tuần có tối đa 5 ngày Thứ 2–Thứ 6 nên vẫn nằm trong khối 5 dòng/tuần; nếu template/cấu hình có ít hơn hoặc nhiều hơn thì chèn thêm hàng tương ứng.
- **`実績稼働時間`**: giữ tiêu đề hàng 1–8; danh sách nhân sự bắt đầu từ hàng 9 (`A9`). Chụp style hàng nhân sự mẫu (hàng 9) và hàng tổng mẫu (hàng 10); xóa các hàng dữ liệu mẫu cũ; chèn đủ `N_employees` hàng nhân sự tại hàng 9; đẩy dòng tổng xuống hàng `9 + N_employees`; ghi tiêu đề tổng (merge `A{t}:C{t}`), công thức tổng D–M. Nếu số nhân sự vượt số hàng mẫu, chèn thêm tương ứng, không cố định hàng 10 hay 50.
- **`集計_Dashboard`**: giữ tiêu đề hàng 1–9; chụp style hàng thành viên mẫu (hàng 10); chèn đủ `N_employees` hàng từ hàng 10; `A6:I6` trỏ tới dòng tổng thực tế của `実績稼働時間`; `A10:I{9+N}` trỏ tới từng dòng nhân sự tương ứng; sau đó vá chart.
- Mọi thao tác chèn/xóa/merge đi qua `workbook_utils` để bảo toàn style, border, fill, number format, row height, column width, conditional formatting và không để lại merge mồ côi/trùng lấn.

### 3. Merge ô an toàn & xử lý tuần ít hơn 5 ngày

- Helper `safe_unmerge_range` bỏ các merge giao cắt trước khi ghi; `safe_merge(range)` kiểm tra vùng chưa bị merge che, tránh chồng lấn, và chỉ merge khi vùng có ≥ 2 ô.
- Với mỗi tuần Thứ 2–Chủ nhật cắt theo `[period_start, period_end]`, lấy danh sách ngày Thứ 2–Thứ 6 trong kỳ (bỏ Thứ 7/CN); ngày lễ vẫn giữ hàng nhưng đánh dấu `is_holiday`. Tuần không có ngày Thứ 2–Thứ 6 nào trong kỳ thì bỏ qua; các tuần còn lại đánh số `Week1`, `Week2`... liên tục.
- Với tuần có `k` ngày (1 ≤ `k` ≤ 5): ghi No theo mẫu (1..k trong tuần), ghi nhãn cột C `Week<n> (<thứ JP> <MM/DD>)`; merge cột B `B{start}:B{end}` **chỉ khi `end > start`** (tuần 1 ngày thì để ô B đơn, không merge); mỗi hàng ngày merge `J{r}:L{r}`; nếu vùng `B` tuần trước/sau chưa unmerge thì unmerge trước để tránh lỗi khi tuần ít hơn 5 ngày.
- Dòng tổng luôn nằm ngay dưới ngày cuối cùng (`totalRow = firstDayRow + totalDays`), merge `A{totalRow}:C{totalRow}` và `J{totalRow}:L{totalRow}` nếu cần; công thức tổng dùng đúng dải `{col}{firstDayRow}:{col}{lastDayRow}` nhưng MUST loại trừ các dòng ngày lễ (`is_holiday=true`) khỏi kết quả tổng.

### 4. Dữ liệu & công thức từng sheet

- **`TimeSheet_<shortName>`**:
  - Cột D = `主業務`, E = `サポート作業`, F = `残業` (OT), G = `作業待ち` — tuân thủ header template chuẩn và Assumptions của spec (khác thứ tự mô tả ban đầu ở F/G, template được ưu tiên).
  - Hàng ngày: H = `=D{r}+E{r}+F{r}` (giờ làm thực), I = `=D{r}+E{r}+F{r}+G{r}` (tổng ghi nhận); J:L chứa comment merge `J{r}:L{r}` (mỗi comment một dòng, comment rỗng không tạo dòng thừa); M để trống/ghi chú theo template.
  - Ngày lễ (`ReportDay.is_holiday = true`, rơi vào Thứ 2–Thứ 6): vẫn giữ dòng và nhãn ngày ở cột C; tô nền phân biệt (fill solid màu xám trong constant) cho các cột `A` và `C:M` (tức toàn dải `A:M` **trừ cột `B` đang merge theo tuần**); giờ/comment để trống (không ghi giờ kể cả khi CSV có dữ liệu ngày đó), không đưa vào tổng, công thức tổng cộng và tính `leave_hours` của nhân sự.
  - Dòng tổng: D–I là công thức tổng từ `firstDayRow` đến `lastDayRow` nhưng MUST loại trừ các dòng ngày lễ (`is_holiday=true`) khỏi kết quả.
- **`実績稼働時間`**:
  - `H4` = kỳ dạng `YYYY/MM/DD->YYYY/MM/DD` (theo `period_start`/`period_end`, mặc định tháng đã chọn); `H5` = `standard_days` (mặc định số ngày của tháng/kỳ, có thể ghi đè); `L4` = `<N>名` theo số nhân sự thực tế trong báo cáo; `C5` đồng bộ với `standard_daily_hours` (mặc định 8.0 khi template không có `C5` hợp lệ; nếu template có `C5` hợp lệ > 0 thì dùng giá trị đó làm chuẩn, ngược lại ghi `standard_daily_hours` vào `C5`); `M5` giữ ngưỡng cảnh báo từ template (0.75); không ghi đè nhãn tĩnh.
  - Mỗi nhân sự tại hàng `r` (bắt đầu 9): A = No tăng dần 1..N; B = `short_name` lấy từ map khi export; C = `role` lấy từ map khi export (rỗng nếu chưa map); D = `=$H$5*$C$5-{leaveHours}` với `leaveHours` = tổng `max(0, standard_daily_hours - tổng_giờ_ngày)` trên các ngày làm việc (Thứ 2–Thứ 6, không phải ngày lễ) có ít nhất một dòng timelog của nhân sự, bỏ qua cuối tuần/ngày lễ/ngày không có dữ liệu, dùng đúng `standard_daily_hours` đã đồng bộ với `$C$5`; E–H = tham chiếu tuyệt đối tới các ô tổng thực tế của `TimeSheet_<shortName>`: E→`$D$<totalRow>`, F→`$E$<totalRow>`, G→`$F$<totalRow>`, H→`$G$<totalRow>` (ví dụ `=TimeSheet_AnhQTV!$D$<totalRow>`, không cố định hàng 50); I = `=E{r}+F{r}+G{r}`; J = `=I{r}/$C$5`; K = `=IF((D{r})>0,I{r}/(D{r}),0)`; L theo template; M giữ công thức đánh giá theo `M5`/`K{r}` nhưng dùng hằng trạng thái tập trung.
  - Dòng tổng tại `t = 9 + N`: D–J dùng `=SUM({col}9:{col}{t-1})` (dải động từ hàng nhân sự đầu đến ngay trên dòng tổng), K tính theo tổng D/G/I, M dùng `COUNTIF` trên dải trạng thái `M9:M{t-1}` với từ khóa/nhãn từ constants.
- **`集計_Dashboard`**:
  - `A6:H6` tham chiếu dòng tổng thực tế `t` của `実績稼働時間`: A6←D{t}, B6←E{t}, C6←F{t}, D6←G{t}, E6←H{t}, F6←I{t}, G6←J{t}, H6←K{t}; `I6` = `=COUNTIF(実績稼働時間!M9:M{t-1},"*要警戒*")` (hoặc dải động tương đương theo constants).
  - Mỗi nhân sự tại hàng `d` từ 10: A←`実績稼働時間!B{r}`, B←C{r}, C←E{r}, D←F{r}, E←G{r}, F←H{r}, G←I{r}, H←J{r}, I←K{r} (với `r` là hàng nhân sự tương ứng).
  - Biểu đồ: giữ định dạng template; neo ban đầu `A12` (0-based drawing row 11) được dịch xuống `A{lastMemberRow + 2}`; series value cập nhật thành `集計_Dashboard!$C$10:$C${lastMemberRow}`, category thành `集計_Dashboard!$A$10:$A${lastMemberRow}` (title series giữ `C9`), bảo đảm biểu đồ bao quát toàn bộ nhân sự.

### 5. Vá chart & bảo toàn OOXML

- Sau khi các writer ghi xong workbook, `chart_patcher` mở gói XLSX như ZIP, đọc `xl/drawings/drawing*.xml` và `xl/charts/chart*.xml` liên quan tới `集計_Dashboard`, cập nhật:
  - Neo two-cell/one-cell: tọa độ `from` (row/col) → `A{lastMemberRow + 2}`; giữ kích thước/offset còn lại theo template.
  - Tham chiếu series/category/title: thay range tĩnh `$C$10:$C$10` → `$C$10:$C${lastMemberRow}` và `$A$10:$A$10` → `$A$10:$A${lastMemberRow}`, giữ nguyên style/biểu đồ cột.
- Các part không bị thư viện XLSX xử lý đầy đủ (drawing, chart, conditional formatting extension) được chép nguyên trạng qua `xml_bridge`; test round-trip so sánh sự hiện diện của chart, anchor, series, và không mất conditional formatting sau khi lưu.

### 6. Tính lại công thức trước khi lưu

- `recalculator`:
  1. Thu thập toàn bộ ô có công thức trong workbook sau khi writers hoàn tất, bao gồm cross-sheet `TimeSheet_*` → `実績稼働時間` → `集計_Dashboard`.
  2. Parse công thức bằng `formula_ast` (tham chiếu ô tuyệt đối/tương đối, range, tên sheet tiếng Nhật/có dấu nháy, toán tử số học, so sánh, nối chuỗi `&`, hàm `SUM`, `IF`, `OR`, `COUNTIF` với wildcard `*...*`, có thể `COUNT`).
  3. Dựng đồ thị phụ thuộc theo ô/sheet; sắp xếp topo (phát hiện chu trình → lỗi `RECALCULATION_FAILED`), đánh giá giá trị số/chuỗi/bool với ngữ nghĩa Excel (chia cho 0 theo nhánh `IF`, ô trống = 0/"" tùy ngữ cảnh, so sánh chuỗi không phân biệt hoa thường theo template).
  4. Ghi giá trị kết quả vào cache của ô công thức (`<v>` tương ứng, kiểu số/chuỗi/bool) trong OOXML; giữ nguyên chuỗi `<f>`; đặt `calcPr@fullCalcOnLoad="1"` để Excel tự tính lại khi mở nếu cần.
  5. Nếu gặp hàm/cú pháp ngoài whitelist hoặc lỗi tham chiếu, dừng xuất với `FORMULA_UNSUPPORTED`/`RECALCULATION_FAILED` thay vì lưu tệp có công thức chưa tính.
- Không phụ thuộc Excel COM hay LibreOffice headless: đảm bảo offline, deterministic trên mọi máy, test được trong CI.

### 7. Đặt tên tệp duy nhất & ghi nguyên tử (không ghi đè)

- Tên cơ sở lấy từ constants: `実績稼働時間管理表_製造第二課-{YYYYMMDD}.xlsx` (ngày xuất theo `export_date` của config, mặc định ngày hiện tại theo múi giờ local; format nằm trong `constants/export.rs`).
- `output_naming` tách phần mở rộng chỉ tại dấu chấm cuối cùng (`Path::file_stem` + `extension`), giữ nguyên các dấu chấm trong thân tên; thử lần lượt `stem.ext`, `stem(1).ext`, `stem(2).ext`, ... cho tới tên chưa tồn tại.
- Để an toàn khi đồng thời: ghi nội dung workbook vào tệp tạm cùng thư mục đích; dùng `OpenOptions::create_new(true)` (hoặc `hard_link` tệp tạm → tên ứng viên rồi xóa tệp tạm) để giữ chỗ nguyên tử cho từng ứng viên; nếu đã tồn tại thì thử số kế tiếp; nếu lỗi ghi thì xóa tệp tạm do mình tạo. Không dùng `rename` đè tệp trên Windows; không mở tệp đích ở chế độ ghi đè.
- Trả `ExportResult` gồm đường dẫn cuối cùng, tên tệp, danh sách sheet đã tạo, số ô công thức đã tính lại, cảnh báo (ví dụ nhân sự chưa map).

## Chiến lược kiểm thử (bắt buộc theo Hiến pháp IV)

### Unit test Rust (colocated trong module)

**CSV parser (`services/csv_parser.rs`)**
- Đọc UTF-8, UTF-8 BOM, tiếng Nhật; comment có dấu phẩy trong ngoặc kép và xuống dòng trong ô quoted; CRLF/LF.
- So khớp header theo tên cột bất kể thứ tự, bỏ BOM/khoảng trắng; thiếu cột bắt buộc → lỗi mức file (`CSV_MISSING_COLUMNS`), các cột thừa bị bỏ qua.
- Phân loại `Issue`: `Task #3764: 主業務`→`MAIN_WORK`, `Task #3784: サポート作業`→`SUPPORT`, `Task #3785: 作業待ち`→`WAITING`, `Task #3786: 残業`→`OVERTIME`; bỏ mã task, chỉ dựa vào tên tiếng Nhật sau mã (kể cả khi mã # khác với tên); xử lý khoảng trắng; tên ngoài 4 loại hoặc thiếu mã `#xxxx` → cảnh báo dòng, không gán sai loại.
- Ngày `12/17/2026` (và các format chấp nhận), ngày lỗi → cảnh báo; `Hours` số thập phân/0 hợp lệ, rỗng/không phải số/âm/NaN → cảnh báo; dòng lỗi không làm hỏng dòng hợp lệ khác.
- Không khử trùng: hai dòng giống hệt cả 5 cột ở 2 file khác nhau đều được giữ.

**Aggregator (`services/aggregator.rs`)**
- Cùng nhân sự/cùng ngày nhiều dòng rải rác nhiều file: cộng đúng giờ từng loại, `total_hours` = tổng 4 loại, đủ cả 4 loại hoặc một số loại = 0.
- Comment nối theo thứ tự nạp, phân tách `\n`, mỗi comment một dòng; comment rỗng không tạo dòng trống; giữ đúng nội dung comment (kể cả comment có xuống dòng sẵn trong ô CSV).
- Xóa file → tổng hợp lại đúng từ các file còn lại; xóa hết → danh sách rỗng; các bản ghi sắp xếp ổn định theo user/date.
- `DailyUserSummary.user` giữ nguyên `User` gốc từ CSV (không thay bằng `short_name`/`role`); ánh xạ `EmployeeMapping` chỉ thực hiện ở tầng export: nhân sự chưa map → tên viết tắt tạm đã chuẩn hóa (hợp lệ làm tên sheet, ≤ giới hạn độ dài), vai trò rỗng, sinh cảnh báo; xử lý trùng tên viết tắt tạm.
- Tính `leave_hours` (shortfall) dùng chung `standard_daily_hours`: với mặc định 8h, ngày làm có timelog tổng 6.5h → thiếu 1.5h; tổng ≥ 8h → 0; đúng 8h → 0; kiểm thử thêm giá trị cấu hình khác 8 (ví dụ 7.5h) để xác nhận không còn số 8 cứng; bỏ qua ngày không có timelog; bỏ qua Thứ 7/CN/ngày lễ kể cả có dữ liệu; `leave_hours` dùng cùng giá trị đã đồng bộ với `C5`.

**Calendar/Holiday (`services/calendar.rs`)**
- Kỳ mặc định theo tháng/năm; ghi đè `period_start`/`period_end`; kỳ cắt qua nhiều tháng; kiểm tra lỗi start > end.
- Chia tuần Thứ 2–Chủ nhật, cắt theo kỳ; nhãn `Week1 (月 11/02)` đúng định dạng và thứ tiếng Nhật; tháng 5 tuần, 6 tuần, tuần đầu/cuối ít hơn 5 ngày; tuần chỉ có cuối tuần bị bỏ; tuần có ngày lễ vẫn giữ số ngày Thứ 2–Thứ 6 và đánh dấu `is_holiday`.
- Ngày lễ: rơi vào Thứ 2–Thứ 6 có hàng nhưng bị loại khỏi tính công/giờ nghỉ; lễ ngoài kỳ bị bỏ; danh sách lễ trùng/không sort được chuẩn hóa; không có cấu hình lễ chỉ loại trừ Thứ 7/CN.
- Format `H4` (`YYYY/MM/DD->YYYY/MM/DD`), `H5` mặc định số ngày tháng/kỳ và override, `L4` `<n>名`; tháng không có ngày làm việc nào xử lý lỗi/trả danh sách rỗng an toàn.

**Excel builder & formula (unit)**
- Formula builders cho từng ô D–M/TimeSheet/Dashboard tạo đúng chuỗi với hàng động; `SUM` dải động; ref chéo đúng sheet/hàng tổng; escape/quote tên sheet khi cần.
- `safe_merge`/`safe_unmerge`: tuần 1 ngày không merge B; tuần 3 ngày merge `B{start}:B{end}` đúng; merge J:L từng ngày; không chồng lấn merge cũ; merge vùng 1 ô không tạo lỗi.
- Sinh tên tệp duy nhất: không tồn tại → `stem.ext`; đã có `stem.ext` → `stem(1).ext`; đã có `(1)` → `(2)`; tên nhiều dấu chấm `a.b.c.xlsx` → `a.b.c(1).xlsx`; giữ chỗ nguyên tử với nhiều luồng không trùng tên và không ghi đè tệp cũ.
- Recalculator: đánh giá đồ thị chéo sheet `TimeSheet`→`Summary`→`Dashboard`; `SUM`, `IF`, `OR`, `COUNTIF` wildcard trạng thái, `&` nối chuỗi, so sánh/ngưỡng; phép chia 0 theo nhánh IF; phát hiện chu trình; hàm ngoài whitelist → lỗi rõ ràng.

### Integration test (Rust `src-tauri/tests/`)

**`csv_parser_integration.rs` / `calendar_holiday_integration.rs`**: chạy bộ fixture CSV thực tế (nhiều user, BOM, quoted multiline) và kịch bản kỳ báo cáo/ngày lễ, xác nhận kết quả tổng hợp/lịch đúng như tính tay độc lập.

**`export_integration.rs`** (dùng `tests/fixtures/template_standard.xlsx` + CSV mẫu, mở lại tệp kết quả bằng thư viện XLSX để kiểm tra):
- Tệp mở thành công, đủ sheet `実績稼働時間`, `集計_Dashboard` và đúng các `TimeSheet_<shortName>` cho từng nhân sự có dữ liệu trong kỳ; template gốc có hash không đổi.
- `実績稼働時間`: `H4`, `H5`, `L4` đúng; bắt đầu `A9`; dòng tổng ở `9 + N`; D có `=$H$5*$C$5-<leave>` đúng giá trị thiếu giờ tính bằng `standard_daily_hours` (đồng bộ `C5`, kiểm thử cả cấu hình khác 8); B/C lấy `short_name`/`role` từ map theo `User` gốc; E–H là ref chéo tuyệt đối tới đúng dòng tổng thực tế của từng `TimeSheet_*`; I/J/K/M đúng công thức; dòng tổng dùng `SUM` dải động `9..t-1`.
- `TimeSheet_*`: cột C đúng nhãn tuần/ngày, ngày Thứ 7/CN không có hàng; mỗi tuần merge `B` đúng vùng kể cả tuần < 5 ngày (tuần 1 ngày không merge); `J:L` merge từng ngày, comment đầy đủ đúng thứ tự/xuống dòng; giá trị D/E/F/G đúng map (D=主業務, E=サポート作業, F=残業, G=作業待ち); H/I đúng công thức; ngày lễ rơi vào Thứ 2–Thứ 6 vẫn có dòng (`is_holiday=true`, nhãn ngày ở cột C) và được tô xám cột A và C:M, **cột B bên trong merge không bị tô**, không ghi giờ/comment kể cả khi CSV có dữ liệu ngày lễ, không tính vào tổng và `leave_hours`; dòng tổng D–I cộng từ ngày đầu đến ngày cuối thực tế nhưng loại trừ dòng ngày lễ.
- I3: dữ liệu tổng hợp/log trả về UI giữ nguyên `User` gốc từ CSV; chỉ tệp Excel xuất ra mới dùng `short_name` (tên sheet, cột B, tên nhân sự) và `role` (cột C/vai trò) từ map.
- Trường hợp vượt khung template (nhiều nhân sự, kỳ nhiều tuần) → hàng được chèn thêm, dòng tổng/công thức/merge vẫn đúng vị trí.
- `集計_Dashboard`: `A6:I6` trỏ dòng tổng thực tế; `A10:I...` đúng ref từng nhân sự; chart giữ nguyên định dạng/biểu đồ, neo ở `A{lastMemberRow + 2}`, series `$C$10:$C${lastMemberRow}`, category `$A$10:$A${lastMemberRow}`; sheet XML vẫn chứa chart part và conditional formatting không bị mất.
- Recalculation: đọc cached values của mọi ô công thức (TimeSheet totals, Summary D–M, Dashboard A6:I…) khớp 100% với tính toán độc lập bằng Rust (giờ làm thực, giờ chuẩn, ngày công, tỷ lệ, tổng cảnh báo); không có lỗi công thức/`#REF!`/`#DIV/0!`; `calcPr@fullCalcOnLoad` được bật.
- Lỗi: template không tồn tại, thiếu sheet bắt buộc, không có nhân sự trong kỳ, thư mục đích không ghi được → trả đúng mã lỗi, không tạo tệp mới/không làm hỏng tệp cũ.

**`export_naming_integration.rs`**: xuất lần 1 rồi lần 2 cùng ngày → `(1)`; có sẵn `(1)` → `(2)`; tên có nhiều dấu chấm; nhiều yêu cầu xuất song song trong cùng thư mục → mọi tệp có tên khác nhau, không tệp cũ nào bị thay đổi nội dung (so sánh hash).

**`recalculator_integration.rs`**: kiểm tra việc ghi `<f>` và `<v>` vào XML, giá trị cache sau khi đọc lại bằng `data_only`, chu trình/không hỗ trợ công thức → không xuất tệp, lỗi rõ ràng.

### Frontend tests (Vitest, tối thiểu)

- `useTimelogFiles`: thêm/xóa file cập nhật danh sách + tổng hợp + cảnh báo từ mock IPC; trạng thái rỗng; lỗi IPC hiển thị thông điệp theo `AppErrorCode`.
- `useEmployeeMappings`: kiểm tra lỗi rỗng/trùng tên viết tắt trước khi gọi lưu; hiển thị lỗi backend; lưu thành công cập nhật danh sách.
- `useReportConfig`: mặc định tháng, ghi đè khoảng ngày/ngày chuẩn/danh sách lễ (và `standard_daily_hours` mặc định 8, > 0, đồng bộ `C5`), gọi preview calendar và export; hiển thị kết quả tên tệp `(n)`.
- `constants/ui.test.ts`: không có chuỗi tọa độ Excel/tên sheet nghiệp vụ xuất hiện ngoài constants backend; mọi mã lỗi có thông điệp; route/path trong `src/constants/routes.ts` hợp lệ và duy nhất.
- `routing-flow.test.tsx`: render ứng dụng với hash router; route mặc định `/timelog`; điều hướng qua `NavLink` giữa `/timelog` → `/employees` → `/export`; `active` state đúng; wildcard/index redirect về `/timelog`; sau khi nạp CSV ở `/timelog`, chuyển trang rồi quay lại thì danh sách file/cảnh báo/tổng hợp vẫn còn (provider không bị reset) và `ExportPage` nhận cùng phiên dữ liệu.

**Cổng chất lượng theo phase**: mỗi phase chỉ hoàn tất khi toàn bộ unit + integration test liên quan đã viết, chạy và pass (`cargo test`, `npm test`); không bỏ qua test không có lý do ghi nhận.

## Phase 0 & Phase 1 Outputs

- **Phase 0** — [research.md](./research.md): chốt các quyết định về stack/Tauri IPC, thư viện XLSX + vá OOXML, chiến lược formula recalculation, xử lý lịch/ngày lễ/tuần, an toàn ghi tệp, persistence JSON, chiến lược test; mọi mục "NEEDS CLARIFICATION" được thay bằng quyết định kèm lý do và phương án thay thế.
- **Phase 1** — [data-model.md](./data-model.md): đặc tả đầy đủ entity/field/validation/quan hệ/state; [contracts/tauri-commands.md](./contracts/tauri-commands.md), [contracts/csv-input-contract.md](./contracts/csv-input-contract.md), [contracts/excel-template-contract.md](./contracts/excel-template-contract.md): hợp đồng IPC có kiểu, hợp đồng CSV & phân loại, hợp đồng template Excel (tọa độ, công thức, chart, đặt tên); [quickstart.md](./quickstart.md): hướng dẫn chạy test và kịch bản xác minh đầu-cuối.

## Complexity Tracking

Không có vi phạm hiến pháp cần miễn trừ.

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| (không có) | — | — |
