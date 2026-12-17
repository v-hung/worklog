# Feature Specification: Nâng cấp giao diện, Settings và xuất Excel

**Feature Branch**: `002-ui-settings-excel-upgrade`

**Created**: 2026-12-17

**Status**: Draft

**Input**: User description: "Tạo spec thay đổi mới cho đợt nâng cấp giao diện, Settings và xuất Excel của ứng dụng worklog. Spec nền hiện tại là specs/001-timelog-excel-report; đây là spec thay đổi, KHÔNG viết lại 001."

## Supersedes / Amends 001

Spec này là spec thay đổi, bổ sung và thay thế một phần `specs/001-timelog-excel-report/spec.md` (sau đây gọi là **001**). Không viết lại nội dung 001; các yêu cầu của 001 không bị liệt kê bên dưới vẫn giữ nguyên hiệu lực.

### Bỏ khỏi phạm vi so với 001

- **Bỏ trang Nhân sự riêng**: không còn màn hình/route quản lý nhân sự độc lập. Chức năng quản lý mapping nhân sự chuyển vào trang Settings.
- **Bỏ trang Xuất báo cáo riêng**: không còn màn hình/route xuất báo cáo độc lập. Chức năng chọn kỳ và xuất báo cáo được tích hợp vào trang Timelog.

### Yêu cầu của 001 bị thay thế

| Yêu cầu 001 | Nội dung cũ | Hành vi mới trong spec này |
|--------------|-------------|----------------------------|
| **FR-011** | Trang giao diện riêng để xem, thêm, sửa, xóa và lưu map nhân sự | Mapping nhân sự được quản lý trong tab "Mapping nhân sự" của trang Settings (US2), có thêm/sửa/xóa inline, Save, Export/Import CSV |
| **FR-014** | Chọn tháng/năm trên trang xuất báo cáo riêng; ghi đè khoảng ngày, số ngày chuẩn, ngày lễ trước khi xuất | Trang Timelog tích hợp chọn khoảng ngày "từ ngày đến ngày" và nút Export; không còn trang xuất riêng (US1). Ngày nghỉ lễ được cấu hình trong Settings; số ngày chuẩn/H5 được tính lại theo kỳ (US2, US4) |
| **FR-016** | Công thức dòng tổng cộng TimeSheet dùng dải từ hàng ngày đầu tiên đến hàng ngày cuối cùng thực tế | Công thức tổng hợp trong template/workbook xuất dùng dạng tổng từ dòng dữ liệu đầu tiên đến dòng ngay trên dòng hiện tại, ví dụ dòng tổng `N` dùng `=SUM(D6:D{N-1})`, tự cập nhật khi thêm/bớt dòng, không còn range cố định kiểu `=SUM(D6:D28)` (US4) |
| **FR-017** | `H5` sheet `実績稼働時間` hiển thị số ngày chuẩn tháng/kỳ, mặc định là số ngày của kỳ/tháng và có thể ghi đè | `H5` sheet `実績稼働時間` luôn được tính tự động đúng tổng số ngày làm việc thật của kỳ (loại cuối tuần và ngày lễ theo cấu hình, không còn ghi đè thủ công), không dùng số ngày cố định của tháng (US4) |
| **FR-019** | Công thức tổng hợp trong template/dashboard/count được sửa dùng phạm vi động | Công thức tổng hợp trong template/workbook xuất dùng dạng từ dòng dữ liệu đầu tiên đến dòng ngay trên dòng hiện tại, tự cập nhật khi thêm/bớt dòng (US4) |
| **FR-021** | Tên file xuất dạng `実績稼働時間管理表_製造第二課-[ngày tháng].xlsx` | Tên file xuất dùng khoảng ngày của kỳ dạng `YYYYMMDD`: `実績稼働時間管理表_製造第二課-<YYYYMMDD bắt đầu>-<YYYYMMDD kết thúc>.xlsx`; vẫn thêm hậu tố `(1)`, `(2)`... trước `.xlsx` nếu trùng (US4) |

### Yêu cầu của 001 vẫn giữ hiệu lực

Các yêu cầu còn lại của 001 vẫn có hiệu lực đầy đủ, bao gồm nhưng không giới hạn:

- Đọc, phân loại và tổng hợp dữ liệu CSV (chọn/kéo thả nhiều file, xử lý BOM/tiếng Nhật/comment nhiều dòng, cộng dồn không khử trùng, cảnh báo dòng lỗi, giữ nguyên `User` gốc khi tổng hợp).
- Map nhân sự được lưu bền vững, validate tên viết tắt/tên thật không rỗng và không trùng; ánh xạ `short_name`/`role` chỉ áp dụng khi xuất báo cáo.
- Xuất Excel dựa trên template gốc `実績稼働時間管理表_製造第二課.xlsx`, **không ghi đè file template gốc**; cấu trúc sheet `実績稼働時間`, `集計_Dashboard`, `TimeSheet_<short_name>`; xử lý ngày lễ, chèn dòng/cột, biểu đồ và tham chiếu chéo theo 001.
- **Không ghi đè file cũ**: nếu tên đích tồn tại (kể cả đã có `(1)` hoặc nhiều dấu chấm), tự thêm hậu tố `(1)`, `(2)`... trước phần mở rộng.
- **Recalc công thức** trước khi lưu và không để lỗi công thức/tham chiếu.
- **Test bắt buộc** theo Hiến pháp cho tính toán, tổng hợp, xuất Excel, quy tắc hậu tố tên file, dải công thức tổng hợp, tên file theo khoảng ngày, giá trị `H5`, và export/import CSV (hợp lệ, thay thế toàn bộ, lỗi giữ nguyên dữ liệu cũ). Mọi test dự án phải chạy và pass trước khi hoàn tất phase.

## Clarifications

### Session 2026-12-17

