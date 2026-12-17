Mình đã đọc cấu trúc SpecKit của project (không sửa gì). Tóm tắt hiện trạng:

- Project đang có 1 spec duy nhất: `specs/001-timelog-excel-report` (spec/plan/tasks đã chạy xong, 106 task `[x]`), `.specify/feature.json` đang trỏ vào nó.
- Constitution đang là v1.2.0 và **có quy định cứng** về các trang Timelog / Nhân sự / Xuất báo cáo → nếu chỉ tạo spec mới mà không sửa constitution, plan/implement sẽ mâu thuẫn với hiến pháp.
- `specs/` đang đánh số tuần tự, nên lần `/speckit.specify` tới sẽ tự sinh `specs/002-...`.
- Repo đang có **rất nhiều thay đổi chưa commit** (cả đã stage lẫn untracked). Trước khi chạy spec mới nên commit/chốt baseline để tránh lẫn thay đổi cũ với thay đổi mới.

## 1. Nên làm gì: tạo spec mới, không viết lại spec cũ

**Khuyến nghị: tạo `002` mới, giữ nguyên `001`.**

Lý do:

- SpecKit quản lý theo **feature/change**, không phải theo "một spec sống mãi". `001` là biên bản của phiên bản đầu tiên; sửa thẳng vào nó sẽ mất lịch sử vì sao code cũ ra đời, và rất khó review vì file đã dài.
- Spec mới ghi rõ mục **"Supersedes / Amends 001"**: liệt kê chính xác FR nào của 001 bị thay thế/bổ sung (ví dụ: bỏ trang Nhân sự riêng, bỏ trang Export riêng, đổi FR-016/017/019/021 về công thức/H5/tên file). Như vậy không có chuyện 2 spec mâu thuẫn ngầm.
- Sau này cần sửa chức năng: **luôn tạo spec mới `003`, `004`...** và ghi rõ nó kế thừa/thay thế phần nào của `001`/`002`. `001` coi như đóng băng (cùng lắm chỉ thêm 1 dòng pointer "một phần được thay thế bởi 002").
- **Constitution** mới là thứ cần cập nhật khi thay đổi quy tắc xuyên suốt (cấu trúc màn hình, tiêu chuẩn UI/UX, quy tắc import/export CSV, quy tắc công thức Excel). Cập nhật constitution lên v1.3.0 (MINOR) trước khi specify.

Về việc gộp hay tách: các yêu cầu của bạn khá liền mạch (UI Timelog tích hợp export + Settings + sửa output Excel), nên **1 spec `002` với 3–4 user story** là ổn. Nếu muốn giảm rủi ro, có thể tách `002` = sửa Excel (nhỏ, backend, làm trước), `003` = redesign UI + Settings. Mình nghiêng về **1 spec `002`** vì bạn đang muốn một đợt nâng cấp tổng thể và chúng cùng chạm vào luồng export.

## 2. Quy trình lệnh đề xuất

```text
0. Commit/chốt baseline hiện tại (và chạy test/build xác nhận xanh)
1. /speckit.constitution      → cập nhật hiến pháp lên v1.3.0
2. /speckit.specify           → tạo specs/002-...
3. /speckit.clarify           → chốt các điểm mơ hồ (H5, tên file, xóa nhân sự, CSV...)
4. /speckit.plan              → thiết kế kỹ thuật, đọc cả 001 + code hiện tại
5. /speckit.tasks             → chia task theo phase
6. /speckit.analyze           → rà soát mâu thuẫn spec/plan/tasks (và với 001)
7. /speckit.implement         → chạy từng đợt task nhỏ
```

Lưu ý: `/speckit.specify` sẽ tự cập nhật `.specify/feature.json` sang `specs/002-...`, còn toàn bộ `specs/001-...` vẫn còn nguyên để tra cứu.

## 3. Prompt cụ thể để copy

### Bước 1 — `/speckit.constitution`
 
