# Feature Specification: Tổng hợp Timelog CSV & Xuất Báo cáo Excel theo Template

**Feature Branch**: `001-timelog-excel-report`

**Created**: 2026-12-17

**Status**: Draft

**Input**: User description: "Ứng dụng desktop tổng hợp dữ liệu từ nhiều file timelog.csv, quản lý map nhân sự và xuất báo cáo Excel theo tháng từ file template."

## Clarifications

### Session 2026-12-17

- Q: Công thức `[giờ nghỉ]` ở cột `D9` sheet `実績稼働時間` nên được tính như thế nào? → A: Cộng dồn `max(0, standard_daily_hours - tổng_giờ_ngày)` trên tất cả loại công việc của từng ngày làm việc có timelog; bỏ qua Thứ 7, Chủ nhật, ngày lễ và ngày không có dữ liệu timelog.
- Q: Ngày nghỉ lễ, dải ngày cho `Week1`, `Week2`… và các giá trị `H4`, `H5`, `L4` nên được lấy tự động hay cho phép nhập tay? → A: Mặc định tự động theo tháng/năm đã chọn và tệp cấu hình ngày lễ; tuần chia theo tuần Thứ 2–Chủ nhật bị cắt theo kỳ và hiển thị các dòng Thứ 2–Thứ 6 (giữ cả dòng ngày lễ với màu nền phân biệt nhưng không tính là ngày làm việc), đánh số `Week1`, `Week2`… từ tuần đầu tiên; `H4`/`H5` tính từ kỳ, `L4` tự tính theo số nhân sự; UI cho phép ghi đè khoảng ngày, số ngày chuẩn và danh sách ngày lễ.
- Q: Khi hai dòng timelog ở các file khác nhau giống hệt nhau cả 5 cột thì nên cộng dồn cả hai hay khử trùng? → A: Cộng dồn tất cả các dòng, không khử trùng; người dùng tự quản lý việc không nạp trùng file.
- Q: Khi thêm dòng nhân viên vào `集計_Dashboard`, biểu đồ ban đầu ở `A12` cần được xử lý như thế nào? → A: Giữ biểu đồ theo template, dịch chuyển vị trí neo xuống dưới dòng nhân sự cuối cùng (ví dụ `A<dòng cuối + 2>`) và cập nhật dải series/category để bao quát toàn bộ các dòng nhân sự.
- Q: Khi chèn thêm dòng vào `TimeSheet_<tên_viết_tắt>`, các công thức tổng cộng và tham chiếu từ `実績稼働時間` nên được xử lý như thế nào? → A: Tính dòng tổng thực tế của từng `TimeSheet_*` sau khi chèn dòng và ghi tham chiếu tuyệt đối vào đúng ô tổng thực tế (ví dụ `=TimeSheet_AnhQTV!$D$<dòng_tổng>`); công thức tổng cộng dùng dải `SUM` từ hàng ngày đầu tiên đến hàng ngày cuối cùng, không cố định hàng 50.
- Q: Ngày lễ rơi vào Thứ 2–Thứ 6 trong sheet TimeSheet nên được xử lý thế nào? → A: Giữ dòng ngày lễ trong bảng, tô màu nền phân biệt, nhưng loại khỏi ngày làm việc, khỏi tính giờ nghỉ phép thiếu và khỏi các ô tổng.
- Q: Chuẩn tính giờ nghỉ phép thiếu nên lấy từ đâu thay vì số 8 cứng? → A: Dùng `standard_daily_hours` (mặc định 8, bắt buộc > 0, đồng bộ với ô cấu hình `C5` trên template nếu có).
- Q: `User` trong CSV được xử lý thế nào giữa tổng hợp/log và xuất báo cáo? → A: Giữ nguyên `User` gốc từ CSV khi tổng hợp và hiển thị log; chỉ khi xuất báo cáo mới ánh xạ `User` sang `short_name` và `role` từ map nhân sự.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Nạp nhiều file CSV và tổng hợp dữ liệu theo nhân viên/ngày (Priority: P1)

