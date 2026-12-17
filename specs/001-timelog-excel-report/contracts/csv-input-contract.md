# Contract: CSV đầu vào, phân loại Issue & tổng hợp dữ liệu

**Feature**: `001-timelog-excel-report` | **Plan**: [plan.md](../plan.md) | **Data model**: [data-model.md](../data-model.md)

Hợp đồng này ràng buộc `src-tauri/src/services/csv_parser.rs`, `aggregator.rs`, `employee_resolver.rs`, `calendar.rs` và các hằng trong `src-tauri/src/constants/csv_schema.rs`, `constants/categories.rs`.

---

## 1. Định dạng tệp CSV

- **Encoding**: UTF-8 và UTF-8 có BOM (`EF BB BF`); đọc được tiếng Nhật. BOM ở đầu tệp phải bị loại khỏi tên cột đầu tiên. Nếu gặp lỗi giải mã/byte không hợp lệ → sinh cảnh báo/`CSV_INVALID_ENCODING` cho tệp; không làm hỏng các tệp khác.
- **Delimiter**: dấu phẩy `,`; hỗ trợ trường có ngoặc kép `"..."`, dấu phẩy bên trong ngoặc kép, xuống dòng bên trong ngoặc kép (quoted multiline), dấu ngoặc kép escape `""`; hỗ trợ line ending CRLF và LF.
- **Header**: dòng đầu tiên là tiêu đề cột, so khớp theo **tên cột** (không phụ thuộc thứ tự). Các cột bắt buộc (hằng `constants/csv_schema.rs`):

| Hằng constant | Tên cột CSV | Ý nghĩa |
|---|---|---|
| `CSV_COL_DATE` | `Date` | Ngày làm việc |
| `CSV_COL_USER` | `User` | Tên thật nhân sự |
| `CSV_COL_ISSUE` | `Issue` | Mã task + tên loại công việc tiếng Nhật |
| `CSV_COL_COMMENT` | `Comment` | Ghi chú/nội dung công việc |
| `CSV_COL_HOURS` | `Hours` | Số giờ (số thực) |

- So khớp header sau khi trim khoảng trắng/BOM, chính xác theo tên (có thể chuẩn hóa trường hợp?). **Quy ước**: trim khoảng trắng đầu/cuối; so khớp chính xác tên cột (phân biệt hoa thường đúng như file mẫu). Cột thừa (ví dụ `Project`, `Created`, `Week`, `Author`, `Activity`, `Tracker`, `Parent task`, `Status`, `Category`, `Target version`, `残業（ＯＴ）`, ...) bị bỏ qua. File mẫu có 2 cột tên `Category` nhưng không ảnh hưởng vì không nằm trong 5 cột bắt buộc.
- **Thiếu bất kỳ cột bắt buộc nào** → tệp ở trạng thái `FAILED` với cảnh báo `CSV_MISSING_COLUMNS` (nêu rõ tên cột thiếu), `row_count = 0`, không có dòng hợp lệ; các tệp khác trong cùng phiên vẫn được xử lý bình thường.
- **Dòng lỗi** (sai số cột/không parse được ngày/giờ/thiếu `User`/Issue không hợp lệ) → sinh `RowWarning` kèm `file_name` và `line` (số dòng bản ghi 1-based theo vị trí record CSV, tính từ dòng 1 là header; nếu dòng tiếp theo thì 2, 3...; với quoted multiline, `line` là số thứ tự record logic của CSV), `field` liên quan; dòng đó bị bỏ khỏi `TimelogRow` nhưng các dòng hợp lệ khác vẫn giữ.

---

## 2. Parse từng cột

### 2.1 `Date`
- Định dạng mẫu trong file thực tế: `12/17/2026` (`M/D/YYYY`, không zero-pad bắt buộc).
- Chấp nhận thêm: `YYYY/MM/DD`, `YYYY-MM-DD`, `M/D/YYYY` (month/day/year theo mẫu).
- Validate là ngày dương lịch hợp lệ; lỗi → `RowWarning` code `CSV_INVALID_DATE`, bỏ dòng.

### 2.2 `User`
- Trim khoảng trắng đầu/cuối; phải không rỗng. Rỗng → `CSV_EMPTY_USER`, bỏ dòng.
- Giá trị `User` là tên thật dùng để ánh xạ `EmployeeMapping.full_name` (so khớp chính xác sau trim).

### 2.3 `Issue` & phân loại `IssueCategory`
- Bỏ tiền tố mã task dạng `#xxxx` (ví dụ `Task #3764: 主業務`, `#3785: 作業待ち`); **không dùng mã số task để phân loại**.
- Phần còn lại sau mã task (bỏ dấu `:`/`：` phân cách và trim khoảng trắng) phải khớp **chính xác một trong 4 nhãn tiếng Nhật** (định nghĩa duy nhất trong `constants/categories.rs`):

| Nhãn tiếng Nhật | `IssueCategory` | Cột tương ứng trên `TimeSheet_` (template) |
|---|---|---|
| `主業務` | `MAIN_WORK` | D |
| `サポート作業` | `SUPPORT` | E |
| `作業待ち` | `WAITING` | G |
| `残業` | `OVERTIME` | F |