```text
/speckit.constitution
Cập nhật hiến pháp dự án lên phiên bản MINOR mới cho đợt nâng cấp sắp tới, giữ nguyên các nguyên tắc hiện có (Tauri + ReactJS/TypeScript, Tailwind CSS + shadcn/ui, React Router hash, không hardcode hằng số, an toàn không ghi đè file Excel, test bắt buộc):

1. Cấu trúc điều hướng mới: chỉ còn 2 màn hình chính:
   - `/timelog`: tích hợp chọn/kéo thả CSV, chọn khoảng ngày, export báo cáo, danh sách file, tab nhân sự dạng carousel và bảng dữ liệu luôn hiển thị.
   - `/settings`: sidebar menu bên trái + nội dung bên phải, gồm các tab Mapping nhân sự và Ngày nghỉ lễ.
   Bỏ trang Nhân sự và trang Xuất báo cáo riêng; cập nhật các chỗ đang liệt kê 3 trang Timelog/Nhân sự/Xuất báo cáo.
2. Bổ sung nguyên tắc UI/UX: giao diện hiện đại, nhất quán, accessible; thao tác xóa phải có nút rõ ràng và bước xác nhận, không dùng cử chỉ vuốt/kéo dễ gây xóa nhầm (đặc biệt trên carousel nhân sự).
3. Bổ sung quy tắc cấu hình: mapping nhân sự và ngày nghỉ lễ hỗ trợ export/import CSV; import thay thế toàn bộ danh sách, phải validate và atomic (lỗi thì giữ nguyên dữ liệu cũ).
4. Bổ sung quy tắc Excel: công thức tổng hợp dùng dải từ dòng dữ liệu đầu tiên đến dòng ngay trên dòng hiện tại; tên file xuất theo khoảng ngày của kỳ; ô H5 sheet 実績稼働時間 phản ánh số ngày làm việc thực tế của kỳ.
5. Cập nhật Sync Impact Report, version và ngày sửa đổi. Chưa sửa code.
```

### Bước 2 — `/speckit.specify`

```text
/speckit.specify
Tạo spec thay đổi mới cho đợt nâng cấp giao diện, Settings và xuất Excel của ứng dụng worklog. Spec nền hiện tại là specs/001-timelog-excel-report; đây là spec thay đổi, KHÔNG viết lại 001.

## Quan hệ với 001 (bắt buộc ghi rõ trong spec)
- Mục "Supersedes / Amends 001" liệt kê:
  - Bỏ trang Nhân sự riêng và trang Xuất báo cáo riêng.
  - Thay thế FR-011 (trang nhân sự), FR-014 (chọn tháng trên trang xuất riêng), FR-016/FR-017/FR-019/FR-021 (công thức, H5, tên file xuất) bằng hành vi mới bên dưới.
  - Các yêu cầu còn lại của 001 vẫn giữ hiệu lực: đọc/tổng hợp CSV, map nhân sự, không ghi đè file cũ, recalc công thức, test bắt buộc.

## User Story 1 — Trang Timelog tích hợp xuất báo cáo
- Toolbar gọn gồm: chọn/kéo thả CSV, chọn khoảng ngày (từ ngày đến ngày) và nút Export; không còn trang Export riêng.
- Danh sách file đã nạp hiển thị ngay trên giao diện; mỗi file có nút xóa; xóa file thì dữ liệu được tổng hợp và load lại ngay.
- Bảng dữ liệu phía dưới luôn hiển thị dạng table.
- Phía trên bảng là dải tab nhân sự dạng carousel kéo ngang mượt mà; nhiều nhân sự thì cuộn/ẩn gọn, không vỡ layout.
- Chọn tab nhân sự nào thì bảng bên dưới hiển thị đúng dữ liệu của người đó.
- Có thể xóa nhân sự ngay tại dải tab, nhưng phải chống xóa nhầm khi kéo carousel (không dùng swipe-to-delete; chỉ xóa bằng nút rõ ràng + xác nhận).
- Export dùng khoảng ngày đã chọn và giữ quy tắc không ghi đè file cũ.

## User Story 2 — Trang Settings riêng
- Một trang Settings với sidebar menu bên trái, nội dung bên phải; hiện có 2 tab: "Mapping nhân sự" và "Ngày nghỉ lễ". Điều hướng cũ tới trang Nhân sự/Báo cáo được chuyển hướng hợp lý.
- Mapping nhân sự: danh sách các dòng gồm tên viết tắt, tên thật, role; thêm/sửa/xóa nhanh ngay trên trang (inline, không popup, không page mới); có nút Save để lưu; hỗ trợ Export CSV và Import CSV (import thay thế toàn bộ danh sách).
- Ngày nghỉ lễ: danh sách ngày nghỉ (ngày + tên/mô tả), thêm/sửa/xóa nhanh trên cùng trang; có Save; hỗ trợ Export CSV và Import CSV (import thay thế toàn bộ danh sách).
- Import CSV phải validate rõ ràng; file lỗi thì báo lỗi và không phá dữ liệu hiện có; thao tác nhanh, nhìn tổng quan.
- CSV thống nhất UTF-8 có BOM, có header.

## User Story 3 — Cải thiện giao diện tổng thể
- Làm mới UI đẹp, hiện đại, nhất quán trên nền Tailwind + shadcn/ui hiện có; phân cấp rõ ràng, dễ dùng, phù hợp cửa sổ desktop; giữ accessibility và thao tác bàn phím.
- Trạng thái rỗng, loading, lỗi, cảnh báo hiển thị rõ ràng.

## User Story 4 — Sửa xuất Excel
- Công thức tổng hợp trong template/workbook xuất dùng dạng tổng từ dòng dữ liệu đầu tiên đến dòng ngay trên dòng hiện tại (ví dụ dòng tổng N dùng =SUM(D6:D{N-1})), tự cập nhật khi thêm/bớt dòng, không còn range cố định kiểu =SUM(D6:D28).
- Tên file xuất đổi từ ngày hiện tại sang khoảng ngày của kỳ: 実績稼働時間管理表_製造第二課-<từ ngày>-<đến ngày>.xlsx; vẫn thêm hậu tố (1), (2)... nếu trùng.
- Ô H5 sheet 実績稼働時間 phải được tính lại đúng tổng số ngày làm việc thật của kỳ (loại cuối tuần và ngày lễ theo cấu hình), không dùng số ngày cố định của tháng.
- Giữ nguyên: template gốc không bị ghi đè khi xuất, recalc công thức, không ghi đè file cũ.

## Acceptance criteria & edge cases
- Nêu rõ acceptance scenario cho từng user story, gồm: xóa file reload đúng; kéo carousel không xóa nhầm; xóa nhân sự có xác nhận; import CSV lỗi không mất dữ liệu cũ; export theo khoảng ngày; tên file trùng có (1); H5 đúng khi kỳ có cuối tuần/ngày lễ; công thức tổng đúng khi chèn thêm dòng.
- Các điểm chưa chốt đánh dấu để /speckit.clarify làm rõ (ví dụ: hành vi xóa nhân sự khỏi dải tab, định dạng chính xác tên file, cột CSV, có sửa file template gốc hay chỉ workbook xuất, H5 có cho ghi đè không).
```