- Q: Ô H5 của sheet 実績稼働時間 có nên luôn được tính tự động bằng số ngày làm việc thực tế của kỳ (Thứ 2–Thứ 6 trừ ngày lễ) và bỏ hẳn khả năng ghi đè số ngày chuẩn, trong khi công thức D9 vẫn giữ `=$H$5*$C$5-<giờ nghỉ>`? → A: Luôn tự tính, bỏ ghi đè — `H5` = số ngày Thứ 2–Thứ 6 trong kỳ trừ ngày lễ theo Settings; bỏ hoàn toàn ô ghi đè số ngày chuẩn; giữ nguyên công thức `D9 = $H$5*$C$5 - <giờ nghỉ>`.
- Q: Tên file xuất nên dùng định dạng ngày nào cho `<từ ngày>`–`<đến ngày>`, và có luôn lấy đúng ngày bắt đầu/kết thúc hiệu lực của kỳ đã chọn (kể cả khi người dùng đổi khoảng ngày)? → A: `YYYYMMDD` và dùng đúng ngày bắt đầu/kết thúc hiệu lực của kỳ đã chọn (kể cả khi người dùng đổi khoảng ngày).
- Q: Khi tên file đã tồn tại, hậu tố `(1)`, `(2)`... vẫn đặt ngay trước `.xlsx` (ví dụ `...-20261102-20261215(1).xlsx`) đúng không? → A: Có — hậu tố `(n)` đặt ngay trước `.xlsx`, không bao giờ ghi đè file cũ.
- Q: Khi người dùng xác nhận xóa một nhân sự trên dải tab Timelog, hành vi đúng nên là gì đối với dữ liệu phiên, mapping nhân sự, file CSV và lần nạp lại sau? → A: Loại khỏi phiên hiện tại — sau xác nhận, nhân sự bị loại khỏi dữ liệu tổng hợp/bảng/export của phiên hiện tại; không sửa mapping trong Settings và không xóa file CSV gốc trên đĩa; không cần undo; nạp lại CSV hoặc phiên mới thì người đó xuất hiện lại nếu CSV còn dữ liệu.
- Q: Cấu trúc cột CSV chuẩn cho Mapping nhân sự và Ngày nghỉ lễ, định dạng ngày, và quy tắc trùng `short_name`/dòng trống nên chốt như thế nào? → A: Header cố định `short_name,full_name,role` (Mapping) và `date,name` (Ngày lễ); ngày `YYYY-MM-DD`; `short_name`/`full_name`/`date`/`name` bắt buộc, `role` được rỗng; cấm trùng `short_name` (không phân biệt hoa thường) và trùng `date`; bỏ qua dòng trống hoàn toàn; mọi lỗi khác từ chối toàn bộ file (atomic).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Trang Timelog tích hợp xuất báo cáo (Priority: P1)

Người dùng làm việc trên một trang Timelog duy nhất: trên thanh công cụ gọn gồm chọn/kéo thả CSV, chọn khoảng ngày `từ ngày`–`đến ngày` và nút Export. Danh sách file CSV đã nạp hiển thị ngay trên giao diện, mỗi file có nút xóa; xóa file thì dữ liệu được tổng hợp và load lại ngay. Phía trên bảng dữ liệu là dải tab nhân sự dạng carousel kéo ngang mượt mà; chọn tab nào thì bảng bên dưới hiển thị đúng dữ liệu của người đó. Người dùng có thể xóa nhân sự ngay tại dải tab bằng nút xóa rõ ràng và bước xác nhận, không dùng cử chỉ vuốt để xóa. Export dùng đúng khoảng ngày đã chọn và không ghi đè file cũ.

**Why this priority**: Đây là màn hình làm việc chính hằng ngày; gom toàn bộ luồng nạp dữ liệu, xem dữ liệu và xuất báo cáo vào một nơi giúp giảm thao tác và loại bỏ trang Xuất báo cáo riêng.

**Independent Test**: Nạp nhiều file CSV, xóa một file và kiểm tra bảng tổng hợp cập nhật ngay; tạo đủ nhiều nhân sự để carousel phải cuộn, kéo ngang rồi chọn tab và kiểm tra bảng đúng nhân sự, không có xóa nhầm; xóa nhân sự qua nút + xác nhận; chọn khoảng ngày, Export và kiểm tra tên file/công thức theo kỳ.

**Acceptance Scenarios**:

1. **Given** trang Timelog đang mở, **When** người dùng quan sát thanh công cụ, **Then** chỉ thấy một toolbar gọn gồm chọn/kéo thả CSV, chọn khoảng ngày từ ngày–đến ngày và nút Export; không tồn tại trang Export riêng và không có route điều hướng tới trang Export riêng.
2. **Given** người dùng chọn hoặc kéo thả nhiều file CSV hợp lệ, **When** các file được nạp, **Then** danh sách file đã nạp hiển thị ngay trên giao diện, mỗi file có nút xóa rõ ràng, và dữ liệu tổng hợp trong bảng được cập nhật theo các file đó.
3. **Given** đang có nhiều file đã nạp, **When** người dùng xóa một file (sau bước xác nhận nếu có), **Then** file biến mất khỏi danh sách, dữ liệu được tổng hợp lại và load lại ngay, bảng hiển thị đúng số liệu của các file còn lại; nếu xóa hết file thì giao diện hiển thị trạng thái rỗng rõ ràng.
4. **Given** đã nạp dữ liệu có nhiều nhân sự, **When** người dùng quan sát khu vực dữ liệu, **Then** bảng dữ liệu luôn hiển thị dạng table và phía trên bảng có dải tab nhân sự dạng carousel kéo ngang mượt mà; khi có nhiều nhân sự, carousel cuộn/ẩn gọn trong khung của nó mà không làm vỡ layout, không đẩy tràn trang.
5. **Given** dải tab nhân sự có nhiều nhân sự, **When** người dùng chọn một tab nhân sự, **Then** tab đó được đánh dấu đang chọn và bảng bên dưới hiển thị đúng dữ liệu của nhân sự đó (đúng ngày, giờ từng loại, tổng giờ, comment).
6. **Given** dải tab nhân sự đang có nhiều nhân sự, **When** người dùng kéo ngang carousel (bằng chuột/cảm ứng/bàn phím) qua lại, **Then** carousel cuộn mượt mà và **không** có nhân sự nào bị xóa, không xuất hiện hành vi xóa do kéo/vuốt; việc xóa chỉ có thể kích hoạt qua nút xóa tường minh.
7. **Given** một tab nhân sự trên dải tab, **When** người dùng nhấn nút xóa của nhân sự đó, **Then** hệ thống hiển thị bước xác nhận nêu rõ tên nhân sự và hủy thao tác nếu người dùng chọn hủy; chỉ khi người dùng xác nhận thì nhân sự mới bị xóa.
8. **Given** người dùng đã chọn khoảng ngày từ ngày–đến ngày và nhấn Export, **When** quá trình xuất hoàn tất, **Then** báo cáo được tạo theo đúng khoảng ngày đã chọn, tên file và `H4`/`H5` phản ánh đúng kỳ, và nếu file đích đã tồn tại thì file mới có hậu tố `(1)`/số tiếp theo chứ không ghi đè.

---

### User Story 2 - Trang Settings riêng với Mapping nhân sự và Ngày nghỉ lễ (Priority: P2)

