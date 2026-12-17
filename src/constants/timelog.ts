/**
 * Nhãn và thông điệp cho trang Timelog (toolbar, khoảng ngày, carousel
 * nhân sự, bảng tổng hợp). Không chứa tọa độ Excel hay tên sheet nghiệp vụ.
 */
export const TIMELOG_MESSAGES = {
  toolbarLabel: 'Thanh công cụ Timelog',
  importCsv: 'Chọn tệp CSV',
  dropCsvHint: 'hoặc kéo thả tệp CSV vào cửa sổ',
  dateRangeLabel: 'Khoảng ngày báo cáo',
  dateStartLabel: 'Từ ngày',
  dateEndLabel: 'Đến ngày',
  dateStartRequired: 'Từ ngày là bắt buộc.',
  dateEndRequired: 'Đến ngày là bắt buộc.',
  dateStartInvalid: 'Từ ngày không hợp lệ (định dạng YYYY-MM-DD).',
  dateEndInvalid: 'Đến ngày không hợp lệ (định dạng YYYY-MM-DD).',
  dateRangeReversed:
    'Ngày bắt đầu phải nhỏ hơn hoặc bằng ngày kết thúc.',
  dateRangeInvalidSummary: 'Khoảng ngày báo cáo không hợp lệ.',
  dateRangeReadySummary: 'Khoảng ngày báo cáo đã hợp lệ.',
  exportDisabledNoFiles: 'Chọn ít nhất một tệp CSV để xuất báo cáo.',
  exportDisabledNoPersonnel:
    'Cần ít nhất một nhân sự trong phiên để xuất báo cáo.',
  exportDisabledInvalidDateRange:
    'Nhập khoảng ngày hợp lệ trước khi xuất báo cáo.',
  exportDisabledBusy: 'Đang xử lý, vui lòng đợi trước khi xuất báo cáo.',
  exportReadyHint: 'Sẵn sàng xuất báo cáo cho khoảng ngày đã chọn.',
  personnelCarouselLabel: 'Danh sách nhân sự trong phiên',
  personnelPrevious: 'Nhân sự trước',
  personnelNext: 'Nhân sự tiếp theo',
  personnelTabsLabel: 'Chọn nhân sự để xem tổng hợp',
  personnelEmpty: 'Nạp tệp CSV để bắt đầu chọn và xem tổng hợp.',
  personnelCount: (count: number) => `${count} nhân sự`,
  deleteUserLabel: (user: string) => `Xóa ${user}`,
  deleteUserTitle: 'Xóa nhân sự khỏi phiên',
  deleteUserConfirm: 'Xóa khỏi phiên',
  deleteUserMessage: (user: string) =>
    `Bạn có chắc chắn muốn xóa nhân sự "${user}" khỏi phiên làm việc hiện tại? Dữ liệu CSV gốc và mapping không bị thay đổi.`,
  tableEmptyNoPersonnel: 'Chưa có dữ liệu nhân sự trong phiên.',
  tableEmptyForUser: 'Chưa có dữ liệu cho nhân sự đã chọn.',
  tableEmptyForRange:
    'Nhân sự này không có giờ làm trong khoảng ngày đã chọn. Báo cáo vẫn xuất đủ các ngày.',
  loadingPersonnel: 'Đang tải nhân sự...',
  loadingFiles: 'Đang tải danh sách tệp...',
  fileStats: (rowCount: number, validRowCount: number, warningCount: number) =>
    `${rowCount} dòng • ${validRowCount} hợp lệ • ${warningCount} cảnh báo`,
  deleteFileLabel: (fileName: string) => `Xóa ${fileName}`,
  deleteFileButton: 'Xóa',
  removeFileMessage: (fileName: string) =>
    `Bạn có chắc chắn muốn xóa tệp ${fileName} khỏi phiên làm việc?`,
  warningLineColumn: (line: number, field?: string) =>
    field ? `Dòng ${line} • Cột ${field}` : `Dòng ${line}`,
  exportResultLine: (line: number) => `• Dòng ${line}`,
  noCommentLabel: 'Không có ghi chú',
  pageDescription:
    'Nạp tệp CSV, chọn khoảng ngày báo cáo, chọn nhân sự và xuất báo cáo Excel.',
  fileListScrollLabel: 'Danh sách tệp CSV có thể cuộn',
} as const;
