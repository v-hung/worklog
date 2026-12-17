<!--
Sync Impact Report
==================
Version change: 1.0.0 → 1.1.0
Bump rationale: Bổ sung React Router (hash-based) làm công nghệ định tuyến frontend
bắt buộc cho Tauri WebView và yêu cầu giữ trạng thái phiên CSV khi chuyển trang;
mở rộng hướng dẫn kỹ thuật có ý nghĩa, không phá vỡ nguyên tắc hiện có (MINOR).
Phiên bản đầu tiên 1.0.0 (từ scaffold rỗng) được giữ trong lịch sử.

Modified principles:
  - I. Nền tảng Tauri + ReactJS/TypeScript (NON-NEGOTIABLE): bổ sung định tuyến
    React Router dạng hash phù hợp Tauri WebView và yêu cầu giữ state phiên CSV
    khi chuyển màn hình.
  - II, III, IV: giữ nguyên nội dung.

Added sections:
  - Ràng buộc Kỹ thuật: bổ sung React Router vào stack bắt buộc, ràng buộc định tuyến
    Tauri WebView và bảo toàn trạng thái danh sách file CSV đã nạp khi chuyển trang.

Removed sections:
  - Không có

Deferred TODOs:
  - Không có
-->

# Hiến pháp Dự án Timelog Desktop

## Nguyên tắc Cốt lõi

### I. Nền tảng Tauri + ReactJS/TypeScript (NON-NEGOTIABLE)

Ứng dụng desktop MUST được xây dựng trên Tauri với frontend là ReactJS sử dụng
TypeScript. Mọi xử lý CSV/Excel nặng và mọi thao tác hệ thống tệp MUST được tổ chức
rõ ràng giữa frontend React và backend Tauri: frontend chịu trách nhiệm hiển thị,
quản lý trạng thái UI và điều phối; backend Tauri (Rust) chịu trách nhiệm đọc/ghi tệp,
phân tích dữ liệu nặng, tổng hợp và xuất Excel. Giao tiếp giữa frontend và backend
MUST đi qua các lệnh Tauri có kiểu dữ liệu rõ ràng (typed contracts); frontend MUST NOT
truy cập trực tiếp hệ thống tệp ngoài cơ chế Tauri. Điều hướng giữa các màn hình
frontend MUST dùng React Router ở chế độ hash (`createHashRouter`/`HashRouter`) để
phù hợp với Tauri WebView không có server fallback cho History API, và trạng thái phiên
làm việc trên UI (đặc biệt danh sách file CSV đã nạp) MUST được giữ nguyên khi chuyển
trang thay vì bị mất do unmount trang.

Lý do: Tận dụng khả năng xử lý tệp và hiệu năng của backend Tauri trong khi giữ UI
React/TypeScript dễ bảo trì, đồng thời tránh phân tán logic nghiệp vụ giữa hai tầng.

### II. Kiến trúc Modular & Nguồn Chân lý Duy nhất cho Hằng số

Mã nguồn MUST được tổ chức theo cấu trúc modular rõ ràng, tách biệt tối thiểu các
lớp: models/types, constants/enums, services/parsers, excel/exporter, ui/components,
pages/hooks. Các chuỗi trạng thái, tên loại công việc, tên sheet, và mọi vị trí
hàng/cột/ô trong Excel MUST NOT được hardcode rải rác trong mã nguồn; tất cả MUST
được định nghĩa tập trung trong các tệp constant/enum tương ứng và được tham chiếu
từ nơi khác.

Lý do: Một nguồn chân lý duy nhất giúp thay đổi cấu trúc báo cáo, nhãn trạng thái
hoặc bố cục Excel chỉ ở một nơi, giảm lỗi không đồng bộ và tăng khả năng kiểm thử.

### III. An toàn File Xuất Excel

Khi xuất tệp Excel, nếu tên tệp đích đã tồn tại, hệ thống MUST tự động thêm hậu tố
(1), (2), (3), ... trước phần mở rộng tệp cho đến khi tìm được tên chưa tồn tại.
Hệ thống MUST NOT ghi đè hoặc xóa tệp đã tồn tại trong bất kỳ trường hợp nào, kể cả
khi xử lý đồng thời hoặc khi tên tệp chứa nhiều dấu chấm.

Lý do: Bảo vệ dữ liệu báo cáo người dùng khỏi mất mát ngoài ý muốn và loại bỏ rủi ro
ghi đè âm thầm.

### IV. Kiểm thử Bắt buộc cho Tính toán, Tổng hợp & Xuất Excel

Mọi module tính toán, tổng hợp dữ liệu và xuất Excel MUST có unit test hoặc
integration test rõ ràng, bao gồm kiểm thử quy tắc hậu tố tên tệp khi trùng tên.
Toàn bộ bộ kiểm thử của dự án MUST chạy và pass trước khi hoàn tất từng phase; một
phase MUST NOT được coi là hoàn tất nếu còn test thất bại hoặc bị bỏ qua không có
lý do được ghi nhận.

