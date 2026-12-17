import type {
  AppErrorCode,
  FileStatus,
  WarningCode,
} from '@/models/generated/bindings';

export const APP_TITLE = 'WorkLog';

export const UI_MESSAGES = {
  scaffoldReady: 'Khung ứng dụng đã sẵn sàng.',
  loading: 'Đang tải...',
  empty: 'Chưa có dữ liệu.',
  processing: 'Đang xử lý...',
  errorTitle: 'Đã xảy ra lỗi',
  confirmTitle: 'Xác nhận',
  confirm: 'Xác nhận',
  cancel: 'Hủy',
  close: 'Đóng',
  retry: 'Thử lại',
  dismiss: 'Bỏ qua',
  timelogPageTitle: 'Tổng hợp Timelog',
  timelogPagePlaceholder: 'Trang nạp và tổng hợp file timelog CSV sẽ được hoàn thiện ở bước tiếp theo.',
  employeesPageTitle: 'Quản lý nhân sự',
  employeesPagePlaceholder:
    'Trang ánh xạ tên viết tắt, tên thật và vai trò nhân sự sẽ được hoàn thiện ở bước tiếp theo.',
  exportPageTitle: 'Xuất báo cáo Excel',
  exportPagePlaceholder:
    'Trang cấu hình kỳ báo cáo và xuất file Excel theo mẫu sẽ được hoàn thiện ở bước tiếp theo.',
  noDataTitle: 'Không có dữ liệu',
  noDataDescription: 'Hãy thêm dữ liệu hoặc thay đổi bộ lọc để xem kết quả.',
} as const;

export const FILE_STATUS_LABELS: Record<FileStatus, string> = {
  OK: 'Thành công',
  WITH_WARNINGS: 'Có cảnh báo',
  FAILED: 'Lỗi',
};

export const REPORT_STATUS_LABELS = {
  warning: 'Cảnh báo',
  caution: 'Lưu ý',
  good: 'Tốt',
} as const;

/**
 * Thông điệp tiếng Việt cho mọi mã lỗi nghiệp vụ trả về từ backend.
 * Khóa được ràng buộc kiểu theo `AppErrorCode` sinh từ Rust.
 */
export const APP_ERROR_MESSAGES: Record<AppErrorCode, string> = {
  CSV_READ_FAILED: 'Không thể đọc tệp CSV. Vui lòng kiểm tra tệp và thử lại.',
  CSV_MISSING_COLUMNS:
    'Tệp CSV thiếu một hoặc nhiều cột bắt buộc (Date, User, Issue, Comment, Hours).',
  MAPPING_INVALID: 'Danh sách ánh xạ nhân sự không hợp lệ. Vui lòng kiểm tra lại.',
  CONFIG_IO_ERROR: 'Không thể đọc hoặc ghi tệp cấu hình. Vui lòng thử lại.',
  HOLIDAY_CONFIG_INVALID: 'Danh sách ngày lễ không hợp lệ. Vui lòng kiểm tra định dạng ngày.',
  INVALID_REPORT_CONFIG: 'Cấu hình báo cáo không hợp lệ. Vui lòng kiểm tra kỳ báo cáo.',
  TEMPLATE_NOT_FOUND: 'Không tìm thấy tệp mẫu Excel. Vui lòng kiểm tra lại đường dẫn.',
  TEMPLATE_INVALID: 'Tệp mẫu Excel không hợp lệ hoặc thiếu cấu trúc bắt buộc.',
  NO_EMPLOYEES_IN_PERIOD: 'Không có nhân sự nào có dữ liệu hợp lệ trong kỳ báo cáo.',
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
