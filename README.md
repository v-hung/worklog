# WorkLog — Tổng hợp Timelog CSV & Xuất báo cáo Excel

Ứng dụng desktop offline cho Windows (Tauri v2 + React/TypeScript) dùng để:

1. Nạp nhiều tệp `timelog.csv`, phân loại công việc theo 4 nhãn tiếng Nhật và tổng hợp giờ làm theo từng nhân sự/ngày; chọn khoảng ngày báo cáo và xuất báo cáo Excel ngay trên trang Timelog.
2. Quản lý cấu hình trong trang **Cài đặt** gồm 2 tab:
   - **Mapping nhân sự**: ánh xạ `short_name`, `full_name`, `role` lưu trong `employee_mappings.json`.
   - **Ngày nghỉ lễ**: ngày lễ (date + name) lưu trong `holiday_config.json` (v2, tương thích v1 dạng danh sách ngày).
   - Cả 2 tab hỗ trợ thêm/sửa/xóa inline, Save, Import/Export CSV UTF-8 BOM với validate toàn bộ và atomic replace.
3. Xuất báo cáo Excel theo mẫu `実績稼働時間管理表_製造第二課.xlsx` với sheet `実績稼働時間`, `集計_Dashboard` và `TimeSheet_<short_name>` cho từng nhân sự; `H5` tự tính theo ngày làm việc thực tế (trừ ngày lễ), công thức tổng dùng dải động, công thức được tính lại trong tiến trình và tên tệp không bao giờ ghi đè (`(1)`, `(2)`, ...).

## 1. Điều kiện tiên quyết

- **Windows 10/11** có **WebView2 Runtime**.
- **Node.js LTS + npm**.
- **Rust stable** (toolchain MSVC) và **Visual Studio Build Tools** (C++ workload).
- **Tauri CLI v2**: đã có trong devDependencies (`@tauri-apps/cli`), có thể chạy qua `npm run tauri`; hoặc cài toàn cục bằng `cargo install tauri-cli --version "^2"`.
- Không cần cài Microsoft Excel hay LibreOffice để chạy ứng dụng hoặc chạy test (formula recalculation chạy thuần Rust).

## 2. Cài đặt

```powershell
# Tại thư mục gốc repository
npm install
```

Nếu PowerShell chặn `npm.ps1` (lỗi `running scripts is disabled on this system`), dùng `npm.cmd` hoặc mở phiên với `Set-ExecutionPolicy -Scope Process Bypass`.

## 3. Chạy kiểm thử

```powershell
# Frontend: Vitest unit + integration
npm.cmd test

# Backend: unit test + integration test Rust
cargo test --manifest-path src-tauri/Cargo.toml

# Kiểm tra kiểu TypeScript
npx.cmd tsc --noEmit

# Kiểm tra binding IPC sinh từ Rust khớp mã nguồn
npm.cmd run bindings:check
```

Một số nhóm test backend có thể chạy riêng:

```powershell
cargo test --manifest-path src-tauri/Cargo.toml --test csv_parser_integration
cargo test --manifest-path src-tauri/Cargo.toml --test export_integration
cargo test --manifest-path src-tauri/Cargo.toml --test export_naming_integration
cargo test --manifest-path src-tauri/Cargo.toml --test recalculator_integration
cargo test --manifest-path src-tauri/Cargo.toml --test app_flow_integration
cargo test --manifest-path src-tauri/Cargo.toml --test performance_integration
cargo test --manifest-path src-tauri/Cargo.toml --test constants_guard_integration
cargo test --manifest-path src-tauri/Cargo.toml --test settings_csv_integration
cargo test --manifest-path src-tauri/Cargo.toml --test legacy_config_integration
cargo test --manifest-path src-tauri/Cargo.toml --test formula_normalizer_integration
cargo test --manifest-path src-tauri/Cargo.toml --test timelog_session_integration
```

Cổng chất lượng theo Hiến pháp IV: toàn bộ `npm test` và `cargo test` phải pass 100%, không có test bị bỏ qua không có lý do.

## 4. Chạy phát triển và build

```powershell
# Chạy dev (Vite + Tauri desktop)
npm.cmd run tauri dev

# Build frontend + kiểm tra kiểu
npm.cmd run build

# Kiểm tra nhanh backend Rust
cargo check --manifest-path src-tauri/Cargo.toml

# Build bộ cài desktop (nếu môi trường có đủ toolchain)
npm.cmd run tauri build
```

Ứng dụng có 2 màn hình chính được định tuyến bằng React Router hash: **Timelog** (`#/timelog`, mặc định) và **Cài đặt** (`#/settings`, mặc định `#/settings/mapping`, tab `#/settings/holidays`). Các đường dẫn cũ `#/employees` và `#/export` được chuyển hướng tương thích về `#/settings/mapping` và `#/timelog`. Phiên CSV đã nạp, khoảng ngày và nhân sự đang chọn được giữ nguyên khi chuyển trang.

## 5. Tệp mẫu và vị trí dữ liệu