Người dùng mở trang Settings có sidebar menu bên trái và nội dung bên phải, gồm 2 tab: "Mapping nhân sự" và "Ngày nghỉ lễ". Ở tab Mapping nhân sự, người dùng xem danh sách dòng gồm tên viết tắt, tên thật, role; thêm/sửa/xóa nhanh ngay trên trang dạng inline (không popup, không mở page mới); bấm Save để lưu; có thể Export CSV và Import CSV (import thay thế toàn bộ danh sách). Tab Ngày nghỉ lễ tương tự với danh sách ngày + tên/mô tả, thêm/sửa/xóa inline, Save, Export/Import CSV thay thế toàn bộ. Import CSV validate rõ ràng; file lỗi báo lỗi và không phá dữ liệu hiện có. Điều hướng cũ tới trang Nhân sự/Báo cáo được chuyển hướng hợp lý.

**Why priority**: Quản lý cấu hình nhân sự và ngày nghỉ lễ là đầu vào cho việc ánh xạ báo cáo và xác định ngày làm việc thực tế (`H5`); gom vào một trang Settings nhất quán giúp thao tác nhanh và sao lưu/chia sẻ cấu hình.

**Independent Test**: Mở Settings, thêm/sửa/xóa một nhân sự inline, Save, khởi động lại ứng dụng và kiểm tra dữ liệu còn đúng; export CSV rồi import lại (round-trip); import file lỗi và kiểm tra danh sách cũ không đổi; lặp lại cho Ngày nghỉ lễ; thử truy cập URL cũ của trang Nhân sự/Báo cáo và kiểm tra chuyển hướng.

**Acceptance Scenarios**:

1. **Given** ứng dụng đang mở, **When** người dùng điều hướng tới Settings, **Then** trang Settings hiển thị bố cục sidebar menu bên trái và nội dung bên phải, với đúng 2 mục/tab "Mapping nhân sự" và "Ngày nghỉ lễ"; chuyển tab cập nhật nội dung bên phải.
2. **Given** người dùng truy cập đường dẫn cũ tới trang Nhân sự hoặc trang Xuất báo cáo, **When** điều hướng được xử lý, **Then** ứng dụng chuyển hướng hợp lý (trang Nhân sự → Settings tại tab Mapping nhân sự; trang Xuất báo cáo → Timelog) và không hiển thị trang riêng cũ.
3. **Given** tab "Mapping nhân sự" đang mở, **When** người dùng thêm một dòng mới với tên viết tắt, tên thật, role và nhấn Save, **Then** dòng mới được thêm trực tiếp trong danh sách (inline, không popup, không page mới), được lưu bền vững và vẫn còn sau khi khởi động lại ứng dụng.
4. **Given** đang có dòng trong Mapping nhân sự, **When** người dùng sửa inline một trường rồi nhấn Save, **Then** thay đổi được lưu bền vững; khi xóa một dòng, ứng dụng yêu cầu xác nhận trước khi xóa và chỉ lưu sau khi Save.
5. **Given** dữ liệu Mapping nhân sự không hợp lệ (tên viết tắt/tên thật rỗng, tên viết tắt trùng), **When** người dùng nhấn Save, **Then** ứng dụng báo lỗi rõ ràng tại vị trí phù hợp và không lưu dữ liệu không hợp lệ.
6. **Given** tab "Mapping nhân sự" đang mở, **When** người dùng Export CSV, **Then** ứng dụng tạo tệp CSV mã hóa UTF-8 có BOM, có header cố định `short_name,full_name,role`, chứa đủ các cột để import lại round-trip đúng danh sách; nếu tệp đích đã tồn tại thì không ghi đè trái quy tắc an toàn tệp.
7. **Given** tab "Mapping nhân sự" đang mở, **When** người dùng Import CSV hợp lệ, **Then** toàn bộ danh sách hiện tại được thay thế bằng nội dung tệp (không merge từng phần), người dùng được thông báo kết quả và có thể Save để lưu bền vững.
8. **Given** đang có danh sách Mapping nhân sự hợp lệ, **When** người dùng Import CSV lỗi (sai header/cột bắt buộc, thiếu dữ liệu bắt buộc, trùng tên viết tắt, định dạng không hợp lệ...), **Then** hệ thống báo lỗi rõ ràng (chỉ rõ lỗi ở dòng/cột nào nếu xác định được) và **giữ nguyên toàn bộ dữ liệu hiện có**, không có trạng thái ghi dở/thay thế một phần.
9. **Given** tab "Ngày nghỉ lễ" đang mở, **When** người dùng thêm/sửa/xóa inline một ngày nghỉ (ngày + tên/mô tả) rồi Save, **Then** thay đổi được lưu bền vững và áp dụng cho việc xác định ngày làm việc thực tế khi xuất báo cáo; thao tác xóa yêu cầu xác nhận.
10. **Given** tab "Ngày nghỉ lễ" đang mở, **When** người dùng Export CSV rồi Import CSV hợp lệ, **Then** tệp CSV là UTF-8 có BOM, có header cố định `date,name`, round-trip đúng; khi Import CSV lỗi thì báo lỗi rõ ràng và giữ nguyên danh sách ngày nghỉ hiện có.
11. **Given** người dùng đang có dữ liệu phiên trên Timelog (file đã nạp, khoảng ngày đã chọn), **When** chuyển sang Settings rồi quay lại Timelog, **Then** trạng thái phiên vẫn được giữ nguyên.

---

### User Story 3 - Cải thiện giao diện tổng thể (Priority: P3)

Toàn bộ ứng dụng được làm mới giao diện đẹp, hiện đại, nhất quán trên nền Tailwind + shadcn/ui hiện có, phân cấp thông tin rõ ràng, dễ dùng trong cửa sổ desktop; giữ accessibility và thao tác bàn phím. Các trạng thái rỗng, loading, lỗi, cảnh báo đều hiển thị rõ ràng.

**Why this priority**: Giao diện nhất quán, accessible và phản hồi trạng thái tốt giúp người dùng hiểu ngay dữ liệu, lỗi và hành động tiếp theo; có thể nghiệm thu song song trên các chức năng đã có.

**Independent Test**: Đi qua các màn hình Timelog và Settings với dữ liệu rỗng, đang tải, có lỗi/cảnh báo và có dữ liệu đầy đủ; chỉ dùng bàn phím để thao tác các control chính; kiểm tra kích thước cửa sổ desktop khác nhau và độ tương phản/focus.

**Acceptance Scenarios**:

