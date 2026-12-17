# Feature Specification: Xuất báo cáo đủ nhân sự theo kỳ và cập nhật bố cục Timelog

**Feature Branch**: `003-timelog-period-export-ui` (không bắt buộc)

**Created**: 2026-12-18

**Status**: Draft

**Input**: User description: "Cập nhật Timelog: xuất báo cáo đủ mọi nhân sự trong phiên dù kỳ không có dữ liệu (bỏ lỗi NO_EMPLOYEES_IN_PERIOD cho trường hợp đó); bảng chi tiết lọc theo khoảng ngày; danh sách tệp đã nạp hiển thị ngang kèm nút Xóa tất cả; bỏ nút Xóa tất cả khỏi toolbar. Ghi rõ đây là thay đổi bổ sung cho 002."

## Amends 002

Spec này là **thay đổi bổ sung** cho `specs/002-ui-settings-excel-upgrade/spec.md` (sau đây gọi là **002**). Không viết lại 002. Các yêu cầu của 002 vẫn có hiệu lực, chỉ các điểm dưới đây được thay đổi.

| Yêu cầu 002 | Nội dung cũ | Hành vi mới trong spec này |
|-------------|-------------|----------------------------|
| **FR-002** | Danh sách file đã nạp hiển thị ngay trên giao diện Timelog, mỗi file có nút xóa | Danh sách file đã nạp hiển thị theo **một hàng ngang** (cuộn ngang khi nhiều file) để tiết kiệm diện tích; nút xóa từng file giữ nguyên |
| **FR-001** | Thanh công cụ gồm chọn/kéo thả CSV, chọn khoảng ngày và nút Export | Thanh công cụ **không còn nút Xóa tất cả**; nút Xóa tất cả chuyển sang tiêu đề danh sách file đã nạp |
| **FR-004** | Bảng dữ liệu timelog luôn hiển thị dạng table bên dưới | Bảng chi tiết **lọc theo khoảng ngày đang chọn** trên thanh công cụ; đổi khoảng ngày thì bảng đổi theo ngay |
| **FR-008** | Export dùng khoảng ngày đã chọn; khoảng ngày không hợp lệ bị chặn | Giữ nguyên. Thêm: xuất báo cáo **không bị chặn** khi kỳ không có giờ làm của nhân sự nào (xem User Story 1) |

Các yêu cầu khác của 002 (FR-003, FR-005 đến FR-007, FR-009 đến FR-030 và các yêu cầu của 001) vẫn có hiệu lực.

## Clarifications

### Session 2026-12-18

- Q: Khi một nhân sự không có giờ làm nào trong kỳ báo cáo, các ngày làm việc của họ nên được tính như thế nào? → A: Bỏ qua các ngày không có dòng timelog (không tính giờ nghỉ). Nhân sự vẫn có cột giờ làm chuẩn đầy đủ, giờ nghỉ = 0.

### Session 2026-12-18 (UI cập nhật)

- Q: Kết quả sau khi xuất báo cáo hiển thị ở đâu? → A: Không còn khối "Kết quả xuất báo cáo" (`ExportResultPanel` đã bỏ). Chỉ hiện một thông báo thành công ở **đầu** trang Timelog, kèm đường dẫn tệp đã lưu và nút đóng; thông báo lỗi giữ nguyên. Các cảnh báo `UNMAPPED_EMPLOYEE`/`SHORT_NAME_COLLISION` không còn hiển thị trên giao diện sau khi xuất.
- Q: Nền khung "Tổng hợp giờ làm" khi chưa nạp CSV là màu gì? → A: Nền trắng (`bg-card`, đồng bộ các thẻ khác), không mờ.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Xuất báo cáo đủ mọi nhân sự cho bất kỳ khoảng ngày nào (Priority: P1)

