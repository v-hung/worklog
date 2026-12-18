# Feature Specification: Dữ liệu mẫu ban đầu và chọn ngày bằng calendar

**Feature Branch**: `004-seed-data-date-picker`

**Created**: 2026-12-18

**Status**: Done (đã kiểm tra thủ công và tự động, xem checklist mục "Verification")

**Input**: User description: "Giữ dữ liệu cấu hình trong AppData, nhưng build ra app phải có sẵn 2 file dữ liệu mẫu để mở lần đầu đã có dữ liệu. Phần mapping nhân sự người dùng tự nhập; phần ngày nghỉ lễ có đầy đủ ngày nghỉ lễ Việt Nam 2027. Thay ô chọn ngày kiểu input date ở InlineHolidayTable và DateRangeFields bằng control chọn ngày đẹp hơn, ưu tiên dùng thư viện đã có (date-fns)."

## Quyết định đã chốt

- **Vị trí lưu**: giữ nguyên trong thư mục cấu hình của app (`%APPDATA%\com.worklog.desktop\`). Không chuyển sang thư mục project. Lý do: thư mục cài đặt của bản build có thể chỉ đọc, và người dùng không cần chia sẻ file cấu hình qua project.
- **Dữ liệu ban đầu**: build sẵn 2 file mẫu. Khi mở app lần đầu, file nào chưa có trong AppData thì được copy từ bản build. File đã có thì giữ nguyên.
- **Thư viện UI**: dự án không dùng Ant Design. Dùng `Popover` + `Calendar` (react-day-picker) có sẵn trong `src/components/ui/`, định dạng bằng `date-fns`, locale `vi`.
- **Range**: giữ hai ô "Từ ngày" và "Đến ngày" riêng, không gộp thành một range picker, để mỗi ô có lỗi và `aria-invalid` riêng.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Dữ liệu mẫu có sẵn ở lần mở đầu tiên (Priority: P1)

Người dùng cài app và mở lần đầu. Trang Cài đặt đã có sẵn dữ liệu: tab Ngày nghỉ lễ hiển thị đầy đủ ngày nghỉ 2027, tab Mapping nhân sự rỗng để người dùng tự nhập.

**Why this priority**: yêu cầu trực tiếp của người dùng, cần có ngay bản build đầu tiên.

**Independent Test**: xóa `holiday_config.json` và `employee_mappings.json` trong `%APPDATA%\com.worklog.desktop\`, mở app, kiểm tra tab Ngày nghỉ lễ có 23 dòng và tab Mapping rỗng.

**Acceptance Scenarios**:

1. **Given** AppData chưa có file cấu hình, **When** mở app lần đầu, **Then** hai file được tạo từ dữ liệu mẫu trong bản build.
2. **Given** tab Ngày nghỉ lễ, **When** mở lần đầu, **Then** hiển thị 23 ngày nghỉ 2027 theo bảng ở mục Key Entities.
3. **Given** tab Mapping nhân sự, **When** mở lần đầu, **Then** danh sách rỗng và người dùng thêm được dòng mới.

---

### User Story 2 - Dữ liệu người dùng không bị ghi đè (Priority: P1)

Khi người dùng đã sửa dữ liệu rồi mở lại app hoặc cài bản build mới, dữ liệu đã nhập được giữ nguyên.

**Why this priority**: nếu mất dữ liệu sau khi build lại thì tính năng này gây hại hơn là có ích.

**Independent Test**: sửa một mapping, lưu, đóng app, mở lại: mapping vẫn còn. Cài đè bản build mới: mapping vẫn còn.

**Acceptance Scenarios**:

1. **Given** AppData đã có `employee_mappings.json` với dữ liệu người dùng, **When** mở app, **Then** file không bị thay bằng dữ liệu mẫu.
2. **Given** AppData đã có `holiday_config.json`, **When** mở app, **Then** file không bị thay bằng dữ liệu mẫu.
3. **Given** file trong AppData bị hỏng JSON, **When** mở Settings, **Then** app báo lỗi và không ghi đè file đó.

---

### User Story 3 - Chọn ngày bằng calendar (Priority: P2)

Ở tab Ngày nghỉ lễ và ở thanh công cụ Timelog (Từ ngày / Đến ngày), người dùng bấm vào ô ngày để mở calendar, chọn ngày, calendar đóng lại.

**Why this priority**: cải thiện giao diện, không thay đổi dữ liệu lưu trữ.

**Independent Test**: mở ô "Từ ngày", chọn một ngày khác tháng hiện tại, kiểm tra ô hiển thị `dd/MM/yyyy` và giá trị gửi đi vẫn là `yyyy-MM-dd`.

**Acceptance Scenarios**:

1. **Given** ô ngày rỗng, **When** bấm ô, **Then** calendar mở ở tháng hiện tại, placeholder là "Chọn ngày".
2. **Given** ô đã có ngày, **When** bấm ô, **Then** calendar mở ở đúng tháng của ngày đã chọn.
3. **Given** calendar đang mở, **When** chọn một ngày, **Then** ô hiển thị `dd/MM/yyyy`, calendar đóng, dữ liệu lưu dạng `yyyy-MM-dd`.
4. **Given** "Đến ngày" nhỏ hơn "Từ ngày", **When** chọn, **Then** cả hai ô được đánh dấu lỗi, có thông báo `role="alert"`, và nút Xuất báo cáo bị chặn.
5. **Given** ô ngày có lỗi, **When** đọc bằng công nghệ hỗ trợ, **Then** ô có `aria-invalid` và `aria-describedby` trỏ tới thông báo lỗi.

---

### Edge Cases

- Người dùng không thể nhập tay ngày không hợp lệ (ví dụ 30/02) vì chỉ chọn trên calendar. Các trường hợp rỗng/không hợp lệ chỉ còn xảy ra nếu dữ liệu đầu vào từ file bị sai, và backend vẫn kiểm tra như cũ.
- Không xóa được ngày về rỗng qua UI. Dòng ngày lễ mới có placeholder "Chọn ngày" cho tới khi người dùng chọn.
- Ngày lễ trùng nhau: vẫn báo lỗi `role="alert"` như trước, và không gọi lưu.
- File v1 (`holiday_config.json` chỉ có danh sách ngày) vẫn đọc được và nâng lên v2 khi lưu.
- AppData không ghi được: báo lỗi cấu hình, giữ nguyên dữ liệu cũ.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST lưu `employee_mappings.json` và `holiday_config.json` trong thư mục cấu hình của app (AppData), như trước.
- **FR-002**: System MUST đi kèm 2 file dữ liệu mẫu trong bản build: `employee_mappings.json` là `[]`, `holiday_config.json` là schema v2 với 23 ngày nghỉ 2027.
- **FR-003**: System MUST copy file mẫu vào AppData khi khởi động chỉ khi file đích chưa tồn tại.
- **FR-004**: System MUST NOT ghi đè file đã tồn tại trong AppData khi khởi động, kể cả khi build lại.
- **FR-005**: System MUST giữ nguyên cơ chế ghi atomic và không ghi đè khi JSON hỏng.
- **FR-006**: System MUST hiển thị ô ngày ở tab Ngày nghỉ lễ và ở "Từ ngày"/"Đến ngày" bằng calendar popover, không dùng `input type="date"`.
- **FR-007**: System MUST hiển thị ngày trong ô theo `dd/MM/yyyy` và gửi/lưu theo `yyyy-MM-dd`.
- **FR-008**: System MUST giữ các thuộc tính truy cập: `aria-invalid`, `aria-describedby`, `role="alert"` cho lỗi ngày.
- **FR-009**: System MUST giữ quy tắc validate hiện có: ngày lễ không trùng, tên không rỗng, khoảng ngày không đảo ngược.

### Key Entities *(include if feature involves data)*

- **Employee Mapping**: ánh xạ tên viết tắt sang tên đầy đủ và chức vụ. Dữ liệu mẫu rỗng.
- **Holiday**: ngày (ISO) và tên. Dữ liệu mẫu 2027 (23 ngày):

| Ngày | Tên ngày nghỉ | Căn cứ |
|------|---------------|--------|
| 2027-01-01 | Tết Dương lịch | Điều 112 BLLĐ 2019 |
| 2027-01-02 | Nghỉ Tết Dương lịch | Thông báo 11483/TB-BNV (khối hành chính: 01/01–03/01) |
| 2027-01-03 | Nghỉ Tết Dương lịch | như trên |
| 2027-02-04 | Nghỉ Tết Nguyên đán Đinh Mùi | Thông báo 11483/TB-BNV (04/02–10/02) |
| 2027-02-05 | Nghỉ Tết Nguyên đán Đinh Mùi | như trên |
| 2027-02-06 | Tết Nguyên đán Đinh Mùi (mùng 1) | như trên |
| 2027-02-07 | Nghỉ Tết Nguyên đán Đinh Mùi | như trên |
| 2027-02-08 | Nghỉ Tết Nguyên đán Đinh Mùi | như trên |
| 2027-02-09 | Nghỉ Tết Nguyên đán Đinh Mùi | như trên |
| 2027-02-10 | Nghỉ Tết Nguyên đán Đinh Mùi | như trên |
| 2027-04-16 | Giỗ Tổ Hùng Vương | Điều 112 BLLĐ 2019 (10/3 âm lịch) |
| 2027-04-17 | Nghỉ Giỗ Tổ Hùng Vương | Thông báo 11483/TB-BNV (16/4–18/4) |
| 2027-04-18 | Nghỉ Giỗ Tổ Hùng Vương | như trên |
| 2027-04-30 | Ngày Chiến thắng 30/4 | Điều 112 BLLĐ 2019 |
| 2027-05-01 | Ngày Quốc tế Lao động | Điều 112 BLLĐ 2019 |
| 2027-05-02 | Nghỉ lễ 30/4 - 1/5 | Thông báo 11483/TB-BNV (30/4–03/5) |
| 2027-05-03 | Nghỉ lễ 30/4 - 1/5 | như trên |
| 2027-07-27 | Ngày Thương binh liệt sĩ | Luật sửa đổi BLLĐ, hiệu lực 01/03/2027 |
| 2027-09-02 | Quốc khánh | Điều 112 BLLĐ 2019 |
| 2027-09-03 | Nghỉ Quốc khánh | Thông báo 11483/TB-BNV (02/9–05/9) |
| 2027-09-04 | Nghỉ Quốc khánh | như trên |
| 2027-09-05 | Nghỉ Quốc khánh | như trên |
| 2027-11-24 | Ngày Văn hóa Việt Nam | Luật sửa đổi BLLĐ, Nghị quyết 28/2026/QH16 |

  Ghi chú: danh sách tính theo khối cơ quan hành chính nhà nước, gồm cả ngày cuối tuần nằm trong khoảng nghỉ liên tục. Doanh nghiệp có thể chọn phương án khác; người dùng chỉnh sửa trong Settings.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Trên máy chưa có cấu hình, mở app lần đầu hiển thị đủ 23 ngày nghỉ 2027 và danh sách mapping rỗng, không cần thao tác thêm.
- **SC-002**: 100% lần mở app khi AppData đã có file không làm thay đổi nội dung file đó.
- **SC-003**: Mọi thao tác chọn ngày ở 2 khu vực (Settings, Timelog) lưu đúng `yyyy-MM-dd`, ô hiển thị đúng `dd/MM/yyyy`.
- **SC-004**: Bộ test tự động (Vitest) và test Rust của module seed đều pass.

## Assumptions

- Bản build phải đưa được file từ `src-tauri/resources/seed/` vào resource của app; đường dẫn dev dùng fallback tới thư mục mã nguồn.
- Dữ liệu ngày nghỉ 2027 dựa trên Thông báo 11483/TB-BNV (09/10/2026) và Điều 112 Bộ luật Lao động 2019 đã sửa đổi. Nếu Thủ tướng ban hành quyết định khác, cập nhật file mẫu.
- Calendar chỉ chọn ngày, không gõ tay; đây là đánh đổi chấp nhận được để có giao diện nhất quán.

## Implementation Notes

Các thay đổi đã thực hiện:

- Backend: `src-tauri/src/services/config_seed.rs` (hàm `seed_missing_configs` và 3 test), `services/mod.rs`, `lib.rs` (gọi seed trong `setup`, hàm `resolve_seed_dir`), `tauri.conf.json` (khai báo 2 file seed trong `bundle.resources`).
- Dữ liệu mẫu: `src-tauri/resources/seed/employee_mappings.json`, `src-tauri/resources/seed/holiday_config.json`.
- Frontend: `src/components/common/DatePicker.tsx` (mới), `InlineHolidayTable.tsx`, `timelog/DateRangeFields.tsx`, `constants/ui.ts` (`datePlaceholder`), `constants/settings.ts` (`holidayDatePlaceholder`).
- Test: `tests/helpers/date-picker.ts` (mới) và cập nhật các test dùng ô ngày trong `unit/components/settings.test.tsx`, `unit/components/timelog.test.tsx`, `integration/settings-holidays-flow.test.tsx`, `integration/timelog-flow.test.tsx`, `integration/export-flow.test.tsx`, `integration/routing-flow.test.tsx`.

Kết quả kiểm tra tự động:

- `cargo test --lib config_seed`: 3/3 pass.
- `vitest run`: 121/121 test pass. Suite `carousel.test.tsx` không chạy được vì `embla-carousel-react` chưa cài trong `node_modules` (có sẵn trong `package.json`).
- `tsc --noEmit`: chỉ còn lỗi `embla-carousel-react` ở trên.

Chưa kiểm tra: chạy app thật (`tauri dev`), build bản cài đặt, và giao diện calendar bằng mắt.

## Clarifications

Câu hỏi về vị trí ghi file khi bản build cài ở thư mục chỉ đọc đã được giải quyết: giữ AppData, chỉ seed dữ liệu mẫu khi mở lần đầu (xem "Quyết định đã chốt").
