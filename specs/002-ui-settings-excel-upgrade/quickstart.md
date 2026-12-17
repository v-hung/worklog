# Quickstart & Hướng dẫn xác minh (002)

**Feature**: `002-ui-settings-excel-upgrade` | **Plan**: [plan.md](./plan.md) | **Spec**: [spec.md](./spec.md)

Tài liệu hướng dẫn chạy test và kịch bản xác minh đầu-cuối cho đợt nâng cấp UI/Settings/Excel. Không chứa mã triển khai; chi tiết hợp đồng xem [data-model.md](./data-model.md) và [contracts/](./contracts/). Tài liệu 001 không bị thay đổi.

## 1. Điều kiện tiên quyết

- Windows 10/11 có WebView2 runtime.
- Node.js LTS + npm (frontend React/TS/Vite).
- Rust stable (MSVC) + Tauri v2 CLI.
- Không cần Microsoft Excel/LibreOffice/mạng khi chạy hoặc test.

Tệp mẫu thủ công hiện có: `timelog.csv`, `実績稼働時間管理表_製造第二課.xlsx`. Fixture tự động nằm ở `src-tauri/tests/fixtures/` (giữ fixture 001 + thêm fixture legacy formulas/CSV settings khi triển khai).

## 2. Cài đặt & chạy test

```powershell
npm install

# Sinh binding TS sau khi đổi models/commands Rust
npm run bindings:gen
npm run bindings:check

# Frontend unit + integration
npm test

# Type-check + build frontend
npx tsc --noEmit
npm run build

# Backend Rust unit + integration
cargo test --manifest-path src-tauri/Cargo.toml

# Nhóm test trọng tâm 002
cargo test --manifest-path src-tauri/Cargo.toml --test export_integration
cargo test --manifest-path src-tauri/Cargo.toml --test export_naming_integration
cargo test --manifest-path src-tauri/Cargo.toml --test settings_csv_integration
cargo test --manifest-path src-tauri/Cargo.toml --test legacy_config_integration
cargo test --manifest-path src-tauri/Cargo.toml --test recalculator_integration
```

**Cổng chất lượng (Hiến pháp IV)**: toàn bộ `cargo test` + `npm test` + `tsc --noEmit` + `bindings:check` phải pass 100%, không có test bị bỏ qua không lý do. Không sửa/xóa file trong `specs/001-timelog-excel-report/`.

## 3. Chạy ứng dụng phát triển

```powershell
npm run tauri dev
```

Ứng dụng chỉ có 2 màn hình chính trên header:
1. **Timelog** (`/timelog`): toolbar gồm chọn/kéo thả CSV, khoảng ngày Từ ngày–Đến ngày, nút Export; danh sách file CSV có nút xóa; carousel tab nhân sự phía trên bảng dữ liệu; bảng luôn hiển thị dữ liệu nhân sự đang chọn.
2. **Settings** (`/settings`): sidebar trái + nội dung phải với 2 tab **Mapping nhân sự** (`/settings/mapping`) và **Ngày nghỉ lễ** (`/settings/holidays`); bảng inline, Save, Export/Import CSV.

Không còn link/màn hình Nhân sự hay Xuất báo cáo riêng; URL cũ `/employees` tự chuyển tới `/settings/mapping`, `/export` chuyển tới `/timelog`.

## 4. Kịch bản xác minh thủ công

### Kịch bản A — Timelog tích hợp & carousel (US1)