Người dùng đã nạp file timelog và có nhân sự trong phiên. Họ chọn một khoảng ngày (ví dụ một tháng mà một số nhân sự không có giờ làm) rồi bấm Xuất báo cáo. Báo cáo phải có đủ tất cả nhân sự trong phiên, kể cả người không có giờ làm trong kỳ. Họ không phải đổi khoảng ngày hay xóa nhân sự chỉ để xuất được file.

**Why this priority**: Đây là lỗi chặn luồng xuất báo cáo hiện tại. Người dùng không thể xuất khi chọn kỳ không khớp dữ liệu, và đây là giá trị cốt lõi của việc xuất.

**Independent Test**: Nạp một file có dữ liệu tháng 12/2026, chọn khoảng ngày tháng 1/2026, bấm Xuất báo cáo. Kết quả: báo cáo được tạo, số nhân sự xuất ra bằng số nhân sự trong phiên, và không có thông báo lỗi.

**Acceptance Scenarios**:

1. **Given** phiên có 12 nhân sự với dữ liệu trong tháng 12/2026, **When** người dùng chọn khoảng ngày tháng 1/2026 và bấm Xuất báo cáo, **Then** báo cáo được tạo với đủ 12 nhân sự, mỗi nhân sự có các ngày trong kỳ với giờ bằng 0 nếu không có dữ liệu.
2. **Given** một nhân sự có dữ liệu trong kỳ, **When** xuất báo cáo, **Then** giờ của họ được tổng hợp như trước (không thay đổi quy tắc tính).
3. **Given** phiên không có nhân sự nào (chưa nạp file hoặc đã xóa hết), **When** người dùng bấm Xuất báo cáo, **Then** nút xuất bị vô hiệu hóa và hiển thị lý do; nếu gửi yêu cầu, hệ thống trả về lỗi `NO_EMPLOYEES_IN_PERIOD` và không tạo file.

---

### User Story 2 - Bảng chi tiết thay đổi theo khoảng ngày đã chọn (Priority: P2)

Người dùng chọn một nhân sự trên dải tab. Bảng chi tiết bên dưới chỉ hiển thị các ngày nằm trong khoảng ngày trên thanh công cụ. Khi đổi khoảng ngày, bảng cập nhật ngay, không cần nạp lại file.

**Why this priority**: Người dùng cần xem trước đúng dữ liệu sẽ được xuất. Hiện bảng không phản ánh khoảng ngày nên dễ hiểu nhầm.

**Independent Test**: Chọn nhân sự có dữ liệu ngày 01/12 và 17/12. Đặt khoảng 15/12–31/12, bảng chỉ hiện 17/12. Đổi sang 01/01–31/01, bảng báo không có dữ liệu trong khoảng.

**Acceptance Scenarios**:

1. **Given** nhân sự A có dữ liệu ngày 01/12 và 17/12, **When** khoảng ngày là 01/12–10/12, **Then** bảng chỉ hiển thị dòng 01/12.
2. **Given** cùng nhân sự, **When** người dùng đổi khoảng ngày sang 15/12–31/12, **Then** bảng cập nhật ngay và chỉ hiển thị dòng 17/12, không cần thao tác khác.
3. **Given** nhân sự A không có dòng nào trong khoảng đã chọn, **When** bảng hiển thị, **Then** bảng hiện thông điệp cho biết nhân sự không có giờ làm trong khoảng ngày và báo cáo vẫn xuất đủ các ngày.

---

### User Story 3 - Bố cục gọn: file đã nạp theo hàng ngang và nút Xóa tất cả (Priority: P3)

Danh sách file đã nạp nằm trên một hàng ngang, mỗi file là một thẻ gọn có tên, thống kê dòng và trạng thái, kèm nút xóa riêng. Nút Xóa tất cả nằm ở tiêu đề danh sách này, không còn trên thanh công cụ. Nhờ đó bảng chi tiết có nhiều diện tích hơn.

**Why this priority**: Đây là cải tiến giao diện giúp dùng màn hình hiệu quả hơn, không ảnh hưởng dữ liệu. Có thể làm sau P1 và P2.

