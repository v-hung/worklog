import type {
  AppErrorCode,
  FileStatus,
  WarningCode,
} from '@/models/generated/bindings';

export const APP_TITLE = 'WorkLog';

export const UI_MESSAGES = {
  navigationLabel: 'Điều hướng chính',
  loading: 'Đang tải...',
  empty: 'Chưa có dữ liệu.',
  processing: 'Đang xử lý...',
  errorTitle: 'Đã xảy ra lỗi',
  layoutErrorDescription:
    'Đã xảy ra lỗi khi hiển thị trang. Vui lòng tải lại ứng dụng.',
  confirmTitle: 'Xác nhận',
  confirm: 'Xác nhận',
  cancel: 'Hủy',
  close: 'Đóng',
  dismiss: 'Bỏ qua',
  timelogPageTitle: 'Tổng hợp giờ làm',
  timelogEmptyDescription:
    'Chọn hoặc kéo thả một hay nhiều tệp timelog.csv để bắt đầu tổng hợp giờ làm theo nhân sự/ngày.',
  employeesPageTitle: 'Quản lý nhân sự',
  exportPageTitle: 'Xuất báo cáo Excel',
  noDataTitle: 'Không có dữ liệu',
  noDataDescription: 'Hãy thêm dữ liệu hoặc thay đổi bộ lọc để xem kết quả.',
  chooseCsvFiles: 'Chọn tệp CSV',
  dropCsvHint: 'hoặc kéo thả tệp CSV vào cửa sổ',
  importedFilesTitle: 'Tệp đã nạp',
  warningsTitle: 'Cảnh báo',
  summaryTitle: 'Tổng hợp theo nhân sự/ngày',
  summaryColumnDate: 'Ngày',
  summaryColumnMainWork: 'Công việc chính',
  summaryColumnSupport: 'Hỗ trợ',
  summaryColumnWaiting: 'Chờ việc',
  summaryColumnOvertime: 'Tăng ca',
  summaryColumnTotal: 'Tổng giờ',
  summaryColumnComments: 'Ghi chú',
  removeFileTitle: 'Xóa tệp CSV',
  removeFileConfirm: 'Xóa',
  clearFilesTitle: 'Xóa tất cả tệp CSV',
  clearFilesAll: 'Xóa tất cả',
  confirmClearFilesMessage:
    'Bạn có chắc chắn muốn xóa toàn bộ tệp CSV khỏi phiên làm việc?',
  reportYearLabel: 'Năm',
  employeeShortName: 'Tên viết tắt',
  employeeFullName: 'Tên thật',
  employeeRole: 'Vai trò',
  employeeShortNamePlaceholder: 'Ví dụ: HungNV',
  employeeFullNamePlaceholder: 'Ví dụ: Nguyen Viet Hung',
  employeeRolePlaceholder: 'Ví dụ: SE (có thể để trống)',
  edit: 'Sửa',
  remove: 'Xóa',
  save: 'Lưu',
  saving: 'Đang lưu...',
  saveMappings: 'Lưu danh sách',
  employeeTableIndex: 'STT',
  employeeTableActions: 'Thao tác',
  fieldErrorsTitle: 'Lỗi dữ liệu nhân sự',
  previewCalendar: 'Xem trước lịch',
  previewing: 'Đang xem trước...',
  exportReport: 'Xuất báo cáo',
  exporting: 'Đang xuất...',
  holidayDateLabel: 'Ngày lễ (YYYY-MM-DD)',
  datePlaceholder: 'Chọn ngày',
  addHoliday: 'Thêm ngày lễ',
  removeHoliday: 'Xóa ngày lễ',
  saveHolidays: 'Lưu ngày lễ',
  holidaysSaved: 'Đã lưu cấu hình ngày lễ.',
  exportFolderDialogTitle: 'Chọn thư mục lưu báo cáo',
  exportSuccessTitle: 'Tải báo cáo thành công',
  exportSuccessMessage: 'Tệp đã được lưu tại:',
  openExportedFile: 'Mở tệp báo cáo',
  openExportFailed: 'Không thể mở tệp báo cáo. Hãy mở thủ công bằng đường dẫn trên.',
  reportNoConfig: 'Chưa tải được cấu hình báo cáo.',
  unsavedChanges: 'Có thay đổi chưa được lưu.',
  csvErrorsTitle: 'Lỗi dữ liệu CSV',
} as const;

export const SUMMARY_RECORDS_COUNT = (count: number): string =>
  `${count} bản ghi`;

export const REPORT_VALIDATION_MESSAGES = {
  yearRange: 'Năm báo cáo phải trong khoảng 2000..9999.',
  monthRange: 'Tháng báo cáo phải trong khoảng 1..12.',
  periodStartInvalid: 'Ngày bắt đầu kỳ không hợp lệ.',
  periodEndInvalid: 'Ngày kết thúc kỳ không hợp lệ.',
  periodReversed: 'Ngày bắt đầu kỳ phải nhỏ hơn hoặc bằng ngày kết thúc.',
  standardDailyHoursPositive: 'Giờ chuẩn/ngày phải là số lớn hơn 0.',
  holidayDateInvalid: (value: string) => `Ngày lễ không hợp lệ: ${value}`,
  outputDirRequired: 'Thư mục đích không được để trống.',
} as const;

