# Quickstart: Kiểm chứng 003

**Date**: 2026-12-18 | **Plan**: [plan.md](./plan.md)

Hướng dẫn chạy để kiểm chứng feature. Không chứa mã triển khai.

## Điều kiện

- Windows 10/11 với WebView2.
- Rust stable và Cargo trong PATH (`%USERPROFILE%\.cargo\bin`).
- Node.js và npm; dependency đã cài (`npm install`).
- File mẫu: `timelog (1).csv` (12 nhân sự, dữ liệu 01/12–17/12/2026) và `timelog.csv` ở thư mục gốc repo.

## 1. Kiểm tra tự động

Từ thư mục gốc repo:

```text
cargo test --manifest-path src-tauri/Cargo.toml
npx tsc --noEmit
npx vitest run
```

Kỳ vọng: Rust pass toàn bộ; `tsc` không lỗi; vitest 19 file, 124 test pass (hoặc nhiều hơn nếu thêm test).

Các test liên quan trực tiếp đến 003:

- `src-tauri/tests/app_flow_integration.rs` (bước 7): kỳ không có dữ liệu vẫn xuất đủ nhân sự.
- `src-tauri/tests/export_integration.rs`: phiên rỗng → `NO_EMPLOYEES_IN_PERIOD`.
- `tests/unit/components/daily-summary-range.test.tsx`: lọc theo khoảng và thông điệp khi rỗng.
- `tests/unit/components/a11y.test.tsx`: danh sách file ngang và nút Xóa tất cả.
- `tests/integration/timelog-flow.test.tsx`: thứ tự Tab từ nút chọn CSV đến ô ngày và nút Export.

## 2. Kiểm chứng thủ công trên app

1. Chạy app: `npm run tauri dev` (hoặc chạy `src-tauri\target\debug\worklog.exe` sau khi `npm run dev` đang chạy).
2. Bấm **Chọn tệp CSV**, chọn `timelog (1).csv`.
3. **Kỳ có dữ liệu**: đặt từ 12/01/2026 đến 12/17/2026. Bảng hiện đủ dòng của nhân sự đang chọn. Bấm **Xuất báo cáo** → thông báo thành công, số nhân sự xuất = 12.
4. **Kỳ không có dữ liệu**: đặt từ 01/01/2026 đến 01/31/2026. Bảng của nhân sự đang chọn hiện thông điệp "không có giờ làm trong khoảng ngày đã chọn". Bấm **Xuất báo cáo** → vẫn thành công, số nhân sự xuất = 12, file mới có tên `…-20260101-20260131.xlsx`.
5. **Đổi khoảng**: đang ở kỳ 12/01–12/17, đổi sang 12/15–12/31. Bảng chỉ còn dòng từ 12/15 trở đi, không cần bấm gì khác.
6. **Bố cục**: danh sách file nằm trên một hàng; không có nút Xóa tất cả trên thanh công cụ. Bấm **Xóa tất cả** ở tiêu đề danh sách → hộp xác nhận hiện ra; bấm Hủy → không đổi gì; bấm xác nhận → mọi file bị gỡ.
7. **Bàn phím**: Tab từ nút chọn CSV đến ô "Từ ngày", "Đến ngày", rồi nút Xuất báo cáo; Enter kích hoạt xuất.
8. **Xóa một file**: bấm × trên chip → hộp xác nhận → bảng tổng hợp lại.

## 3. Kiểm tra giờ nghỉ (Clarification A)

Với nhân sự không có dòng nào trong kỳ, mở file xuất và kiểm tra sheet `TimeSheet_<short_name>`:

- Các ngày làm việc có giờ = 0, không có ghi chú.
- Ô giờ nghỉ trong sheet `実績稼働時間` của nhân sự đó bằng 0.
- Cột giờ làm chuẩn = H5 × C5 (đủ giờ chuẩn).

## Ghi nhận khi kiểm chứng

Ghi lại kết quả vào `tasks.md` sau khi chạy `/speckit.tasks`. Nếu một bước thất bại, mở issue hoặc bổ sung vào `Việc còn lại` trong [plan.md](./plan.md).
