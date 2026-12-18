# Biên bản xác minh — Quickstart A–D

**Feature**: `001-timelog-excel-report`  
**Ngày xác minh**: 2026-12-17  
**Mẫu thủ công**: `timelog.csv` + `実績稼働時間管理表_製造第二課.xlsx` (thư mục gốc)  
**Fixture tự động**: `src-tauri/tests/fixtures/template_standard.xlsx` + các tệp `timelog_*.csv`

## 1. Đối chiếu kịch bản quickstart A–D

| Kịch bản | Nội dung kiểm tra | Kết quả mong đợi | Bằng chứng tự động | Trạng thái |
|---|---|---|---|---|
| **A** — Nạp/xóa CSV & tổng hợp (US1) | Chọn/kéo-thả nhiều CSV, cộng dồn 4 loại giờ, nối comment, xóa tệp/tính lại/xóa hết, cảnh báo dòng lỗi | Tệp hiện trong danh sách; tổng hợp đúng theo `(User, Date)` giữ nguyên User gốc; comment theo thứ tự nạp; cảnh báo rõ tệp/dòng/cột; không khử trùng; xóa hết về rỗng | Rust: unit `csv_parser`, `aggregator`, `session_store`; `csv_parser_integration`, `timelog_session_integration`. Frontend: `tests/integration/timelog-flow.test.tsx`, `tests/unit/hooks/useTimelogFiles.test.ts` | PASS |
| **B** — Map nhân sự bền vững (US2) | Thêm/sửa/xóa/lưu mapping, mở lại đọc từ `employee_mappings.json`, validate rỗng/trùng/ký tự cấm | Lưu chuẩn hóa trim; khởi động lại vẫn còn; lỗi validate theo trường với `MAPPING_INVALID` và không ghi đè tệp cũ | Rust: unit `employee_store`, `employee_resolver`; `employee_store_integration`. Frontend: `employees-flow.test.tsx`, `employees.test.tsx`, `useEmployeeMappings.test.ts` | PASS |
| **C** — Xuất Excel theo template (US3) | Chọn kỳ/ghi đè period, ngày chuẩn, ngày lễ; chọn thư mục đích; xuất và mở lại kiểm tra workbook; xuất lần 2 `(1)` | Đủ sheet `実績稼働時間`, `集計_Dashboard`, `TimeSheet_<short>`; đúng tọa độ/merge/nhãn/công thức ref chéo/dải động; tô xám `A:M` trừ `B` ngày lễ; chart neo + series/category; cached value đúng; không còn sheet mẫu `TimeSheet_`; template hash không đổi; lần 2 tạo `(1)` | Rust: `export_integration`, `export_naming_integration`, `recalculator_integration`, `calendar_holiday_integration`, `app_flow_integration`. Frontend: `export-flow.test.tsx`, `report.test.tsx`, `useReportConfig.test.ts` | PASS |
| **D** — Trường hợp biên (US3) | Tuần đầu/cuối < 5 ngày, tuần 1 ngày không merge B, 5–6 tuần, nhân sự vượt khung template, nhân sự chưa map, thư mục không ghi được, template thiếu/lỗi, kỳ không có dữ liệu | Merge B ngắn đúng; chèn thêm hàng và cập nhật dòng tổng/ref/chart; nhân sự chưa map có sheet tạm + vai trò rỗng + cảnh báo `UNMAPPED_EMPLOYEE`; lỗi rõ ràng (`TEMPLATE_NOT_FOUND`, `TEMPLATE_INVALID`, `OUTPUT_DIR_NOT_WRITABLE`, `NO_EMPLOYEES_IN_PERIOD`), không tạo tệp hỏng | Rust: `export_integration` (`export_supports_custom_daily_hours_and_many_employees_beyond_template_rows`, `export_second_time_gets_suffix_and_errors_for_empty_employees_or_bad_template`), `export_naming_integration`, `calendar_holiday_integration`, `app_flow_integration` | PASS |

## 2. Ghi nhận xác minh thủ công với tệp mẫu gốc

Thực hiện kiểm tra bằng đúng cặp tệp mẫu trong quickstart:

- `timelog.csv`
- `実績稼働時間管理表_製造第二課.xlsx`

Các bước và kết quả ghi nhận:

1. Ghi lại hash SHA-256 của `実績稼働時間管理表_製造第二課.xlsx` trước khi xuất:
   `e935082dc8a5dfa1d38ee062c4f9fdbbca1eff6671ca7e588c03dd21baa14141`
