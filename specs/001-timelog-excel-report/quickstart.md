# Quickstart & Hướng dẫn xác minh

**Feature**: `001-timelog-excel-report` | **Plan**: [plan.md](./plan.md) | **Spec**: [spec.md](./spec.md)

Tài liệu này mô tả cách chạy bộ kiểm thử và các kịch bản xác minh đầu-cuối sau khi triển khai. Không chứa mã nguồn triển khai; chi tiết hợp đồng xem [data-model.md](./data-model.md) và thư mục [contracts/](./contracts/).

---

## 1. Điều kiện tiên quyết

- Windows 10/11 có WebView2 runtime.
- Node.js LTS + npm (cho frontend React/TypeScript/Vite).
- Rust stable (toolchain MSVC) + Tauri CLI v2 (`npm run tauri` hoặc `cargo tauri`).
- Không cần cài Microsoft Excel hay LibreOffice để chạy ứng dụng hoặc chạy test (formula recalculation chạy trong Rust).

Các tệp mẫu hiện có trong repo để thử thủ công:
- CSV: `timelog.csv`
- Template chuẩn: `実績稼働時間管理表_製造第二課.xlsx`
- (Tham khảo) dữ liệu mẫu đã điền: `実績稼働時間管理表_製造第二課_data_that.xlsx`

Fixture tự động cho test nằm trong `src-tauri/tests/fixtures/` (bản sao template + các CSV mẫu), không phụ thuộc tệp gốc.

---

## 2. Cài đặt & chạy test

```powershell
# 1. Cài dependencies frontend (sau khi phase scaffold tạo package.json)
npm install

# 2. Chạy unit + integration test frontend (Vitest)
npm test

# 3. Chạy unit + integration test Rust backend (CSV, aggregator, calendar, Excel, recalc, naming)
cargo test --manifest-path src-tauri/Cargo.toml

# 4. Chạy riêng nhóm test integration Excel/naming/recalc
cargo test --manifest-path src-tauri/Cargo.toml --test export_integration
cargo test --manifest-path src-tauri/Cargo.toml --test export_naming_integration
cargo test --manifest-path src-tauri/Cargo.toml --test recalculator_integration

# 5. Kiểm tra kiểu binding IPC sinh từ Rust
npx tsc --noEmit
```

**Cổng chất lượng**: cả `npm test` và `cargo test` phải pass 100%, không có test bị bỏ qua không có lý do ghi nhận (Hiến pháp IV).

---

## 3. Chạy ứng dụng ở chế độ phát triển

```powershell
npm run tauri dev
```

Cửa sổ desktop mở với 3 trang/khu vực chính:
1. **Timelog**: vùng chọn/kéo-thả nhiều `timelog.csv`, danh sách tệp đã nạp, cảnh báo, bảng tổng hợp theo nhân sự/ngày (4 loại giờ, tổng giờ, comment).
2. **Nhân sự**: bảng map `short_name` / `full_name` / `role`, thêm/sửa/xóa/lưu.
3. **Xuất báo cáo**: chọn năm/tháng, xem trước tuần/ngày lễ, ghi đè khoảng ngày/số ngày chuẩn/danh sách ngày lễ, chọn thư mục đích, nút xuất Excel và hiển thị kết quả.

---

## 4. Kịch bản xác minh đầu-cuối (thủ công)

### Kịch bản A — Nạp/xóa CSV & tổng hợp (US1)

1. Mở ứng dụng, vào trang **Timelog**; ban đầu danh sách tệp và bảng tổng hợp rỗng.
2. Chọn hoặc kéo-thả `timelog.csv` (có thể nhân bản thành 2–3 tệp khác tên để thử nhiều tệp).
3. **Kỳ vọng**: các tệp xuất hiện trong danh sách; bảng tổng hợp hiển thị theo từng nhân sự/ngày; số giờ của `Task #3764: 主業務`, `Task #3784: サポート作業`, `Task #3785: 作業待ち`, `Task #3786: 残業` được gán đúng 4 loại và cộng dồn; comment hiển thị theo dòng, đúng thứ tự nạp.
4. Nạp thêm một tệp có cùng dữ liệu: **Kỳ vọng** giờ tiếp tục được cộng dồn (không khử trùng), comment mới nối sau.
5. Xóa một tệp khỏi danh sách: **Kỳ vọng** bảng tổng hợp tính lại ngay theo các tệp còn lại. Xóa hết: danh sách và bảng về rỗng.
6. Nạp tệp CSV thiếu cột bắt buộc hoặc có dòng `Hours` lỗi/loại công việc lạ: **Kỳ vọng** cảnh báo rõ tên tệp/dòng/cột; dữ liệu hợp lệ của các dòng/tệp khác vẫn hiển thị.