### Bước 3 — `/speckit.clarify`

```text
/speckit.clarify
Rà soát spec 002 và hỏi ngắn gọn các điểm sau (ưu tiên câu hỏi có đáp án rõ ràng):
1. H5 sheet 実績稼働時間: xác nhận H5 = số ngày làm việc thực tế của kỳ (Thứ 2–Thứ 6 trừ ngày lễ) đúng không? Công thức D9 = $H$5*$C$5 - <giờ nghỉ> giữ nguyên? Nếu người dùng ghi đè số ngày chuẩn thì H5 lấy giá trị nào?
2. Tên file xuất: định dạng chính xác là ...-YYYYMMDD-YYYYMMDD.xlsx hay dạng khác? Dùng đúng ngày bắt đầu/kết thúc của kỳ đã chọn (kể cả khi ghi đè)? Hậu tố (1) vẫn đặt trước .xlsx?
3. Nút xóa nhân sự trên dải tab Timelog: xóa khỏi mapping nhân sự, xóa toàn bộ dữ liệu timelog của người đó trong phiên, hay chỉ ẩn? Có cần xác nhận/undo không? Nếu CSV vẫn còn người đó thì lần nạp lại có xuất hiện lại không?
4. Cột CSV chuẩn cho mapping (ví dụ short_name, full_name, role) và ngày nghỉ lễ (ví dụ date, name) là gì? Định dạng ngày (YYYY-MM-DD)? Có cho phép trùng short_name hoặc dòng trống không?
5. Import CSV thay thế toàn bộ: có cần xem trước/confirm trước khi thay thế không? Nếu lỗi ở giữa file thì giữ nguyên dữ liệu cũ (atomic) đúng không?
6. Chọn khoảng ngày export: mặc định là gì? Có còn giữ các ô ghi đè khoảng ngày/số ngày chuẩn/ngày lễ trên UI Timelog không, hay chỉ dùng cấu hình trong Settings?
7. Công thức "sum từ dòng đầu đến dòng trên dòng hiện tại": áp dụng cho những sheet/cột nào (TimeSheet, 実績稼働時間, 集計_Dashboard, count cảnh báo)? Có sửa luôn file template gốc 実績稼働時間管理表_製造第二課.xlsx không, hay chỉ sửa logic khi xuất? (Nếu sửa template gốc thì cập nhật test/hash tương ứng.)
8. Route cũ /employees và /export: redirect sang /settings và /timelog hay bỏ hẳn?
9. Carousel nhân sự: có cần ô tìm kiếm/lọc, hiển thị bao nhiêu tab, có hiển thị cảnh báo/số liệu tóm tắt trên tab không?
10. Giao diện: dùng tiếng Việt hay tiếng Nhật cho nhãn? Có cần dark mode không?
```

