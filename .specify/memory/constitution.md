<!--
Sync Impact Report
==================
Version change: 1.2.0 → 1.3.0
Bump rationale: Bổ sung nguyên tắc UI/UX (hiện đại, nhất quán, accessible, xóa an
toàn có xác nhận) và nguyên tắc cấu hình (export/import CSV cho mapping nhân sự và
ngày nghỉ lễ, import thay thế toàn bộ, validate và atomic); thay đổi cấu trúc điều
hướng còn 2 màn hình `/timelog` và `/settings`, bỏ trang Nhân sự và trang Xuất báo
cáo riêng; bổ sung quy tắc Excel (dải công thức tổng hợp, tên file theo khoảng ngày
của kỳ, ô H5 sheet 実績稼働時間). Đây là mở rộng hướng dẫn có ý nghĩa, giữ nguyên
các nguyên tắc hiện có (MINOR).

Modified principles:
  - I. Nền tảng Tauri + ReactJS/TypeScript (NON-NEGOTIABLE): giữ nguyên stack và
    bảo toàn state phiên; cập nhật ngữ cảnh điều hướng còn 2 màn hình `/timelog`
    và `/settings`.
  - II. Kiến trúc Modular & Nguồn Chân lý Duy nhất cho Hằng số: giữ nguyên nguyên
    tắc; cập nhật ví dụ component nghiệp vụ và `pages/` còn Timelog, Settings.
  - III. An toàn File Xuất Excel: giữ nguyên; bổ sung liên kết tới quy tắc tên file
    xuất theo khoảng ngày của kỳ trong Ràng buộc Kỹ thuật.
  - IV. Kiểm thử Bắt buộc cho Tính toán, Tổng hợp & Xuất Excel: giữ nguyên; mở rộng
    phạm vi kiểm thử cho import/export CSV cấu hình và các quy tắc Excel mới.

Added principles:
  - V. UI/UX Hiện đại, Nhất quán & Accessible: giao diện hiện đại, nhất quán,
    accessible; thao tác xóa có nút rõ ràng và bước xác nhận, không dùng cử chỉ
    vuốt/kéo dễ gây xóa nhầm (đặc biệt trên carousel nhân sự).
  - VI. Cấu hình An toàn & Toàn vẹn: mapping nhân sự và ngày nghỉ lễ hỗ trợ
    export/import CSV; import thay thế toàn bộ danh sách, validate và atomic (lỗi
    thì giữ nguyên dữ liệu cũ).

Added sections (nội dung bổ sung trong mục hiện có):
  - Ràng buộc Kỹ thuật: cấu trúc điều hướng 2 màn hình `/timelog`, `/settings`;
    quy chuẩn UI/UX và xóa an toàn; quy tắc export/import CSV cấu hình; quy tắc
    Excel (công thức tổng hợp dùng dải từ dòng dữ liệu đầu tiên đến dòng ngay trên
    dòng hiện tại, tên file xuất theo khoảng ngày của kỳ, ô H5 sheet 実績稼働時間
    phản ánh số ngày làm việc thực tế của kỳ).

Removed sections / nội dung:
  - Bỏ trang Nhân sự và trang Xuất báo cáo riêng cùng các tham chiếu 3 trang
    Timelog/Nhân sự/Xuất báo cáo khỏi mô tả định tuyến, cấu trúc thư mục và
    layout.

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
để phù hợp với Tauri WebView không có server fallback cho History API. Ứng dụng chỉ có
2 màn hình chính là `/timelog` và `/settings`; trạng thái phiên làm việc trên UI (đặc
biệt danh sách file CSV đã nạp, khoảng ngày đã chọn và dữ liệu tổng hợp) MUST được giữ
nguyên khi chuyển giữa các màn hình thay vì bị mất do unmount trang.

Lý do: Tận dụng khả năng xử lý tệp và hiệu năng của backend Tauri trong khi giữ UI
React/TypeScript dễ bảo trì, đồng thời tránh phân tán logic nghiệp vụ giữa hai tầng.

### II. Kiến trúc Modular & Nguồn Chân lý Duy nhất cho Hằng số

Mã nguồn MUST được tổ chức theo cấu trúc modular rõ ràng, tách biệt tối thiểu các
lớp: models/types, constants/enums, services/parsers, excel/exporter, ui/components
(primitive shadcn/ui tách riêng tại `src/components/ui/`), routes/, pages/hooks. Các
chuỗi trạng thái, tên loại công việc, tên sheet, tên mặc định/cấu trúc tệp xuất, và
mọi vị trí hàng/cột/ô trong Excel MUST NOT được hardcode rải rác trong mã nguồn; tất
cả MUST được định nghĩa tập trung trong các tệp constant/enum tương ứng và được tham
chiếu từ nơi khác.