Các tệp mẫu ở thư mục gốc repository:

- `timelog.csv` — CSV mẫu để thử thủ công.
- `実績稼働時間管理表_製造第二課.xlsx` — template chuẩn (chỉ đọc, không bao giờ bị sửa khi xuất).
- `実績稼働時間管理表_製造第二課_data_that.xlsx` — bản tham khảo đã điền dữ liệu mẫu.

Template được bundle trong ứng dụng tại `src-tauri/resources/templates/実績稼働時間管理表_製造第二課.xlsx`. Fixture tự động cho test nằm ở `src-tauri/tests/fixtures/`.

Cấu hình được lưu trong thư mục app config của Tauri (Windows: `%APPDATA%\com.worklog.desktop\`):

- `employee_mappings.json`
- `holiday_config.json`

Tệp xuất được ghi vào thư mục đích người dùng chọn với tên `実績稼働時間管理表_製造第二課-{YYYYMMDD bắt đầu}-{YYYYMMDD kết thúc}.xlsx`; nếu đã tồn tại sẽ tự thêm `(1)`, `(2)`, ... trước phần mở rộng. Template gốc và fixture chuẩn không bao giờ bị sửa.

## 6. Xử lý lỗi thường gặp

| Triệu chứng | Cách xử lý |
|---|---|
| `Cannot find module ...` / thiếu dependency | Chạy lại `npm install` (và `npm.cmd install` nếu PowerShell chặn script). |
| `running scripts is disabled` khi chạy `npm` | Dùng `npm.cmd` hoặc `Set-ExecutionPolicy -Scope Process Bypass`. |
| `link.exe not found` / lỗi build Rust | Cài Visual Studio Build Tools với workload **Desktop development with C++** và dùng toolchain `stable-x86_64-pc-windows-msvc`. |
| Cửa sổ trắng hoặc lỗi WebView | Cài **Microsoft Edge WebView2 Runtime** và chạy lại `npm.cmd run tauri dev`. |
| `TEMPLATE_NOT_FOUND` / `TEMPLATE_INVALID` | Kiểm tra đường dẫn template, đảm bảo tệp `.xlsx` mở được và có đủ 3 sheet `実績稼働時間`, `集計_Dashboard`, `TimeSheet_`. |
| `NO_EMPLOYEES_IN_PERIOD` | Phiên chưa có nhân sự nào. Nạp CSV trước ở trang Timelog. Kỳ không có giờ làm của ai vẫn xuất đủ nhân sự. |
| `OUTPUT_DIR_NOT_WRITABLE` / `OUTPUT_WRITE_FAILED` | Chọn thư mục đích tồn tại và có quyền ghi; đóng tệp Excel đang mở nếu bị khóa. |
| `CONFIG_IO_ERROR` / `HOLIDAY_CONFIG_INVALID` | Tệp JSON cấu hình trong app config bị hỏng; sửa hoặc sao lưu rồi xóa tệp lỗi để ứng dụng tạo lại. |
| `FORMULA_UNSUPPORTED` / `RECALCULATION_FAILED` | Template chứa công thức ngoài whitelist hoặc tham chiếu lỗi; dùng template chuẩn. |
| `MAPPING_INVALID` | Kiểm tra lỗi theo từng trường hiển thị trên tab Mapping nhân sự (`#/settings/mapping`): tên viết tắt/tên thật không rỗng, không trùng, không chứa `\ / ? * [ ] :`, tối đa 21 ký tự. |
| `CSV_IMPORT_INVALID` / `CSV_EXPORT_FAILED` | Kiểm tra tệp CSV cấu hình (UTF-8 BOM, header `short_name,full_name,role` hoặc `date,name`) và thông báo lỗi theo dòng/cột; dữ liệu cũ được giữ nguyên khi import lỗi. |

## 7. Tài liệu

- Đặc tả 002: [`specs/002-ui-settings-excel-upgrade/spec.md`](specs/002-ui-settings-excel-upgrade/spec.md)
- Kế hoạch kỹ thuật 002: [`specs/002-ui-settings-excel-upgrade/plan.md`](specs/002-ui-settings-excel-upgrade/plan.md)
- Quickstart & kịch bản xác minh 002: [`specs/002-ui-settings-excel-upgrade/quickstart.md`](specs/002-ui-settings-excel-upgrade/quickstart.md)
- Đặc tả 001: [`specs/001-timelog-excel-report/spec.md`](specs/001-timelog-excel-report/spec.md)
- Kế hoạch kỹ thuật 001: [`specs/001-timelog-excel-report/plan.md`](specs/001-timelog-excel-report/plan.md)
- Quickstart & kịch bản xác minh 001: [`specs/001-timelog-excel-report/quickstart.md`](specs/001-timelog-excel-report/quickstart.md)
- Biên bản xác minh: [`docs/verification.md`](docs/verification.md)
- Rà soát tuân thủ hiến pháp: [`docs/compliance.md`](docs/compliance.md)
