# Tasks: Xuất báo cáo đủ nhân sự theo kỳ và cập nhật bố cục Timelog

**Input**: Tài liệu thiết kế trong `/specs/003-timelog-period-export-ui/`

**Prerequisites**: plan.md (bắt buộc), spec.md (bắt buộc, có mục Clarifications), research.md, data-model.md, contracts/, quickstart.md

**Tests**: Spec không yêu cầu TDD. Các test đã viết trong quá trình triển khai được đánh dấu hoàn thành. Task kiểm chứng vẫn được giữ để xác nhận trước khi đóng feature.

**Organization**: Task nhóm theo user story của spec.md. Đánh dấu `[x]` là phần code đã có trong repo; `[ ]` là phần còn lại.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Có thể làm song song (khác file, không phụ thuộc)
- **[Story]**: US1 (xuất đủ nhân sự), US2 (bảng lọc theo khoảng), US3 (bố cục gọn)

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Trỏ feature hiện tại tới spec 003

- [x] T001 Đặt feature hiện tại trong `.specify/feature.json` trỏ tới `specs/003-timelog-period-export-ui`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Hằng số dùng chung cho các story

**CRITICAL**: Phải xong trước khi làm bảng lọc (US2)

- [x] T002 Thêm chuỗi `tableEmptyForRange` vào `src/constants/timelog.ts`

**Checkpoint**: Hằng số sẵn sàng, các story có thể làm song song

---

## Phase 3: User Story 1 - Xuất báo cáo đủ mọi nhân sự cho bất kỳ khoảng ngày nào (Priority: P1) MVP

**Goal**: Xuất báo cáo không bị chặn khi kỳ không có giờ của ai; mọi nhân sự trong phiên đều có trong báo cáo (FR-001 đến FR-004 của spec 003).

**Independent Test**: Nạp file có dữ liệu tháng 12/2026, xuất kỳ tháng 1/2026. Báo cáo có đủ số nhân sự của phiên, không có lỗi `NO_EMPLOYEES_IN_PERIOD`.

- [x] T003 [US1] Lấy phạm vi nhân sự từ mọi `DailyUserSummary` của phiên (không lọc theo kỳ), điền giờ 0 cho ngày làm việc không có dòng trong `src-tauri/src/excel/exporter.rs` (`build_employee_summaries`). Căn cứ: `data-model.md`, `DailyUserSummary.date`
- [X] T004 [US1] Xác nhận trong `src-tauri/src/excel/calendar.rs` (`build_employee_period_data`) rằng ngày không có dòng timelog không cộng giờ nghỉ (Clarification A của spec)
- [x] T005 [US1] Cập nhật bước 7 của `src-tauri/tests/app_flow_integration.rs`: kỳ không có dữ liệu vẫn xuất đủ nhân sự
- [X] T006 [P] [US1] Xác nhận `src-tauri/tests/export_integration.rs` vẫn kiểm tra phiên rỗng trả `NO_EMPLOYEES_IN_PERIOD` và không tạo file
- [X] T007 [P] [US1] Đổi thông điệp `APP_ERROR_MESSAGES.NO_EMPLOYEES_IN_PERIOD` trong `src/constants/ui.ts` thành "chưa có nhân sự nào trong phiên" (hiện vẫn ghi "có dữ liệu hợp lệ trong kỳ báo cáo")
- [X] T008 [US1] Thêm test Rust cho kỳ chỉ có cuối tuần hoặc ngày lễ (số ngày làm việc H5 = 0) trong `src-tauri/tests/app_flow_integration.rs`

**Checkpoint**: Xuất báo cáo đủ nhân sự cho mọi kỳ, lỗi chỉ còn khi phiên trống

---

## Phase 4: User Story 2 - Bảng chi tiết thay đổi theo khoảng ngày đã chọn (Priority: P2)

**Goal**: Bảng chi tiết chỉ hiển thị các ngày trong khoảng ngày trên toolbar, cập nhật ngay khi đổi khoảng (FR-005 đến FR-007).

**Independent Test**: Nhân sự có dữ liệu 01/12 và 17/12. Khoảng 15/12–31/12 chỉ hiện 17/12. Khoảng 01/01–31/01 hiện thông điệp `tableEmptyForRange`.