**Independent Test**: Nạp 3 file. Danh sách hiển thị trên một hàng, không xuống dòng. Thanh công cụ không có nút Xóa tất cả. Bấm Xóa tất cả ở tiêu đề danh sách, hộp xác nhận hiện ra, xác nhận thì toàn bộ file bị gỡ.

**Acceptance Scenarios**:

1. **Given** đã nạp 3 file, **When** xem trang Timelog, **Then** 3 file nằm trên cùng một hàng ngang và thanh công cụ không có nút Xóa tất cả.
2. **Given** đã nạp nhiều file vượt chiều rộng, **When** người dùng cuộn ngang trong danh sách, **Then** các file còn lại truy cập được và bảng bên dưới không bị đẩy xuống quá mức.
3. **Given** người dùng bấm Xóa tất cả ở tiêu đề danh sách, **When** xác nhận trong hộp thoại, **Then** toàn bộ file và dữ liệu tổng hợp bị xóa; nếu hủy thì không thay đổi gì.
4. **Given** người dùng bấm nút xóa của một file, **When** thao tác hoàn tất, **Then** dữ liệu được tổng hợp lại như FR-003 của 002 yêu cầu.

---

### Edge Cases

- Khoảng ngày không giao với bất kỳ dữ liệu nào nhưng phiên có nhân sự: xuất thành công, mọi nhân sự có giờ bằng 0 trong kỳ và giờ nghỉ bằng 0 (theo Clarifications).
- Khoảng ngày chỉ gồm ngày cuối tuần hoặc toàn ngày nghỉ lễ: báo cáo vẫn được tạo; số ngày làm việc (H5) bằng 0 theo FR-028 của 002.
- Nhân sự đã bị xóa khỏi phiên: không xuất (hành vi hiện có, giữ nguyên).
- File đã nạp bị lỗi (FAILED) nhưng vẫn nằm trong danh sách: hiển thị trạng thái lỗi trên thẻ, không ảnh hưởng dữ liệu hợp lệ.
- Nhiều file làm danh sách ngang rất dài (ví dụ 40 file): danh sách cuộn ngang, không làm dài thêm trang.
- Người dùng chỉ dùng bàn phím: danh sách file, nút xóa từng file và nút Xóa tất cả đều lấy được tiêu điểm và kích hoạt bằng Enter/Space.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Khi xuất báo cáo, hệ thống MUST đưa vào báo cáo mọi nhân sự có trong phiên làm việc, kể cả nhân sự không có dòng timelog nào trong khoảng ngày đã chọn.
- **FR-002**: Với nhân sự không có dữ liệu trong kỳ, mỗi ngày làm việc của kỳ MUST có giờ bằng 0 và không có ghi chú. Các ngày này MUST NOT được tính là giờ nghỉ, nên giờ nghỉ của nhân sự đó bằng 0 (theo Clarifications). Quy tắc tổng hợp và công thức của 002 không thay đổi.
- **FR-003**: Hệ thống MUST NOT trả lỗi `NO_EMPLOYEES_IN_PERIOD` khi phiên có ít nhất một nhân sự nhưng kỳ không có giờ làm của ai. Lỗi này chỉ được trả khi phiên không có nhân sự nào.
- **FR-004**: Nếu phiên không có nhân sự nào, nút Xuất báo cáo MUST bị vô hiệu hóa và hiển thị lý do bằng văn bản (đã có ở 002).
- **FR-005**: Bảng chi tiết theo nhân sự MUST chỉ hiển thị các dòng có ngày nằm trong khoảng ngày đang chọn trên thanh công cụ (bao gồm hai đầu mút).
- **FR-006**: Khi khoảng ngày thay đổi, bảng chi tiết MUST cập nhật ngay mà không cần nạp lại file hoặc chọn lại nhân sự.
- **FR-007**: Khi nhân sự đang chọn không có dòng nào trong khoảng ngày, bảng MUST hiển thị thông điệp riêng (không dùng thông điệp "chưa có dữ liệu" chung) cho biết khoảng ngày không có giờ làm.
- **FR-008**: Danh sách file đã nạp MUST hiển thị trên một hàng ngang; khi không đủ chỗ, danh sách cuộn ngang trong khung của nó, không làm tăng chiều cao trang.
- **FR-009**: Mỗi thẻ file MUST hiển thị tên file, thống kê dòng (tổng / hợp lệ / cảnh báo), trạng thái bằng màu kèm chữ đọc được, và nút xóa riêng có tên truy cập được.
- **FR-010**: Thanh công cụ Timelog MUST NOT chứa nút Xóa tất cả.
- **FR-011**: Nút Xóa tất cả MUST nằm trong tiêu đề của danh sách file đã nạp, chỉ hiển thị khi có ít nhất một file, và MUST yêu cầu xác nhận trước khi xóa (đúng FR-025 của 002).
- **FR-012**: Các thao tác xóa và điều hướng bàn phím của 002 (FR-023, FR-025) MUST tiếp tục hoạt động với bố cục mới.

