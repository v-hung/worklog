# Research: Xuất báo cáo đủ nhân sự theo kỳ và cập nhật bố cục Timelog

**Date**: 2026-12-18 | **Plan**: [plan.md](./plan.md)

Không còn `NEEDS CLARIFICATION` nào. Câu hỏi về giờ nghỉ đã được chốt trong spec (Clarifications, Session 2026-12-18).

## 1. Phạm vi nhân sự khi xuất

- **Decision**: lấy danh sách nhân sự từ mọi `DailyUserSummary` của phiên, không lọc theo `period_start`/`period_end`. Chỉ lọc ngày khi gán dòng vào kỳ.
- **Rationale**: spec FR-001 yêu cầu mọi nhân sự trong phiên. Phiên đã chứa đủ dữ liệu cho mọi ngày của mọi nhân sự, nên không cần thay đổi `SessionStore`.
- **Alternatives considered**:
  - Thêm trường `users` vào `TimelogSessionView`: đúng hơn về mô hình nhưng đổi bindings và contract IPC không cần thiết.
  - Lọc ở frontend rồi truyền danh sách nhân sự vào lệnh export: làm lệnh phụ thuộc vào trạng thái UI, và trùng logic giữa hai bên.

## 2. Giờ nghỉ của ngày không có dữ liệu

- **Decision**: giữ công thức hiện có. Ngày không có dòng timelog không cộng giờ nghỉ. Nhân sự không có giờ trong kỳ có giờ làm chuẩn = `H5 × C5`, giờ nghỉ = 0.
- **Rationale**: Clarification A trong spec. Khớp quy tắc trong `note.md` ("giờ nghỉ tính theo từng ngày nhân viên làm mà không đủ 8, bỏ qua ngày nghỉ") và không đổi số liệu của người có dữ liệu.
- **Alternatives considered**: tính ngày trống là nghỉ đủ giờ chuẩn (Option B/C trong câu hỏi). Bị loại vì đổi số liệu của người có thiếu vài ngày, hoặc tạo quy tắc đặc biệt chỉ cho người không có dữ liệu.
- **Lưu ý cho người review**: kết quả là nhân sự không có giờ vẫn có D = đầy đủ giờ chuẩn. Đây là hệ quả đã biết, không phải lỗi.

## 3. Nơi lọc bảng chi tiết theo khoảng ngày

- **Decision**: lọc trong `DailySummaryTable` bằng so sánh chuỗi ISO (`date` là `YYYY-MM-DD`), nhận `dateRange` là prop.
- **Rationale**: dữ liệu đã có trên frontend (`summaries`), khoảng ngày là state UI, và FR-006 yêu cầu cập nhật ngay.
- **Alternatives considered**: gọi `get_timelog_session` với khoảng ngày. Thừa IPC và tăng độ trễ.

## 4. Thông điệp khi nhân sự không có dòng trong khoảng

- **Decision**: thêm `tableEmptyForRange` riêng. Thứ tự chọn thông điệp: chưa chọn nhân sự → `tableEmptyNoPersonnel`; nhân sự có dữ liệu ở ngoài khoảng → `tableEmptyForRange`; nhân sự không có dữ liệu nào → `tableEmptyForUser`.
- **Rationale**: FR-007 yêu cầu thông điệp riêng cho khoảng ngày.

## 5. Vị trí nút Xóa tất cả và xác nhận

- **Decision**: nút nằm trong tiêu đề của `ImportedFileList` (prop `onRequestClearAll`). Hộp xác nhận vẫn là `ConfirmDialog` trong `TimelogPage` (đã có sẵn).
- **Rationale**: FR-010, FR-011; constitution V yêu cầu xác nhận trước khi xóa.

## 6. Danh sách file ngang

- **Decision**: `ul` với `flex gap-2 overflow-x-auto`, mỗi file là chip `shrink-0`. Chấm màu cho trạng thái kèm `aria-label` và `title`. Nút xóa là `icon-xs` có `aria-label`.
- **Rationale**: FR-008 yêu cầu một hàng; cuộn ngang giữ chiều cao cố định.
- **Alternatives considered**:
  - Xuống dòng (`flex-wrap`): không tiết kiệm diện tích như yêu cầu.
  - Giữ danh sách dọc có `max-h`: trái với yêu cầu.
- **Risk**: vùng cuộn không focus được bằng bàn phím (xem plan, Việc còn lại mục 2).

## 7. Bố cục và màu sắc

- **Decision**: đổi token trong `src/styles/app.css` (nền giấy ấm, màu nhấn xanh thẫm, bỏ gradient nền), thu gọn header và khoảng cách. Không thêm font mới.
- **Rationale**: ứng dụng chạy offline trên Windows; font hệ thống (Segoe UI) hỗ trợ tiếng Việt và tiếng Nhật, không cần tải font. Constitution I và V yêu cầu token tập trung.
- **Alternatives considered**: nhập font qua CDN hoặc `@fontsource`. Bị loại vì cần mạng hoặc thêm dependency.

## 8. Căn lề cột số và cố định tiêu đề bảng

- **Decision**: cột giờ căn phải (`text-right`). `TableHeader` có `sticky top-0 z-10 bg-muted`; vùng bảng `overflow-auto`.
- **Rationale**: đọc số dễ hơn; bảng chiếm phần còn lại của màn hình, tiêu đề vẫn thấy khi cuộn.
- **Lưu ý**: thay đổi này ảnh hưởng `DataTable` dùng chung, các bảng trong Settings cũng nhận tiêu đề dính. Đã kiểm tra bằng test toàn bộ.
