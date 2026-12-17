# Implementation Plan: Xuất báo cáo đủ nhân sự theo kỳ và cập nhật bố cục Timelog

**Branch**: `003-timelog-period-export-ui` | **Date**: 2026-12-18 | **Spec**: [spec.md](./spec.md)

**Note**: Kế hoạch này là thay đổi bổ sung cho [spec 002](../002-ui-settings-excel-upgrade/spec.md). Không sửa spec 002 và không sửa 001. Tài liệu tuân thủ [constitution.md](../../.specify/memory/constitution.md) v1.3.0.

## Summary

Bốn thay đổi trên màn hình `/timelog` và luồng xuất Excel, theo [spec.md](./spec.md):

1. **Xuất đủ nhân sự theo kỳ (FR-001 đến FR-004)**: mọi nhân sự trong phiên được đưa vào báo cáo, kể cả khi kỳ không có giờ làm của họ. Ngày không có dòng timelog được điền 0 và **không** tính giờ nghỉ (Clarification A). Lỗi `NO_EMPLOYEES_IN_PERIOD` chỉ còn khi phiên không có nhân sự.
2. **Bảng chi tiết lọc theo khoảng ngày (FR-005 đến FR-007)**: lọc phía frontend trên dữ liệu tổng hợp đã có, không gọi lại backend.
3. **Danh sách file ngang + Xóa tất cả (FR-008, FR-009, FR-011)**: chip file trên một hàng cuộn ngang; nút Xóa tất cả nằm ở tiêu đề danh sách và đi qua `ConfirmDialog`.
4. **Bỏ Xóa tất cả khỏi toolbar (FR-010)**.

Phần lớn code đã được viết trong các bước trước. Plan này ghi lại thiết kế đã chọn, kiểm tra tuân thủ, và liệt kê việc còn lại (xem mục Việc còn lại).

## Technical Context

**Language/Version**: Rust stable (edition 2021, Tauri v2) + TypeScript 5.7 / React 19 (Vite) + Tailwind CSS v4 + shadcn/ui.

**Primary Dependencies**: không thêm dependency mới. Dùng lại `umya-spreadsheet`, `chrono`, `tauri`, `react-router-dom`, `lucide-react`, `radix-ui`, `vitest`, `@testing-library/react`.

**Storage**: không đổi. Phiên timelog trong bộ nhớ (`AppState.session`), cấu hình trong `app_config_dir()`, template Excel chỉ đọc.

**Testing**: `cargo test` (unit + `src-tauri/tests/`), `vitest` (`tests/unit`, `tests/integration`), `tsc --noEmit`.

**Target Platform**: Desktop offline Windows 10/11 (WebView2).

**Project Type**: Desktop app hai tầng (`src/` frontend + `src-tauri/` backend).

**Performance Goals**: đổi khoảng ngày cập nhật bảng dưới 1 giây (SC-002); xuất Excel vẫn trong vài giây như 002.

**Constraints**:
- Không gọi IPC mới để lọc theo ngày; khoảng ngày là state UI.
- Danh sách file cuộn ngang không làm tăng chiều cao trang (FR-008).
- Không gây ghi đè file xuất (constitution III).

**Scale/Scope**: hàng chục nhân sự, đến 40 file CSV trên một hàng cuộn, kỳ từ 1 ngày đến vài tháng.

## Constitution Check

*Đánh giá trước Phase 0 và sau Phase 1 theo constitution v1.3.0.*

| Nguyên tắc | Kiểm tra | Kết quả |
|------------|----------|---------|
| I. Tauri + React, xử lý nặng ở Rust | Xuất đủ nhân sự nằm trong `excel/exporter.rs` (Rust). Lọc bảng theo ngày chỉ là hiển thị, không phải xử lý nặng | Đạt |
| I. Điều hướng 2 màn hình, giữ state phiên | Không thêm route. State `dateRange` đã nằm trong `TimelogSessionContext` | Đạt |
| II. Hằng số tập trung | Chuỗi mới (`tableEmptyForRange`) nằm trong `src/constants/timelog.ts`. Chưa có chuỗi mới ở Rust ngoài thông điệp lỗi (xem Việc còn lại) | Đạt, có ngoại lệ ghi nhận ở dưới |
| III. Không ghi đè file xuất | Không đổi `publish_unique_file`; test `export_second_time_gets_suffix…` vẫn pass | Đạt |
| IV. Test cho tính toán và xuất | Có test cho xuất đủ nhân sự (`app_flow_integration` bước 7), test lọc bảng theo khoảng (`daily-summary-range.test.tsx`), test tab order và overflow ngang | Đạt |
| IV. Toàn bộ test pass | `cargo test` pass, `npm test` 124/124 pass, `tsc` pass | Đạt |
| V. UI/UX accessible, xóa có xác nhận | Nút Xóa tất cả đi qua `ConfirmDialog`; nút xóa từng chip có `aria-label`; không có swipe-to-delete. Danh sách cuộn ngang cần tiêu điểm bàn phím (xem Việc còn lại) | Đạt có điều kiện |
| VI. Cấu hình CSV atomic | Không thay đổi phạm vi này | Không áp dụng |
| Ràng buộc: chỉ `/timelog` và `/settings` | Không thêm trang | Đạt |
| Ràng buộc: bảng luôn hiển thị | Bảng vẫn hiển thị và chỉ đổi dòng | Đạt |