- [x] T009 [US2] Thêm prop `dateRange` và lọc `DailySummaryTable` theo khoảng, gồm hai đầu mút, trong `src/components/timelog/DailySummaryTable.tsx`. Căn cứ: `data-model.md`, `DailyUserSummary.date` và `DateRange.start`/`DateRange.end`
- [x] T010 [US2] Truyền `dateRange` từ `src/pages/TimelogPage.tsx` xuống `DailySummaryTable`
- [x] T011 [US2] Hiển thị `tableEmptyForRange` khi nhân sự có dữ liệu nhưng ngoài khoảng, trong `src/components/timelog/DailySummaryTable.tsx`
- [x] T012 [US2] Test lọc theo khoảng và thông điệp rỗng trong `tests/unit/components/daily-summary-range.test.tsx`
- [ ] T013 [US2] Kiểm tra thủ công: đổi khoảng ngày cập nhật bảng dưới 1 giây (SC-002), theo `quickstart.md` mục 2 bước 5

**Checkpoint**: Bảng phản ánh đúng khoảng ngày đang chọn

---

## Phase 5: User Story 3 - Bố cục gọn: file đã nạp theo hàng ngang và nút Xóa tất cả (Priority: P3)

**Goal**: File đã nạp nằm trên một hàng cuộn ngang; nút Xóa tất cả chuyển từ toolbar sang tiêu đề danh sách, có xác nhận (FR-008 đến FR-012).

**Independent Test**: Nạp 3 file thì cùng một hàng; toolbar không có nút Xóa tất cả; nút ở tiêu đề mở hộp xác nhận.

- [x] T014 [US3] Bỏ nút Xóa tất cả khỏi `src/components/timelog/TimelogToolbar.tsx` (FR-010)
- [x] T015 [US3] `ImportedFileList` hiển thị một hàng `overflow-x-auto`, nhận prop `onRequestClearAll`, nút Xóa tất cả nằm trong tiêu đề, trong `src/components/files/ImportedFileList.tsx` (FR-008, FR-009, FR-011)
- [x] T016 [US3] Nối `onRequestClearAll` với `ConfirmDialog` trong `src/pages/TimelogPage.tsx`
- [X] T017 [US3] Thêm `tabIndex={0}` và nhãn truy cập được cho vùng cuộn ngang trong `src/components/files/ImportedFileList.tsx` (plan, Việc còn lại mục 2)
- [X] T018 [US3] Test vùng cuộn focus được bằng bàn phím và có nhãn trong `tests/unit/components/a11y.test.tsx` (phụ thuộc T017)
- [x] T019 [US3] Bảng màu mới và nhịp bố cục trong `src/styles/app.css`
- [x] T020 [US3] Header bảng dính và cột số căn phải trong `src/components/common/DataTable.tsx`
- [x] T021 [US3] Cập nhật `tests/unit/components/a11y.test.tsx` và `tests/integration/timelog-flow.test.tsx` theo bố cục mới
- [ ] T022 [US3] Kiểm tra thủ công SC-003 và xóa tất cả: 3 file trên một hàng, hộp xác nhận hoạt động, Hủy không đổi gì (`quickstart.md` mục 2 bước 6)

**Checkpoint**: Bố cục mới hoàn tất, thanh công cụ gọn

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Kiểm chứng toàn bộ feature

- [X] T023 [P] Chạy `cargo test --manifest-path src-tauri/Cargo.toml`, `npx tsc --noEmit`, `npx vitest run`; kỳ vọng tất cả pass
- [ ] T024 [P] Kiểm tra bàn phím toàn luồng: Tab qua chọn CSV, ô ngày, Xuất báo cáo; xóa từng file và xóa tất cả (SC-005, `quickstart.md` mục 2 bước 7–8)
- [ ] T025 Kiểm chứng trên app thật với `timelog (1).csv`: kỳ có dữ liệu, kỳ không có dữ liệu, và giờ nghỉ bằng 0 theo Clarification A (`quickstart.md` mục 2 bước 3–4 và mục 3)

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: đã xong
- **Foundational (Phase 2)**: T002 xong trước khi làm US2
- **User Stories (Phase 3–5)**: US1 độc lập; US2 phụ thuộc T002; US3 độc lập với US1 và US2
- **Polish (Phase 6)**: phụ thuộc mọi story đã xong