Người dùng mở ứng dụng, chọn hoặc kéo thả nhiều file `timelog.csv` vào giao diện. Ứng dụng hiển thị danh sách các file đã nạp, đọc các cột `Date`, `User`, `Issue`, `Comment`, `Hours`, phân loại `Issue` thành 4 loại công việc và hiển thị dữ liệu tổng hợp theo từng nhân viên và từng ngày. Khi người dùng thêm hoặc xóa một file, dữ liệu tổng hợp và giao diện được cập nhật ngay lập tức.

**Why this priority**: Đây là đầu vào của toàn bộ quy trình; không có dữ liệu được nạp và tổng hợp đúng thì không thể xuất báo cáo.

**Independent Test**: Nạp 2–3 file CSV mẫu có dòng trùng lặp giữa các file; kiểm tra danh sách file, số giờ cộng dồn theo 4 loại, nội dung comment nối nhiều dòng và kết quả cập nhật khi xóa một file.

**Acceptance Scenarios**:

1. **Given** giao diện chưa có file nào, **When** người dùng chọn hoặc kéo thả 3 file `timelog.csv`, **Then** cả 3 file xuất hiện trong danh sách và dữ liệu tổng hợp hiển thị theo từng nhân viên/ngày.
2. **Given** đã nạp nhiều file có các dòng cùng nhân viên, cùng ngày, **When** dữ liệu được tổng hợp, **Then** số giờ của từng loại công việc được cộng dồn và các comment được nối xuống dòng, mỗi comment một dòng.
3. **Given** đã nạp nhiều file, **When** người dùng xóa một file khỏi danh sách, **Then** dữ liệu tổng hợp được tính lại ngay và phản ánh đúng các file còn lại.
4. **Given** một dòng CSV có `Issue` chứa mã task `#xxxx` và tên tiếng Nhật, **When** phân loại, **Then** mã task bị bỏ qua và dòng được gán đúng một trong 4 loại `主業務`, `サポート作業`, `作業待ち`, `残業`.

---

### User Story 2 - Quản lý map nhân sự và vai trò (Priority: P2)

Người dùng mở trang quản lý nhân sự để xem danh sách ánh xạ giữa tên viết tắt (ví dụ `HungNV`), tên thật (ví dụ `Nguyen Viet Hung`) và vai trò. Người dùng có thể thêm, sửa, xóa và lưu trực tiếp; dữ liệu được lưu bền vững và dùng để tra cứu vai trò, tên viết tắt khi xuất báo cáo.

**Why this priority**: Báo cáo cần tên viết tắt để đặt tên sheet và vai trò để điền cột vai trò; tuy nhiên chức năng này có thể phát triển và kiểm thử độc lập.

**Independent Test**: Thêm một nhân sự mới, sửa vai trò, xóa một nhân sự, đóng và mở lại ứng dụng để kiểm tra dữ liệu map được lưu đúng.

**Acceptance Scenarios**:

1. **Given** chưa có dữ liệu map, **When** người dùng thêm nhân sự với tên viết tắt, tên thật và vai trò rồi lưu, **Then** nhân sự xuất hiện trong danh sách và vẫn còn sau khi khởi động lại ứng dụng.
2. **Given** đã có nhân sự trong map, **When** người dùng sửa tên thật hoặc vai trò và lưu, **Then** thay đổi được lưu bền vững và hiển thị ngay.
3. **Given** đã có nhân sự trong map, **When** người dùng xóa nhân sự và lưu, **Then** nhân sự không còn trong danh sách và không còn được dùng khi xuất báo cáo mới.
4. **Given** người dùng nhập tên viết tắt trùng hoặc bỏ trống trường bắt buộc, **When** lưu, **Then** ứng dụng báo lỗi rõ ràng và không ghi dữ liệu không hợp lệ.

---

### User Story 3 - Chọn tháng và xuất báo cáo Excel theo template (Priority: P3)

Người dùng chọn tháng/kỳ báo cáo, nhấn xuất báo cáo và nhận được file Excel mới dựa trên file template chuẩn. File xuất có sheet `実績稼働時間`, `集計_Dashboard` và mỗi nhân sự một sheet `TimeSheet_<tên_viết_tắt>`, dữ liệu và công thức được điền đầy đủ, công thức được tính lại trước khi lưu, và file không bao giờ ghi đè file đã tồn tại.

