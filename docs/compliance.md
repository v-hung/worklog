# Rà soát tuân thủ Hiến pháp II/III

**Ngày rà soát**: 2026-12-17  
**Phạm vi**: Phase 5 (T089) — toàn bộ `src/`, `src-tauri/src/`, kiểm tra hardcode hằng số nghiệp vụ và ranh giới filesystem frontend/backend.

## 1. Hiến pháp II — Kiến trúc Modular & Nguồn chân lý duy nhất

### 1.1 Hằng số nghiệp vụ tập trung

| Nhóm hằng số | Nguồn chân lý duy nhất | Rà soát |
|---|---|---|
| Tên sheet, prefix `TimeSheet_`, giới hạn tên sheet | `src-tauri/src/constants/sheets.rs` | PASS — `services/`, `excel/`, `commands/` chỉ tham chiếu hằng số (kể cả thông điệp lỗi về sheet mẫu dùng `SHEET_TIMESHEET_TEMPLATE`). |
| 4 nhãn công việc tiếng Nhật | `src-tauri/src/constants/categories.rs` | PASS — parser/aggregator/exporter tra cứu qua `constants::categories`. |
| Chuỗi trạng thái, từ khóa COUNTIF, ngưỡng cảnh báo | `src-tauri/src/constants/status.rs` | PASS — formula builder và writer dùng hằng số. |
| Tiêu đề cột CSV | `src-tauri/src/constants/csv_schema.rs` | PASS — `csv_parser` tham chiếu hằng số. |
| Format ngày/tuần/kỳ/quy mô, giờ chuẩn mặc định | `src-tauri/src/constants/calendar.rs` | PASS. |
| Tên template, đuôi tệp, format ngày xuất, hậu tố `(n)` | `src-tauri/src/constants/export.rs` | PASS. |
| Tọa độ ô/hàng/cột/merge/chart/công thức Excel | `src-tauri/src/constants/excel_layout/{summary,timesheet,dashboard,formulas}.rs` | PASS — các writer chỉ dùng hằng số/formula builder; không hardcode tọa độ trong `services/`/`excel/`. |
| Route, nhãn điều hướng frontend | `src/constants/routes.ts` | PASS — router/layout/pages đọc `APP_ROUTES`/`getRoutePath`. |
| Thông điệp lỗi/cảnh báo, nhãn trạng thái UI | `src/constants/ui.ts` | PASS — mọi `AppErrorCode`/`WarningCode`/`FileStatus` sinh từ Rust đều có thông điệp tiếng Việt; test đối chiếu trực tiếp với `src/models/generated/bindings.ts`. |
| Theme/token Tailwind & shadcn | `src/styles/app.css`, `components.json` | PASS — token CSS variables tập trung; không có inline style/màu cứng trong component nghiệp vụ; class layout dùng chung khai báo trong `@layer components`. |

Cơ chế bảo vệ tự động:

- `src-tauri/tests/constants_guard_integration.rs` quét mã nguồn production trong `services/`, `excel/`, `commands/` (bỏ qua comment và khối `#[cfg(test)]`) để phát hiện chuỗi cấm hardcode: tên sheet, prefix `TimeSheet_`, 4 nhãn công việc, chuỗi/kết quả đánh giá trạng thái.
- `tests/unit/constants/ui.test.ts` kiểm tra mọi `AppErrorCode`, `WarningCode`, `FileStatus` trong binding sinh từ Rust đều có thông điệp/nhãn tiếng Việt không rỗng, và `src/constants/` không chứa tên sheet/tọa độ Excel.

### 1.2 Cấu trúc thư mục

| Lớp | Vị trí | Trạng thái |
|---|---|---|
| Models Rust | `src-tauri/src/models/` | PASS |
| Constants/enums Rust | `src-tauri/src/constants/` | PASS |
| Services (parser, aggregator, calendar, store, naming) | `src-tauri/src/services/` | PASS |
| Excel (validator, writers, chart, recalc, xml bridge, exporter) | `src-tauri/src/excel/` | PASS |
| Tauri commands | `src-tauri/src/commands/` | PASS |
| Routes/layout hash router | `src/routes/` (`router.tsx`, `AppLayout.tsx`) | PASS |
| Pages | `src/pages/` (Timelog, Employees, Export) | PASS |
| Primitive shadcn/ui | `src/components/ui/` (không chứa logic nghiệp vụ) | PASS |
| Component nghiệp vụ compose từ `ui/` | `src/components/{common,files,timelog,employees,report}/` | PASS |
| Hooks/context/lib/styles | `src/hooks/`, `src/context/`, `src/lib/`, `src/styles/` | PASS |
| Binding sinh tự động | `src/models/generated/bindings.ts` (từ `tauri-specta`) | PASS |

