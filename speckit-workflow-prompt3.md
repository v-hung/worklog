Đã làm xong cả 3 phần: giao diện, xuất đủ nhân sự theo kỳ, và bảng theo khoảng ngày. Type-check, toàn bộ test frontend (124) và test Rust đều pass.

## 1. Giao diện

- **Toolbar** gọn trên một dải: chọn CSV, từ ngày – đến ngày, nút xuất báo cáo. Đã bỏ nút "Xóa tất cả" ở đây.
- **Tệp đã nạp** hiển thị thành dải chip nằm ngang, mỗi tệp là một viên có chấm màu trạng thái, số dòng, nút ×. Nút **Xóa tất cả** chuyển lên tiêu đề của mục này.
- **Bảng bên dưới** chiếm phần còn lại của màn hình, cuộn riêng, tiêu đề cột dính khi cuộn. Các cột giờ căn phải.
- **Bảng màu** đổi sang nền giấy ấm, chữ xanh đen, một màu nhấn xanh thẫm thay cho xanh điện. Bỏ nền gradient và phần tiêu đề phụ lớn.

Mình đã chụp ảnh giao diện bằng dữ liệu giả để kiểm tra bố cục. Ảnh này không thay thế việc bạn mở app thật với file CSV của bạn.

## 2. Chọn ngày không còn báo lỗi

- **Backend**: khi xuất, mọi nhân sự có trong phiên đều được đưa vào báo cáo, kể cả khi họ không có giờ nào trong kỳ. Các ngày trống được điền 0. Lỗi `NO_EMPLOYEES_IN_PERIOD` chỉ còn xảy ra khi phiên không có nhân sự nào.
- **Bảng chi tiết** lọc theo khoảng ngày trên toolbar. Đổi ngày là bảng đổi ngay. Nếu nhân sự không có giờ trong khoảng đó, bảng hiện thông báo thay vì báo lỗi.

Lưu ý: nhân sự không có giờ trong kỳ sẽ có **giờ rảnh (leave hours) = đủ giờ chuẩn mỗi ngày**. Nếu bạn muốn họ bị bỏ qua hoặc ghi khác, cho mình biết.

Trong code, mình đã cập nhật 2 test (tab order và danh sách tệp) và thêm test lọc theo khoảng ngày.

## 3. Đồng bộ với speckit

Hiện `.specify/feature.json` đang trỏ tới `specs/002-ui-settings-excel-upgrade`. Thay đổi lần này là **thay đổi hành vi so với spec 002** (xuất theo kỳ, bố cục toolbar), nên đề xuất:

1. **Tạo spec mới dạng delta** cho thay đổi này:
   ```
   /speckit.specify Cập nhật Timelog: xuất báo cáo đủ mọi nhân sự trong phiên dù kỳ không có dữ liệu (bỏ lỗi NO_EMPLOYEES_IN_PERIOD cho trường hợp đó); bảng chi tiết lọc theo khoảng ngày; danh sách tệp đã nạp hiển thị ngang kèm nút Xóa tất cả; bỏ nút Xóa tất cả khỏi toolbar. Ghi rõ đây là thay đổi bổ sung cho 002.
   ```
   Lệnh này sẽ tạo `specs/003-...` và cập nhật `feature.json`. Đừng sửa thẳng spec 002 vì nó đã dài và là lịch sử.
2. `/speckit.clarify` nếu còn điểm mơ hồ (ví dụ nhân sự không có giờ có nên hiện trong bảng không).
3. `/speckit.plan` rồi `/speckit.tasks`.
4. `/speckit.analyze` để kiểm tra spec 003 có mâu thuẫn với 002 không.
5. Vì phần này mình đã làm trước, dùng `/speckit.converge` để so code hiện tại với spec và thêm task còn thiếu (ví dụ cập nhật `contracts/tauri-commands.md`, và tài liệu về `NO_EMPLOYEES_IN_PERIOD` trong spec 002).

Quy tắc đơn giản để giữ đồng bộ: **mỗi thay đổi hành vi → một spec delta → tasks → implement**. Chỉ sửa spec cũ khi đó là lỗi trong spec cũ.


/speckit.specify Tôi cần sửa lại. khi xuất báo cáo hiển thị folder cho người dùng chọn giống download trên web về. và hiển thị thông báo đã download thành công và đường dẫn giống báo lỗi là được. và giao diện ở Chọn nhân sự để xem tổng hợp (danh sách nhân sự) đang bị lỗi do 2 button 2 bên che mất 1 phần trái phải

/speckit.specify Tôi muốn sửa lại đường dẫn lưu file thay vì ở %APPDATA%\com.worklog.desktop\employee_mappings.json và %APPDATA%\com.worklog.desktop\holiday_config.json thì ngay lưu trên project. để tôi tạo 1 data mẫu bạn đầu trước, sau này khi build project ra nó sẽ có sẵn data mẫu luôn, phần mapping tôi tự nhập, nhưng phần ngày nghỉ lễ thì thêm tất cả các ngày nghỉ lễ ở việt nam có thể biết trong năm 2027 cho tôi

Vậy tôi nghĩ cứ build ra app data nhưng ban đầu phải có 2 file data mẫu, để khi mở app lần đầu tiên đã có data rồi. và tôi thấy trong giao diện phần chọn datetime đang hơi xấu. cả ở trang InlineHolidayTable và DateRangeFields của timelogtoolbar, trong andesign có sẵn input chọn date và date range không (nếu phạm vi sửa không quá lớn và ảnh hưởng nhiều có thể chọn nó), ưu tiên liên quan đén date-fns

Tôi cần sửa 1 chút, ở sheet 実績稼働時間 các dòng 9, khi copy các dòng mới không copy style kèm theo, 2 dòng cần copy tyle là K9 và M9 (có conditional formatting).  ở sheet 集計_Dashboard là từ dòng I10 (có màu conditional formatting). ở các sheet TimeSheet_ cột No, từ A6 chưa đánh lại STT tăng dần

tôi vừa sửa lại mã màu thôi, cứ trong file template đã có sẵn màu rồi (màu theo giá trị,  conditional formatting).ở sheet 実績稼働時間 các dòng 9, khi copy các dòng mới không copy style kèm theo, 2 dòng cần copy tyle là K9 và M9 (có conditional formatting).  ở sheet 集計_Dashboard là từ dòng I10 (có màu conditional formatting). ở các sheet TimeSheet_ cột No, từ A6 chưa đánh lại STT tăng dần


CÒn 1 lỗi nữa là trong sheet 集計_Dashboard từ cột I10 trở xuống, trong template của tôi có 3 conditional formatting, nhưng sau khi xuất ra file excel thì tất cả các dòng từ I10 đều chỉ còn 1 conditional formatting

xem cho tôi khi xuất data ra các file TimeSheet_[nhanvien]. trong các ngày nghỉ lễ bôi xám, nó đúng rồi nhưng phần nội dung Cột j-l(merge) điền nội dung vào, lấy từ name trong holiday