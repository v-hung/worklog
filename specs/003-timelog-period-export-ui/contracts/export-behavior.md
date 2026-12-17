# Contract: Hành vi xuất báo cáo (`export_excel_report`)

**Date**: 2026-12-18 | **Plan**: [../plan.md](../plan.md)

Mô tả hành vi bên ngoài của lệnh Tauri `export_excel_report` sau thay đổi 003. Tham chiếu: spec FR-001 đến FR-004. Không đổi chữ ký lệnh, không đổi `MonthlyReportConfig`, không đổi `ExportResult`.

## Đầu vào

`config: MonthlyReportConfig` (không đổi): `year`, `month`, `periodStart`, `periodEnd`, `standardDailyHours`, `holidays`, `outputDir`, `templatePath`.

## Đầu ra thành công

`ExportResult` (không đổi). Thay đổi về nội dung:

- `employeesExported` = số nhân sự **có trong phiên** (không phụ thuộc kỳ).
- `sheetNames` có một sheet `TimeSheet_<short_name>` cho mỗi nhân sự, kể cả khi kỳ không có giờ.
- Mỗi sheet có đủ các ngày làm việc của kỳ; ngày không có dữ liệu có giờ = 0 và không có ghi chú.

## Lỗi

| Mã | Điều kiện | Thay đổi |
|----|-----------|----------|
| `NO_EMPLOYEES_IN_PERIOD` | Phiên không có nhân sự nào | Giữ, nhưng **không** còn được trả khi kỳ không có giờ của ai |
| `INVALID_REPORT_CONFIG` | Kỳ đảo ngược, năm/tháng ngoài phạm vi, giờ chuẩn không dương | Không đổi |
| `TEMPLATE_NOT_FOUND`, `TEMPLATE_INVALID`, `OUTPUT_DIR_NOT_WRITABLE`, `OUTPUT_WRITE_FAILED` | Như 002 | Không đổi |

## Quy tắc không đổi

- Tên file: `<stem>-<YYYYMMDD đầu>-<YYYYMMDD cuối>.xlsx`, thêm `(n)` nếu trùng (FR-021/FR-027 của 002).
- Template gốc không bị ghi đè.
- Giờ nghỉ: chỉ ngày có dòng timelog mới cộng giờ nghỉ.
- `H5` = số ngày làm việc của kỳ (đã trừ ngày lễ).

## Kiểm chứng

- `src-tauri/tests/app_flow_integration.rs` bước 7: kỳ 01/2026 khi dữ liệu là 12/2026 → `employees_exported` bằng số nhân sự của phiên, file tồn tại.
- `src-tauri/tests/export_integration.rs`: phiên rỗng → `NO_EMPLOYEES_IN_PERIOD`, không tạo file.