**Why this priority**: Đây là kết quả nghiệp vụ cuối cùng của ứng dụng; phụ thuộc vào dữ liệu tổng hợp và map nhân sự nhưng vẫn có thể kiểm thử độc lập với dữ liệu mẫu cố định.

**Independent Test**: Với bộ CSV mẫu, map nhân sự mẫu và template chuẩn, chọn một tháng, xuất báo cáo; mở file kết quả kiểm tra cấu trúc sheet, vị trí ô, công thức, biểu đồ, giá trị đã tính lại và quy tắc đặt tên khi trùng tệp.

**Acceptance Scenarios**:

1. **Given** đã nạp dữ liệu và có map nhân sự, **When** người dùng chọn tháng và xuất báo cáo, **Then** ứng dụng tạo file Excel mới chứa đủ các sheet `実績稼働時間`, `集計_Dashboard` và `TimeSheet_<tên_viết_tắt>` cho từng nhân sự có dữ liệu trong kỳ.
2. **Given** tháng được chọn có ngày làm việc vượt khung mẫu của sheet TimeSheet, **When** xuất báo cáo, **Then** các hàng/cột cần thiết được chèn thêm và dòng tổng cộng được cập nhật đúng vị trí.
3. **Given** kỳ báo cáo có ngày nghỉ lễ rơi vào Thứ 2–Thứ 6, **When** xuất sheet `TimeSheet_<tên_viết_tắt>`, **Then** dòng của ngày lễ đó vẫn được giữ trong bảng (cột C hiển thị ngày/thứ tương ứng theo tuần) và được tô màu nền phân biệt từ cột A đến cột M, trừ phần đã merge của cột B.
4. **Given** ngày nghỉ lễ rơi vào Thứ 2–Thứ 6 đã có dòng trong bảng TimeSheet, **When** tính ngày làm việc, giờ nghỉ phép thiếu và các ô tổng, **Then** dòng ngày lễ đó bị loại khỏi ngày làm việc, không được tính vào giờ nghỉ phép thiếu và không được cộng vào bất kỳ ô tổng nào (dòng tổng cộng của TimeSheet, tổng hợp trên `実績稼働時間` và `集計_Dashboard`), kể cả khi có dữ liệu giờ rơi vào ngày đó; ngày lễ rơi vào Thứ 7 hoặc Chủ nhật không tạo dòng trong bảng.
5. **Given** đã tồn tại file tên `実績稼働時間管理表_製造第二課-[ngày tháng].xlsx`, **When** người dùng xuất báo cáo lần nữa, **Then** file mới có hậu tố `(1)` (hoặc số tiếp theo chưa tồn tại) và file cũ không bị thay đổi.
6. **Given** file Excel đã được ghi dữ liệu và công thức, **When** lưu file, **Then** toàn bộ công thức đã được tính lại và không có lỗi công thức hoặc tham chiếu sai.

---

### Edge Cases

- CSV có BOM, tiếng Nhật, dấu phẩy trong comment có ngoặc kép, hoặc xuống dòng trong ô comment.
- CSV thiếu một trong các cột bắt buộc (`Date`, `User`, `Issue`, `Comment`, `Hours`) hoặc có dòng dữ liệu lỗi: ứng dụng phải báo rõ file/dòng lỗi và không làm hỏng dữ liệu của các file/dòng hợp lệ.
- `Issue` không chứa mã task `#xxxx` hoặc chứa tên loại không thuộc 4 loại quy định: dòng đó không được gán sai loại; ứng dụng cần cảnh báo cho người dùng biết.
- Cùng một nhân viên, cùng ngày có nhiều dòng trùng lặp rải rác trên nhiều file, có đủ cả 4 loại hoặc có comment rỗng.
- Xóa toàn bộ file đã nạp: danh sách và dữ liệu tổng hợp trở về trạng thái rỗng.
- Tên nhân viên trong CSV không có trong map nhân sự: cần xử lý theo giả định được ghi rõ và cảnh báo cho người dùng.
- Tuần đầu/cuối tháng có ít hơn 5 ngày làm việc; tuần chứa cả ngày cuối tháng và đầu tháng kế tiếp; tháng không có ngày làm việc nào.
- Ngày cuối tuần (Thứ 7, Chủ nhật) không được tính vào lưới ngày làm việc và không tạo dòng trong sheet TimeSheet.
- Ngày nghỉ lễ rơi vào Thứ 2–Thứ 6 được giữ dòng trong bảng TimeSheet với màu nền phân biệt nhưng không được tính là ngày làm việc, không tính vào giờ nghỉ phép thiếu và không được cộng vào các ô tổng.
- Số ngày làm việc trong tháng vượt số dòng mẫu (5 ngày/tuần trong template), số tuần vượt số dòng mẫu, số nhân sự vượt số dòng mẫu của `実績稼働時間` và `集計_Dashboard`.
- Ngày làm việc có timelog nhưng tổng giờ dưới `standard_daily_hours`: phần thiếu `max(0, standard_daily_hours - tổng_giờ_ngày)` được cộng vào tổng giờ nghỉ để trừ trong công thức giờ chuẩn; ngày nghỉ, cuối tuần, ngày lễ và ngày không có dòng timelog nào không được tính là thiếu giờ.
- Xuất file khi thư mục đích không ghi được, file template không tồn tại hoặc thiếu sheet bắt buộc: ứng dụng báo lỗi rõ ràng và không tạo file hỏng.
- Tên file đích đã tồn tại với hậu tố `(1)`, `(2)`; tên file có nhiều dấu chấm; nhiều lần xuất trong cùng một ngày.