### Kịch bản B — Map nhân sự bền vững (US2)

1. Vào trang **Nhân sự**, thêm bản ghi: `short_name = HungNV`, `full_name = Nguyen Viet Hung`, `role = SE`; lưu.
2. **Kỳ vọng** bản ghi xuất hiện trong danh sách; đóng và mở lại ứng dụng, bản ghi vẫn còn (đọc từ `employee_mappings.json` trong app config dir).
3. Thử lưu `short_name` rỗng, `full_name` rỗng hoặc `short_name` trùng (khác hoa thường): **Kỳ vọng** thông báo lỗi rõ ràng theo trường, không ghi đè tệp cấu hình.
4. Sửa vai trò/tên thật rồi lưu: **Kỳ vọng** thay đổi được lưu và phản ánh ngay khi xuất báo cáo mới. Xóa một nhân sự: không còn dùng trong báo cáo mới.

### Kịch bản C — Xuất Excel theo template (US3)

1. Trên trang **Xuất báo cáo**, chọn tháng/năm khớp với dữ liệu CSV mẫu; kiểm tra phần xem trước tuần/ngày lễ.
2. Có thể ghi đè `Khoảng ngày`, `Số ngày chuẩn`, danh sách ngày lễ; chọn thư mục đích; nhấn xuất.
3. **Kỳ vọng** file mới được tạo với tên `実績稼働時間管理表_製造第二課-{YYYYMMDD}.xlsx` (hoặc có `(1)`, `(2)`... nếu trùng), gồm:
   - Sheet `実績稼働時間`: `H4` dạng `YYYY/MM/DD->YYYY/MM/DD`, `H5` ngày chuẩn, `L4` `<N>名`; nhân sự bắt đầu hàng 9; dòng tổng ngay dưới nhân sự cuối; D có công thức `=$H$5*$C$5-<giờ nghỉ>` đúng phần thiếu; E–H tham chiếu tuyệt đối tới đúng dòng tổng thực tế của từng `TimeSheet_*`; I/J/K/M đúng công thức; dòng tổng dùng `SUM` dải động.
   - Mỗi nhân sự một sheet `TimeSheet_<short_name>`: tuần bắt đầu hàng 6, nhãn `Week1 (月 11/02)`...; mỗi tuần merge cột B đúng vùng kể cả tuần < 5 ngày; cột D=主業務, E=サポート作業, F=残業, G=作業待ち; H `=D+E+F`, I `=D+E+F+G`; J:L merge comment nhiều dòng; dòng tổng `SUM` từ ngày đầu tới ngày cuối thực tế.
   - Ngày lễ (Thứ 2–Thứ 6) được tô xám cột A và C–M, **không tô cột B** trong vùng merge; Thứ 7/Chủ nhật không có hàng; ngày lễ không được cộng vào tổng/không tính giờ nghỉ thiếu.
   - Sheet `集計_Dashboard`: `A6:I6` trỏ dòng tổng `実績稼働時間`; hàng nhân sự từ 10; biểu đồ giữ định dạng, neo tại `A{dòng nhân sự cuối + 2}`, series `$C$10:$C${dòng cuối}`, category `$A$10:$A${dòng cuối}`.
   - Toàn bộ công thức đã được tính lại: mở file (hoặc đọc `data_only`) thấy giá trị đúng, không có `#REF!`/`#DIV/0!`/`#VALUE!`/`#NAME?`; không còn sheet mẫu `TimeSheet_`.
4. Kiểm tra template gốc: hash/nội dung `実績稼働時間管理表_製造第二課.xlsx` không đổi; không có tệp nào bị ghi đè.
5. Xuất lần 2 cùng ngày: **Kỳ vọng** tạo `...-{YYYYMMDD}(1).xlsx`; xuất lần 3 → `(2)`; nội dung các tệp cũ giữ nguyên.

### Kịch bản D — Trường hợp biên quan trọng

