# Data Model: Xuất báo cáo đủ nhân sự theo kỳ và cập nhật bố cục Timelog

**Date**: 2026-12-18 | **Plan**: [plan.md](./plan.md)

Không có entity mới và không có trường mới trong bindings. Tài liệu này ghi các thực thể đã có và cách chúng được dùng trong 003.

## Thực thể có sẵn (không đổi)

### TimelogSessionView (backend → frontend)

| Trường | Kiểu | Ghi chú |
|--------|------|---------|
| `files` | `FileEntry[]` | Mỗi file có `id`, `fileName`, `rowCount`, `validRowCount`, `warningCount`, `status` |
| `warnings` | `RowWarning[]` | Không đổi |
| `summaries` | `DailyUserSummary[]` | Một dòng cho mỗi cặp (nhân sự, ngày) có dữ liệu, không lọc theo kỳ |

### DailyUserSummary

| Trường | Kiểu | Ghi chú |
|--------|------|---------|
| `user` | string | Tên gốc trong CSV. Dùng làm khóa nhân sự |
| `date` | string `YYYY-MM-DD` | So sánh chuỗi được vì định dạng cố định |
| `mainWorkHours`, `supportHours`, `waitingHours`, `overtimeHours`, `totalHours` | number | |
| `comments` | string[] | |

### DateRange (frontend, `src/models/ui.ts`)

| Trường | Kiểu | Ghi chú |
|--------|------|---------|
| `start` | string `YYYY-MM-DD` | Ngày đầu kỳ, bao gồm |
| `end` | string `YYYY-MM-DD` | Ngày cuối kỳ, bao gồm |

## Quan hệ và quy tắc dẫn xuất

- **Danh sách nhân sự trong phiên** = tập `user` khác nhau trong `summaries`. Dùng cho carousel và cho xuất báo cáo. Không phụ thuộc `DateRange`.
- **Nhân sự trong kỳ** (khi xuất) = mọi nhân sự của phiên. Với mỗi ngày làm việc (Thứ 2–Thứ 6, không phải ngày lễ) của `[period_start, period_end]`:
  - có dòng `DailyUserSummary` → dùng giờ thực tế, cộng giờ nghỉ nếu tổng < giờ chuẩn;
  - không có dòng → giờ bằng 0, không cộng giờ nghỉ (Clarification A).
- **Bảng chi tiết** = các `DailyUserSummary` có `user` đang chọn và `date` trong `DateRange` (bao gồm hai đầu mút), sắp xếp theo `date`.
- **Xuất báo cáo rỗng**: chỉ khi phiên không có `summaries` nào → `NO_EMPLOYEES_IN_PERIOD`.

## Trạng thái UI

| State | Nơi giữ | Ghi chú |
|-------|---------|---------|
| `dateRange` | `TimelogSessionContext` | Không đổi. Được truyền xuống `TimelogToolbar` và `DailySummaryTable` |
| `selectedUser` | `TimelogSessionContext` | Không đổi |
| `pendingRemoval`, `confirmClear` | `TimelogPage` | Trạng thái hộp xác nhận. Xóa tất cả đặt `confirmClear = true` |

Không có thay đổi chuyển trạng thái nào ngoài việc `confirmClear` được mở từ `ImportedFileList`.
