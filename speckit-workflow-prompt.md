# Bộ Prompt & Phân Tích Spec Kit — Ứng dụng Tổng Hợp Timelog & Xuất Excel (`worklog`)

## 1. Phân tích nhanh & Tách tầng trước khi chạy Spec Kit

Đoạn mô tả gốc rất sát nghiệp vụ thực tế, nhưng chứa cả **luật nền tảng**, **hành vi người dùng**, **tọa độ ô Excel**, và **cấu trúc code**. Nếu đưa hết vào 1 prompt, AI dễ bỏ sót chi tiết Excel hoặc viết code lộn xộn. Cách tốt nhất là chia theo đúng 5 giai đoạn của Spec Kit:

1. **`/speckit.constitution` (Chạy 1 lần đầu dự án):** Chốt stack **Tauri + ReactJS**, nguyên tắc kiến trúc phân lớp, dùng **constant/enum** cho trạng thái/loại công việc/tọa độ Excel, và quy tắc không ghi đè file xuất.
2. **`/speckit.specify` (Chạy 1 lần/lượt cho feature):** Mô tả **hành vi, quy tắc nghiệp vụ và tiêu chí chấp nhận (Acceptance Criteria)** theo từng User Story (nạp/xóa file CSV tổng hợp lại, map nhân sự & vai trò, xuất Excel theo tháng, quy tắc 4 loại issue theo tên tiếng Nhật, xử lý ngày làm việc/nghỉ lễ/cuối tuần).
3. **`/speckit.clarify` (Chạy 0–vài lần):** Làm rõ các chỗ dễ gây hiểu nhầm trước khi thiết kế kỹ thuật (ví dụ: logic tính "giờ nghỉ" ở cột `D9` khi ngày làm thiếu 8h, danh sách ngày nghỉ lễ, quy tắc cộng dồn vs khử trùng khi trùng dòng giữa các file, cập nhật vùng dữ liệu biểu đồ trên `集計_Dashboard`).
4. **`/speckit.plan` (Chạy 1–vài lần):** Chốt kiến trúc thư mục Tauri + ReactJS, các **data model**, **constants** cho vị trí hàng/cột Excel & trạng thái, công thức Excel cụ thể, và cách tính toán lại công thức (`recalc`) trước khi lưu file cuối.
5. **`/speckit.tasks` & `/speckit.implement` (Chạy theo từng đợt/phase):** Chia nhỏ thành các task đánh số (`T001`, `T002`...) và thực thi từng phase nhỏ, kèm kiểm tra/test ở mỗi đợt.

---

## 2. Prompt Giai đoạn 1 — `/speckit.constitution` (Chạy 1 lần đầu dự án)

Copy prompt dưới đây để chạy lệnh `/speckit.constitution`:

```text
/speckit.constitution
Xây dựng hiến pháp dự án cho ứng dụng desktop tổng hợp timelog và xuất báo cáo Excel:
- Tech stack: Tauri + ReactJS (TypeScript ở frontend; nếu xử lý CSV/Excel nặng hoặc thao tác file hệ thống thì tổ chức rõ ràng giữa frontend React và backend Tauri).
- Kiến trúc & tổ chức code: Tổ chức code theo cấu trúc modular rõ ràng (tách biệt models/types, constants/enums, services/parsers, excel/exporter, ui/components, pages/hooks). Tuyệt đối không hardcode rải rác các chuỗi trạng thái, tên loại công việc, tên sheet, hay vị trí hàng/cột Excel — mọi vị trí ô/cột/hàng và trạng thái phải đặt trong các file constant/enum tương ứng.
- An toàn file xuất: Khi xuất file Excel, nếu tên file đã tồn tại thì tự động hậu tố (1), (2), (3)... để không bao giờ ghi đè file cũ.
- Kiểm thử & chất lượng: Mọi module tính toán, tổng hợp dữ liệu và xuất Excel phải có unit test/integration test rõ ràng và chạy pass trước khi hoàn tất từng phase.

```

---

## 3. Prompt Giai đoạn 2 — `/speckit.specify` (Đặc tả nghiệp vụ & User Stories)

Copy prompt dưới đây để chạy lệnh `/speckit.specify`:

```text
/speckit.specify
Viết đặc tả chi tiết cho ứng dụng Tauri + ReactJS tổng hợp dữ liệu từ nhiều file `timelog.csv` và xuất báo cáo Excel theo tháng từ file template.

### 1. Quản lý file CSV & Tổng hợp dữ liệu trên giao diện
- Có giao diện web cho phép chọn nhiều file `timelog.csv` (hoặc kéo thả).
- Hiển thị danh sách các file đã nạp. Khi thêm hoặc xóa một file trên giao diện, dữ liệu được tổng hợp lại ngay lập tức và cập nhật lên giao diện.
- Đọc các cột quan trọng gồm: `Date`, `User`, `Issue`, `Comment`, `Hours`.
- Phân loại `Issue` theo tên tiếng Nhật sau mã task (bỏ qua mã task `#xxxx`), gồm đúng 4 loại:
  1. `主業務` (Giờ làm chính)
  2. `サポート作業` (Giờ hỗ trợ)
  3. `作業待ち` (Giờ rảnh)
  4. `残業` (Giờ OT)