1. **Given** giao diện được làm mới, **When** người dùng quan sát Timelog và Settings, **Then** phong cách nhất quán (typography, spacing, màu sắc, component, trạng thái hover/focus/disabled) và phân cấp rõ ràng trong cửa sổ desktop.
2. **Given** chưa có dữ liệu/file/nhân sự/ngày nghỉ, **When** người dùng mở màn hình tương ứng, **Then** trạng thái rỗng hiển thị rõ ràng, có hướng dẫn hành động tiếp theo.
3. **Given** hệ thống đang xử lý nạp file, tổng hợp, lưu, import/export hoặc xuất Excel, **When** tác vụ đang chạy, **Then** giao diện hiển thị trạng thái loading rõ ràng, ngăn thao tác trùng gây hại và thông báo khi hoàn tất.
4. **Given** có lỗi hoặc cảnh báo (CSV lỗi, thiếu map nhân sự, import lỗi, xuất Excel lỗi...), **When** sự kiện xảy ra, **Then** thông báo lỗi/cảnh báo hiển thị rõ ràng, dễ hiểu, không chỉ dựa vào màu sắc và không che khuất nội dung chính.
5. **Given** người dùng chỉ dùng bàn phím, **When** di chuyển qua toolbar, carousel nhân sự, bảng, các mục Settings, form inline và dialog xác nhận, **Then** mọi control đều focus được với focus visible, có nhãn/ARIA phù hợp, thao tác được bằng bàn phím, và Escape/Enter hoạt động đúng trong dialog/form.
6. **Given** cửa sổ desktop ở kích thước nhỏ hơn hoặc lớn hơn, **When** hiển thị dữ liệu nhiều file/nhiều nhân sự, **Then** layout không vỡ, không tràn ngang ngoài ý muốn; carousel và bảng có cách cuộn/ẩn gọn phù hợp.

---

### User Story 4 - Sửa xuất Excel (Priority: P4)

Khi xuất báo cáo, công thức tổng hợp trong template/workbook xuất dùng dạng tổng từ dòng dữ liệu đầu tiên đến dòng ngay trên dòng hiện tại (ví dụ dòng tổng `N` dùng `=SUM(D6:D{N-1})`), tự cập nhật khi thêm/bớt dòng, không còn range cố định kiểu `=SUM(D6:D28)`. Tên file xuất đổi từ ngày hiện tại sang khoảng ngày của kỳ: `実績稼働時間管理表_製造第二課-<từ ngày>-<đến ngày>.xlsx`; vẫn thêm hậu tố `(1)`, `(2)`... nếu trùng. Ô `H5` sheet `実績稼働時間` được tính lại đúng tổng số ngày làm việc thật của kỳ (loại cuối tuần và ngày lễ theo cấu hình), không dùng số ngày cố định của tháng. Giữ nguyên: template gốc không bị ghi đè khi xuất, recalc công thức, không ghi đè file cũ.

**Why this priority**: Đây là các lỗi/thiếu sót chính xác nghiệp vụ của báo cáo xuất ra (công thức, tên file, số ngày làm việc), ảnh hưởng trực tiếp đến tính đúng đắn của báo cáo.

**Independent Test**: Xuất báo cáo cho kỳ có cả ngày thường, cuối tuần và ngày lễ; kiểm tra công thức dòng tổng/ô tổng, chèn thêm dòng dữ liệu rồi kiểm tra công thức vẫn bao đúng dải; kiểm tra `H5`; kiểm tra tên file theo khoảng ngày; xuất lần nữa khi đã tồn tại file để kiểm tra hậu tố `(1)`; kiểm tra template gốc không đổi.

**Acceptance Scenarios**:

1. **Given** workbook xuất đã có dòng tổng hợp, **When** kiểm tra công thức tổng hợp của dòng tổng (hoặc ô tổng) ở dòng `N`, **Then** công thức dùng dải từ dòng dữ liệu đầu tiên (ví dụ hàng 6) đến dòng ngay trên dòng hiện tại (`N-1`), ví dụ `=SUM(D6:D{N-1})`, và không còn dải cố định kiểu `=SUM(D6:D28)`.
2. **Given** workbook có công thức tổng dạng `=SUM(D6:D{N-1})`, **When** chèn thêm một hoặc nhiều dòng dữ liệu hợp lệ phía trên dòng tổng và tính lại, **Then** công thức và dải tổng tự cập nhật bao gồm các dòng dữ liệu mới, giá trị tổng đúng, không cần sửa thủ công.
3. **Given** người dùng chọn kỳ báo cáo trong khoảng ngày `<từ ngày>`–`<đến ngày>`, **When** xuất báo cáo, **Then** tên file có dạng `実績稼働時間管理表_製造第二課-<YYYYMMDD bắt đầu>-<YYYYMMDD kết thúc>.xlsx` (dùng đúng ngày bắt đầu/kết thúc hiệu lực của kỳ đã chọn, kể cả khi người dùng đổi khoảng ngày, không dùng ngày hiện tại).
4. **Given** đã tồn tại file tên `実績稼働時間管理表_製造第二課-<YYYYMMDD bắt đầu>-<YYYYMMDD kết thúc>.xlsx`, **When** xuất báo cáo lần nữa cùng kỳ, **Then** file mới có hậu tố `(1)` (hoặc số tiếp theo chưa tồn tại) trước `.xlsx` và file cũ không bị thay đổi; nếu đã có `(1)` thì tạo `(2)`...
5. **Given** kỳ báo cáo có cuối tuần và các ngày lễ đã cấu hình trong Settings rơi vào ngày làm việc, **When** xuất báo cáo, **Then** ô `H5` sheet `実績稼働時間` bằng đúng tổng số ngày làm việc thật của kỳ (tổng số ngày trong kỳ trừ Thứ 7, Chủ nhật và các ngày lễ theo cấu hình, không dùng số ngày cố định của tháng).
6. **Given** kỳ báo cáo không có ngày lễ hoặc chỉ có ngày lễ rơi vào cuối tuần, **When** xuất báo cáo, **Then** `H5` chỉ loại trừ cuối tuần (không trừ trùng ngày lễ rơi vào cuối tuần).
7. **Given** chuẩn bị xuất báo cáo, **When** quá trình xuất hoàn tất, **Then** file template gốc `実績稼働時間管理表_製造第二課.xlsx` không bị thay đổi (không bị ghi đè), toàn bộ công thức trong workbook xuất đã được tính lại và không có lỗi công thức/tham chiếu.
8. **Given** đã cấu hình danh sách ngày lễ trong Settings, **When** xuất báo cáo nhiều kỳ khác nhau, **Then** `H5` và lịch làm việc phản ánh đúng cấu hình ngày lễ hiện hành tại thời điểm xuất.

---

### Edge Cases