## 2. Hiến pháp I/II — Ranh giới frontend/backend và filesystem

Rà soát toàn bộ `src/` (trừ `src/models/generated/bindings.ts`):

- Mọi lời gọi Tauri command đi qua duy nhất `src/services/ipc.ts` (`invoke()`); không có `invoke()` rải rác trong component/page.
- Frontend chỉ dùng Tauri dialog/event để **lấy đường dẫn** hoặc nhận sự kiện kéo-thả:
  - `src/components/files/CsvDropzone.tsx`: `open()` từ `@tauri-apps/plugin-dialog`, `listen('tauri://drag-drop')` từ `@tauri-apps/api/event`.
  - `src/pages/ExportPage.tsx`: `open()` từ `@tauri-apps/plugin-dialog`.
- Không import `@tauri-apps/plugin-fs`, không dùng `fs`, `readFile`, `writeFile` hay truy cập filesystem trực tiếp trong frontend.
- Toàn bộ đọc/ghi CSV, JSON cấu hình, template và tệp Excel thực hiện ở Rust (`src-tauri/src/services/`, `src-tauri/src/excel/`).

## 3. Hiến pháp III — An toàn file xuất Excel

| Yêu cầu | Bằng chứng | Trạng thái |
|---|---|---|
| Không ghi đè tệp đã tồn tại | `services/output_naming.rs` dùng `create_new`/hard-link giữ chỗ nguyên tử; `excel/exporter.rs` chỉ publish qua `publish_unique_file` | PASS |
| Hậu tố `(1)`, `(2)`, ... trước phần mở rộng | `constants/export.rs` (`OUTPUT_SUFFIX_TEMPLATE`) + unit/integration test `output_naming`/`export_naming_integration`/`app_flow_integration` | PASS |
| Tên nhiều dấu chấm `a.b.c.xlsx` → `a.b.c(1).xlsx` | Unit test `split_file_name_keeps_intermediate_dots`, `publish_handles_multiple_dots_and_preserves_old_files` | PASS |
| An toàn khi xuất đồng thời | Unit test `concurrent_publishes_are_unique_and_content_exact`; integration test `concurrent_publishes_produce_unique_files_with_intact_content` | PASS |
| Template gốc không bị sửa | Test `export_generates_sheets_formulas_holiday_fill_and_chart` so sánh fingerprint trước/sau; `app_flow_integration` xuất lần 2 giữ nguyên nội dung tệp lần 1 | PASS |
| Không tạo tệp hỏng khi lỗi | `exporter.rs` validate config/template/output dir/nhân sự trước khi publish; `publish_unique_file` dọn tệp tạm khi lỗi | PASS |

## 4. Hiến pháp IV — Kiểm thử

Các nhóm test bắt buộc đều tồn tại và được chạy ở T095:

- Backend: 130+ unit test trong module + integration tests `csv_parser_integration`, `calendar_holiday_integration`, `employee_store_integration`, `timelog_session_integration`, `recalculator_integration`, `export_naming_integration`, `export_integration`, `app_flow_integration`, `performance_integration`, `constants_guard_integration`.
- Frontend: unit tests cho constants/routes, services IPC/errorMapper, hooks `useTimelogFiles`/`useEmployeeMappings`/`useReportConfig`, component tests, và integration tests cho luồng Timelog, routing/state, Employees, Export.

## 5. Kết luận

Không phát hiện vi phạm Hiến pháp I–IV. Hai ngoại lệ nhỏ đã được xử lý trong T089:

1. `excel/exporter.rs` trước đây hardcode `TimeSheet_` trong thông điệp lỗi → đã đổi sang `SHEET_TIMESHEET_TEMPLATE`.
2. `excel/timesheet_writer.rs` trước đây hardcode `TimeSheet_` trong thông điệp lỗi → đã đổi sang `SHEET_TIMESHEET_TEMPLATE`.

Các vi phạm tiềm ẩn trong tương lai sẽ bị chặn bởi `constants_guard_integration.rs` và `tests/unit/constants/ui.test.ts`.