## Requirements *(mandatory)*

### Functional Requirements

#### Quản lý file CSV & Tổng hợp dữ liệu

- **FR-001**: Ứng dụng MUST cho phép người dùng chọn nhiều file `timelog.csv` cùng lúc hoặc kéo thả nhiều file vào vùng tiếp nhận.
- **FR-002**: Ứng dụng MUST hiển thị danh sách các file đã nạp, gồm ít nhất tên file, và cho phép xóa từng file.
- **FR-003**: Khi thêm hoặc xóa file, ứng dụng MUST tổng hợp lại toàn bộ dữ liệu và cập nhật giao diện ngay lập tức mà không cần thao tác thủ công khác.
- **FR-004**: Ứng dụng MUST đọc các cột `Date`, `User`, `Issue`, `Comment`, `Hours` từ mỗi file CSV, so khớp tên cột theo tiêu đề; xử lý đúng UTF-8/UTF-8 BOM, tiếng Nhật, dấu phẩy và xuống dòng trong ô có ngoặc kép.
- **FR-005**: Ứng dụng MUST phân loại `Issue` dựa trên tên tiếng Nhật nằm sau mã task `#xxxx`, bỏ qua mã task, và chỉ chấp nhận đúng 4 loại:
  1. `主業務` — Giờ làm chính
  2. `サポート作業` — Giờ hỗ trợ
  3. `作業待ち` — Giờ rảnh
  4. `残業` — Giờ OT
- **FR-006**: Ứng dụng MUST tổ chức dữ liệu tổng hợp thành danh sách các object theo từng nhân viên (`User`) và từng ngày (`Date`), mỗi object chứa giờ của 4 loại công việc (mỗi loại từ 0 trở lên), tổng giờ và danh sách comment.
- **FR-007**: Với nhiều dòng/trùng lặp của cùng nhân viên trong cùng ngày rải rác trên nhiều file, ứng dụng MUST cộng dồn số giờ theo từng loại và nối các `Comment` theo thứ tự nạp, phân tách bằng ký tự xuống dòng, mỗi comment một dòng; comment rỗng không tạo dòng trống thừa. Các dòng giống hệt nhau cả 5 cột (`Date`, `User`, `Issue`, `Comment`, `Hours`) trên các file khác nhau MUST được cộng dồn đầy đủ, MUST NOT khử trùng tự động.
- **FR-008**: Ứng dụng MUST hiển thị cảnh báo rõ ràng cho các dòng không đọc được, thiếu cột bắt buộc, `Hours` không hợp lệ hoặc loại công việc không thuộc 4 loại, đồng thời không làm hỏng dữ liệu hợp lệ khác.
- **FR-009**: Ứng dụng MUST xử lý được ngày tháng theo định dạng trong CSV mẫu (ví dụ `12/17/2026`) và gom nhóm đúng theo ngày dương lịch.