- Xóa file CSV duy nhất/đầu tiên/cuối cùng: dữ liệu tổng hợp và danh sách nhân sự cập nhật ngay; xóa hết file thì hiển thị trạng thái rỗng và Export phải báo lỗi rõ ràng hoặc bị vô hiệu hóa phù hợp.
- Xóa file CSV trong khi đang xem một nhân sự: nếu nhân sự đang chọn không còn dữ liệu, chọn nhân sự còn lại đầu tiên hoặc hiển thị trạng thái rỗng của bảng.
- Carousel có 1 nhân sự, vài nhân sự, hoặc rất nhiều nhân sự (ví dụ 30+): không vỡ layout, không tràn trang, tab đang chọn vẫn nhìn thấy/truy cập được.
- Kéo ngang carousel bằng chuột, touchpad, cảm ứng hoặc bàn phím: không kích hoạt xóa; click/chọn tab không bị nhầm với kéo.
- Xóa nhân sự khỏi dải tab: cần xác nhận; sau xác nhận, nhân sự bị loại khỏi dữ liệu tổng hợp/bảng/export của phiên hiện tại, không sửa mapping trong Settings, không xóa file CSV gốc, không cần undo; nhân sự xuất hiện lại khi nạp lại CSV hoặc mở phiên mới nếu CSV còn dữ liệu.
- Xóa nhân sự cuối cùng: dải tab và bảng chuyển trạng thái rỗng; Export xử lý theo quy tắc không có nhân sự trong kỳ.
- Khoảng ngày không hợp lệ (từ ngày sau đến ngày, bỏ trống, ngày không tồn tại): chặn Export và báo lỗi rõ ràng; khoảng ngày rất ngắn (1 ngày) hoặc dài nhiều tháng vẫn xử lý đúng.
- Kỳ báo cáo bắt đầu/kết thúc giữa tuần, có cuối tuần ở đầu/cuối kỳ, có ngày lễ trùng cuối tuần, có nhiều ngày lễ liên tiếp, hoặc toàn bộ kỳ là ngày nghỉ: `H5` phản ánh đúng số ngày làm việc (có thể bằng 0 nếu mọi ngày đều nghỉ) và không trừ âm.
- Ngày lễ trong Settings trùng ngày, thiếu ngày, sai định dạng ngày (khác `YYYY-MM-DD`), thiếu tên/mô tả, ngày không hợp lệ: validate rõ ràng và không lưu/không áp dụng dữ liệu lỗi.
- Mapping nhân sự có `short_name` trùng (không phân biệt hoa thường), `short_name`/`full_name` rỗng, `role` rỗng (được phép), ký tự không hợp lệ cho tên sheet Excel: validate rõ ràng; chỉ `role` được phép rỗng.
- Import CSV mapping/ngày lễ: file rỗng, sai header, thiếu cột bắt buộc, thừa/thiếu cột, sai encoding, BOM, dấu phẩy/ngoặc kép/xuống dòng trong ô, có dòng lỗi giữa file, trùng `short_name`/`date`, dữ liệu sai định dạng — toàn bộ file bị từ chối, dữ liệu cũ giữ nguyên, thông báo lỗi rõ ràng; dòng trống hoàn toàn được bỏ qua (không phải lỗi).
- Import CSV thay thế toàn bộ: danh sách cũ bị thay bằng nội dung mới sau khi validate; nếu người dùng chưa Save và rời trang/đóng ứng dụng, cần xác định rõ hành vi (Open Questions/Clarify).
- Export CSV khi file đích đã tồn tại: áp dụng quy tắc không ghi đè/hậu tố `(1)`, `(2)`...
- Thao tác xóa (file, nhân sự trên carousel, dòng mapping, dòng ngày nghỉ): luôn có nút rõ ràng + xác nhận; hủy xác nhận không thay đổi dữ liệu.
- Xuất Excel khi chưa chọn khoảng ngày, chưa có file CSV, chưa có nhân sự trong kỳ, template thiếu/hỏng, thư mục đích không ghi được: báo lỗi rõ ràng, không tạo file hỏng, không ghi đè.
- Workbook xuất có số dòng nhân sự khác template, chèn thêm dòng vào giữa hoặc cuối vùng dữ liệu, xóa bớt dòng: công thức tổng dạng `SUM(dòng đầu:dòng trên dòng hiện tại)` vẫn đúng sau recalc.
- Tên file xuất dùng định dạng ngày `YYYYMMDD` (không dấu phân cách); nhiều dấu chấm, đã tồn tại bản `(1)`, xuất nhiều lần trong cùng ngày/kỳ: không ghi đè, hậu tố `(1)`, `(2)`... tăng dần ngay trước `.xlsx`.
- `H5` khi cấu hình ngày lễ thay đổi sau khi mở ứng dụng: luôn tính lại theo kỳ + cấu hình ngày lễ hiện hành tại thời điểm xuất; không có ghi đè thủ công số ngày chuẩn.
- Không có kết nối mạng hoặc đường dẫn tệp chứa tiếng Nhật/tiếng Việt/ký tự Unicode: ứng dụng vẫn xử lý đúng.

## Requirements *(mandatory)*

### Functional Requirements

#### A. Trang Timelog tích hợp xuất báo cáo (US1)

- **FR-001**: Ứng dụng MUST chỉ có một trang Timelog tích hợp, với thanh công cụ gọn gồm: chọn/kéo thả CSV, chọn khoảng ngày (từ ngày–đến ngày) và nút Export; ứng dụng MUST NOT còn trang Xuất báo cáo riêng.
- **FR-002**: Khi người dùng chọn hoặc kéo thả file CSV, danh sách file đã nạp MUST hiển thị ngay trên giao diện Timelog; mỗi file MUST có nút xóa tường minh và dữ liệu tổng hợp MUST được cập nhật ngay khi thêm file.
- **FR-003**: Khi người dùng xóa một file CSV, ứng dụng MUST tổng hợp lại dữ liệu từ các file còn lại và load lại ngay trên giao diện, không cần thao tác thủ công khác; xóa file MUST qua bước xác nhận theo nguyên tắc an toàn xóa.
- **FR-004**: Bảng dữ liệu timelog MUST luôn hiển thị dạng table trên trang Timelog (không bị ẩn sau trang/bước điều hướng riêng), kể cả khi đang chọn nhân sự khác.
- **FR-005**: Phía trên bảng MUST có dải tab nhân sự dạng carousel kéo ngang mượt mà; khi có nhiều nhân sự, dải tab MUST cuộn/ẩn gọn trong khu vực của nó và MUST NOT làm vỡ layout hoặc tràn trang.
- **FR-006**: Chọn một tab nhân sự MUST đánh dấu tab đang chọn và cập nhật bảng bên dưới hiển thị đúng dữ liệu của nhân sự đó; nếu nhân sự đang chọn không còn xuất hiện, ứng dụng MUST chọn tab hợp lệ còn lại hoặc hiển thị trạng thái rỗng rõ ràng.
- **FR-007**: Người dùng MUST có thể xóa nhân sự ngay tại dải tab thông qua nút xóa rõ ràng (có nhãn/accessible name) và bước xác nhận trước khi xóa; sau khi xác nhận, nhân sự MUST bị loại khỏi dữ liệu tổng hợp, bảng và báo cáo export của phiên hiện tại nhưng MUST NOT sửa mapping nhân sự trong Settings và MUST NOT xóa file CSV gốc trên đĩa; không cần cơ chế undo; khi nạp lại CSV hoặc mở phiên mới, nhân sự đó MUST xuất hiện lại nếu CSV còn dữ liệu. Ứng dụng MUST NOT dùng cử chỉ vuốt/kéo hoặc swipe-to-delete để xóa nhân sự, và kéo carousel MUST NOT kích hoạt xóa.
- **FR-008**: Nút Export MUST dùng đúng khoảng ngày `từ ngày`–`đến ngày` người dùng đã chọn; khoảng ngày không hợp lệ MUST được chặn với thông báo lỗi rõ ràng; xuất báo cáo MUST tuân thủ quy tắc không ghi đè file cũ.
- **FR-009**: Khi chuyển giữa Timelog và Settings, danh sách file CSV đã nạp, khoảng ngày đã chọn và dữ liệu tổng hợp phiên làm việc MUST được giữ nguyên.