1. Mở `/timelog`: toolbar gọn chỉ gồm CSV + khoảng ngày + Export; không có trang Export riêng.
2. Chọn/kéo thả nhiều `timelog.csv`: danh sách file hiện ngay, dữ liệu tổng hợp cập nhật; mỗi file có nút xóa rõ ràng.
3. Xóa một file (qua xác nhận): bảng/danh sách nhân sự cập nhật ngay theo các file còn lại; xóa hết → trạng thái rỗng và Export bị vô hiệu hóa/báo lỗi.
4. Nạp dữ liệu nhiều nhân sự (30+): carousel cuộn ngang mượt trong khung, không tràn trang; chọn tab → bảng đúng dữ liệu người đó; kéo ngang nhiều lần không xóa nhầm.
5. Trên một tab, bấm nút xóa nhân sự → confirm nêu tên; hủy không đổi; xác nhận → nhân sự biến mất khỏi carousel/bảng/tổng hợp; mapping ở Settings và file CSV trên đĩa không đổi; nạp lại CSV hoặc phiên mới → nhân sự xuất hiện lại.
6. Chọn khoảng ngày hợp lệ (ví dụ `2026-12-14`–`2026-12-18`), bấm Export: file tạo tên `実績稼働時間管理表_製造第二課-20261214-20261218.xlsx`; chọn khoảng ngày khác → tên đổi theo đúng kỳ; xuất lần 2 cùng kỳ → `(1)` không ghi đè. Khoảng ngày sai (từ > đến, bỏ trống) → chặn Export + lỗi rõ ràng.

### Kịch bản B — Settings Mapping & Ngày nghỉ lễ (US2)

1. Mở `/settings`: sidebar trái + nội dung phải đúng 2 tab Mapping nhân sự / Ngày nghỉ lễ.
2. Tab Mapping: thêm/sửa/xóa inline (không popup/page mới; xóa có confirm), bấm Save → lưu bền vững; khởi động lại app dữ liệu còn đúng. Thử lưu shortName/fullName rỗng hoặc trùng không phân biệt hoa thường → báo lỗi tại dòng/cột, không lưu.
3. Export CSV mapping → file UTF-8 BOM, header `short_name,full_name,role`; Import lại → round-trip đúng, toàn bộ danh sách được thay thế. Import file sai header/thiếu field/trùng → báo lỗi dòng/cột, danh sách cũ không đổi.
4. Tab Ngày nghỉ lễ: thêm/sửa/xóa inline (date + name), Save; validate date `YYYY-MM-DD`, name bắt buộc, trùng date lỗi. Export/Import CSV header `date,name` UTF-8 BOM round-trip; import lỗi giữ nguyên dữ liệu.
5. Kiểm tra tương thích dữ liệu cũ: đặt sẵn `holiday_config.json` dạng `{"holidays":["2026-12-16"]}` và `employee_mappings.json` array camelCase → mở app đọc được; holiday hiện với tên mặc định; Save → holiday chuyển sang format v2. Đặt JSON hỏng → báo lỗi và không bị ghi đè.
6. Trên `/timelog` nạp CSV, chọn khoảng ngày, chọn tab nhân sự → sang `/settings`, chuyển tab, quay lại `/timelog` → file/cảnh báo/khoảng ngày/nhân sự đang chọn vẫn nguyên.
7. Truy cập `#/employees` → chuyển tới `#/settings/mapping`; `#/export` → `#/timelog`; không hiển thị trang cũ.

### Kịch bản C — Xuất Excel sửa quy tắc (US4)

1. Chuẩn bị kỳ có cuối tuần và ngày lễ trong tuần (cấu hình ở Settings); xuất báo cáo:
   - Sheet `実績稼働時間` `H5` = đúng tổng ngày Thứ 2–Thứ 6 trừ ngày lễ (không dùng số ngày tháng); thử lễ cuối tuần → không bị trừ; toàn kỳ nghỉ → `H5 = 0`.
   - `D9` vẫn `=$H$5*$C$5-<leave>`; giá trị cache đúng.
2. Kiểm tra công thức dòng tổng: Summary `=SUM(D9:D{t-1})`, TimeSheet `=SUM(D6:D{N-1})`, không còn dải cố định `=SUM(D6:D28)`; thêm/bớt dòng dữ liệu rồi tính lại → công thức/giá trị đúng.
3. Tên file đúng `<YYYYMMDD start>-<YYYYMMDD end>.xlsx`; đổi khoảng ngày → đổi tên; xuất lần nữa → `(1)`/`(2)` trước `.xlsx`, file cũ nguyên vẹn.
4. Hash `実績稼働時間管理表_製造第二課.xlsx` trước/sau export không đổi; không có ô lỗi công thức; chart/conditional formatting còn nguyên (như 001).

### Kịch bản D — UI/accessibility & biên (US3)