#### Quản lý map nhân sự & vai trò

- **FR-010**: Ứng dụng MUST quản lý một bộ ánh xạ nhân sự gồm tên viết tắt (ví dụ `HungNV`), tên thật (ví dụ `Nguyen Viet Hung`) và vai trò, được lưu bền vững vào một tệp cấu hình.
- **FR-011**: Ứng dụng MUST có trang giao diện cho phép xem danh sách, thêm, sửa, xóa và lưu trực tiếp map nhân sự; thay đổi phải được ghi ngay vào tệp cấu hình khi người dùng lưu.
- **FR-012**: Ứng dụng MUST kiểm tra tính hợp lệ của map nhân sự: tên viết tắt và tên thật không được rỗng, tên viết tắt không được trùng; thông báo lỗi rõ ràng khi dữ liệu không hợp lệ.
- **FR-013**: Khi tổng hợp dữ liệu và hiển thị log, ứng dụng MUST giữ nguyên giá trị `User` gốc đọc từ CSV (không thay thế bằng tên viết tắt hay vai trò). Việc ánh xạ nhân sự MUST chỉ áp dụng khi xuất báo cáo: dùng `User` gốc từ CSV để tra cứu map nhân sự, lấy `short_name` (tên viết tắt) để đặt tên sheet `TimeSheet_<short_name>` và điền các ô tên nhân sự trong báo cáo, đồng thời lấy `role` (vai trò) từ map để điền cột vai trò trên báo cáo.

#### Chọn tháng & Xuất file Excel theo template

- **FR-014**: Ứng dụng MUST cho phép người dùng chọn tháng/năm cần xuất báo cáo; kỳ xuất mặc định là tháng dương lịch đã chọn, danh sách ngày nghỉ lễ được đọc từ tệp cấu hình, và giao diện MUST cho phép ghi đè khoảng ngày bắt đầu–kết thúc, số ngày chuẩn và danh sách ngày nghỉ lễ trước khi xuất.
- **FR-015**: Ứng dụng MUST tạo file Excel mới dựa trên file template chuẩn `実績稼働時間管理表_製造第二課.xlsx`, không sửa đổi file template gốc; file xuất MUST chứa các sheet `実績稼働時間`, `集計_Dashboard` và một sheet `TimeSheet_<tên_viết_tắt_nhân_viên>` cho từng nhân sự có dữ liệu trong kỳ.
- **FR-016**: Với mỗi sheet `TimeSheet_<tên_viết_tắt_nhân_viên>`:
  - Khối tuần bắt đầu từ hàng 6 đến hàng 10 (A6–A10), mỗi tuần tối đa 5 dòng ngày (Thứ 2–Thứ 6, bao gồm cả dòng ngày lễ nếu có); dòng tổng cộng ở hàng 11 (A11); nếu số ngày/tuần vượt số dòng hoặc số cột của template thì MUST chèn thêm hàng/cột tương ứng và cập nhật vị trí dòng tổng cộng và phạm vi công thức tổng.
  - Cột A từ hàng 6: `No` tăng dần trong phạm vi từng tuần theo mẫu.
  - Cột B từ hàng 6: tên viết tắt nhân viên, merge theo tuần (ví dụ `B6:B10`); tuần đầu/cuối có ít ngày hơn thì vùng merge tương ứng ít hàng hơn.
  - Cột C từ hàng 6: nhãn dạng `Week<N> (<thứ> <MM/DD>)` theo tháng/kỳ được chọn, ví dụ `Week1 (月 11/02)`; tuần được chia theo tuần Thứ 2–Chủ nhật, cắt theo khoảng ngày của kỳ, gồm các ngày Thứ 2–Thứ 6 (bỏ Thứ 7, Chủ nhật), trong đó ngày lễ rơi vào Thứ 2–Thứ 6 vẫn được giữ dòng trong bảng nhưng không được tính là ngày làm việc; các tuần được đánh số `Week1`, `Week2`… bắt đầu từ tuần đầu tiên của kỳ.
  - Ngày nghỉ lễ rơi vào Thứ 2–Thứ 6 MUST được giữ dòng trong bảng, tô màu nền phân biệt (ví dụ màu xám) từ cột A đến cột M, trừ phần đã merge của cột B; dòng ngày lễ MUST NOT được tính vào ngày làm việc, MUST NOT được tính vào giờ nghỉ phép thiếu và MUST NOT được cộng vào các ô tổng (dòng tổng cộng và các công thức tổng hợp liên quan), kể cả khi có dữ liệu giờ trên dòng đó. Ngày lễ rơi vào Thứ 7 hoặc Chủ nhật MUST NOT tạo dòng trong bảng.
  - Cột D, E, F, G lần lượt ghi giờ `主業務`, `サポート作業`, `残業` (OT) và `作業待ち` theo đúng cấu trúc cột của template chuẩn.
  - Cột H và I MUST áp dụng công thức của template tính giờ làm thực và tổng ghi nhận cho từng hàng ngày.
  - Vùng `J:L` của mỗi hàng ngày MUST là ô merge chứa nội dung comment của nhân sự trong ngày đó, mỗi comment một dòng.
  - Dòng tổng cộng MUST tổng hợp các cột D–I bằng công thức `SUM` trên dải từ hàng ngày đầu tiên đến hàng ngày cuối cùng thực tế của nhân sự trong sheet (không cố định số hàng theo template) và MUST loại trừ giờ của các dòng ngày nghỉ lễ khỏi kết quả tổng.