- Tổ chức dữ liệu thành danh sách object theo từng nhân viên (`User`) và từng ngày (`Date`).
- Một nhân viên trong cùng một ngày có thể có nhiều loại (tối đa 4 loại) hoặc nhiều dòng/trùng lặp rải rác trên nhiều file CSV: cộng dồn số giờ theo từng loại và nối nội dung `Comment` xuống dòng theo từng comment.

### 2. Quản lý map nhân sự & vai trò
- Có file cấu hình/lưu trữ ánh xạ giữa tên viết tắt nhân viên (ví dụ `"HungNV"`), tên thật (ví dụ `"Nguyen Viet Hung"`), và vai trò.
- Có trang trên giao diện để xem, thêm, sửa, xóa và lưu trực tiếp dữ liệu map nhân sự này.

### 3. Chọn tháng & Xuất file Excel theo template
- Người dùng chọn tháng cần xuất báo cáo và xuất ra file Excel dựa trên file template có sẵn.
- File xuất gồm các sheet chính: `実績稼働時間`, `集計_Dashboard`, và các sheet `TimeSheet_<ten_viet_tat_nhan_vien>` cho từng nhân viên.
- Với mỗi sheet `TimeSheet_<ten_viet_tat_nhan_vien>`:
  - Khối tuần bắt đầu từ `A6`–`A10` (mỗi tuần tối đa 5 ngày làm việc), dòng tổng cộng tại `A11`; nếu vượt số dòng/cột của template thì chèn thêm hàng/cột mới tương ứng và cập nhật vị trí tổng cộng.
  - `A6`: `No` tăng dần.
  - `B6`: Tên viết tắt nhân viên, merge theo tuần (ví dụ `B6:B10`; lưu ý tuần đầu/cuối tháng có thể ít hơn 5 ngày làm việc).
  - `C6`: Nhãn dạng `Week1 (月 11/02)` theo tháng được chọn; chỉ tính ngày làm việc (bỏ Thứ 7, Chủ nhật). Nếu là ngày nghỉ lễ thì tô màu xám từ cột `A` đến `M` (trừ phần đã merge của cột `B`).
  - `D6`: Giờ làm chính (`主業務`), `E6`: Giờ hỗ trợ (`サポート作業`), `F6`: Giờ rảnh (`作業待ち`), `G6`: Giờ OT (`残業`).
  - `H6`, `I6`: Giữ/áp dụng công thức tính giờ làm thực và tổng ghi nhận theo template.
  - `J6:L6`: Cột merge chứa nội dung comment (mỗi comment xuống dòng).
- Với sheet `実績稼働時間`:
  - `H4`: Kỳ/thời gian dạng `2026/11/02->2026/12/15` (hoặc khoảng ngày theo kỳ xuất).
  - `H5`: Số ngày chuẩn tháng dạng `31` (hoặc theo cấu hình kỳ).
  - `L4`: Quy mô dạng `10名` (hoặc số nhân sự).
  - Danh sách nhân viên bắt đầu từ dòng `A9`, dòng tổng cộng ban đầu ở `A10`; mỗi nhân viên thêm vào sẽ chèn/copy dòng tương ứng và đẩy dòng tổng cộng xuống.
  - `A9`: `No`; `B9`: Tên viết tắt; `C9`: Vai trò (lấy từ map nhân sự); `D9`: Giờ làm chuẩn với công thức dạng `=$H$5*$C$5-[giờ nghỉ]` (giờ nghỉ tính dựa trên từng ngày nhân viên làm việc không đủ 8h, bỏ qua ngày nghỉ); `E9`–`H9`: Liên kết sang các ô tổng của sheet `TimeSheet_<ten_viet_tat>` (ví dụ `=TimeSheet_AnhQTV!$D$50`...); `I9`: Giờ làm thực (`=E9+F9+G9`); `J9`: Ngày công thực (`=I9/$C$5`); `K9:M9`: Giữ/điều chỉnh công thức theo template.
- Với sheet `集計_Dashboard`:
  - `A6:I6`: Tổng hợp từ sheet `実績稼働時間` sang.
  - `A10:I10`: Dữ liệu từng người; mỗi người chèn thêm dòng mới tương ứng.
  - Biểu đồ tại vị trí `A12` (ban đầu, dịch chuyển theo số dòng thêm mới) dựa theo tên và giờ làm việc của từng người.