- Kỳ có tuần đầu/cuối ít hơn 5 ngày làm việc: merge `B{start}:B{end}` ngắn đúng tuần; tuần 1 ngày không merge B.
- Kỳ có 5–6 tuần hoặc nhiều nhân sự vượt khung template: hàng được chèn thêm; dòng tổng, công thức `SUM`, tham chiếu chéo và biểu đồ cập nhật đúng vị trí mới.
- Nhân sự trong CSV chưa có trong map: vẫn có sheet `TimeSheet_<tên tạm hợp lệ>` + vai trò rỗng; kết quả xuất hiện cảnh báo nhân sự chưa map.
- Chọn thư mục đích không ghi được hoặc template không tồn tại/thiếu sheet bắt buộc: **Kỳ vọng** ứng dụng báo lỗi rõ ràng, không tạo tệp hỏng, không đổi tệp cũ.
- Chọn kỳ không có nhân sự nào có dữ liệu hợp lệ: báo lỗi `NO_EMPLOYEES_IN_PERIOD`, không tạo tệp.

---

## 5. Kịch bản xác minh tự động (map với test bắt buộc)

| Nhóm | Test chính | Kỳ vọng |
|---|---|---|
| CSV parser | `csv_parser_integration.rs` + unit trong `csv_parser.rs` | UTF-8/BOM/tiếng Nhật/quoted comma/multiline đúng; thiếu cột → cảnh báo file; phân loại 4 nhãn đúng; dòng lỗi cảnh báo và không phá dòng hợp lệ; không khử trùng |
| Aggregator | unit `aggregator.rs` + test session | Cộng dồn 4 loại theo `(user,date)`; comment nối đúng thứ tự, bỏ rỗng; xóa/thêm file tổng hợp lại đúng; fallback map nhân sự + cảnh báo |
| Calendar/Holiday | `calendar_holiday_integration.rs` + unit `calendar.rs` | Chia tuần T2–CN cắt kỳ, nhãn `Week1 (月 11/02)`; bỏ cuối tuần; ngày lễ giữ hàng đánh dấu + không tính công/giờ nghỉ; giờ nghỉ thiếu `Σmax(0,8−tổng)` chỉ ngày có timelog; format `H4/H5/L4` |
| Excel exporter | `export_integration.rs`, unit formula builders/merge | Đủ sheet đúng tên; tọa độ/merge/công thức động/tham chiếu chéo đúng; tô xám A–M trừ B; chart neo + series/category đúng; cached values khớp tính tay; template bất biến; xử lý vượt khung dòng; lỗi template/thư mục/nhân sự rỗng |
| Chống ghi đè | `export_naming_integration.rs`, unit `output_naming.rs` | `(1)`, `(2)`... trước `.xlsx`; có sẵn `(1)` → `(2)`; tên nhiều dấu chấm giữ nguyên thân; xuất đồng thời tạo tệp riêng, không ghi đè/hỏng tệp cũ |
| Recalculator | `recalculator_integration.rs`, unit `formula_ast`/`recalculator` | Đồ thị cross-sheet `TimeSheet→Summary→Dashboard`; `SUM/IF/OR/COUNTIF` wildcard/`&`; chia 0 an toàn; phát hiện chu trình; hàm ngoài whitelist → lỗi không tạo tệp; `<v>` + `fullCalcOnLoad` đúng |
| Frontend | Vitest `tests/unit`, `tests/integration` | Hooks cập nhật state từ mock IPC; validate map trước khi lưu; hiển thị cảnh báo/lỗi; cấu hình kỳ ghi đè và kết quả tên tệp `(n)` |

---

## 6. Tài liệu tham chiếu

- Đặc tả nghiệp vụ: [spec.md](./spec.md)
- Hiến pháp dự án: [constitution.md](../../.specify/memory/constitution.md)
- Kế hoạch kỹ thuật: [plan.md](./plan.md)
- Nghiên cứu quyết định: [research.md](./research.md)
- Mô hình dữ liệu: [data-model.md](./data-model.md)
- Hợp đồng IPC: [contracts/tauri-commands.md](./contracts/tauri-commands.md)
- Hợp đồng CSV: [contracts/csv-input-contract.md](./contracts/csv-input-contract.md)
- Hợp đồng template Excel & tọa độ ô: [contracts/excel-template-contract.md](./contracts/excel-template-contract.md)