- Ví dụ: `Task #3764: 主業務` → `MAIN_WORK`; `Task #3784: サポート作業` → `SUPPORT`; `Task #3785: 作業待ち` → `WAITING`; `Task #3786: 残業` → `OVERTIME`; `#9999: 主業務` vẫn → `MAIN_WORK` (bỏ mã, dựa vào tên).
- Không tìm thấy mã `#xxxx` → `CSV_MISSING_TASK_CODE` (cảnh báo) và bỏ dòng (không gán sai loại).
- Tên tiếng Nhật không thuộc 4 nhãn (hoặc có thêm nội dung lạ) → `CSV_UNKNOWN_ISSUE_CATEGORY`, bỏ dòng; không tự động đoán theo cột `Activity`/`Tracker`/`Category` khác.
- Chuỗi nhãn tiếng Nhật không được lặp lại trong parser/aggregator/exporter; parser tra qua bảng constant.

### 2.4 `Comment`
- Giữ nguyên nội dung văn bản sau khi CSV parser xử lý quote/newline; trim khoảng trắng đầu/cuối của từng comment; nếu rỗng sau trim thì không thêm vào `comments` của `DailyUserSummary`.
- Không cắt bỏ xuống dòng bên trong một comment (comment nhiều dòng được giữ nguyên như một phần tử).
- Dòng trùng lặp giữa các file: comment vẫn được nối theo thứ tự nạp (không khử trùng comment).

### 2.5 `Hours`
- Parse số thực dương hoặc 0; chấp nhận dạng thập phân (`1.00`, `7.5`, `0.25`, `4.50`), không chấp nhận chuỗi rỗng, chữ, `NaN`, `Infinity`, số âm.
- Lỗi → `CSV_INVALID_HOURS`, bỏ dòng. Giá trị `0` là hợp lệ (dòng có thể vẫn đóng góp comment nếu comment không rỗng).
- Cộng dồn dùng `f64`; so sánh kiểm thử với sai số ≤ `1e-9`.

---

## 3. Tổng hợp theo nhân sự & ngày

- Khóa nhóm: `(user, date)` trên toàn bộ các `TimelogRow` hợp lệ của tất cả tệp trong phiên; **không khử trùng** các dòng giống hệt nhau cả 5 cột (FR-007).
- Với mỗi khóa tạo một `DailyUserSummary`:
  - `main_work_hours`, `support_hours`, `waiting_hours`, `overtime_hours` = tổng `hours` của các dòng tương ứng loại; khởi tạo 0.
  - `total_hours = main_work_hours + support_hours + waiting_hours + overtime_hours`.
  - `comments`: duyệt các tệp theo `FileEntry.loaded_order` tăng dần, trong mỗi tệp theo thứ tự dòng; với mỗi dòng thuộc khóa, nếu `comment` không rỗng sau trim thì thêm vào cuối danh sách. Khi ghi Excel, nối các phần tử bằng `\n` (mỗi comment một dòng, không thêm dòng trống thừa).
- Thứ tự nạp quyết định thứ tự comment; thêm tệp mới → comment của tệp mới nối sau các comment hiện có của cùng ngày; xóa tệp → comment của tệp đó biến mất, thứ tự các tệp còn lại giữ nguyên.
- Thêm/xóa tệp: tổng hợp lại **toàn bộ** từ danh sách tệp hiện tại (không cộng dồn tăng dần dễ sai khi xóa); phiên rỗng → danh sách `summaries` rỗng.
- Danh sách `DailyUserSummary` trả về sắp xếp ổn định theo `user` (tăng dần theo thứ tự chuỗi Unicode) rồi `date` tăng dần; UI có thể nhóm lại theo nhân sự/ngày khi hiển thị.

---

## 4. Ánh xạ nhân sự & lọc theo kỳ xuất

- Khi xuất báo cáo, chỉ xét các `DailyUserSummary` có `date` trong `[config.period_start, config.period_end]`; nhân sự được đưa vào báo cáo khi có **ít nhất một dòng timelog hợp lệ** trong kỳ (kể cả nếu ngày đó là cuối tuần/ngày lễ? **Quy ước**: vẫn cần ≥ 1 `TimelogRow` hợp lệ trong kỳ; nếu dòng đó rơi vào cuối tuần/ngày lễ thì báo cáo không có giờ làm cho ngày đó nhưng nhân sự vẫn được đưa vào nếu có dữ liệu trong kỳ; thực tế dữ liệu mẫu là ngày làm việc).
- Resolve `EmployeeMapping` theo `full_name == user` (trim, chính xác). Không tìm thấy → `short_name` tạm = chuẩn hóa `user` thành tên sheet hợp lệ (`\ / ? * [ ] :` → `_`, bỏ ký tự điều khiển, trim, cắt ≤ 21 ký tự, nếu rỗng dùng `User`; nếu trùng với bất kỳ `short_name` nào khác thì thêm hậu tố `_2`, `_3`...), `role` rỗng, sinh cảnh báo `UNMAPPED_EMPLOYEE`.
- Map có 2 bản ghi cùng `full_name` (trường hợp dữ liệu cũ/hỏng) → dùng bản ghi đầu tiên; không chặn export nhưng ghi cảnh báo (nếu cần). Validation lúc lưu map đã chặn trùng `short_name`; `full_name` trùng nên tránh trong UI/validation.