#### B. Trang Settings (US2)

- **FR-010**: Ứng dụng MUST có một trang Settings riêng với sidebar menu bên trái và nội dung bên phải; hiện tại MUST có 2 mục/tab: "Mapping nhân sự" và "Ngày nghỉ lễ".
- **FR-011**: Điều hướng cũ tới trang Nhân sự (`/employees`) MUST được chuyển hướng hợp lý tới Settings tại tab Mapping nhân sự; điều hướng cũ tới trang Xuất báo cáo (`/export`) MUST được chuyển hướng hợp lý tới Timelog (`/timelog`); ứng dụng MUST NOT hiển thị trang Nhân sự hoặc trang Xuất báo cáo riêng.
- **FR-012**: Tab "Mapping nhân sự" MUST hiển thị danh sách các dòng gồm tên viết tắt, tên thật và role; người dùng MUST thêm, sửa, xóa nhanh ngay trên trang dưới dạng inline (không popup, không mở page mới).
- **FR-013**: Tab "Mapping nhân sự" MUST có nút Save để lưu toàn bộ thay đổi vào cấu hình bền vững; khi lưu MUST validate `short_name` và `full_name` không rỗng, `short_name` không trùng (không phân biệt hoa thường) và báo lỗi rõ ràng, không lưu dữ liệu không hợp lệ; `role` được phép rỗng.
- **FR-014**: Tab "Mapping nhân sự" MUST hỗ trợ Export CSV và Import CSV; Import CSV MUST thay thế toàn bộ danh sách hiện tại (không merge từng phần); tệp CSV xuất MUST mã hóa UTF-8 có BOM, có header cố định `short_name,full_name,role` và cấu trúc cột tương thích với import để round-trip. Import MUST yêu cầu đúng các cột/header `short_name,full_name,role`; `short_name`/`full_name` bắt buộc, `role` được rỗng; cấm trùng `short_name` (không phân biệt hoa thường); bỏ qua dòng trống hoàn toàn.
- **FR-015**: Thao tác xóa một dòng Mapping nhân sự MUST dùng nút xóa tường minh và qua bước xác nhận trước khi xóa khỏi danh sách làm việc.
- **FR-016**: Tab "Ngày nghỉ lễ" MUST hiển thị danh sách ngày nghỉ gồm ngày + tên/mô tả; người dùng MUST thêm, sửa, xóa nhanh ngay trên trang dưới dạng inline (không popup, không mở page mới) và MUST có nút Save để lưu bền vững.
- **FR-017**: Tab "Ngày nghỉ lễ" MUST hỗ trợ Export CSV và Import CSV với cùng quy chuẩn UTF-8 có BOM, có header cố định `date,name`, cấu trúc cột tương thích round-trip; Import CSV MUST thay thế toàn bộ danh sách hiện tại. Ngày MUST theo định dạng `YYYY-MM-DD`; `date` và `name` bắt buộc; cấm trùng `date`; bỏ qua dòng trống hoàn toàn.
- **FR-018**: Thao tác xóa một dòng Ngày nghỉ lễ MUST dùng nút xóa tường minh và qua bước xác nhận trước khi xóa khỏi danh sách làm việc.
- **FR-019**: Import CSV cho cả Mapping nhân sự và Ngày nghỉ lễ MUST validate toàn bộ tệp trước khi áp dụng (header/cột bắt buộc theo schema `short_name,full_name,role` hoặc `date,name`, giá trị bắt buộc, định dạng ngày `YYYY-MM-DD`, giá trị hợp lệ, trùng `short_name` không phân biệt hoa thường hoặc trùng `date`; bỏ qua dòng trống hoàn toàn) và MUST atomic: nếu có bất kỳ lỗi nào, hệ thống MUST báo lỗi rõ ràng (nêu lỗi ở dòng/cột khi xác định được) và MUST giữ nguyên toàn bộ dữ liệu hiện có, không thay thế một phần.
- **FR-020**: Danh sách ngày nghỉ lễ đã lưu trong Settings MUST được đọc khi xác định số ngày làm việc thực tế của kỳ báo cáo và khi xuất báo cáo.
- **FR-021**: Trang Settings MUST cho phép nhìn tổng quan nhanh danh sách mapping và ngày nghỉ lễ, thêm/sửa/xóa nhanh với ít thao tác; mọi hành động Save/Import/Export phải có phản hồi thành công/thất bại rõ ràng.

#### C. Cải thiện giao diện tổng thể (US3)

- **FR-022**: Giao diện toàn ứng dụng MUST được làm mới đẹp, hiện đại, nhất quán trên nền Tailwind + shadcn/ui hiện có, phân cấp thông tin rõ ràng, phù hợp cửa sổ desktop, không làm vỡ layout khi có nhiều file/nhân sự/dữ liệu.
- **FR-023**: Giao diện MUST giữ accessibility và thao tác bàn phím: focus visible, tab order hợp lý, nhãn/ARIA đầy đủ cho control và biểu tượng, tương phản màu đủ đọc, không truyền tải thông tin chỉ bằng màu sắc; dialog xác nhận và form inline hỗ trợ bàn phím (Enter/Escape hợp lý).
- **FR-024**: Ứng dụng MUST hiển thị rõ ràng các trạng thái rỗng, loading, lỗi và cảnh báo trên màn hình/control liên quan, kèm hướng dẫn hoặc thông báo dễ hiểu; trong lúc xử lý phải có phản hồi loading và ngăn thao tác trùng gây hại.
- **FR-025**: Mọi thao tác xóa (file CSV, nhân sự trên dải tab, dòng mapping, dòng ngày nghỉ lễ) MUST có nút xóa tường minh và bước xác nhận trước khi thực hiện; MUST NOT dùng cử chỉ vuốt/kéo/swipe-to-delete để kích hoạt xóa.

#### D. Sửa xuất Excel (US4)