### Key Entities

- **Phiên làm việc (Session)**: tập file đã nạp và tập nhân sự suy ra từ các dòng timelog; nguồn duy nhất cho danh sách nhân sự xuất báo cáo.
- **Khoảng ngày báo cáo (Period)**: cặp ngày bắt đầu/kết thúc trên thanh công cụ; quyết định kỳ xuất và phạm vi bảng chi tiết.
- **Nhân sự trong kỳ**: nhân sự thuộc phiên, có một dòng ngày cho mỗi ngày làm việc của kỳ, giờ có thể bằng 0.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Với một phiên 12 nhân sự và khoảng ngày không có giờ làm của ai, người dùng xuất được báo cáo chứa đủ 12 nhân sự trong lần bấm đầu tiên, không có thông báo lỗi.
- **SC-002**: Khi đổi khoảng ngày, bảng chi tiết phản ánh khoảng mới trong thời gian người dùng không cảm nhận được độ trễ (dưới 1 giây).
- **SC-003**: Với 3 file đã nạp, danh sách file nằm trên đúng một hàng và không làm chiều cao vùng nội dung tăng so với bố cục cũ.
- **SC-004**: Thanh công cụ không còn nút Xóa tất cả; người dùng xóa toàn bộ file bằng đúng một nút trong tiêu đề danh sách và một bước xác nhận.
- **SC-005**: Toàn bộ thao tác trên (xuất, đổi khoảng ngày, xóa từng file, xóa tất cả) hoàn thành được bằng bàn phím.

## Assumptions

- **Giờ nghỉ của nhân sự không có dữ liệu trong kỳ**: đã làm rõ ở Clarifications (Session 2026-12-18). Quy tắc giữ như hiện có: chỉ ngày có dòng timelog nhưng dưới giờ chuẩn mới được tính giờ nghỉ; ngày không có dòng bị bỏ qua. Kết quả là cột giờ làm chuẩn của nhân sự đó bằng đầy đủ H5 × C5 và giờ nghỉ bằng 0.
- **Phạm vi nhân sự**: "mọi nhân sự trong phiên" nghĩa là nhân sự có ít nhất một dòng timelog trong bất kỳ file đã nạp nào (bất kể ngày). Nhân sự đã xóa khỏi phiên không được xuất.
- **Khoảng ngày**: vẫn là khoảng do người dùng chọn trên thanh công cụ, không tự động thu theo dữ liệu. Ngày bắt đầu/kết thúc đều được tính vào kỳ.
- **Đổi tên file báo cáo** và quy tắc ghi đè không thay đổi (theo FR-021/FR-027 của 002).
- Chỉ thay đổi trang Timelog; trang Settings không bị ảnh hưởng.
- Danh sách nhân sự (carousel) vẫn hiển thị mọi nhân sự trong phiên, không lọc theo khoảng ngày; chỉ bảng chi tiết được lọc.