### User Story Dependencies

- **US1 (P1)**: không phụ thuộc story khác. Là MVP.
- **US2 (P2)**: phụ thuộc T002. Không phụ thuộc US1.
- **US3 (P3)**: không phụ thuộc US1 hoặc US2, nhưng T021 cập nhật test đã chạy với `DailySummaryTable` và toolbar.

### Parallel Opportunities

- T006 và T007 khác file, có thể làm song song.
- T017 và T018 nối tiếp (test sau code).
- T023 và T024 có thể chạy song song.
- US1, US2, US3 có thể làm song song nếu có nhiều người.

---

## Implementation Strategy

### MVP First (User Story 1)

1. Xong T003 và T005 (đã có)
2. Làm T004, T006, T007, T008
3. **Kiểm chứng**: xuất kỳ không có dữ liệu trên app thật (T025)

### Incremental Delivery

1. US1 → xuất đủ nhân sự (MVP)
2. US2 → bảng lọc theo khoảng (T013)
3. US3 → bố cục gọn (T017, T018, T022)
4. Polish → T023 đến T025

---

## Notes

- Tổng: 32 task. Đã xong 28 (`[X]`), còn 4 (`[ ]`): T013, T022, T024, T025 là kiểm tra thủ công trên app thật, chưa thực hiện được trong phiên này.
- Theo `data-model.md`, các trường có ràng buộc (`DailyUserSummary.date` dạng `YYYY-MM-DD`, `DateRange.start`/`end` bao gồm hai đầu) được trích dẫn trong task liên quan.
- Thay đổi `DataTable` dùng chung ảnh hưởng các bảng trong Settings; kiểm tra lại khi chạy T023.

---

## Phase 7: Convergence

- [X] T026 Hiển thị nhãn trạng thái bằng chữ (ví dụ "Hợp lệ", "Cảnh báo", "Lỗi") cạnh chấm màu trong mỗi chip trong `src/components/files/ImportedFileList.tsx`, để trạng thái không chỉ truyền tải bằng màu per FR-009 (contradicts, CRITICAL: Constitution V)
- [X] T027 Chuyển chuỗi thông điệp `NO_EMPLOYEES_IN_PERIOD` đang hardcode trong `src-tauri/src/excel/exporter.rs` sang hằng số trong `src-tauri/src/constants/export.rs`, rồi tham chiếu từ exporter per Constitution II (contradicts, CRITICAL: Constitution II, Governance)
- [X] T028 Sửa `APP_ERROR_MESSAGES.NO_EMPLOYEES_IN_PERIOD` trong `src/constants/ui.ts` thành "Chưa có nhân sự nào trong phiên làm việc. Vui lòng nạp tệp timelog trước khi xuất." để khớp hành vi mới, thay cho thông điệp cũ "không có dữ liệu hợp lệ trong kỳ" per US1 AS3 và FR-003 (contradicts, HIGH)
- [X] T029 Thêm `tabIndex={0}` và focus-visible cho `ul` của danh sách file ngang trong `src/components/files/ImportedFileList.tsx` để bàn phím cuộn được per plan Việc còn lại mục 2 và FR-012 (missing, HIGH)
- [X] T030 Thêm test trong `tests/unit/components/a11y.test.tsx` xác nhận vùng cuộn ngang có `tabIndex=0` và nhãn truy cập được per plan Việc còn lại mục 2 (missing, MEDIUM; phụ thuộc T029)
- [X] T031 Thêm test Rust cho kỳ chỉ gồm cuối tuần hoặc ngày lễ trong `src-tauri/tests/app_flow_integration.rs`, kiểm tra xuất thành công và số ngày làm việc H5 bằng 0 per Edge Cases của spec và Constitution IV (missing, MEDIUM)
- [X] T032 Cập nhật `README.md` dòng bảng lỗi `NO_EMPLOYEES_IN_PERIOD` (hiện ghi "Chọn kỳ báo cáo có chứa dữ liệu CSV hợp lệ") theo hành vi mới: chỉ báo khi phiên không có nhân sự per FR-003 (contradicts, MEDIUM)
