<!--
Sync Impact Report
==================
Version change: 1.1.0 → 1.2.0
Bump rationale: Bổ sung Tailwind CSS + shadcn/ui làm hệ thống styling và UI
component chuẩn, tách primitive tại src/components/ui/; chuẩn hóa cấu trúc route
tại src/routes/ (React Router hash-based) và quy chuẩn styling bắt buộc. Đây là
mở rộng hướng dẫn có ý nghĩa, không phá vỡ nguyên tắc hiện có (MINOR).

Modified principles:
  - I. Nền tảng Tauri + ReactJS/TypeScript (NON-NEGOTIABLE): giữ nguyên yêu cầu
    React Router hash-based và bảo toàn state phiên CSV; bổ sung stack UI
    Tailwind CSS + shadcn/ui cho frontend React.
  - II. Kiến trúc Modular & Nguồn Chân lý Duy nhất: bổ sung tách bạch primitive
    UI tại src/components/ui/ và cấu trúc routes/, pages/, components/ui/.
  - III, IV: giữ nguyên nội dung.

Added sections:
  - Ràng buộc Kỹ thuật: bổ sung Tailwind CSS + shadcn/ui vào stack bắt buộc, quy
    chuẩn styling/theme/component và cấu trúc thư mục routes/, pages/, components/ui/.

Removed sections:
  - Không có

Deferred TODOs:
  - Không có
-->

# Hiến pháp Dự án Timelog Desktop

## Nguyên tắc Cốt lõi

### I. Nền tảng Tauri + ReactJS/TypeScript (NON-NEGOTIABLE)

Ứng dụng desktop MUST được xây dựng trên Tauri với frontend là ReactJS sử dụng
TypeScript, được styling bằng Tailwind CSS và xây dựng UI component trên shadcn/ui.
Mọi xử lý CSV/Excel nặng và mọi thao tác hệ thống tệp MUST được tổ chức rõ ràng giữa
frontend React và backend Tauri: frontend chịu trách nhiệm hiển thị, quản lý trạng
thái UI và điều phối; backend Tauri (Rust) chịu trách nhiệm đọc/ghi tệp, phân tích dữ
liệu nặng, tổng hợp và xuất Excel. Giao tiếp giữa frontend và backend MUST đi qua các
lệnh Tauri có kiểu dữ liệu rõ ràng (typed contracts); frontend MUST NOT truy cập trực
tiếp hệ thống tệp ngoài cơ chế Tauri. Điều hướng giữa các màn hình frontend MUST dùng
React Router ở chế độ hash (`createHashRouter`/`HashRouter`) đặt trong `src/routes/`
để phù hợp với Tauri WebView không có server fallback cho History API, và trạng thái
phiên làm việc trên UI (đặc biệt danh sách file CSV đã nạp) MUST được giữ nguyên khi
chuyển trang thay vì bị mất do unmount trang.

Lý do: Tận dụng khả năng xử lý tệp và hiệu năng của backend Tauri trong khi giữ UI
React/TypeScript dễ bảo trì, đồng thời tránh phân tán logic nghiệp vụ giữa hai tầng.

### II. Kiến trúc Modular & Nguồn Chân lý Duy nhất cho Hằng số

Mã nguồn MUST được tổ chức theo cấu trúc modular rõ ràng, tách biệt tối thiểu các
lớp: models/types, constants/enums, services/parsers, excel/exporter, ui/components
(primitive shadcn/ui tách riêng tại `src/components/ui/`), routes/, pages/hooks. Các
chuỗi trạng thái, tên loại công việc, tên sheet, và mọi vị trí hàng/cột/ô trong Excel
MUST NOT được hardcode rải rác trong mã nguồn; tất cả MUST được định nghĩa tập trung
trong các tệp constant/enum tương ứng và được tham chiếu từ nơi khác.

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
  Tailwind CSS + shadcn/ui cho styling/UI component + React Router (`react-router-dom`)
  cho định tuyến SPA.