### Bước 4–7 — plan / tasks / analyze / implement

```text
/speckit.plan
Lập kế hoạch kỹ thuật cho spec 002. Đọc constitution.md, spec 002, toàn bộ tài liệu và code hiện có của 001 (đặc biệt src/routes, src/pages, src/context, src-tauri/src/excel, services, commands) để tái sử dụng tối đa.
Yêu cầu plan nêu rõ:
- Frontend: route /timelog và /settings (sidebar + nội dung), component mới cho toolbar tích hợp, danh sách file, carousel tab nhân sự, bảng dữ liệu, form inline mapping/ngày nghỉ, import/export CSV UI; giữ session state khi chuyển trang; dùng shadcn/ui + Tailwind, không hardcode hằng số.
- Backend Tauri: command import/export CSV mapping và ngày nghỉ (validate + atomic replace), CRUD ngày nghỉ, sửa output naming theo khoảng ngày, H5 theo ngày làm việc thật, công thức tổng dạng đến dòng trên dòng hiện tại; chiến lược với template gốc và fixture/test.
- Tương thích dữ liệu cũ: file JSON mapping/holidays hiện tại vẫn đọc được; migration nếu cần.
- Test: unit + integration frontend/Rust, cập nhật test 001 bị ảnh hưởng (routes, export naming, H5, formulas, employees page), giữ toàn bộ test cũ pass.
- Không sửa tài liệu 001; ghi rõ quan hệ supersedes trong 002.
```

```text
/speckit.tasks
Tạo tasks.md cho spec 002, chia phase rõ ràng, mỗi phase có task viết test và task chạy test. Ưu tiên thứ tự: (1) nền tảng + sửa Excel/naming/H5 + test, (2) Settings + CSV import/export + test, (3) Timelog tích hợp export + carousel + xóa an toàn + test, (4) redesign UI + hoàn thiện/regression test. Đánh dấu task nào ảnh hưởng test cũ của 001.
```

```text
/speckit.analyze
Kiểm tra tính nhất quán giữa constitution, spec 002, plan, tasks và đối chiếu các điểm supersedes với spec 001; báo cáo mâu thuẫn hoặc thiếu sót trước khi implement.
```

```text
/speckit.implement
Thực hiện các task từ Txxx đến Tyyy trong tasks.md của spec 002. Chạy test/build tương ứng, dừng lại báo cáo file đã sửa để tôi review trước khi sang đợt tiếp theo.
```

Bạn có thể lưu các prompt trên vào một file riêng (ví dụ `docs/prompts/002-redesign-settings-excel.md`) hoặc nối tiếp vào `speckit-workflow-prompt.md` để tái sử dụng — nhưng đó là việc bạn làm sau, mình chưa sửa gì.

## 4. Vài lưu ý quan trọng trước khi chạy

- **Commit baseline trước**: hiện repo đang dirty rất nhiều; nếu chạy implement ngay sẽ khó phân biệt thay đổi mới với code cũ.
- **Sửa constitution trước specify**: vì constitution hiện đang bắt buộc có trang Nhân sự và Xuất báo cáo, không sửa sẽ mâu thuẫn với spec 002.
- **Điểm dễ gây hiểu nhầm nhất** nên chốt ở `/speckit.clarify`: H5 là "số ngày làm việc thực tế" hay vẫn là "số ngày chuẩn có ghi đè"; và nút xóa nhân sự ở dải tab thực chất xóa cái gì (mapping hay dữ liệu phiên).
- **File template gốc**: cần xác nhận bạn muốn sửa công thức trong chính file `実績稼働時間管理表_製造第二課.xlsx` hay chỉ sửa logic sinh công thức khi xuất; điều này ảnh hưởng test hash template hiện có.
- **Quy tắc cho tương lai**: mỗi lần đổi chức năng → spec mới `003`, `004`... + ghi "Supersedes/Amends" các FR cũ; chỉ cập nhật constitution khi đổi quy tắc chung. Không sửa nội dung spec cũ đã hoàn tất (tối đa thêm 1 dòng trỏ sang spec mới).


```text
/speckit.implement
Thực hiện các task từ T001 đến T006 trong tasks.md của spec 002. Chạy test/build tương ứng, dừng lại báo cáo file đã sửa để tôi review trước khi sang đợt tiếp theo.
```
  
/speckit.implement Thực hiện các task từ T049 đến T053 trong tasks.md của spec 002.
/speckit.implement Thực hiện các task từ T054 đến T063 trong tasks.md của spec 002.
/speckit.implement Thực hiện các task từ T064 đến T071 trong tasks.md của spec 002.