- **FR-017**: Với sheet `実績稼働時間`:
  - `H4` MUST hiển thị kỳ báo cáo dạng `YYYY/MM/DD->YYYY/MM/DD` (ví dụ `2026/11/02->2026/12/15`), mặc định lấy theo khoảng ngày của kỳ đã chọn và có thể bị ghi đè từ giao diện.
  - `H5` MUST hiển thị số ngày chuẩn tháng/kỳ (ví dụ `31`), mặc định là số ngày của kỳ/tháng đã chọn và có thể bị ghi đè từ giao diện.
  - `L4` MUST hiển thị quy mô dạng `<số>名` tự động theo số nhân sự trong báo cáo.
  - Danh sách nhân sự MUST bắt đầu từ hàng 9 (A9), dòng tổng cộng ban đầu ở hàng 10 (A10); mỗi nhân sự thêm vào MUST chèn/copy dòng tương ứng và đẩy dòng tổng cộng xuống dưới.
  - Mỗi dòng nhân sự từ hàng 9: A là `No` tăng dần; B là tên viết tắt; C là vai trò lấy từ map nhân sự; D là giờ làm chuẩn với công thức dạng `=$H$5*$C$5-<giờ nghỉ>`, trong đó `<giờ nghỉ>` là tổng của `max(0, standard_daily_hours - tổng_giờ_ngày)` trên tất cả loại công việc của từng ngày làm việc có timelog của nhân sự, bỏ qua Thứ 7, Chủ nhật, ngày lễ và ngày không có dòng timelog nào (không mặc định trừ `standard_daily_hours` cho ngày không có dữ liệu); `standard_daily_hours` MUST mặc định là 8, MUST bắt buộc lớn hơn 0 và MUST đồng bộ với ô cấu hình `C5` trên template nếu có (dùng giá trị `C5` hợp lệ của template/ghi đồng bộ để công thức và phép tính giờ nghỉ phép thiếu cùng một chuẩn); E–H là liên kết tuyệt đối sang các ô tổng thực tế (cột D, E, F, G) của sheet `TimeSheet_<tên_viết_tắt>` sau khi đã chèn dòng, ví dụ `=TimeSheet_AnhQTV!$D$<dòng_tổng>` (không cố định hàng 50 nếu dòng tổng thực tế khác); I là giờ làm thực với công thức `=E<row>+F<row>+G<row>`; J là ngày công thực với công thức `=I<row>/$C$5`; K–M giữ và điều chỉnh công thức theo template (tỷ lệ làm thực, nguyên nhân, trạng thái đánh giá).
  - Công thức tổng hợp của dòng tổng cộng MUST tự động tính từ dòng nhân sự đầu tiên đến dòng ngay trên dòng tổng cộng, để không phải sửa thủ công khi thêm hoặc bớt nhân sự.