Lý do: Một nguồn chân lý duy nhất giúp thay đổi cấu trúc báo cáo, nhãn trạng thái
hoặc bố cục Excel chỉ ở một nơi, giảm lỗi không đồng bộ và tăng khả năng kiểm thử.

### III. An toàn File Xuất Excel

Khi xuất tệp Excel, nếu tên tệp đích đã tồn tại, hệ thống MUST tự động thêm hậu tố
(1), (2), (3), ... trước phần mở rộng tệp cho đến khi tìm được tên chưa tồn tại.
Hệ thống MUST NOT ghi đè hoặc xóa tệp đã tồn tại trong bất kỳ trường hợp nào, kể cả
khi xử lý đồng thời hoặc khi tên tệp chứa nhiều dấu chấm. Tên tệp xuất MUST phản ánh
khoảng ngày của kỳ báo cáo theo quy tắc trong Ràng buộc Kỹ thuật.

Lý do: Bảo vệ dữ liệu báo cáo người dùng khỏi mất mát ngoài ý muốn và loại bỏ rủi ro
ghi đè âm thầm.

### IV. Kiểm thử Bắt buộc cho Tính toán, Tổng hợp & Xuất Excel

Mọi module tính toán, tổng hợp dữ liệu và xuất Excel MUST có unit test hoặc
integration test rõ ràng, bao gồm kiểm thử quy tắc hậu tố tên tệp khi trùng tên, quy
tắc dải công thức tổng hợp, tên tệp xuất theo khoảng ngày của kỳ và giá trị ô H5
sheet 実績稼働時間. Mọi logic export/import CSV cho mapping nhân sự và ngày nghỉ lễ
MUST có test cho trường hợp hợp lệ, dữ liệu lỗi (giữ nguyên dữ liệu cũ) và thay thế
toàn bộ danh sách. Toàn bộ bộ kiểm thử của dự án MUST chạy và pass trước khi hoàn
tất từng phase; một phase MUST NOT được coi là hoàn tất nếu còn test thất bại hoặc bị
bỏ qua không có lý do được ghi nhận.

Lý do: Các phép tính và xuất báo cáo là chức năng cốt lõi; kiểm thử tự động bảo đảm
độ chính xác và ngăn hồi quy qua từng phase phát triển.

### V. UI/UX Hiện đại, Nhất quán & Accessible

Giao diện MUST hiện đại, nhất quán về bố cục, typography, spacing, màu sắc và trạng
thái tương tác (hover, focus, disabled, loading, empty, error) trên toàn ứng dụng.
Giao diện MUST đáp ứng accessibility: điều hướng bằng bàn phím, focus visible, nhãn
ARIA đầy đủ cho control và biểu tượng, tương phản màu đủ đọc, và mọi hành động quan
trọng đều có nhãn văn bản rõ ràng. Thao tác xóa (file, mapping nhân sự, ngày nghỉ lễ
hoặc mục dữ liệu bất kỳ) MUST có nút xóa tường minh và bước xác nhận trước khi thực
hiện; MUST NOT dùng cử chỉ vuốt/kéo hoặc tương tác kéo-thả ẩn để kích hoạt xóa nhằm
tránh xóa nhầm, đặc biệt trên carousel nhân sự.

Lý do: Trải nghiệm nhất quán, dễ tiếp cận và phòng ngừa mất dữ liệu ngoài ý muốn cho
mọi nhóm người dùng.

### VI. Cấu hình An toàn & Toàn vẹn

Mapping nhân sự và ngày nghỉ lễ MUST hỗ trợ export/import CSV. Import CSV MUST thay
thế toàn bộ danh sách hiện tại (không merge từng phần), MUST validate toàn bộ dữ liệu
đầu vào (cấu trúc, cột bắt buộc, kiểu/định dạng giá trị, trùng lặp, giá trị hợp lệ)
trước khi áp dụng, và MUST thực hiện atomic: nếu có bất kỳ lỗi nào thì giữ nguyên
toàn bộ dữ liệu cũ và báo lỗi rõ ràng cho người dùng. Export CSV MUST tạo tệp có cấu
trúc cột tương thích với import để có thể round-trip.

Lý do: Đảm bảo cấu hình nhân sự và lịch nghỉ lễ có thể sao lưu/chia sẻ an toàn mà
không làm hỏng hoặc mất dữ liệu hiện có.