**Ngoại lệ ghi nhận**: thông điệp lỗi `NO_EMPLOYEES_IN_PERIOD` trong `exporter.rs` là chuỗi tiếng Việt viết trực tiếp, cùng kiểu với các thông điệp lỗi khác trong module này. Frontend hiển thị thông điệp từ `APP_ERROR_MESSAGES` (không phải thông điệp Rust), nên ngoại lệ không ảnh hưởng hiển thị. Không cần phê duyệt riêng; nếu muốn tuân thủ tuyệt đối, chuyển thông điệp sang module constant của Rust.

**Gate**: Đạt. Không có vi phạm cần biện minh trong Complexity Tracking.

## Quyết định thiết kế

Chi tiết và lý do nằm trong [research.md](./research.md). Tóm tắt:

- **Phạm vi nhân sự xuất** lấy từ mọi `DailyUserSummary` của phiên, không lọc theo ngày. Sau đó chỉ lọc ngày khi dựng từng dòng ngày của kỳ.
- **Giờ nghỉ** giữ nguyên công thức của `calendar::build_employee_period_data`: chỉ ngày có dòng timelog mới được cộng giờ nghỉ.
- **Lọc bảng** là hàm thuần ở frontend, nhận `dateRange` làm prop.
- **Xóa tất cả** là prop `onRequestClearAll` của `ImportedFileList`, state xác nhận giữ trong `TimelogPage`.

## Project Structure

### Documentation (this feature)

```text
specs/003-timelog-period-export-ui/
├── spec.md                       # Spec (đã làm rõ, có mục Clarifications)
├── plan.md                       # File này
├── research.md                   # Phase 0
├── data-model.md                 # Phase 1
├── quickstart.md                 # Phase 1 (hướng dẫn kiểm chứng)
├── contracts/
│   ├── export-behavior.md        # Hành vi lệnh export_excel_report
│   └── timelog-ui-contract.md    # Props và hành vi UI của toolbar, danh sách file, bảng
├── checklists/requirements.md
└── tasks.md                      # Sẽ tạo bởi /speckit.tasks
```

### Source Code (repository root)

```text
src-tauri/
├── src/excel/exporter.rs          # build_employee_summaries: phạm vi nhân sự + điền 0 theo kỳ
├── tests/app_flow_integration.rs  # bước 7: kỳ không dữ liệu vẫn xuất đủ nhân sự
└── tests/export_integration.rs    # giữ nguyên: phiên rỗng vẫn trả NO_EMPLOYEES_IN_PERIOD

src/
├── components/files/ImportedFileList.tsx   # chip ngang, nút Xóa tất cả trong tiêu đề
├── components/timelog/TimelogToolbar.tsx   # bỏ nút Xóa tất cả, bố cục một dải
├── components/timelog/DailySummaryTable.tsx# prop dateRange, lọc và thông điệp riêng
├── components/common/DataTable.tsx         # tiêu đề cột dính, cột số căn phải
├── pages/TimelogPage.tsx                   # nối onRequestClearAll, truyền dateRange
├── constants/timelog.ts                    # tableEmptyForRange
└── styles/app.css                          # bảng màu và nhịp bố cục mới

tests/
├── unit/components/daily-summary-range.test.tsx  # mới
├── unit/components/a11y.test.tsx                  # cập nhật: danh sách ngang, nút Xóa tất cả
└── integration/timelog-flow.test.tsx              # cập nhật: thứ tự Tab
```

**Structure Decision**: giữ cấu trúc hiện có của 002 (`components/files`, `components/timelog`, `excel/`, `services/`). Không thêm module mới.

## Việc còn lại

Các mục này cần làm trước khi đóng feature (sẽ thành task trong `/speckit.tasks`):

1. **Thông điệp lỗi hiển thị** `NO_EMPLOYEES_IN_PERIOD` trong `src/constants/ui.ts` vẫn ghi "không có dữ liệu hợp lệ trong kỳ báo cáo", không còn đúng. Đổi thành "chưa có nhân sự nào trong phiên".
2. **Tiêu điểm bàn phím cho danh sách cuộn ngang**: `ul` có `overflow-x-auto` cần `tabIndex={0}` và nhãn để người dùng bàn phím cuộn được (WCAG scrollable region).
3. **Bảng chi tiết khi kỳ không có ngày làm việc** (chỉ cuối tuần hoặc toàn ngày lễ): kiểm tra thủ công xem bảng Excel có ổn không; hiện `write_timesheet` không có test cho trường hợp này.
4. **Kiểm tra trên app thật** với file CSV của người dùng: ảnh chụp trước đó dùng dữ liệu giả.
5. **Tài liệu hợp đồng**: cập nhật `specs/002-ui-settings-excel-upgrade/contracts/tauri-commands.md` mục liên quan là việc ngoài phạm vi 003 (spec 002 không sửa). Ghi nhận hành vi mới trong `contracts/export-behavior.md` của 003 thay thế.

## Complexity Tracking

Không có vi phạm cần biện minh.

## Completion Report

Plan đã tạo: `specs/003-timelog-period-export-ui/plan.md`, cùng `research.md`, `data-model.md`, `contracts/` và `quickstart.md` trong cùng thư mục.