---

## 5. Quy tắc liên quan lịch khi tổng hợp/xuất

- **Giờ nghỉ thiếu** (dùng cho công thức `D{r}` sheet `実績稼働時間`):
  - Chỉ xét các ngày của nhân sự trong kỳ là **Thứ 2–Thứ 6**, **không phải ngày lễ**, và **có ít nhất một dòng timelog hợp lệ** (tức có trong `summaries` khớp kỳ và user).
  - `leave(user) = Σ max(0, standard_daily_hours - daily_total_hours)` với `daily_total_hours` là tổng 4 loại của ngày đó (bao gồm cả OT/waiting/support/main).
  - Ngày không có dữ liệu timelog, Thứ 7/Chủ nhật, ngày lễ đều bị bỏ qua (không trừ 8 giờ).
  - Giá trị `leave` ghi vào công thức dạng số thập phân không dấu phẩy; nếu là số nguyên có thể ghi không có `.0` (ví dụ `8.5`, `0`, `1.25`), đảm bảo biểu diễn chính xác tới 4 chữ số thập phân (round half-up về 4 chữ số khi cần).
  - Ví dụ: ngày làm có timelog tổng 6.5h → thiếu 1.5h; tổng 9h → thiếu 0; ngày không có dòng nào → không tính; Thứ 7 có timelog → không tính.
- **Ngày làm việc / tuần / ngày lễ**:
  - Tuần Thứ 2–Chủ nhật, cắt theo `[period_start, period_end]`; lưới TimeSheet chỉ có các ngày Thứ 2–Thứ 6 trong kỳ (tối đa 5 ngày/tuần).
  - Thứ 7/Chủ nhật bị bỏ khỏi lưới ngày; ngày lễ rơi vào Thứ 2–Thứ 6 vẫn có hàng lưới nhưng `is_holiday = true`, giờ/comment để trống, không tính vào ngày làm việc/giờ nghỉ, được tô xám (chi tiết tô xám ở [excel-template-contract.md](./excel-template-contract.md)).
  - Tuần có ít nhất một ngày Thứ 2–Thứ 6 trong kỳ được đánh số `Week1`, `Week2`... liên tục từ 1; nhãn mỗi ngày `Week<n> (<thứ JP> <MM/DD>)` (ví dụ `Week1 (月 11/02)`), dùng hằng thứ tiếng Nhật `月火水木金土日`.
- **Nhân sự chưa có dữ liệu trong kỳ**: không tạo sheet `TimeSheet_*`, không có dòng trong 2 sheet tổng hợp; nếu toàn bộ không có nhân sự nào trong kỳ → `NO_EMPLOYEES_IN_PERIOD`, không tạo file.

---

## 6. Cảnh báo CSV (mapping với FR-008)

Tối thiểu các mã cảnh báo cấp dòng/tệp phải được phát:

| `WarningCode` | Khi nào | `line` | Hành vi |
|---|---|---|---|
| `CSV_READ_ERROR` | Không đọc được tệp/không tồn tại/lỗi IO | 0 | Tệp `FAILED`, bỏ tệp |
| `CSV_MISSING_COLUMNS` | Thiếu ≥1 cột trong 5 cột bắt buộc | 0 | Tệp `FAILED`, bỏ tệp |
| `CSV_INVALID_ENCODING` | Lỗi giải mã UTF-8 | 0/dòng | Cảnh báo; bỏ phần không đọc được |
| `CSV_INVALID_DATE` | Không parse được `Date` | ≥2 | Bỏ dòng, phát cảnh báo |
| `CSV_INVALID_HOURS` | `Hours` rỗng/không phải số/âm/NaN/Inf | ≥2 | Bỏ dòng, phát cảnh báo |
| `CSV_UNKNOWN_ISSUE_CATEGORY` | Nhãn sau mã task không thuộc 4 nhãn | ≥2 | Bỏ dòng, phát cảnh báo |
| `CSV_MISSING_TASK_CODE` | `Issue` không chứa mã `#xxxx` | ≥2 | Bỏ dòng, phát cảnh báo |
| `CSV_EMPTY_USER` | `User` rỗng sau trim | ≥2 | Bỏ dòng, phát cảnh báo |
| `UNMAPPED_EMPLOYEE` | Nhân sự có dữ liệu trong kỳ chưa có trong map (phát lúc export) | 0 | Vẫn xuất với tên viết tắt tạm + vai trò rỗng |
| `SHORT_NAME_COLLISION` | Tên viết tắt tạm/trùng khi resolve (phát lúc export) | 0 | Tự thêm hậu tố phân biệt, xuất bình thường |

Mỗi cảnh báo có `message` tiếng Việt rõ ràng nêu tên tệp/cột/lý do; UI hiển thị danh sách cảnh báo mà không chặn hiển thị/tổng hợp dữ liệu hợp lệ của các dòng/tệp khác.