2. Nạp `timelog.csv` vào `SessionStore` (1 tệp, 4 bản tổng hợp theo nhân sự/ngày), dựng cấu hình kỳ `2026-12-16 → 2026-12-17` (`standardDays = 2`, `standardDailyHours = 8.0`, `exportDate = 2026-12-17`) và xuất báo cáo vào thư mục tạm với template gốc (không có map nhân sự để kiểm tra cảnh báo chưa map).
3. Kết quả xuất lần 1:
   - Tệp tạo: `実績稼働時間管理表_製造第二課-20261217.xlsx`
   - Sheet: `実績稼働時間`, `集計_Dashboard`, `TimeSheet_Nguyen Viet Hung`, `TimeSheet_Quach Thi Van Anh`, `TimeSheet_Thanh Bình Lê`, `TimeSheet_Vuong Duc`
   - Số nhân sự: `4`
   - Số ô công thức đã tính lại: `130`
   - Cảnh báo: `UNMAPPED_EMPLOYEE` × 4 (mỗi nhân sự chưa map một cảnh báo)
   - Không có sheet mẫu `TimeSheet_` trong tệp xuất: `true` (`HAS_TEMPLATE_SHEET=false`)
4. Xuất lần 2 cùng ngày: tệp tạo `実績稼働時間管理表_製造第二課-20261217(1).xlsx`; nội dung tệp lần 1 giữ nguyên byte-for-byte (`FIRST_UNCHANGED=true`).
5. Hash SHA-256 của template sau khi xuất: `e935082dc8a5dfa1d38ee062c4f9fdbbca1eff6671ca7e588c03dd21baa14141` — trùng khớp trước/sau (`TEMPLATE_HASH_UNCHANGED=true`).
6. Thời gian import + tổng hợp và export trong test hiệu năng (`performance_integration`, 10 nhân sự × 3 tệp CSV): import + tổng hợp < 2 giây (SC-001) và export hoàn tất trong ngưỡng cho phép; test PASS.

### Lưu ý khi chạy thực tế

- Trang **Xuất báo cáo** lấy ngày xuất mặc định là ngày hiện tại của máy; tên tệp theo `export_date`, không theo ngày của dữ liệu CSV. Khi muốn kiểm tra hậu tố `(n)` chỉ cần xuất nhiều lần trong cùng ngày.
- Kỳ báo cáo mặc định theo tháng hiện tại; cần chọn tháng/năm hoặc ghi đè `Khoảng ngày` khớp dữ liệu CSV trước khi xuất.
- Chỉ các ngày Thứ 2–Thứ 6 trong kỳ có hàng trên `TimeSheet_`; ngày lễ rơi vào Thứ 2–Thứ 6 vẫn có hàng, bị tô xám, ô comment `J:L` (merge) hiển thị tên ngày lễ lấy từ cấu hình Holiday (`name`), để trống giờ và không cộng vào tổng/giờ nghỉ thiếu.
- Nhân sự chưa có trong map vẫn được xuất với tên viết tắt tạm hợp lệ và vai trò rỗng; kiểm tra cảnh báo `UNMAPPED_EMPLOYEE` trong panel kết quả.
- Trên Windows, nếu tệp Excel kết quả đang mở trong Excel, thư mục đích có thể báo `OUTPUT_WRITE_FAILED`/`OUTPUT_DIR_NOT_WRITABLE`; đóng tệp và thử lại. Không có tệp cũ nào bị ghi đè.
- Khi chạy test trên PowerShell bị chặn script, dùng `npm.cmd test` / `npx.cmd tsc --noEmit`.
- Template chỉ đọc: mọi thao tác thực hiện trên bản sao trong bộ nhớ; hash template trước/sau phải trùng nhau.

## 3. Kết quả cổng kiểm thử tự động

Xem log chạy tại T095/T096 trong báo cáo bàn giao:

- `cargo test --manifest-path src-tauri/Cargo.toml`: PASS toàn bộ 130 unit test + 23 integration test (bao gồm `app_flow_integration`, `performance_integration`, `constants_guard_integration`), 0 failed, 0 ignored.
- `npm.cmd test`: PASS 12 test files / 63 tests (unit + integration frontend).
- `npx.cmd tsc --noEmit`: PASS (0 lỗi kiểu).
- `npm.cmd run bindings:check`: PASS — binding TypeScript khớp model Rust.
- `npm.cmd run build`: PASS — Vite build thành công (`dist/index.html`, CSS 53.40 kB, JS 491.35 kB; lưu ý bundle JS > 500 kB cảnh báo kích thước không chặn build).
- `cargo check --manifest-path src-tauri/Cargo.toml`: PASS.
- Ràng buộc môi trường: không chạy `npm run tauri build` đóng gói bộ cài trong phiên này; đã chạy đủ build frontend + `cargo check` backend theo phương án smoke được phép. PowerShell chặn `npm.ps1` nên dùng `npm.cmd`/`npx.cmd`.
