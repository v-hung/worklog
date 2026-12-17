# Phase 0 Research: Tổng hợp Timelog CSV & Xuất Báo cáo Excel theo Template

**Feature**: `001-timelog-excel-report` | **Date**: 2026-12-17 | **Plan**: [plan.md](./plan.md)

Tài liệu này ghi lại các quyết định kỹ thuật để giải quyết toàn bộ điểm chưa rõ trong Technical Context và các ràng buộc của hiến pháp. Không còn mục `NEEDS CLARIFICATION`.

---

## R1. Nền tảng & cấu trúc dự án: Tauri v2 + ReactJS/TypeScript + Rust backend

**Decision**: Ứng dụng desktop Tauri v2, frontend React + TypeScript (Vite) trong `src/`, backend Rust trong `src-tauri/`. Toàn bộ đọc/ghi tệp, parse CSV, tổng hợp, lịch/ngày lễ, dựng Excel, tính lại công thức và đặt tên tệp nằm ở Rust. Frontend chỉ hiển thị, quản lý state UI, gọi Tauri commands thông qua một adapter duy nhất `src/services/ipc.ts`.

**Rationale**:
- Đáp ứng Hiến pháp I (NON-NEGOTIABLE): xử lý nặng và filesystem ở backend Tauri, frontend không truy cập filesystem trực tiếp.
- Tách hai tầng giúp parser/aggregator/exporter/recalculator được kiểm thử thuần Rust, không phụ thuộc WebView.
- Một repository, hai thư mục nguồn là mô hình chuẩn của Tauri, tránh thêm workspace/package thừa.

**Alternatives considered**:
- *Xử lý CSV/Excel bằng JavaScript ở frontend (SheetJS/exceljs)*: vi phạm Hiến pháp I và làm mất kiểm soát an toàn ghi tệp; bị loại.
- *Tách backend service HTTP riêng*: tăng độ phức tạp, cần đóng gói/cổng mạng, không cần cho ứng dụng desktop offline; bị loại.
- *Monorepo nhiều package npm*: không cần thiết cho một ứng dụng desktop; bị loại.

---

## R2. Hợp đồng IPC có kiểu giữa Rust và TypeScript

**Decision**: Dùng `serde` cho struct/enum Rust và `specta` + `tauri-specta` để sinh binding TypeScript (`src/models/generated/bindings.ts`) cho tập Tauri commands. `src/services/ipc.ts` là nơi duy nhất gọi `invoke()`. Mọi lỗi nghiệp vụ trả về `AppError { code, message, details }` với `AppErrorCode` là enum có kiểu; frontend map mã lỗi sang thông điệp tiếng Việt ở `src/constants/ui.ts`.

**Rationale**:
- Đáp ứng Hiến pháp I về typed contracts; tránh lệch kiểu thủ công giữa Rust và TS khi field model thay đổi.
- Mã lỗi có kiểu cho phép UI hiển thị rõ nguyên nhân (thiếu cột CSV, template không hợp lệ, không có nhân sự trong kỳ, không ghi được thư mục đích...) thay vì chỉ string tự do.

**Alternatives considered**:
- *Định nghĩa tay interface TS trùng Rust*: dễ lệch theo thời gian, cần contract test thủ công; bị loại làm mặc định (chỉ dùng `models/ui.ts` cho view-model thuần UI).
- *Truyền JSON không schema*: không đảm bảo typed contract; bị loại.

---

## R3. Parse CSV & phân loại dữ liệu

**Decision**: Dùng crate `csv` (hỗ trợ quoted field, dấu phẩy và xuống dòng trong ngoặc kép) + `encoding_rs`/xử lý BOM UTF-8 + `chrono` cho ngày. Header so khớp theo tên 5 cột bắt buộc `Date`, `User`, `Issue`, `Comment`, `Hours` (không phụ thuộc thứ tự; cột thừa bị bỏ qua). `encoding` mặc định UTF-8/UTF-8 BOM; lỗi giải mã không làm hỏng các file khác. `Issue` được phân loại bằng cách bỏ tiền tố mã task `#...`, chỉ so khớp chính xác nhãn tiếng Nhật với 4 hằng trong `constants/categories.rs`:
`主業務` → `MAIN_WORK`, `サポート作業` → `SUPPORT`, `作業待ち` → `WAITING`, `残業` → `OVERTIME`.