Lý do: Các phép tính và xuất báo cáo là chức năng cốt lõi; kiểm thử tự động bảo đảm
độ chính xác và ngăn hồi quy qua từng phase phát triển.

## Ràng buộc Kỹ thuật

- **Stack bắt buộc**: Tauri (backend Rust) + ReactJS + TypeScript (frontend) +
  React Router (`react-router-dom`) cho định tuyến SPA.
- **Định tuyến Tauri WebView**: dùng React Router dạng hash (`createHashRouter` hoặc
  `HashRouter`) thay cho History API/BrowserRouter để tránh lỗi khi tải lại hoặc định
  tuyến sâu trên custom protocol của Tauri. Định nghĩa route tập trung trong
  `constants/routes.ts`, dùng layout chung (`AppLayout` + `Outlet`/`NavLink`) cho các
  màn hình Timelog, Nhân sự và Xuất báo cáo.
- **Bảo toàn trạng thái phiên UI**: danh sách file CSV đã nạp, cảnh báo và dữ liệu tổng
  hợp trên frontend MUST được giữ khi chuyển trang (ví dụ đặt state dùng chung trong
  context/provider ở cấp trên router hoặc đồng bộ lại từ backend `get_timelog_session`);
  không được để state cục bộ của trang bị mất khi trang unmount.
- **Cấu trúc thư mục tối thiểu**:
  - `models/` hoặc `types/`: định nghĩa kiểu dữ liệu và interface dùng chung.
  - `constants/` hoặc `enums/`: trạng thái, loại công việc, tên sheet, tọa độ
    hàng/cột/ô Excel và mọi hằng số nghiệp vụ khác.
  - `services/` hoặc `parsers/`: đọc và phân tích CSV/Excel, tổng hợp dữ liệu.
  - `excel/` hoặc `exporter/`: logic tạo và ghi tệp Excel.
  - `ui/components/`: thành phần giao diện tái sử dụng, bao gồm `components/layout/`.
  - `pages/`, `hooks/`, `context/` và router (`router.tsx`): màn hình, logic React,
    trạng thái phiên dùng chung và định tuyến.
- **Ranh giới frontend/backend**: logic phân tích, tổng hợp và xuất tệp chạy ở backend
  Tauri; frontend gọi qua lệnh Tauri với kiểu dữ liệu chia sẻ rõ ràng.
- **Không hardcode**: không lặp lại chuỗi trạng thái, tên loại công việc, tên sheet
  hay vị trí ô/cột/hàng ở bất kỳ tệp nào ngoài module constant/enum tương ứng.
- **An toàn ghi tệp**: quy trình tạo tên tệp duy nhất và ghi tệp phải tránh ghi đè
  ngay cả trong điều kiện cạnh tranh; phần hậu tố tuân theo đúng dạng `(1)`, `(2)`,
  `(3)` đặt trước phần mở rộng.

## Quy trình Phát triển & Cổng Chất lượng

- **Cổng kiểm thử theo phase**: mỗi phase chỉ được đánh dấu hoàn tất khi toàn bộ test
  liên quan (đơn vị và tích hợp) đã được viết, chạy và pass.
- **Phạm vi kiểm thử bắt buộc**: tính toán, tổng hợp dữ liệu, parse CSV/Excel, xuất
  Excel, và xử lý trùng tên tệp xuất (kiểm thử cả trường hợp có sẵn `(1)`, nhiều dấu
  chấm trong tên tệp).
- **Đánh giá tuân thủ**: mỗi thay đổi mã nguồn phải được rà soát theo các nguyên tắc
  I–IV, đặc biệt kiểm tra không có hằng số bị hardcode ngoài các tệp constant/enum.
- **Cập nhật hằng số**: khi bố cục Excel, trạng thái hoặc loại công việc thay đổi,
  cập nhật tại module constant/enum tương ứng và bổ sung/cập nhật test tương ứng.

## Governance

- Hiến pháp này có hiệu lực cao hơn các thực hành khác trong dự án; mọi tài liệu,
  kế hoạch và thay đổi mã nguồn phải tuân thủ hiến pháp.
- Sửa đổi hiến pháp yêu cầu: đề xuất thay đổi bằng văn bản, nêu rõ lý do và phạm vi
  ảnh hưởng, cập nhật Sync Impact Report, và được chấp thuận trước khi ghi vào tệp.
- Chính sách phiên bản theo SemVer: MAJOR cho thay đổi không tương thích hoặc loại bỏ/
  định nghĩa lại nguyên tắc; MINOR cho việc thêm nguyên tắc/mục hoặc mở rộng hướng dẫn
  có ý nghĩa; PATCH cho làm rõ, sửa lỗi chữ nghĩa hoặc tinh chỉnh không thay đổi ngữ nghĩa.
- Mọi thay đổi phải rà soát tính tuân thủ; mọi ngoại lệ đối với nguyên tắc MUST được
  ghi chú rõ lý do và phê duyệt trong đánh giá thay đổi.

**Version**: 1.1.0 | **Ratified**: 2026-12-17 | **Last Amended**: 2026-12-17