## Ràng buộc Kỹ thuật

- **Stack bắt buộc**: Tauri (backend Rust) + ReactJS + TypeScript (frontend) +
  Tailwind CSS + shadcn/ui cho styling/UI component + React Router (`react-router-dom`)
  cho định tuyến SPA.
- **Định tuyến Tauri WebView**: dùng React Router dạng hash (`createHashRouter` hoặc
  `HashRouter`) thay cho History API/BrowserRouter để tránh lỗi khi tải lại hoặc định
  tuyến sâu trên custom protocol của Tauri. Router và layout route MUST đặt trong
  `src/routes/` (ví dụ `routes/router.tsx`, `routes/AppLayout.tsx`); path/label định
  nghĩa tập trung trong `constants/routes.ts`. Ứng dụng chỉ có 2 màn hình chính:
  - `/timelog`: tích hợp chọn/kéo thả CSV, chọn khoảng ngày, export báo cáo, danh
    sách file, tab nhân sự dạng carousel và bảng dữ liệu luôn hiển thị.
  - `/settings`: sidebar menu bên trái + nội dung bên phải, gồm các tab Mapping nhân
    sự và Ngày nghỉ lễ.
  Layout chung (`AppLayout` + `Outlet`/`NavLink`) chỉ điều hướng giữa 2 màn hình
  `/timelog` và `/settings`; MUST NOT tồn tại trang Nhân sự và trang Xuất báo cáo
  riêng.
- **Bảo toàn trạng thái phiên UI**: danh sách file CSV đã nạp, cảnh báo, khoảng ngày
  đã chọn và dữ liệu tổng hợp trên frontend MUST được giữ khi chuyển giữa `/timelog`
  và `/settings` (ví dụ đặt state dùng chung trong context/provider ở cấp trên router
  hoặc đồng bộ lại từ backend `get_timelog_session`); không được để state cục bộ của
  trang bị mất khi trang unmount.
- **Quy chuẩn Styling & UI Components**:
  - Tailwind CSS MUST là hệ thống styling mặc định cho toàn bộ frontend; hạn chế tối đa
    CSS tùy biến ngoài entry Tailwind và các token/theme dùng chung.
  - shadcn/ui MUST là nền tảng cho các UI primitive chuẩn (Button, Input, Dialog,
    AlertDialog, Table, Select, Badge, Card, Tabs, Toast, Carousel...); primitive MUST
    đặt tại `src/components/ui/` và không trộn logic nghiệp vụ vào đó.
  - Component đặc thù nghiệp vụ MUST compose từ primitive ở `src/components/ui/` và
    đặt ngoài thư mục `ui/` (ví dụ `components/common/`, `components/files/`,
    `components/timelog/`, `components/settings/`).
  - Theme/token (màu, spacing, radius, typography, dark mode nếu có) MUST tập trung ở
    entry CSS Tailwind (`src/styles/app.css`) và cấu hình shadcn (`components.json`);
    MUST NOT hardcode màu sắc/lớp style lặp lại rải rác hoặc dùng inline style tùy ý
    ngoại trừ giá trị động thực sự cần thiết.
  - Biến thể component MUST quản lý bằng `cva`/variant của shadcn thay vì tạo nhiều
    component trùng lặp; tiện ích ghép class dùng `cn()` từ `src/lib/utils.ts`.
  - Primitive shadcn/ui MUST bảo đảm accessibility (keyboard, focus, ARIA) theo chuẩn
    Radix và dùng semantic token thay cho mã màu cứng.
- **Quy chuẩn UI/UX & Xóa An toàn**:
  - Mọi màn hình/component MUST giữ phong cách hiện đại, nhất quán, có đủ trạng thái
    loading/empty/error/disabled và phản hồi rõ ràng cho hành động người dùng.
  - Mọi control tương tác MUST accessible: focus visible, thao tác được bằng bàn phím,
    có nhãn/ARIA phù hợp, tương phản màu đạt chuẩn đọc và không phụ thuộc duy nhất
    vào màu sắc/màu icon để truyền tải thông tin.
  - Thao tác xóa MUST dùng nút xóa tường minh (có nhãn văn bản/icon kèm accessible
    name) và MUST qua bước xác nhận (ví dụ dialog xác nhận) trước khi xóa; MUST NOT
    gán hành vi xóa cho cử chỉ vuốt/kéo hoặc drag ngẫu nhiên trên carousel nhân sự
    hay bất kỳ danh sách nào khác.
  - Tab nhân sự dạng carousel trên `/timelog` MUST chỉ dùng cho việc chọn/chuyển
    nhân sự; không dùng thao tác vuốt/kéo để xóa và bảng dữ liệu MUST luôn hiển thị
    (không bị ẩn sau bước điều hướng riêng).