export const FILE_STATUS_LABELS: Record<FileStatus, string> = {
  OK: 'Thành công',
  WITH_WARNINGS: 'Có cảnh báo',
  FAILED: 'Lỗi',
};

/**
 * Thông điệp tiếng Việt cho mọi mã lỗi nghiệp vụ trả về từ backend.
 * Khóa được ràng buộc kiểu theo `AppErrorCode` sinh từ Rust.
 */
export const APP_ERROR_MESSAGES: Record<AppErrorCode, string> = {
  CSV_READ_FAILED: 'Không thể đọc tệp CSV. Vui lòng kiểm tra tệp và thử lại.',
  CSV_MISSING_COLUMNS:
    'Tệp CSV thiếu một hoặc nhiều cột bắt buộc (Date, User, Issue, Comment, Hours).',
  CSV_IMPORT_INVALID:
    'Tệp CSV cấu hình không hợp lệ. Vui lòng kiểm tra lỗi theo dòng và cột rồi thử lại.',
  CSV_EXPORT_FAILED:
    'Không thể ghi tệp CSV cấu hình. Vui lòng kiểm tra thư mục đích và thử lại.',
  MAPPING_INVALID: 'Danh sách ánh xạ nhân sự không hợp lệ. Vui lòng kiểm tra lại.',
  CONFIG_IO_ERROR: 'Không thể đọc hoặc ghi tệp cấu hình. Vui lòng thử lại.',
  HOLIDAY_CONFIG_INVALID: 'Danh sách ngày lễ không hợp lệ. Vui lòng kiểm tra định dạng ngày.',
  INVALID_REPORT_CONFIG: 'Cấu hình báo cáo không hợp lệ. Vui lòng kiểm tra kỳ báo cáo.',
  TEMPLATE_NOT_FOUND: 'Không tìm thấy tệp mẫu Excel. Vui lòng kiểm tra lại đường dẫn.',
  TEMPLATE_INVALID: 'Tệp mẫu Excel không hợp lệ hoặc thiếu cấu trúc bắt buộc.',
  NO_EMPLOYEES_IN_PERIOD: 'Chưa có nhân sự nào trong phiên làm việc. Vui lòng nạp tệp timelog trước khi xuất.',
  OUTPUT_DIR_NOT_WRITABLE:
    'Không thể ghi vào thư mục đích. Vui lòng chọn thư mục khác.',
  OUTPUT_WRITE_FAILED: 'Không thể ghi tệp báo cáo. Vui lòng thử lại.',
  FORMULA_UNSUPPORTED: 'Tệp mẫu chứa công thức không được hỗ trợ.',
  RECALCULATION_FAILED: 'Không thể tính lại công thức trong báo cáo.',
  SHEET_NAME_INVALID: 'Tên sheet không hợp lệ theo quy tắc của Excel.',
  FILE_NOT_FOUND: 'Không tìm thấy tệp trong phiên làm việc hiện tại.',
  INTERNAL_ERROR: 'Đã xảy ra lỗi nội bộ. Vui lòng thử lại.',
};

/**
 * Mẫu hiển thị chi tiết lỗi `CsvRowError` khi import CSV cấu hình.
 * `{line}` là số dòng 1-based (tính cả header); `line = 0` là lỗi mức tệp.
 */
export const CSV_ROW_ERROR_FORMATS = {
  withColumn: 'Dòng {line}, cột {column}: {reason}',
  withoutColumn: 'Dòng {line}: {reason}',
  fileLevel: 'Tệp: {reason}',
} as const;

/**
 * Thông điệp tiếng Việt cho mọi mã cảnh báo dòng/tệp.
 */
export const WARNING_MESSAGES: Record<WarningCode, string> = {
  CSV_READ_ERROR: 'Không thể đọc nội dung tệp CSV.',
  CSV_MISSING_COLUMNS: 'Tệp CSV thiếu cột bắt buộc.',
  CSV_INVALID_ENCODING: 'Mã hóa ký tự của tệp CSV không hợp lệ.',
  CSV_INVALID_DATE: 'Giá trị ngày trong dòng không hợp lệ.',
  CSV_INVALID_HOURS: 'Giá trị giờ trong dòng không hợp lệ.',
  CSV_UNKNOWN_ISSUE_CATEGORY: 'Loại công việc trong dòng không thuộc 4 loại quy định.',
  CSV_MISSING_TASK_CODE: 'Mã công việc trong cột Issue bị thiếu.',
  CSV_EMPTY_USER: 'Tên nhân sự trong dòng bị trống.',
  UNMAPPED_EMPLOYEE: 'Nhân sự chưa có trong danh sách ánh xạ; đã dùng tên tạm.',
  SHORT_NAME_COLLISION: 'Tên viết tắt bị trùng; đã thêm hậu tố để tránh xung đột.',
};