- Với các công thức tổng hợp, sửa lại ở template cho tôi tính từ dòng đầu đến dòng trên dòng hiện tại, để đỡ phải sửa mỗi lần. Có thể xem 実績稼働時間管理表_製造第二課_data_that.xlsx để xem công thức, và 実績稼働時間管理表_製造第二課.xlsx là template chuẩn
- Sau khi ghi dữ liệu, tính toán lại (recalculate) toàn bộ công thức trong file Excel trước khi lưu.
- Tên file xuất: `実績稼働時間管理表_製造第二課-[ngày tháng](1,2,3 nếu trùng, không ghi đè).xlsx`.

```

---

## 4. Prompt Giai đoạn 3 — `/speckit.clarify` (Làm rõ điểm dễ gây mơ hồ)

Copy prompt dưới đây để chạy lệnh `/speckit.clarify` sau khi có bản `spec.md`:

```text
/speckit.clarify
Rà soát bản spec hiện tại và đặt các câu hỏi làm rõ ngắn gọn, tập trung vào các điểm kỹ thuật/nghiệp vụ có thể gây hiểu sai khi code:
1. Công thức tính `[giờ nghỉ]` ở cột `D9` sheet `実績稼働時間`: có phải cộng dồn `(8 - tổng_giờ_ngày)` cho các ngày làm việc có tổng giờ nhỏ hơn 8h (bỏ qua ngày nghỉ/cuối tuần/lễ), hay tính theo từng loại công việc?
2. Danh sách ngày nghỉ lễ (holidays) và cách xác định dải ngày cho `Week1`, `Week2`... cũng như giá trị `H4`, `H5`, `L4` (lấy từ file cấu hình, tự động theo tháng/năm hay nhập tay trên UI)?
3. Khi 2 dòng timelog trên các file khác nhau giống hệt nhau (`Date`, `User`, `Issue`, `Comment`, `Hours`) thì cộng dồn hết hay có khử trùng?
4. Khi thêm dòng nhân viên vào `集計_Dashboard`, biểu đồ ở vùng `A12` cũ có cần cập nhật lại dải ô (series range) hoặc vị trí neo không?
5. Khi chèn thêm dòng vào `TimeSheet_<ten_viet_tat>`, công thức tổng cộng và các tham chiếu ô như `TimeSheet_AnhQTV!$D$50` ở sheet `実績稼働時間` sẽ được tính động theo dòng tổng thực tế của từng sheet nhân viên như thế nào?

```

---

## 5. Prompt Giai đoạn 4 — `/speckit.plan` (Kiến trúc, Models, Constants & Excel)

Copy prompt dưới đây để chạy lệnh `/speckit.plan`:

```text
/speckit.plan
Lập bản kế hoạch kỹ thuật chi tiết cho ứng dụng Tauri + ReactJS dựa trên constitution.md, spec.md và các câu trả lời clarify:
1. Cấu trúc thư mục dự án: Tổ chức rõ ràng giữa UI (components, pages, hooks), domain models/types, constants/enums, business logic (CSV parser, aggregator, holiday/calendar helper), Excel generator & formula recalculator, và Tauri commands/IPC.
2. Models & Constants bắt buộc:
   - Models cho `TimelogRow`, `IssueCategory` (`MAIN_WORK`, `SUPPORT`, `WAITING`, `OVERTIME`), `DailyUserSummary`, `EmployeeMapping` (tên viết tắt, tên thật, vai trò), `MonthlyReportConfig`, `FileEntry`.
   - Constants tập trung cho tên sheet (`実績稼働時間`, `集計_Dashboard`, `TimeSheet_`), tên 4 loại tiếng Nhật (`主業務`, `サポート作業`, `作業待ち`, `残業`), và toàn bộ tọa độ hàng/cột/ô của từng sheet trong template Excel (không hardcode rải rác).
3. Chiến lược xử lý Excel & tính lại công thức:
   - Mô tả cách đọc template, nhân bản/chèn dòng khi có nhiều tuần hoặc nhiều nhân viên, merge ô an toàn khi tuần ít hơn 5 ngày, tô xám ngày nghỉ lễ (`A`–`M` trừ cột merge tên viết tắt), cập nhật công thức tham chiếu động, và chạy tính toán lại công thức (formula evaluation) trước khi xuất file theo quy tắc đặt tên không ghi đè.
4. Chiến lược kiểm thử: Liệt kê các unit test và integration test trọng yếu cho parser CSV, aggregator, calendar/holiday, và Excel exporter.