- Điều hướng toàn bộ bằng bàn phím: toolbar, carousel (Arrow/Home/End), bảng, sidebar Settings, form inline, dialog xác nhận (Escape/Enter); focus visible, aria-label cho nút icon, lỗi có `aria-invalid`/`role=alert`.
- Cửa sổ desktop nhỏ/lớn với nhiều file/nhân sự: không tràn ngang, carousel/bảng cuộn gọn trong khung.
- Trạng thái rỗng/loading/lỗi/cảnh báo rõ ràng trên Timelog & Settings; không truyền tải chỉ bằng màu.
- Xóa file/nhân sự/dòng mapping/dòng ngày lễ: luôn nút tường minh + xác nhận, hủy không đổi; không có swipe-to-delete.

## 5. Kịch bản xác minh tự động (map test bắt buộc)

| Nhóm | Test chính | Kỳ vọng |
|---|---|---|
| Routing/session | `tests/integration/routing-flow.test.tsx` | `/` → `/timelog`; `/settings` 2 tab; redirect `/employees`, `/export`; chỉ 2 NavLink; state file/dateRange/selectedUser giữ khi chuyển trang |
| Timelog & carousel | `tests/integration/timelog-flow.test.tsx`, unit components/hooks | Toolbar tích hợp, file list add/remove/confirm, carousel 30+ tab, chọn tab đúng bảng, xóa user confirm + loại khỏi phiên, không xóa khi kéo, keyboard/aria, date validation |
| Settings mapping | `employees-flow.test.tsx`, unit `useEmployeeMappings`/components | Inline add/edit/delete confirm/Save bền vững, validate client/backend, Export/Import CSV round-trip, import lỗi giữ list |
| Settings holidays | `settings-holidays-flow.test.tsx`, unit `useHolidays`/components | Inline CRUD, validate date/name/trùng, Save, Export/Import CSV, lỗi giữ list, legacy load |
| Excel naming | `export_naming_integration.rs`, `export_integration.rs`, `app_flow_integration.rs` | Tên `<start>-<end>`, `(1)`/`(2)`, nhiều dấu chấm, đồng thời, không ghi đè |
| H5/calendar | `calendar_holiday_integration.rs`, unit calendar, `export_integration.rs` | `working_days` làm `H5`; lễ trong tuần/cuối tuần/nhiều lễ/toàn kỳ nghỉ; bỏ `standard_days` |
| Formulas/template | unit formulas, `export_integration.rs`, `recalculator_integration.rs`, normalizer test | `SUM(first:N-1)`, không range cố định, thêm/bớt dòng recalc đúng, fixture legacy normalize, template hash không đổi |
| CSV settings backend | `settings_csv_integration.rs`, unit `settings_csv.rs`, `legacy_config_integration.rs` | UTF-8 BOM/header/bắt buộc/trùng/date lỗi; import lỗi giữ file cũ; import thành công thay thế toàn bộ atomic; export không ghi đè; đọc JSON v1/v2 |
| CRUD holiday | unit `holiday_store.rs`, integration settings | list/add/update/delete validate + atomic, file hỏng không ghi đè |
| Constants/guard | `constants_guard_integration.rs`, `tests/unit/constants/ui.test.ts` | Không hardcode header/tên file/chuỗi nghiệp vụ ngoài constants; error code mới có message |
| Performance | `performance_integration.rs` | Import/tổng hợp 10 nhân sự × 3 file < 2s; export hoàn tất |

## 6. Tài liệu tham chiếu

- Đặc tả 002: [spec.md](./spec.md)
- Hiến pháp: [constitution.md](../../.specify/memory/constitution.md)
- Kế hoạch: [plan.md](./plan.md)
- Nghiên cứu: [research.md](./research.md)
- Mô hình dữ liệu: [data-model.md](./data-model.md)
- Hợp đồng: [contracts/tauri-commands.md](./contracts/tauri-commands.md), [contracts/settings-csv-contract.md](./contracts/settings-csv-contract.md), [contracts/excel-output-contract.md](./contracts/excel-output-contract.md)
- Tài liệu nền 001 (chỉ tham chiếu, không sửa): `specs/001-timelog-excel-report/`