- **FR-026**: Công thức tổng hợp trong template/workbook xuất MUST dùng dạng tổng từ dòng dữ liệu đầu tiên đến dòng ngay trên dòng hiện tại (ví dụ dòng tổng `N` dùng `=SUM(D6:D{N-1})`), MUST tự cập nhật đúng khi thêm/bớt dòng và MUST NOT còn range cố định kiểu `=SUM(D6:D28)`.
- **FR-027**: Tên file xuất MUST đổi từ ngày hiện tại sang khoảng ngày của kỳ theo dạng `実績稼働時間管理表_製造第二課-<YYYYMMDD bắt đầu>-<YYYYMMDD kết thúc>.xlsx`, dùng đúng ngày bắt đầu/kết thúc hiệu lực của kỳ đã chọn (kể cả khi người dùng đổi khoảng ngày); nếu file đã tồn tại, MUST tự động thêm hậu tố `(1)`, `(2)`, `(3)`... ngay trước phần mở rộng `.xlsx` để không bao giờ ghi đè file cũ.
- **FR-028**: Ô `H5` sheet `実績稼働時間` MUST luôn được tính tự động đúng tổng số ngày làm việc thật của kỳ (Thứ 2–Thứ 6, loại Thứ 7, Chủ nhật và ngày lễ theo cấu hình trong Settings), MUST NOT dùng số ngày cố định của tháng và MUST NOT còn khả năng ghi đè thủ công số ngày chuẩn; công thức `D9` MUST giữ nguyên dạng `=$H$5*$C$5-<giờ nghỉ>` và dùng giá trị `H5` tự tính này.
- **FR-029**: Khi xuất báo cáo, file template gốc `実績稼働時間管理表_製造第二課.xlsx` MUST NOT bị ghi đè hay thay đổi; ứng dụng MUST tính toán lại (recalculate) toàn bộ công thức trong workbook xuất trước khi lưu và MUST NOT để lỗi công thức hoặc tham chiếu sai.
- **FR-030**: Xuất báo cáo MUST tiếp tục tuân thủ các yêu cầu còn hiệu lực của 001 về cấu trúc sheet, vị trí ô, xử lý ngày lễ, chèn dòng/cột, dashboard, biểu đồ, ánh xạ nhân sự và tham chiếu chéo; nếu có xung đột giữa 001 và spec này, các quy tắc tại mục "Supersedes / Amends 001" và các FR mới của spec này được ưu tiên áp dụng.

### Key Entities *(include if feature involves data)*

- **Phiên làm việc Timelog (Timelog Session)**: trạng thái UI gồm danh sách file CSV đã nạp, khoảng ngày đã chọn (từ ngày–đến ngày), dữ liệu tổng hợp, cảnh báo và nhân sự đang chọn; được giữ nguyên khi chuyển giữa Timelog và Settings.
- **Tệp CSV đã nạp (Imported CSV File)**: tên file, các dòng hợp lệ/không hợp lệ; thêm/xóa được từ giao diện Timelog, xóa kích hoạt tổng hợp lại ngay.
- **Khoảng ngày báo cáo (Report Date Range)**: cặp từ ngày–đến ngày người dùng chọn trên Timelog, dùng cho Export, tính ngày làm việc thực tế (`H5`), `H4` và đặt tên file xuất.
- **Nhân sự & Tab nhân sự (Personnel Tab)**: mục trong carousel chọn nhân sự trên Timelog, gắn với dữ liệu tổng hợp của người đó; có nút xóa + xác nhận riêng (loại khỏi phiên hiện tại, không sửa mapping/file CSV, không undo), không xóa bằng cử chỉ kéo.
- **Mapping nhân sự (Personnel Mapping)**: dòng cấu hình gồm tên viết tắt (`short_name`), tên thật (`full_name`), role; quản lý inline trong Settings, lưu bền vững; CSV header cố định `short_name,full_name,role`, export/import thay thế toàn bộ.
- **Ngày nghỉ lễ (Holiday)**: dòng cấu hình gồm ngày (`date`, `YYYY-MM-DD`) và tên/mô tả (`name`); quản lý inline trong Settings, lưu bền vững; CSV header cố định `date,name`, export/import thay thế toàn bộ; dùng để tính ngày làm việc thực tế của kỳ.
- **Tệp CSV cấu hình (Settings CSV)**: tệp export/import cho mapping nhân sự (`short_name,full_name,role`) hoặc ngày nghỉ lễ (`date,name`), mã hóa UTF-8 có BOM, có header, cấu trúc cột round-trip; ngày dạng `YYYY-MM-DD`; không trùng `short_name`/`date`; bỏ qua dòng trống hoàn toàn.
- **Báo cáo Excel (Excel Report)**: file xuất dựa trên template gốc, tên file theo khoảng ngày kỳ báo cáo dạng `YYYYMMDD` và hậu tố `(n)` trước `.xlsx` khi trùng, công thức tổng động từ dòng dữ liệu đầu tiên đến dòng ngay trên dòng hiện tại, `H5` tính theo ngày làm việc thực tế.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Người dùng hoàn tất luồng chọn/kéo thả CSV → xem bảng theo từng tab nhân sự → chọn khoảng ngày → Export ngay trên trang Timelog mà không cần mở trang Xuất báo cáo riêng; 0 route/màn hình Xuất báo cáo hoặc Nhân sự riêng tồn tại trong ứng dụng.
- **SC-002**: Trong 100% trường hợp xóa file CSV, dữ liệu tổng hợp và bảng được tính lại đúng theo các file còn lại trong vòng dưới 2 giây với bộ dữ liệu mẫu 10 nhân sự/3 file.
- **SC-003**: Với 30+ nhân sự, dải tab carousel vẫn cuộn/ẩn gọn không vỡ layout; kéo ngang 100 lần không gây xóa nhầm lần nào; 100% thao tác xóa nhân sự chỉ xảy ra sau khi người dùng xác nhận.
- **SC-004**: Chọn bất kỳ tab nhân sự nào hiển thị đúng 100% dữ liệu của nhân sự đó so với dữ liệu tổng hợp độc lập; bảng luôn hiển thị dạng table.
- **SC-005**: 100% thao tác thêm/sửa/xóa mapping nhân sự và ngày nghỉ lễ được lưu bền vững khi Save và khôi phục đúng sau khi khởi động lại; dữ liệu không hợp lệ bị từ chối với thông báo rõ ràng.
- **SC-006**: Export CSV mapping/ngày lễ là UTF-8 có BOM, có header; import lại đúng round-trip 100%; import CSV lỗi bị từ chối 100% và dữ liệu cũ không thay đổi (0 bản ghi bị mất/thêm/sửa).
- **SC-007**: Điều hướng cũ tới trang Nhân sự/Báo cáo luôn chuyển hướng tới đích hợp lệ (Settings tab Mapping nhân sự / Timelog) trong 100% trường hợp, không hiển thị trang cũ.
- **SC-008**: Tất cả control tương tác chính trên Timelog và Settings thao tác được chỉ bằng bàn phím, có focus visible và accessible name; không có lỗi accessibility nghiêm trọng khi kiểm tra tự động/thủ công.
- **SC-009**: Mọi màn hình có đủ trạng thái rỗng/loading/lỗi/cảnh báo rõ ràng, không chỉ dựa vào màu sắc; layout không vỡ ở các kích thước cửa sổ desktop phổ biến.
- **SC-010**: 100% file Excel xuất ra có công thức tổng dạng từ dòng dữ liệu đầu tiên đến dòng ngay trên dòng hiện tại, đúng sau khi chèn thêm dòng và recalc; 0 công thức còn dạng dải cố định kiểu `=SUM(D6:D28)`.
- **SC-011**: 100% tên file xuất dùng khoảng ngày kỳ báo cáo theo định dạng `実績稼働時間管理表_製造第二課-<YYYYMMDD bắt đầu>-<YYYYMMDD kết thúc>.xlsx`, dùng ngày bắt đầu/kết thúc hiệu lực kể cả khi người dùng đổi khoảng ngày; khi file đích đã tồn tại (kể cả đã có `(1)`) tạo `(1)`/`(2)`... trước `.xlsx` và 0 file cũ bị ghi đè.
- **SC-012**: Với mọi kỳ kiểm thử (có cuối tuần, có ngày lễ trong tuần, ngày lễ rơi cuối tuần, nhiều ngày lễ), `H5` khớp 100% với tổng số ngày làm việc thực tế tính độc lập từ khoảng ngày + cấu hình ngày lễ; 0 trường hợp dùng số ngày cố định của tháng.
- **SC-013**: 100% lần xuất giữ nguyên template gốc (hash/nội dung không đổi), công thức được tính lại và không có lỗi công thức/tham chiếu trong workbook xuất.