```

---

## 6. Prompt Giai đoạn 5 — `/speckit.tasks` & Chạy `/speckit.implement` theo từng đợt

### Bước 5A — Sinh danh sách task (`/speckit.tasks`)

```text
/speckit.tasks
Tạo danh sách task chi tiết (`tasks.md`) đánh số thứ tự (`T001`, `T002`...) chia theo từng phase rõ ràng:
- Phase 1: Setup dự án Tauri + ReactJS, cấu trúc thư mục, models và constants (Excel coordinates, issue types, sheet names).
- Phase 2: Đọc & tổng hợp nhiều file timelog.csv (thêm/xóa file tự tính lại, gom theo User + Date, phân loại theo tên tiếng Nhật, cộng dồn giờ & nối comment).
- Phase 3: Quản lý map nhân sự (tên viết tắt, tên thật, vai trò) trên giao diện và lưu trữ.
- Phase 4: Xuất Excel theo template cho sheet `TimeSheet_<ten_viet_tat>`, `実績稼働時間`, `集計_Dashboard`, tính lại công thức và đặt tên file không ghi đè.
- Phase 5: Giao diện hoàn chỉnh, xử lý lỗi, kiểm thử tổng thể và hướng dẫn chạy thực tế.
Mỗi phase phải có task viết test và task chạy test xác nhận pass.

```

### Bước 5B — Mẫu lệnh `/speckit.implement` chạy theo từng đợt nhỏ (tránh làm ẩu)

```text
/speckit.implement
Chỉ thực hiện các task từ T001 đến T006 (Phase 1) trong `tasks.md`.
Sau khi code xong, chạy test/build tương ứng và kiểm tra xem mọi constant/model đã đúng chuẩn chưa.
Dừng lại sau khi hoàn tất T006 và báo cáo tóm tắt những file đã tạo/sửa để tôi review trước khi sang đợt tiếp theo.

```

/speckit.implement thực hiện các task từ T007 đến T018 (Phase 1) trong `tasks.md`.
/speckit.implement thực hiện các task từ T019 đến T026 (Phase 1) trong `tasks.md`.
/speckit.implement thực hiện các task từ T027 đến T029 (Phase 1) trong `tasks.md`.


/speckit.specify trong spec hiện tại "001-timelog-excel-report" về phần fontend tôi muốn sử dụng react router cho điều hướng

```text
Tôi đã hoàn thành Phase 1 và muốn bổ sung React Router vào frontend React (Tauri + ReactJS) để điều hướng giữa màn hình Tổng hợp Timelog & Xuất Excel và màn hình Quản lý Map Nhân Sự.

Hãy thực hiện đúng các bước sau:
1. Đọc `.specify/memory/constitution.md`, `plan.md` và `tasks.md` hiện tại.
2. Cập nhật `constitution.md` (nếu có liệt kê tech stack) và `plan.md` để bổ sung React Router (lưu ý dùng router phù hợp với Tauri webview và giữ state danh sách file CSV đã nạp khi chuyển trang).
3. Cập nhật `tasks.md`: giữ nguyên các task Phase 1 đã đánh dấu `[x]`, chỉ thêm/điều chỉnh các task liên quan đến cài đặt React Router, tạo layout và định tuyến trang vào đúng Phase UI phù hợp.
```

```text
Tôi  muốn bổ sung Tailwind CSS (và shadcn/ui) làm hệ thống styling cho giao diện React của dự án (Tauri + ReactJS).Hãy:
1. Đọc `.specify/memory/constitution.md`, `plan.md` và `tasks.md` hiện tại.
2. Cập nhật `constitution.md` và `plan.md` để ghi nhận Tailwind CSS (kèm cấu hình path alias `@/*` nếu dùng shadcn/ui và quy tắc tách `src/components/ui/`). Không đụng vào phần kiến trúc React Router đã chốt.
3. Báo ngắn gọn những dòng/mục nào đã cập nhật (chưa sửa code).

Cập nhật `tasks.md`: giữ nguyên các task Phase 1 đã đánh dấu `[x]`, chỉ thêm/điều chỉnh các task liên quan đến cài đặt tailwind và shadcn, ưu tiên dùng các thành phần shadcn có sẵn trước khi tự viết
```

/speckit.implement thực hiện các task từ T030 đến T036 (Phase 2).

/speckit.implement thực hiện các task từ T037 đến T046 (Phase 2).

/speckit.implement thực hiện các task từ T098 đến T101 (Phase 2).
/speckit.implement thực hiện các task từ T102 đến T106 (Phase 2).
/speckit.implement thực hiện task T047 (Phase 2).

/speckit.implement thực hiện các task từ T048 đến T052 (Phase 3).
/speckit.implement thực hiện các task từ T053 đến T060 (Phase 3).
/speckit.implement thực hiện các task từ T061 đến T067 (Phase 4).
/speckit.implement thực hiện các task từ T068 đến T086 (Phase 4).

/speckit.implement thực hiện các task từ T087 đến T097 (Phase 5).