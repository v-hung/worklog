# Contract: Giao diện Timelog (props và hành vi)

**Date**: 2026-12-18 | **Plan**: [../plan.md](../plan.md)

Mô tả props và hành vi của các component bị thay đổi bởi 003. Không phải API công khai; dùng để viết test.

## TimelogToolbar

Props:

| Prop | Kiểu | Ghi chú |
|------|------|---------|
| `files` | `FileEntry[]` | Dùng để tính trạng thái nút Export |
| `hasPersonnel` | boolean | |
| `dateRange` | `DateRange` | |
| `loading`, `exporting` | boolean | |
| `onImportPaths` | `(paths: string[]) => void \| Promise<void>` | |
| `onDateRangeChange` | `(range: DateRange) => void` | |
| `onExport` | `() => unknown` | |

**Không còn** prop `onRequestClearAll`. Toolbar **không** chứa nút "Xóa tất cả" (FR-010).

Hành vi: nút Export bị vô hiệu hóa khi đang bận, chưa có file, chưa có nhân sự, hoặc khoảng ngày không hợp lệ; dòng gợi ý hiển thị lý do.

## ImportedFileList

Props:

| Prop | Kiểu | Ghi chú |
|------|------|---------|
| `files` | `FileEntry[]` | Không có file → không render |
| `onRemove` | `(file: FileEntry) => void` | Mở hộp xác nhận ở `TimelogPage` |
| `onRequestClearAll` | `() => void` | Mở hộp xác nhận xóa tất cả |
| `disabled` | boolean | |

Hành vi:

- Tiêu đề: tên mục, số file, và nút "Xóa tất cả" (ghost, bên phải). Nút này chỉ hiện khi có file.
- Danh sách: một hàng `ul` với `overflow-x-auto`; mỗi `li` là chip.
- Chip: chấm trạng thái có `role="img"` và `aria-label` (nhãn trạng thái), tên file, thống kê dòng, nút xóa `aria-label="Xóa <tên file>"`.
- Vùng cuộn cần `tabIndex={0}` và nhãn để điều hướng bàn phím (xem plan, Việc còn lại).

## DailySummaryTable

Props:

| Prop | Kiểu | Ghi chú |
|------|------|---------|
| `summaries` | `DailyUserSummary[]` | Toàn bộ phiên |
| `selectedUser` | `string \| null` | |
| `dateRange` | `DateRange` (tùy chọn) | Không truyền → không lọc (tương thích ngược) |

Hành vi:

- Chỉ hiển thị dòng có `user === selectedUser` và `date ∈ [start, end]`.
- Số đếm trong badge là số dòng sau lọc.
- Thông điệp rỗng:
  - chưa chọn nhân sự → `tableEmptyNoPersonnel`;
  - nhân sự có dữ liệu nhưng ngoài khoảng → `tableEmptyForRange`;
  - nhân sự không có dữ liệu → `tableEmptyForUser`.
- Cột giờ căn phải; tiêu đề bảng dính khi cuộn.

## TimelogPage

- Truyền `onRequestClearAll={() => setConfirmClear(true)}` cho `ImportedFileList`.
- Truyền `dateRange` cho `DailySummaryTable`.
- Hộp xác nhận xóa tất cả (`ConfirmDialog`) giữ nguyên.
- Không render `ExportResultPanel`. Sau khi xuất thành công, hiện `ExportSuccessBanner` ngay **dưới tiêu đề trang, phía trên thanh công cụ** (`outputPath` là đường dẫn đầy đủ, nút đóng xóa thông báo). Lỗi xuất hiện trong `ErrorBanner` ở cùng vị trí.
- Khung trạng thái rỗng "Tổng hợp giờ làm" (`EmptyState`) dùng `className="bg-card"` (nền trắng đặc, đồng bộ các thẻ khác), không dùng `bg-card/70`.

## ExportSuccessBanner

| Prop | Kiểu | Ghi chú |
|------|------|---------|
| `outputPath` | `string` | Đường dẫn đầy đủ của tệp đã lưu, hiển thị nguyên văn (`data-testid="export-success-path"`) |
| `onDismiss` | `() => void` (tùy chọn) | Có nút "Đóng" khi truyền vào |