- **FR-018**: Với sheet `集計_Dashboard`:
  - Vùng `A6:I6` MUST tổng hợp từ dòng tổng cộng của sheet `実績稼働時間`.
  - Vùng `A10:I10` trở đi MUST hiển thị dữ liệu từng nhân sự; mỗi nhân sự thêm vào MUST chèn thêm dòng mới tương ứng và công thức tổng hợp/count phải bao quát đúng toàn bộ các dòng nhân sự.
  - Biểu đồ MUST giữ định dạng theo template, ban đầu nằm tại `A12`, được dịch chuyển vị trí neo xuống dưới dòng nhân sự cuối cùng (ví dụ `A<dòng cuối + 2>`) theo số dòng nhân sự thêm mới; dải series và category của biểu đồ MUST được cập nhật để bao quát toàn bộ các dòng nhân sự, hiển thị dữ liệu theo tên và giờ làm việc của từng nhân sự.
- **FR-019**: Các công thức tổng hợp trong template (tổng cộng, dashboard, count cảnh báo) MUST được sửa để tự tính từ dòng dữ liệu đầu tiên đến dòng phía trên dòng hiện tại (hoặc phạm vi động tương đương), bảo đảm đúng khi số nhân sự thay đổi. Mọi tham chiếu chéo từ `実績稼働時間`/`集計_Dashboard` sang `TimeSheet_*` MUST trỏ tới dòng tổng thực tế được xác định sau khi chèn dòng của từng sheet, không dùng vị trí hàng cố định của template.
- **FR-020**: Sau khi ghi dữ liệu và công thức, ứng dụng MUST tính toán lại (recalculate) toàn bộ công thức trong file Excel trước khi lưu và lưu giá trị/công thức đã tính đúng.
- **FR-021**: Tên file xuất MUST theo dạng `実績稼働時間管理表_製造第二課-[ngày tháng].xlsx`; nếu file đã tồn tại, ứng dụng MUST tự động thêm hậu tố `(1)`, `(2)`, `(3)`, ... trước phần mở rộng để không bao giờ ghi đè file cũ.
- **FR-022**: Nếu template không tồn tại, thiếu sheet bắt buộc, dữ liệu không có nhân sự nào trong kỳ hoặc thư mục đích không ghi được, ứng dụng MUST thông báo lỗi rõ ràng và không tạo file hỏng hay ghi đè file cũ.

### Key Entities *(include if feature involves data)*

- **Tệp CSV đã nạp (Imported CSV File)**: tên file và toàn bộ dòng hợp lệ/không hợp lệ đã đọc; có thể thêm hoặc xóa khỏi phiên làm việc.
- **Dòng timelog (Timelog Entry)**: một dòng CSV gồm ngày (`Date`), nhân viên (`User`), nội dung công việc (`Issue`), ghi chú (`Comment`), số giờ (`Hours`) và loại công việc được phân loại.
- **Bản ghi ngày của nhân viên (Daily Work Record)**: khóa nhân viên + ngày; chứa giờ của 4 loại công việc, tổng giờ, danh sách comment.
- **Nhân sự (Personnel Mapping)**: tên viết tắt, tên thật, vai trò; được lưu bền vững và dùng để ánh xạ dữ liệu CSV cũng như điền báo cáo.
- **Kỳ báo cáo (Report Period)**: tháng/năm được chọn, khoảng ngày bắt đầu–kết thúc, số ngày chuẩn, danh sách ngày làm việc và ngày nghỉ lễ.
- **Báo cáo Excel (Excel Report)**: file kết quả dựa trên template, gồm các sheet tổng hợp, dashboard và TimeSheet theo nhân sự, cùng tên file duy nhất không trùng.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Với bộ dữ liệu mẫu 10 nhân sự và ít nhất 3 file CSV trong một tháng, người dùng thấy dữ liệu tổng hợp được cập nhật trong vòng dưới 2 giây sau khi thêm hoặc xóa file.
- **SC-002**: 100% các dòng CSV hợp lệ thuộc 4 loại quy định được phân loại đúng và cộng dồn đúng số giờ so với tính toán thủ công độc lập.
- **SC-003**: 100% comment của cùng nhân sự trong cùng ngày xuất hiện đầy đủ, đúng thứ tự và phân tách xuống dòng trên giao diện và trong báo cáo.
- **SC-004**: 100% thao tác thêm/sửa/xóa nhân sự được lưu và khôi phục đúng sau khi khởi động lại ứng dụng; dữ liệu không hợp lệ bị từ chối với thông báo rõ ràng.
- **SC-005**: Báo cáo xuất ra mở thành công, có đủ các sheet yêu cầu, đúng vị trí ô/nhãn/công thức theo template và không có lỗi công thức hoặc tham chiếu sau khi tính toán lại.
- **SC-006**: Trong 100% trường hợp file đích đã tồn tại (kể cả đã có `(1)`, nhiều dấu chấm trong tên), file mới được tạo với hậu tố tăng dần và không file cũ nào bị ghi đè hay thay đổi.
- **SC-007**: Với cùng dữ liệu đầu vào, báo cáo xuất ra có giá trị tổng hợp khớp 100% với tính toán thủ công của giờ làm thực, giờ chuẩn, ngày công thực và tỷ lệ làm thực.
- **SC-008**: Người dùng có thể hoàn tất quy trình từ nạp CSV đến xuất báo cáo mà không cần sửa công thức Excel thủ công sau khi xuất.

