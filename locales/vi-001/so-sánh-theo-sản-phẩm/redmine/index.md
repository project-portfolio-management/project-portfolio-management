# Quản lý danh mục dự án và Redmine

*Hai mô hình vấn đề có thể cấu hình và điểm khác nhau của chúng.*

**Cơ sở của phép so sánh.** Cột Redmine trong bảng dưới đây được kiểm tra vào ngày 5 tháng 11 năm 2026 dựa trên tài liệu của chính Redmine: [vai trò và quyền](https://www.redmine.org/projects/redmine/wiki/RedmineRoles), [thiết lập theo dõi vấn đề](https://www.redmine.org/projects/redmine/wiki/RedmineIssueTrackingSetup) và [cài đặt dự án](https://www.redmine.org/projects/redmine/wiki/RedmineProjectSettings). Redmine không được cài đặt hay chạy, và phần còn lại của trang này là mô tả chung. Các sản phẩm không được chấm điểm. Các phát biểu về dự án này dựa trên kho mã của nó.

## Giới thiệu về Redmine

Một công cụ theo dõi dự án mã nguồn mở lâu đời, có thể cấu hình, trong đó tổ chức định nghĩa loại vấn đề, trạng thái, trường tùy chỉnh và vai trò.

## Khi nào Redmine có thể phù hợp hơn

- Vai trò cần kiểm soát nhiều hơn các thao tác trên vấn đề, chẳng hạn ghi chú, người theo dõi, truy vấn đã lưu và những vấn đề mà thành viên được xem
- Thành viên dự án, không chỉ quản trị viên, cần quản lý thành viên và bộ theo dõi của dự án mình
- Nhóm cần giữ được vai trò, hoặc quy tắc trường cần bao gồm trường tùy chỉnh
- Cần lịch sử vận hành lâu dài và hệ sinh thái tiện ích bổ sung lớn

## Khi nào dự án này có thể phù hợp hơn

- Cần loại vấn đề, trạng thái, vai trò và quy tắc trường bên cạnh sổ đăng ký danh mục
- Cần các chế độ xem danh mục, đường găng, giá trị thu được và quản trị
- Cần đối sánh trùng lặp có thể giải thích được

## So sánh cấu hình vấn đề

| Khái niệm | Redmine | Dự án này |
| --- | --- | --- |
| Loại vấn đề | Bộ theo dõi, do quản trị viên định nghĩa. Mỗi dự án chọn những bộ nó dùng, và thành viên dự án có quyền có thể thực hiện lựa chọn đó | Loại vấn đề, do quản trị viên định nghĩa cho toàn bộ hệ thống triển khai. Quản trị viên có thể giới hạn một kế hoạch ở một phần trong số đó. Một loại được ngừng sử dụng chứ không bao giờ bị xóa |
| Trạng thái | Danh sách trạng thái dùng chung. Có thể đánh dấu nhiều trạng thái là đã đóng, và mỗi trạng thái có thể đặt phần trăm hoàn thành | Một trạng thái của quy trình làm việc. Mỗi trạng thái tuyên bố ý nghĩa của mình (chưa bắt đầu, đang hoạt động, đang chờ hoặc xong), và tổng số cùng số liệu chậm trễ theo ý nghĩa đó |
| Vai trò | Một tập hợp quyền có tên trên vấn đề, ghi chú, người theo dõi, truy vấn và hơn thế nữa. Vai trò cũng có thể thu hẹp những vấn đề mà người giữ vai trò thấy | Một tập hợp có tên gồm bốn quyền về vấn đề: thêm, sửa, di chuyển và xóa. Các quyền chỉ có thể thu hẹp những gì tài khoản đăng nhập của người đó cho phép, và những gì họ thấy do quyền riêng tư của kế hoạch quyết định |
| Thành viên | Một người dùng hoặc nhóm giữ một hay nhiều vai trò trong dự án, và các quyền được gộp lại | Một người giữ một hay nhiều vai trò trong kế hoạch, và các quyền được gộp lại. Kế hoạch không bị ảnh hưởng cho đến khi có thành viên đầu tiên. Chỉ quản trị viên thay đổi tư cách thành viên, và nhóm không thể giữ vai trò |
| Quy trình làm việc | Các thay đổi trạng thái được phép cho từng tổ hợp vai trò và bộ theo dõi | Các bước chuyển được phép cho một quy trình làm việc, mỗi bước mở cho bất kỳ ai hoặc cho một vai trò có tên. Quy trình làm việc có thể áp dụng cho một loại vấn đề, một kế hoạch hoặc cả hai |
| Quy tắc trường | Theo từng trạng thái, một trường có thể chỉ đọc hoặc bắt buộc, theo vai trò và bộ theo dõi. Điều này bao gồm cả trường tùy chỉnh | Theo từng trạng thái, một trong bảy trường chuẩn có thể chỉ đọc hoặc bắt buộc, cho mọi người hoặc cho một vai trò có tên. Trường tùy chỉnh không được bao gồm. Quản trị viên không bị ràng buộc bởi chỉ đọc |
| Tên được dịch | Không được kiểm tra cho phép so sánh này | Một tổ chức có thể đặt cho mỗi loại vấn đề, vai trò và trạng thái một tên theo từng ngôn ngữ |

## Di chuyển dữ liệu

**Không có công cụ nhập cho Redmine**. Dự án này tiếp nhận các ý tưởng từ Redmine nhưng không lấy mã của nó: trường tùy chỉnh, mô-đun theo từng kế hoạch, người theo dõi và phê duyệt.

## Tình trạng dự án

Dự án đang ở giai đoạn đầu, chỉ có một người bảo trì và chưa được bên thứ ba kiểm toán. Những gì cần có để dùng trong vận hành, từng mục kèm ước tính, nằm ở trang [con đường đến vận hành](../../con-đường-đến-vận-hành/index.md). Dự án không có ứng dụng di động và không có chỉnh sửa cộng tác theo thời gian thực. Xem [các hạn chế đã biết](../../chủ-đề/so-sánh/index.md#các-hạn-chế-đã-biết).

Có thể gửi chỉnh sửa dưới dạng [vấn đề](https://github.com/project-portfolio-management/project-portfolio-management/issues) kèm nguồn.

Redmine là tên sản phẩm của chủ sở hữu. Dự án này không liên kết với chủ sở hữu đó và không được họ chấp thuận.
