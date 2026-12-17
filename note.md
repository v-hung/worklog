Công nghệ sử dụng tauri , reactjs, cần tổ chức code theo cấu trúc tốt, tạo các model cho data, các trạng thái, vị trí hàng cột trong excel tạo constant tương ứng

- có giao diện web để chọn các file timelog.csv (hoặc kéo thả). data sẽ được tổng hợp và hiện thị luôn, có danh sách các file, xóa trên giao diện sẽ lại tổng hợp lại thành data hiển thị luôn, cho chọn theo tháng để export ra file excel theo template
- đọc data từ các file timelog, tổng hợp thành list object (tổ chức lại data theo từng người, từng ngày)
- trong file timelog có các cột quan trọng như Date, User, Issue (Task #3764: 主業務, Task #3785: 作業待ち, Task #3786: 残業, Task #3784: サポート作業, đừng xem mã, hãy phân biệt theo tên tiếng nhật sau mã, có 4 loại), COmment, Hours
- vì 1 user trong 1 ngày có thể có nhiều loại (4 loại) thậm chí trùng nhau trên nhiều file data


- file excel tạo ra sẽ có các sheet
  - 実績稼働時間
  - 集計_Dashboard
  - TimeSheet_[ten viet tat nhan vien], có 1 file map giữa tên viet tắt và tên thật (VD: "HungNV": "Nguyen Viet Hung"). cso 1 trang để quản lý và thay đổi trực tiếp các data này trên giao diện

- Mỗi 1 nhân viên sẽ có 1 sheet TimeSheet_[ten viet tat nhan vien] trong file template, bao gồm:
  - bắt đầu từ A6 - A10 (1 tuần), A11 là tổng cộng. điền data tương ứng, thiếu thì chèn thêm cột mới.
  - A6 là No (tắng dần). B6 là tên viết tắt của nhân viên (merge theo 1 tuần, ví dụ từ B6 - B10, có tuần trong tháng sẽ ít hơn 5 ngày, phải cẩn thận). C6 dạng Week1 (月 11/02), thay data theo tháng vào, (chỉ tính các ngày làm việc trong tuần, bỏ thứ 7, cn, nếu là ngày nghỉ lễ, sẽ tô xám từ A-M trừ B do merge rồi).  D6 là giờ làm chính (主業務). E6 là giờ hỗ trợ (サポート作業). F6 là giờ rảnh (作業待ち). G6 là giờ OT(残業). H6 và I6 là do công thức tính giờ làm thực và tổng ghi nhận. J6-L6 là cột merge chứa nội dung comment
  - và vì data của cá nhân có thể có nhiều hoặc lẻ tẻ, cứ cộng tổng theo loại rồi điền quá * tiếng cũng được, nội dung thì cứ cho xuống dòng theo từng comment.
- Sau khi xong ghi vào sheet 実績稼働時間
  - H4 (対象期間 / Kỳ:) ghi ngày tháng dạng 2026/11/02->2026/12/15
  - H5 (月基準日数 / Ngày/tháng:	) ghi data dạng 31
  - L4 (体制規模 / Quy mô:	) ghi data dạng 10名
  - Bắt đầu từ A9, dòng A10 là tổng cộng, mỗi nhân viên copy thêm dòng tương ứng và tắng dòng 10 lên.
  - A9 (no). B9 tên viết tắt nhân viên. C9 vai trò (xem trong file map tên với tên viết tắt, sẽ có vai trò luôn). D9 giờ làm chuẩn, công thức là =$H$5*$C$5-[giờ nghỉ]. giờ nghỉ sẽ tính dựa theo từng ngày nhân viên làm mà không đủ 8, bỏ qua ngày nghỉ.
  - E9 là giờ làm chính (VD =TimeSheet_AnhQTV!$D$50)
  - F9 là giờ hỗ trợ (VD =TimeSheet_AnhQTV!$E$50)
  - G9 là giờ OT (VD =TimeSheet_AnhQTV!$F$50)
  - H9 là giờ rảnh (VD =TimeSheet_AnhQTV!$G$50)
  - I9 là giờ làm thực (VD =E9+F9+G9)
  - J9 là giờ ngày công thực (VD =I9/$C$5)
  - K - M xem template có công thức
- Tiếp đến sheet 集計_Dashboard
  - từ A6 - I6 là tổng hợp từ sheet đầu sang.
  - từ A10 - I10 là từng người. mỗi người chèn thêm dòng mới
  - A12 (cũ, sẽ bị tăng sau khi thêm người) là biểu đồ dựa theo tên và giờ làm việc của từng người


- tính toán lại các công thức trong file excel sau khi xuất ra, tên file là 実績稼働時間管理表_製造第二課-[ngày tháng](1,2,3 nếu trùng, không ghi đè).xlsx