## Assumptions

- Kỳ báo cáo mặc định là tháng dương lịch người dùng chọn (từ ngày đầu tháng đến ngày cuối tháng); người dùng có thể ghi đè khoảng ngày và số ngày chuẩn trên giao diện, khi đó `H4` và `H5` phản ánh theo giá trị đã chọn/ghi đè.
- Danh sách ngày nghỉ lễ được đọc từ tệp cấu hình và có thể chỉnh sửa trên giao diện trước khi xuất; nếu chưa có cấu hình ngày lễ thì chỉ loại trừ Thứ 7 và Chủ nhật. Ngày lễ rơi vào Thứ 2–Thứ 6 vẫn được giữ dòng trong bảng TimeSheet với màu nền phân biệt nhưng không tính là ngày làm việc, không tính vào giờ nghỉ phép thiếu và không cộng vào các ô tổng.
- Tuần trong sheet TimeSheet được xác định theo tuần Thứ 2–Chủ nhật, cắt theo khoảng ngày của kỳ; tuần đầu/cuối có thể ít hơn 5 ngày làm việc và các tuần được đánh số `Week1`, `Week2`… liên tục từ tuần đầu tiên của kỳ.
- Cột công việc trên sheet TimeSheet tuân theo header và công thức của template chuẩn: D = `主業務`, E = `サポート作業`, F = `残業` (OT), G = `作業待ち`; H = D+E+F (giờ làm thực) và I = D+E+F+G (tổng ghi nhận). Khi mô tả ban đầu liệt kê khác thứ tự F/G, template chuẩn và file dữ liệu mẫu được ưu tiên áp dụng.
- Nhân sự có dữ liệu CSV nhưng chưa có trong map nhân sự vẫn được đưa vào báo cáo với tên viết tắt tạm dùng chính `User` (đã chuẩn hóa để hợp lệ làm tên sheet) và vai trò để trống, đồng thời ứng dụng hiển thị cảnh báo để người dùng cập nhật map.
- Các nhân sự được đưa vào báo cáo là những nhân sự có ít nhất một dòng dữ liệu hợp lệ trong kỳ được chọn.
- Tên file xuất sử dụng ngày tháng theo định dạng của yêu cầu (ví dụ ngày xuất hoặc kỳ báo cáo) và phần hậu tố `(n)` được đặt ngay trước `.xlsx`.
- Dữ liệu CSV được cung cấp dưới dạng tệp cục bộ trên máy người dùng; ứng dụng không yêu cầu kết nối mạng.
- Ngày làm việc chuẩn dùng `standard_daily_hours` (mặc định 8 giờ/ngày, bắt buộc > 0), đồng bộ với ô cấu hình `C5` trong template nếu có; số ngày chuẩn mặc định là số ngày của tháng/kỳ.
- Khi tổng hợp và hiển thị log, `User` gốc từ CSV được giữ nguyên; ánh xạ sang `short_name` và `role` chỉ áp dụng ở bước xuất báo cáo.
- Giá trị công thức sau khi tính lại cần khớp với kết quả Excel tính từ cùng công thức; định dạng hiển thị theo template.