**Rationale**:
- Spec FR-004/FR-005/FR-008 yêu cầu xử lý BOM, tiếng Nhật, dấu phẩy/xuống dòng trong ô quoted, nhận diện theo tên cột, và phân loại theo tên sau mã task.
- Không khử trùng (FR-007): parser giữ mọi dòng hợp lệ; hai dòng giống hệt nhau ở các file khác nhau đều được đưa vào aggregator.
- Dòng lỗi (thiếu cột, `Hours` không hợp lệ/âm, ngày lỗi, loại công việc ngoài 4 loại, `Issue` không có mã `#xxxx`) sinh `RowWarning` kèm tên file + số dòng, bị loại khỏi tổng hợp nhưng không ảnh hưởng dòng/file hợp lệ khác.

**Alternatives considered**:
- *Đọc CSV bằng JavaScript/PapaParse ở frontend*: vi phạm Hiến pháp I, chậm với file lớn; bị loại.
- *Tự split theo dấu phẩy*: sai với comment có dấu phẩy hoặc xuống dòng trong ngoặc kép (edge cases spec); bị loại.
- *Phân loại theo mã task (#3764/#3785...)*: spec yêu cầu bỏ mã task, phân biệt theo tên tiếng Nhật; bị loại.

---

## R4. Thao tác Excel template, chèn dòng, merge, tô xám, biểu đồ

**Decision**: Thao tác workbook bằng `umya-spreadsheet` (thuần Rust, đọc/ghi XLSX, style, formula, merge) kết hợp lớp vá OOXML bằng `zip` + `quick-xml` (`excel/xml_bridge.rs`, `excel/chart_patcher.rs`) cho các phần cần bảo toàn chính xác: drawing/chart của `集計_Dashboard` (neo ô + series/category references), extension conditional formatting, và việc ghi giá trị cache công thức (`<v>`) / `calcPr`. Thao tác chèn/xóa dòng, clone style, merge đều qua `excel/workbook_utils.rs`.

**Template thực tế đã khảo sát**:
- Sheet `実績稼働時間`: A1:M10 (mẫu) — tiêu đề hàng 1–2, khối nhãn/giá trị hàng 4–5 (`H4` kỳ, `H5` ngày chuẩn, `L4` quy mô, `C5`=8, `M5`=0.75), tiêu đề mục hàng 7, header hàng 8, dòng nhân sự mẫu hàng 9, dòng tổng mẫu hàng 10 (merge `A10:C10`, công thức D–M).
- Sheet `集計_Dashboard`: A1:I10 (mẫu) — tổng đội `A6:I6`, header thành viên hàng 9, dòng thành viên đầu `A10:I10`, 1 BarChart neo tại `A12` (zero-based drawing row 11), series `$C$10:$C$10`, category `$A$10:$A$10`, title `$C$9`.
- Sheet `TimeSheet_`: A1:M11 (mẫu) — ghi chú B1/B2, tiêu đề mục `A4:K4`, header hàng 5 (`J5:L5` merge), khối ngày mẫu hàng 6–10 (1 tuần 5 ngày; `B6:B10` merge; `J6:L6`... merge từng ngày), dòng tổng hàng 11 (merge `A11:C11`, `SUM(D6:D10)`...), cột D=主業務, E=サポート作業, F=残業, G=作業待ち, H=D+E+F, I=D+E+F+G, J:L comment, M ghi chú.

**Chiến lược cụ thể**:
- Luôn thao tác trên bản làm việc trong bộ nhớ/tệp tạm; không mở ghi template gốc.
- Trước khi dựng dữ liệu: chụp style hàng ngày mẫu (hàng 6 TimeSheet / hàng 9 Summary / hàng 10 Dashboard), hàng tổng mẫu (hàng 11 TimeSheet / hàng 10 Summary); unmerge/xóa vùng dữ liệu mẫu; chèn đủ số hàng dữ liệu tại hàng bắt đầu (6 / 9 / 10); copy style cho từng hàng; đặt dòng tổng ngay dưới dữ liệu (TimeSheet `firstDayRow + N_days`, Summary `9 + N_employees`).
- **Merge an toàn**: `safe_unmerge_overlapping` trước, `safe_merge` chỉ merge vùng không giao cắt và có ≥2 ô. Tuần có `k` ngày (1..5): merge `B{start}:B{end}` chỉ khi `end > start`; tuần 1 ngày để B đơn; mỗi ngày merge `J{r}:L{r}`; dòng tổng merge `A{t}:C{t}`.
- **Ngày lễ & tô xám**: xem R6. Tô fill xám solid cho `A` và `C:M` của hàng ngày lễ, **không tô cột B** (B nằm trong merge tuần); giữ nguyên định dạng chữ/viền.
- **Chart patch**: cập nhật `from` anchor thành hàng `lastMemberRow + 2`, cột A; cập nhật series value `$C$10:$C${lastMemberRow}`, category `$A$10:$A${lastMemberRow}`, giữ nguyên style/chart type/title.

**Rationale**:
- Không có thư viện Rust phổ biến nào vừa dựng báo cáo vừa bảo toàn tuyệt đối chart/drawing/extension của một template phức tạp; kết hợp thư viện + vá OOXML có kiểm soát là cách thực tế nhất, vẫn thuần Rust và offline.
- Giữ đúng yêu cầu FR-015..FR-019 và Clarifications: tham chiếu chéo trỏ dòng tổng thực tế, `SUM` dải động, chart dịch chuyển và mở rộng dải.

**Alternatives considered**:
- *`rust_xlsxwriter`*: chỉ ghi mới, không mở template để chèn dòng/giữ định dạng/chart; bị loại.
- *`calamine`*: chỉ đọc, không ghi; bị loại.
- *Excel COM automation / `libreoffice --headless`*: phụ thuộc phần mềm ngoài, không deterministic, chậm, khó test CI, không đảm bảo offline trên mọi máy; bị loại.
- *Tự sinh toàn bộ workbook từ đầu bằng code*: không giữ đúng template/format/chart như yêu cầu; bị loại.
- *Chỉ dùng `umya-spreadsheet` không vá XML*: rủi ro mất chart/drawing hoặc cached value/lost conditional formatting; bị loại làm phương án duy nhất (vẫn dùng cho cấu trúc workbook, luôn chạy patch + test preservation).

---

## R5. Tính lại công thức (formula evaluation) trước khi lưu

**Decision**: Thực hiện **recalculation in-process thuần Rust** trong `excel/recalculator.rs` + `formula_ast.rs`:
1. Tập hợp mọi ô công thức sau khi writer hoàn tất.
2. Parse công thức (tham chiếu ô/range tuyệt đối–tương đối, tên sheet tiếng Nhật hoặc có dấu nháy, toán tử số học/so sánh, nối chuỗi `&`, hàm `SUM`, `IF`, `OR`, `COUNTIF` wildcard `*...*`, có thể `COUNT`) — dùng crate `formulas` cho parser/evaluator nền nếu đáp ứng, bổ sung resolver workbook + handler COUNTIF wildcard/so sánh chuỗi theo ngữ nghĩa template; whitelist hàm được kiểm soát rõ ràng.
3. Dựng đồ thị phụ thuộc theo ô và theo sheet; sắp xếp topo; phát hiện chu trình.
4. Đánh giá và ghi giá trị cache (`<v>` đúng kiểu số/chuỗi/bool) vào XML ô công thức, giữ nguyên `<f>`; đặt `calcPr@fullCalcOnLoad="1"`.
5. Nếu gặp hàm/cú pháp ngoài whitelist hoặc tham chiếu lỗi → fail export (`FORMULA_UNSUPPORTED`/`RECALCULATION_FAILED`), không tạo tệp kết quả.

**Phạm vi hàm thực tế của template**: `SUM`, `IF`, `OR`, `COUNTIF` (wildcard `*要警戒*`/`*要注意*`), phép `+ - * /`, so sánh `<`, `>`, `=`, nối chuỗi `&`, tham chiếu chéo sheet (`TimeSheet_<short>!$D$<total>`), tham chiếu tuyệt đối `$H$5`, `$C$5`, `$M$5`, range `D6:D49`, hằng số/chuỗi tiếng Nhật. Whitelist này bao phủ 100% công thức trong template và công thức do exporter sinh ra.

**Rationale**:
- Yêu cầu FR-020/SC-005/SC-007: file lưu ra phải có giá trị công thức đã tính đúng, không lỗi tham chiếu, không cần sửa tay.
- In-process thuần Rust đảm bảo offline, deterministic, chạy được trong CI, không phụ thuộc Excel/LibreOffice cài trên máy người dùng.
- Whitelist + fail-fast phù hợp Hiến pháp III (không tạo tệp hỏng) và dễ unit test từng hàm/đồ thị phụ thuộc.

**Alternatives considered**:
- *LibreOffice headless recalc*: cần cài LibreOffice, khởi động chậm, output XML có thể làm đổi định dạng/chart, không phù hợp ứng dụng desktop offline tự chứa; bị loại.
- *Excel COM (`Application.Calculate`)*: chỉ Windows có Excel, không deterministic, chậm, không test CI; bị loại.
- *Chỉ đặt `fullCalcOnLoad` và không tính trước*: vi phạm FR-020 (file phải có giá trị đã tính lại trước khi lưu; đọc `data_only` sẽ trống/sai); bị loại.
- *Dùng crate `formulas` nguyên bản không kiểm soát*: có thể thiếu/khác ngữ nghĩa COUNTIF wildcard/so sánh chuỗi/tên sheet Nhật; bị loại nếu không bọc resolver + test whitelist (vẫn có thể dùng làm parser nền).

---

## R6. Lịch báo cáo, tuần, ngày lễ & giờ nghỉ thiếu

**Decision**:
- Kỳ mặc định = tháng dương lịch đã chọn (`period_start` = ngày 1, `period_end` = ngày cuối tháng); UI cho ghi đè `period_start`, `period_end`, `standard_days` (H5), danh sách ngày lễ. `standard_daily_hours` mặc định 8 (khớp `C5` template), nguồn từ hằng + giá trị template đã validate.
- Danh sách ngày lễ đọc từ `holiday_config.json` trong app config dir; UI cho sửa/ghi đè danh sách trước khi xuất. Nếu chưa cấu hình → rỗng, chỉ loại trừ Thứ 7/CN.
- Tuần = Thứ 2–Chủ nhật, cắt theo `[period_start, period_end]`; chỉ lấy các ngày **Thứ 2–Thứ 6** trong kỳ làm hàng lưới (tối đa 5 ngày/tuần, khớp khối 5 dòng template). Bỏ Thứ 7/CN. Các tuần có ít nhất một ngày Thứ 2–Thứ 6 được đánh số `Week1`, `Week2`... liên tục.
- **Ngày lễ rơi vào Thứ 2–Thứ 6**: vẫn có hàng trong lưới (để tô xám `A:M` trừ cột `B` theo FR-016), đánh dấu `is_holiday = true`; ô giờ/comment để trống, không tính vào ngày làm việc, không tính giờ nghỉ thiếu, không cộng vào tổng. Đây là cách giải quyết khác biệt câu chữ giữa "bỏ ngày lễ khỏi ngày làm việc" và yêu cầu tô xám hàng ngày lễ.
- Nhãn tuần `Week{n} ({thứ JP} {MM/DD})` dùng hằng thứ Nhật `月火水木金土日`, pad 2 chữ số tháng/ngày. `H4 = YYYY/MM/DD->YYYY/MM/DD`, `H5 = standard_days`, `L4 = {N}名`.
- **Giờ nghỉ thiếu**: với từng nhân sự, xét từng ngày trong kỳ thỏa: là Thứ 2–Thứ 6, không phải ngày lễ, và có ít nhất một dòng timelog hợp lệ. `leave = Σ max(0, 8 - Σ hours 4 loại trong ngày)`. Ngày không có dữ liệu, cuối tuần, ngày lễ bị bỏ qua hoàn toàn (không trừ 8 giờ). Công thức Summary D = `=$H$5*$C$5-{leave}`.

**Rationale**: Khớp Clarifications + FR-014/FR-016/FR-017 + Assumptions; đồng thời giải quyết yêu cầu tô xám ngày lễ và giữ tối đa 5 ngày/tuần cho template.

**Alternatives considered**:
- *Loại hẳn hàng ngày lễ khỏi lưới*: mâu thuẫn yêu cầu tô xám hàng ngày lễ (FR-016/acceptance scenario 3) và không có ô để tô; bị loại.
- *Tính giờ nghỉ 8h cho mọi ngày làm việc kể cả không có timelog*: trái clarification "bỏ qua ngày không có dữ liệu timelog"; bị loại.
- *Tuần bắt đầu Chủ nhật*: trái clarification tuần Thứ 2–Chủ nhật; bị loại.

---

## R7. Quy tắc đặt tên & ghi tệp an toàn

**Decision**: Tên cơ sở `実績稼働時間管理表_製造第二課-{YYYYMMDD}.xlsx` (base stem/extension/format trong `constants/export.rs`; ngày xuất lấy từ `export_date` của config, mặc định ngày local hiện tại). Thuật toán:
- Tách extension tại dấu chấm cuối cùng (`Path::file_stem`/`Path::extension`), giữ nguyên các dấu chấm trong stem.
- Ứng viên: `stem.ext`, `stem(1).ext`, `stem(2).ext`, ...
- Ghi workbook vào tệp tạm cùng thư mục đích; giữ chỗ tên ứng viên nguyên tử bằng `OpenOptions::create_new(true)` hoặc `fs::hard_link(temp, candidate)` rồi xóa tệp tạm; lặp số tiếp theo khi đã tồn tại; chỉ xóa tệp tạm do mình tạo khi lỗi; không bao giờ mở tệp đích ở chế độ ghi đè/truncate.
- Kiểm tra thư mục đích tồn tại/ghi được trước khi dựng file; lỗi → `OUTPUT_DIR_NOT_WRITABLE`, không để lại tệp hỏng.

**Rationale**: Đáp ứng Hiến pháp III và FR-021/FR-022/SC-006, an toàn cả khi nhiều tiến trình/luồng xuất đồng thời và tên có nhiều dấu chấm (edge case spec).

**Alternatives considered**:
- *`exists()` rồi `save`*: TOCTOU race, có thể ghi đè khi đồng thời; bị loại.
- *`rename` đè tệp*: trên Windows/POSIX có thể ghi đè; bị loại.
- *Tách tên theo `split('.')` đầu tiên*: sai với tên nhiều dấu chấm; bị loại.

---

## R8. Lưu trữ bền vững map nhân sự & ngày lễ

**Decision**: File JSON trong `app.path().app_config_dir()` (Rust backend quản lý): `employee_mappings.json` chứa mảng `EmployeeMapping`, `holiday_config.json` chứa `HolidayConfig { holidays: Vec<NaiveDate> }`. Ghi nguyên tử: serialize JSON → ghi tệp tạm cùng thư mục → `rename` thay thế (đây là ghi cấu hình nội bộ của app, không phải tệp xuất Excel nên được phép thay thế tệp cấu hình cũ của chính app). Lần đầu chưa có file → trả danh sách rỗng; file hỏng → lỗi `CONFIG_IO_ERROR` rõ ràng kèm đường dẫn, không tự ghi đè mất dữ liệu.

**Validation map**: `short_name`/`full_name` trim không rỗng; `short_name` không trùng (so sánh không phân biệt hoa thường); `short_name` hợp lệ làm phần tên sheet: không chứa `\ / ? * [ ] :`, độ dài `TimeSheet_` + `short_name` ≤ 31 (tức `short_name` ≤ 21 ký tự), không bắt đầu/kết thúc bằng dấu nháy đơn; `role` trim (được phép rỗng). UI hiển thị lỗi cụ thể theo trường và không gửi lưu dữ liệu không hợp lệ.

**Nhân sự chưa map**: vẫn xuất báo cáo với `short_name` tạm = chuẩn hóa `User` (thay ký tự không hợp lệ bằng `_`, cắt độ dài ≤ 21, thêm hậu tố phân biệt nếu trùng), `role` rỗng, kèm cảnh báo trong `ExportResult` để người dùng cập nhật map (FR-013/Assumptions).

**Rationale**: Phù hợp offline desktop, không cần DB; đáp ứng FR-010..FR-012, SC-004.

**Alternatives considered**:
- *SQLite*: thêm dependency/migration cho dữ liệu nhỏ dạng danh sách; bị loại.
- *localStorage frontend*: frontend không được tự quản filesystem/không bền vững theo app config; bị loại.

---

## R9. Chiến lược kiểm thử & fixture

**Decision**: Rust `cargo test` cho unit (trong module) + integration (`src-tauri/tests/`); Vitest + React Testing Library cho frontend. Fixture:
- Bản sao cố định template chuẩn `tests/fixtures/template_standard.xlsx` (không phụ thuộc đường dẫn tệp gốc có tên tiếng Nhật; test template validator vẫn thấy sheet tiếng Nhật bên trong).
- CSV fixture: BOM + tiếng Nhật, comment có dấu phẩy/xuống dòng quoted, nhiều user/ngày, dòng lỗi, dòng trùng lặp giữa file.
- Test exporter mở lại file kết quả để assert ô/merge/formula/chart/cached value/style xám; so hash template trước/sau; test naming với `(1)`, nhiều dấu chấm, đa luồng.
- Test recalculator với giá trị kỳ vọng tính tay độc lập (giờ làm thực, giờ chuẩn, MD, tỷ lệ, tổng cảnh báo); test lỗi template/sheet/thư mục/nhân sự rỗng.

**Rationale**: Đáp ứng Hiến pháp IV; đảm bảo các yêu cầu định lượng SC-002..SC-007; chạy được offline không cần Excel.

**Alternatives considered**:
- *Chỉ snapshot ảnh/so sánh file nhị phân*: dễ vỡ khi metadata thay đổi, khó chẩn đoán; dùng assertion cấu trúc ô/công thức/chart thay thế.
- *Chỉ test thủ công mở Excel*: không tự động, không chặn hồi quy theo phase; bị loại (chỉ bổ sung như kiểm tra thủ công trong quickstart).

---

## R10. Xử lý lỗi, cảnh báo & performance

**Decision**: Mọi command trả `Result<T, AppError>` với mã lỗi enum; lỗi cấp file/dòng CSV trả trong danh sách `RowWarning` thay vì fail toàn bộ phiên. Phiên nạp giữ `ParsedFile` trong `AppState`; command thêm/xóa file tổng hợp lại toàn bộ bằng Rust (`O(total rows)` cho tập dữ liệu tháng, dễ đáp ứng < 2s SC-001). Frontend hiển thị danh sách cảnh báo theo file/dòng và cho phép xóa file lỗi.

**Rationale**: FR-002/FR-003/FR-008/FR-022 yêu cầu cập nhật tức thời, cảnh báo rõ, không làm hỏng dữ liệu hợp lệ; Rust xử lý nhanh dữ liệu cỡ tháng.

**Alternatives considered**:
- *Fail toàn bộ khi một dòng CSV lỗi*: trái FR-008; bị loại.
- *Lưu state aggregation ở frontend và tự tính lại*: trái Hiến pháp I (logic tổng hợp phải ở backend); bị loại.

---

## Tổng hợp quyết định

| Mã | Chủ đề | Quyết định chính |
|---|---|---|
| R1 | Nền tảng | Tauri v2 + React/TS + Rust backend cho toàn bộ nghiệp vụ/IO |
| R2 | IPC | serde + specta/tauri-specta, binding TS sinh tự động, `AppErrorCode` có kiểu |
| R3 | CSV | `csv` + UTF-8/BOM + `chrono`; phân loại theo 4 nhãn tiếng Nhật; cảnh báo dòng lỗi; không khử trùng |
| R4 | Excel | `umya-spreadsheet` + vá OOXML (`zip`/`quick-xml`) cho chart/drawing/cached value; chèn dòng động, merge an toàn, tô xám A:M trừ B |
| R5 | Recalc | In-process Rust dependency graph + whitelist hàm template, ghi cached `<v>` + `fullCalcOnLoad`, fail-fast nếu không hỗ trợ |
| R6 | Lịch | Tuần T2–CN cắt kỳ; lưới T2–T6; lễ giữ hàng xám nhưng không tính công/giờ nghỉ; leave = Σmax(0,8−tổng ngày có timelog) |
| R7 | Xuất file | Hậu tố `(1)`, `(2)`... trước extension; giữ chỗ nguyên tử; không ghi đè kể cả đồng thời/nhiều dấu chấm |
| R8 | Lưu trữ | JSON app config dir cho map nhân sự & ngày lễ; validation chặt; fallback nhân sự chưa map + cảnh báo |
| R9 | Test | Rust unit/integration + Vitest; fixture template/CSV; assertion ô/merge/công thức/chart/cached values/naming đa luồng |
| R10 | Lỗi/Perf | `AppError` có mã; `RowWarning` không phá dữ liệu hợp lệ; tổng hợp lại toàn bộ trong Rust đáp ứng < 2s |