- **Định tuyến Tauri WebView**: dùng React Router dạng hash (`createHashRouter` hoặc
  `HashRouter`) thay cho History API/BrowserRouter để tránh lỗi khi tải lại hoặc định
  tuyến sâu trên custom protocol của Tauri. Router và layout route MUST đặt trong
  `src/routes/` (ví dụ `routes/router.tsx`, `routes/AppLayout.tsx`); path/label định
  nghĩa tập trung trong `constants/routes.ts`; dùng layout chung (`AppLayout` +
  `Outlet`/`NavLink`) cho các màn hình Timelog, Nhân sự và Xuất báo cáo.
- **Bảo toàn trạng thái phiên UI**: danh sách file CSV đã nạp, cảnh báo và dữ liệu tổng
  hợp trên frontend MUST được giữ khi chuyển trang (ví dụ đặt state dùng chung trong
  context/provider ở cấp trên router hoặc đồng bộ lại từ backend `get_timelog_session`);
  không được để state cục bộ của trang bị mất khi trang unmount.
- **Quy chuẩn Styling & UI Components**:
  - Tailwind CSS MUST là hệ thống styling mặc định cho toàn bộ frontend; hạn chế tối đa
    CSS tùy biến ngoài entry Tailwind và các token/theme dùng chung.
  - shadcn/ui MUST là nền tảng cho các UI primitive chuẩn (Button, Input, Dialog,
    Table, Select, Badge, Card, Tabs, Toast...); primitive MUST đặt tại
    `src/components/ui/` và không trộn logic nghiệp vụ vào đó.
  - Component đặc thù nghiệp vụ MUST compose từ primitive ở `src/components/ui/` và
    đặt ngoài thư mục `ui/` (ví dụ `components/common/`, `components/files/`,
    `components/timelog/`, `components/employees/`, `components/report/`).
  - Theme/token (màu, spacing, radius, typography, dark mode nếu có) MUST tập trung ở
    entry CSS Tailwind (`src/styles/app.css`) và cấu hình shadcn (`components.json`);
    MUST NOT hardcode màu sắc/lớp style lặp lại rải rác hoặc dùng inline style tùy ý
    ngoại trừ giá trị động thực sự cần thiết.
  - Biến thể component MUST quản lý bằng `cva`/variant của shadcn thay vì tạo nhiều
    component trùng lặp; tiện ích ghép class dùng `cn()` từ `src/lib/utils.ts`.
  - Primitive shadcn/ui MUST bảo đảm accessibility (keyboard, focus, ARIA) theo chuẩn
    Radix và dùng semantic token thay cho mã màu cứng.
- **Cấu trúc thư mục tối thiểu**:
  - `models/` hoặc `types/`: định nghĩa kiểu dữ liệu và interface dùng chung.
  - `constants/` hoặc `enums/`: trạng thái, loại công việc, tên sheet, tọa độ
    hàng/cột/ô Excel và mọi hằng số nghiệp vụ khác.
  - `services/` hoặc `parsers/`: đọc và phân tích CSV/Excel, tổng hợp dữ liệu.
  - `excel/` hoặc `exporter/`: logic tạo và ghi tệp Excel.
  - `routes/`: định nghĩa router hash-based, layout route và cấu hình route (`router.tsx`,
    `AppLayout.tsx`).
  - `pages/`: component cấp trang gắn với từng route (Timelog, Employees, Export).
  - `components/ui/`: primitive UI chuẩn theo shadcn/ui, không chứa logic nghiệp vụ.
  - `components/`: các component nghiệp vụ/tái sử dụng khác compose từ `components/ui/`.
  - `hooks/`, `context/`, `lib/` và `styles/`: logic React, trạng thái phiên dùng chung,
    tiện ích (`cn()`) và entry Tailwind/theme.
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
  I–IV, đặc biệt kiểm tra không có hằng số bị hardcode ngoài các tệp constant/enum,
  primitive UI nằm đúng `src/components/ui/`, và styling dùng Tailwind/shadcn theo quy
  chuẩn thay vì CSS/inline style tùy ý.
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

**Version**: 1.2.0 | **Ratified**: 2026-12-17 | **Last Amended**: 2026-12-17