## Open Questions / Clarify Items

Các điểm chưa chốt dưới đây được đánh dấu để `/speckit.clarify` làm rõ trước khi lập kế hoạch triển khai. Cho đến khi có quyết định, các giả định tương ứng trong mục Assumptions được dùng tạm.

1. **Sửa file template gốc hay chỉ workbook xuất (Clarify)**: Công thức tổng dạng `=SUM(D6:D{N-1})` và các thay đổi Excel được áp dụng trực tiếp vào file template gốc `実績稼働時間管理表_製造第二課.xlsx` (có được phép sửa template một lần) hay chỉ sửa trên workbook xuất mỗi lần, trong khi template gốc vẫn bất biến? Nếu sửa template gốc, cần quy trình/backup và xác nhận rõ.
2. **Hành vi chưa Save khi Import CSV / rời Settings (Clarify)**: Import CSV thay thế danh sách làm việc ngay lập tức hay chỉ sau khi nhấn Save? Nếu người dùng import rồi rời trang/đóng ứng dụng mà chưa Save thì có cảnh báo thay đổi chưa lưu không, và Import có tự lưu bền vững không?

## Assumptions

- Spec này chỉ mô tả thay đổi so với 001; các hành vi không bị thay thế trong 001 (đọc/tổng hợp CSV, map nhân sự, cấu trúc báo cáo, ngày lễ trong TimeSheet, biểu đồ, recalc, không ghi đè file cũ, test bắt buộc) tiếp tục có hiệu lực.
- Ứng dụng đã dùng Tailwind CSS + shadcn/ui và sẽ tiếp tục nền tảng này để làm mới giao diện, không thay đổi stack.
- Trang Timelog hiển thị bảng dạng table cho nhân sự đang chọn; dải tab nhân sự dùng để chọn nhân sự, còn xóa nhân sự trên dải tab loại nhân sự khỏi dữ liệu tổng hợp/bảng/export của phiên hiện tại (không sửa mapping, không xóa file CSV, không cần undo); nhân sự xuất hiện lại khi nạp lại CSV hoặc mở phiên mới nếu CSV còn dữ liệu.
- Xóa file CSV được hiểu là bỏ file khỏi danh sách file đã nạp của phiên và tổng hợp lại ngay từ các file còn lại; file gốc trên ổ đĩa không bị xóa.
- Khoảng ngày mặc định khi mở ứng dụng có thể để trống hoặc theo tháng hiện tại; người dùng chọn từ ngày–đến ngày trước khi Export. Khoảng ngày dùng cho cả tên file, `H4`, `H5` và lọc dữ liệu báo cáo.
- Tên file xuất dùng các ngày dạng `YYYYMMDD` (không dấu phân cách), lấy đúng ngày bắt đầu/kết thúc hiệu lực của kỳ đã chọn (kể cả khi người dùng đổi khoảng ngày); phần mở rộng luôn là `.xlsx`; hậu tố `(1)`, `(2)`... đặt ngay trước `.xlsx`.
- CSV cấu hình dùng UTF-8 có BOM, có header cố định: mapping nhân sự `short_name,full_name,role` (`role` được rỗng) và ngày nghỉ lễ `date,name` (ngày `YYYY-MM-DD`, `name` bắt buộc); không trùng `short_name` (không phân biệt hoa thường)/`date`; dòng trống hoàn toàn được bỏ qua; cấu trúc export round-trip với import.
- Import CSV chỉ thay thế danh sách đang làm việc và người dùng nhấn Save để lưu bền vững; nếu import xong chưa Save mà rời đi thì thay đổi chưa được lưu (có thể cảnh báo nếu cần) — chờ `/speckit.clarify` xác nhận.
- `H5` luôn được tính tự động theo kỳ báo cáo và danh sách ngày lễ đã lưu trong Settings; không còn sử dụng số ngày cố định của tháng và đã bỏ hoàn toàn ghi đè thủ công số ngày chuẩn/`H5`. Công thức `D9` giữ nguyên `=$H$5*$C$5-<giờ nghỉ>`.
- Template gốc `実績稼働時間管理表_製造第二課.xlsx` là bất biến khi xuất; quy tắc công thức động được áp dụng cho workbook xuất (và có thể cả template nếu người dùng chủ động sửa template theo quy trình riêng — chờ `/speckit.clarify` xác nhận).
- Ngày lễ cấu hình là ngày dương lịch cụ thể; ngày lễ trùng cuối tuần không bị trừ hai lần khi tính ngày làm việc thực tế; nếu mọi ngày trong kỳ đều là ngày nghỉ thì `H5` bằng 0.
- Mọi chuỗi/định dạng/tọa độ Excel mới (tên file, vị trí `H5`, dải công thức, định dạng ngày, header CSV) sẽ tuân thủ Hiến pháp về nguồn chân lý duy nhất và test bắt buộc ở giai đoạn triển khai.
