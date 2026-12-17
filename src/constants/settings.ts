/**
 * Nhãn, thông điệp và tên tệp gợi ý cho khu vực Settings.
 * Không chứa tọa độ Excel hay tên sheet nghiệp vụ.
 */
export const SETTINGS_MESSAGES = {
  pageTitle: 'Cài đặt',
  sidebarLabel: 'Điều hướng cài đặt',
  mappingTab: 'Mapping nhân sự',
  holidaysTab: 'Ngày nghỉ lễ',
  mappingPanelTitle: 'Mapping nhân sự',
  holidaysPanelTitle: 'Ngày nghỉ lễ',
  mappingPanelDescription:
    'Quản lý danh sách ánh xạ tên nhân sự dùng khi xuất báo cáo Excel.',
  holidaysPanelDescription:
    'Quản lý danh sách ngày nghỉ lễ áp dụng khi chọn kỳ báo cáo.',
  addMappingRow: 'Thêm dòng mapping',
  addHolidayRow: 'Thêm dòng ngày lễ',
  removeMappingRow: 'Xóa',
  removeHolidayRow: 'Xóa',
  mappingEmptyTitle: 'Chưa có ánh xạ nhân sự',
  mappingEmptyDescription:
    'Thêm dòng mới để nhập tên viết tắt, tên thật và vai trò, sau đó bấm Lưu.',
  holidaysEmptyTitle: 'Chưa có ngày nghỉ lễ',
  holidaysEmptyDescription:
    'Thêm dòng mới để nhập ngày và tên ngày lễ, sau đó bấm Lưu.',
  mappingTableLabel: 'Bảng mapping nhân sự',
  holidaysTableLabel: 'Bảng ngày nghỉ lễ',
  holidayDateLabel: 'Ngày lễ',
  holidayNameLabel: 'Tên ngày lễ',
  holidayDatePlaceholder: 'YYYY-MM-DD',
  holidayNamePlaceholder: 'Ví dụ: Tết Dương lịch',
  deleteMappingTitle: 'Xóa dòng mapping',
  deleteHolidayTitle: 'Xóa ngày lễ',
  deleteConfirm: 'Xóa',
  deleteMappingMessage: (label: string) =>
    `Bạn có chắc chắn muốn xóa dòng mapping "${label}" khỏi danh sách làm việc?`,
  deleteHolidayMessage: (label: string) =>
    `Bạn có chắc chắn muốn xóa ngày lễ "${label}" khỏi danh sách làm việc?`,
  unsavedChanges: 'Có thay đổi chưa được lưu.',
  csvTransferLabel: 'Xuất/Nhập CSV',
  exportCsv: 'Xuất CSV',
  importingCsv: 'Đang nhập CSV...',
  exportingCsv: 'Đang xuất CSV...',
  importCsv: 'Nhập CSV',
  exportCsvDialogTitle: 'Xuất CSV cấu hình',
  importCsvDialogTitle: 'Nhập CSV cấu hình',
  exportSuccess: 'Đã xuất CSV',
  importSuccess: 'Đã nhập CSV và thay thế toàn bộ danh sách.',
  mappingCsvFileName: 'employee_mappings.csv',
  holidaysCsvFileName: 'holidays.csv',
  mappingSaved: 'Đã lưu danh sách mapping nhân sự.',
  holidaysSaved: 'Đã lưu danh sách ngày nghỉ lễ.',
  mappingRowLabel: 'Dòng mapping',
  holidayRowLabel: 'Dòng ngày lễ',
  rowNumber: (index: number) => `dòng ${index + 1}`,
  formErrorsTitle: 'Vui lòng kiểm tra các lỗi sau',
  mappingSaving: 'Đang lưu mapping...',
  leaveTitle: 'Rời trang Cài đặt?',
  leaveMessage:
    'Có thay đổi chưa được lưu. Nếu rời trang, các thay đổi này sẽ bị mất.',
  leaveConfirm: 'Rời trang',
  leaveCancel: 'Ở lại',
  validation: {
    shortNameRequired: 'Tên viết tắt không được để trống.',
    shortNameTooLong: (maxLength: number) =>
      `Tên viết tắt vượt quá ${maxLength} ký tự cho phép của tên sheet.`,
    shortNameForbiddenChars:
      'Tên viết tắt chứa ký tự không hợp lệ cho tên sheet (\\ / ? * [ ] :).',
    shortNameQuotes:
      'Tên viết tắt không được bắt đầu hoặc kết thúc bằng dấu nháy đơn.',
    shortNameDuplicate: (firstIndex: number) =>
      `Tên viết tắt bị trùng với bản ghi ${firstIndex + 1} (không phân biệt hoa thường).`,
    fullNameRequired: 'Tên thật không được để trống.',
    holidayDateInvalid:
      'Ngày lễ phải theo định dạng YYYY-MM-DD và là ngày có thật.',
    holidayDateDuplicate: (firstIndex: number) =>
      `Ngày lễ bị trùng với bản ghi ${firstIndex + 1}.`,
    holidayNameRequired: 'Tên ngày lễ không được để trống.',
  },
} as const;
