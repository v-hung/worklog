# Contract: CSV cấu hình Mapping nhân sự & Ngày nghỉ lễ

**Feature**: `002-ui-settings-excel-upgrade` | **Plan**: [plan.md](../plan.md) | **Data model**: [data-model.md](../data-model.md)

Hợp đồng cho export/import CSV của 2 tab Settings. Giá trị header/encoding/tên file gợi ý phải lấy từ `src-tauri/src/constants/settings_csv.rs` và `constants/holidays.rs`; không hardcode trong service/command/frontend (frontend chỉ hiển thị label từ `src/constants/`).

## 1. Encoding & cấu trúc chung

- **Encoding**: UTF-8. Export **bắt buộc có BOM UTF-8** (`EF BB BF` / ký tự `\u{FEFF}` ở đầu file). Import chấp nhận UTF-8 có BOM hoặc không BOM; UTF-8 không hợp lệ → lỗi mức file (`line: 0`).
- **Line endings**: xuất `\n` hoặc `\r\n` đều được; import chấp nhận cả hai (dùng crate `csv`).
- **Header**: dòng đầu tiên; so khớp đúng tên cột, đúng thứ tự, không thừa/thiếu cột; bỏ BOM trước khi so; trim khoảng trắng đầu/cuối quanh tên cột? Chấp nhận trim nhẹ nhưng tên cột phải khớp chính xác sau trim (chọn trim).
- **RFC 4180**: hỗ trợ ô quoted có dấu phẩy, ngoặc kép escape `""`, xuống dòng bên trong ô; export dùng crate `csv` để quote đúng.
- **Dòng trống hoàn toàn**: dòng mà tất cả ô sau trim đều rỗng → **bỏ qua**, không phải lỗi, không tạo bản ghi, không đánh số lỗi. Dòng chỉ có dấu phẩy (ví dụ `,,`) là dòng trống hoàn toàn → bỏ qua. Dòng có ít nhất một ô không rỗng nhưng sai số cột → lỗi.
- **Trim**: mọi giá trị ô được trim trước khi validate/lưu; export ghi giá trị đã chuẩn hóa (trim) từ backend.
- **Lỗi import**: mọi lỗi trả `AppError { code: "CSV_IMPORT_INVALID", message, details: CsvRowError[] }`; `line` 1-based tính cả header (dòng dữ liệu đầu tiên là line 2); `column` tên cột CSV nếu xác định; `field` trường logic; `reason` tiếng Việt rõ ràng. Thu thập tối đa các lỗi (hoặc ít nhất lỗi đầu tiên rõ ràng); **không có bản ghi nào được ghi/nhận** nếu còn bất kỳ lỗi nào.
- **Atomic**: validate toàn bộ xong mới ghi; ghi JSON config bằng `write_json_atomic` (temp cùng thư mục + flush + rename) thay thế toàn bộ danh sách; lỗi giữa chừng giữ nguyên file cũ, không temp sót lại. Import không merge từng phần.

## 2. Mapping nhân sự

### 2.1 Header cố định

```csv
short_name,full_name,role
```

### 2.2 Quy tắc cột & validate

| Cột | Bắt buộc | Quy tắc |
|---|---|---|
| `short_name` | Có | Không rỗng sau trim; ≤ 21 ký tự; không chứa `\ / ? * [ ] :`; không bắt đầu/kết thúc bằng `'`; duy nhất trong toàn file **không phân biệt hoa thường** (`HungNV` trùng `hungnv`) |
| `full_name` | Có | Không rỗng sau trim |
| `role` | Có cột, giá trị được rỗng | Trim; rỗng hợp lệ; không giới hạn ký tự đặc biệt ngoài trim |

- Sai header (thiếu/thừa/đổi tên/đổi thứ tự) → lỗi mức file `line: 1` (hoặc line 1 + column liên quan), không đọc dữ liệu.
- File rỗng/không có header → lỗi mức file.
- File chỉ có header (0 dòng dữ liệu) → hợp lệ: import thay thế danh sách bằng rỗng (`[]`).
- Dòng dữ liệu thiếu/thừa ô (không khớp 3 cột) → lỗi dòng đó.
- Trùng `short_name` → lỗi tại dòng trùng, nêu dòng gốc (ví dụ "trùng với dòng 2").

### 2.3 Ví dụ export

```csv
﻿short_name,full_name,role
HungNV,Nguyen Viet Hung,SE
AnhQTV,"Tran, Quoc Anh",
```

- Có BOM ở đầu (hiển thị `﻿` trong ví dụ), header đúng, role rỗng ghi ô trống, ô chứa dấu phẩy được quote.
- Round-trip: export rồi import lại cho đúng danh sách đã chuẩn hóa (thứ tự, giá trị trim).

### 2.4 Lưu trữ & thay thế

- Import hợp lệ → ghi atomic `employee_mappings.json` (giữ format array camelCase `[{shortName, fullName, role}]` để tương thích file cũ) và trả danh sách đã chuẩn hóa.
- Import lỗi → **không thay đổi** `employee_mappings.json`, trả lỗi chi tiết; UI giữ nguyên working list và dữ liệu đã lưu.
- Export dùng danh sách working hiện tại (validate trước), ghi file CSV cố định; nếu tệp đích tồn tại → thêm `(1)`, `(2)`... trước `.csv`, không ghi đè.

## 3. Ngày nghỉ lễ

### 3.1 Header cố định

```csv
date,name
```

### 3.2 Quy tắc cột & validate

| Cột | Bắt buộc | Quy tắc |
|---|---|---|
| `date` | Có | Strict `YYYY-MM-DD` (4 chữ số năm, 2 chữ số tháng/ngày, `-`); phải là ngày dương lịch tồn tại thật (ví dụ `2026-02-30` lỗi, không chấp nhận format khác); duy nhất trong file |
| `name` | Có | Không rỗng sau trim; giữ nguyên nội dung đã trim (có thể chứa dấu phẩy/ngoặc kép/xuống dòng nếu quoted) |

- Sai header/thiếu cột/thừa cột → lỗi mức file.
- File chỉ có header → hợp lệ, thay thế bằng danh sách rỗng.
- Trùng `date` → lỗi tại dòng trùng, nêu dòng gốc.
- Import hợp lệ: sort tăng dần theo `date` (chuẩn hóa), ghi atomic `holiday_config.json` v2 `{version:2, holidays:[{date,name}]}` (tự nâng cấp file v1 legacy cũ), trả config chuẩn hóa.
- Import lỗi: giữ nguyên file JSON/dữ liệu cũ (kể cả file v1 legacy đang đọc được), không ghi một phần.
- Export: validate danh sách hiện tại, sort theo `date`, ghi UTF-8 BOM + header `date,name`; tệp tồn tại → hậu tố `(n)` trước `.csv`.

### 3.3 Ví dụ export

```csv
﻿date,name
2026-11-03,"文化の日, lễ"
2026-11-23,勤労感謝の日
```

## 4. Mapping lỗi → UI

- `details` là mảng `{ line, column?, field?, reason }`; UI hiển thị danh sách lỗi dạng "Dòng X, cột Y: reason" (dùng constants nhãn) trong `ErrorBanner`/Alert, có `role="alert"`; giữ nguyên working list và không đổi dirty state sai lệch.
- Import thành công: UI thay working list bằng list backend trả về, dirty=false, toast thành công (kèm số dòng nếu có).
- Export thành công: UI thông báo `fileName`/`path` thực tế trả về (có thể có `(n)`).