- **Quy tắc Cấu hình Export/Import CSV**:
  - Mapping nhân sự và Ngày nghỉ lễ trong `/settings` MUST hỗ trợ export CSV và import
    CSV; cấu trúc cột export MUST tương thích với import để round-trip.
  - Import CSV MUST thay thế toàn bộ danh sách hiện tại, MUST validate toàn bộ tệp
    (header/cột bắt buộc, kiểu dữ liệu, định dạng ngày nếu có, giá trị hợp lệ, trùng
    lặp) trước khi ghi nhận.
  - Import CSV MUST atomic: chỉ áp dụng khi toàn bộ dữ liệu hợp lệ; nếu có bất kỳ lỗi
    nào, dữ liệu cũ MUST được giữ nguyên hoàn toàn và người dùng nhận thông báo lỗi
    rõ ràng; MUST NOT có trạng thái ghi dở/danh sách bị thay thế một phần.
  - Export CSV MUST NOT ghi đè tệp hiện có trái với nguyên tắc an toàn tệp đã nêu.
- **Quy tắc Xuất Excel**:
  - Công thức tổng hợp MUST dùng dải từ dòng dữ liệu đầu tiên đến dòng ngay trên dòng
    hiện tại (ví dụ tổng ở dòng `n` dùng dải từ dòng dữ liệu đầu tiên tới `n-1`),
    không dùng dải cố định hay dải bao gồm dòng tổng.
  - Tên tệp xuất MUST theo khoảng ngày của kỳ báo cáo và MUST tuân thủ quy tắc hậu tố
    tránh ghi đè hiện có.
  - Ô `H5` của sheet `実績稼働時間` MUST phản ánh số ngày làm việc thực tế của kỳ (được
    xác định từ dữ liệu/cấu hình ngày nghỉ lễ, không hardcode).
  - Tọa độ ô, tên sheet, cấu trúc dải công thức và định dạng tên tệp MUST được định
    nghĩa tập trung trong module constant/enum tương ứng.
- **Cấu trúc thư mục tối thiểu**:
  - `models/` hoặc `types/`: định nghĩa kiểu dữ liệu và interface dùng chung.
  - `constants/` hoặc `enums/`: trạng thái, loại công việc, tên sheet, tọa độ
    hàng/cột/ô Excel và mọi hằng số nghiệp vụ khác.
  - `services/` hoặc `parsers/`: đọc và phân tích CSV/Excel, tổng hợp dữ liệu.
  - `excel/` hoặc `exporter/`: logic tạo và ghi tệp Excel.
  - `routes/`: định nghĩa router hash-based, layout route và cấu hình route (`router.tsx`,
    `AppLayout.tsx`).
  - `pages/`: component cấp trang gắn với từng route (chỉ còn Timelog và Settings).
  - `components/ui/`: primitive UI chuẩn theo shadcn/ui, không chứa logic nghiệp vụ.
  - `components/`: các component nghiệp vụ/tái sử dụng khác compose từ `components/ui/`
    (ví dụ `files/`, `timelog/` với carousel nhân sự và bảng dữ liệu, `settings/` với
    mapping và ngày nghỉ lễ).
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
  Excel (bao gồm dải công thức tổng hợp, tên tệp theo khoảng ngày của kỳ, ô H5 sheet
  実績稼働時間), xử lý trùng tên tệp xuất (kiểm thử cả trường hợp có sẵn `(1)`, nhiều
  dấu chấm trong tên tệp), và export/import CSV cho mapping nhân sự và ngày nghỉ lễ
  (hợp lệ, thay thế toàn bộ, lỗi validate giữ nguyên dữ liệu cũ).
- **Đánh giá tuân thủ**: mỗi thay đổi mã nguồn phải được rà soát theo các nguyên tắc
  I–VI, đặc biệt kiểm tra không có hằng số bị hardcode ngoài các tệp constant/enum,
  primitive UI nằm đúng `src/components/ui/`, styling dùng Tailwind/shadcn theo quy
  chuẩn thay vì CSS/inline style tùy ý, điều hướng chỉ gồm `/timelog` và `/settings`,
  xóa có xác nhận không dùng cử chỉ vuốt/kéo, và import CSV là atomic.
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

**Version**: 1.3.0 | **Ratified**: 2026-12-17 | **Last Amended**: 2026-12-17
