# ADR-0005 — APACHE-2.0 + COMMUNITY EDITION

- **Trạng thái:** Accepted
- **Ngày:** 2026-12-13
- **Liên quan:** `YTuongChung.txt`, `README.md`, `CONTRIBUTING.md`, `ROADMAP.md`

## Bối cảnh

Dự án cần chọn giấy phép và mô hình phân phối để tối đa hóa adoption, thu hút contributor, bảo vệ người dùng và duy trì khả năng tồn tại dài hạn.

Các lựa chọn giấy phép:

- Apache-2.0.
- MIT.
- GPLv3.
- AGPL.
- MPL-2.0.
- Dual license/Open core.

## Quyết định

1. Phát hành mã nguồn theo **Apache License 2.0**.
2. Mô hình **Community Edition 100% miễn phí**, không có bản trả phí, không feature gating, không subscription.
3. Không telemetry, không account bắt buộc, không lock-in.
4. Dùng **DCO** (Developer Certificate of Origin), không yêu cầu CLA.
5. Các tính năng "Enterprise" cũ được đổi nghĩa thành **tính năng tổ chức/quy mô lớn**, vẫn mã nguồn mở và miễn phí. Không có paywall.
6. Nguồn thu (nếu có) đến từ sponsorship, consulting, support contract, hosted service tùy chọn — không bán tính năng.

## Hệ quả

### Tích cực

- Doanh nghiệp dễ chấp nhận Apache-2.0 hơn GPL/AGPL.
- Có điều khoản bảo vệ bằng sáng chế.
- Cho phép sử dụng thương mại, fork, phân phối.
- Không mâu thuẫn với mục tiêu cộng đồng.
- Dễ tích hợp vào sản phẩm khác.

### Tiêu cực / rủi ro

- Người khác có thể fork và đóng gói thương mại mà không đóng góp lại.
- Không có cơ chế copyleft bảo vệ cộng đồng.
- Cần quản lý nhãn hiệu để tránh fork gây nhầm lẫn.
- Không có doanh thu trực tiếp từ license.

### Trung tính

- Cần giữ thông báo bản quyền/NOTICE khi phân phối.
- Cần kiểm tra license dependency tương thích.

## Các lựa chọn thay thế

| Lựa chọn | Ưu | Nhược | Kết luận |
|---|---|---|---|
| MIT | Đơn giản, tương thích rộng | Ít bảo vệ bằng sáng chế | Không chọn |
| GPLv3 | Copyleft mạnh | Giảm adoption doanh nghiệp | Không chọn |
| AGPL | Bảo vệ SaaS | Quá hạn chế, không cần cho desktop local | Không chọn |
| MPL-2.0 | Copyleft theo file | Ít quen thuộc hơn Apache | Không chọn |
| Open core | Có doanh thu | Mâu thuẫn “không feature gating” | Không chọn |

## Nguyên tắc không thay đổi

- Không thêm tính năng chỉ dành cho bản trả phí.
- Không giới hạn số tài liệu/thiết bị/tính năng.
- Không watermark/popup quảng cáo.
- Dữ liệu thuộc về người dùng; xuất được bất kỳ lúc nào.
- Quyết định thay đổi license phải có ADR mới và thảo luận cộng đồng.

## Điều kiện xem xét lại

- Có vấn đề pháp lý với Apache-2.0.
- Cần bảo vệ chống fork độc quyền (cân nhắc MPL/GPL, nhưng phải đánh giá lại toàn bộ).
- Mô hình tài chính không bền vững (ưu tiên sponsorship/consulting trước khi đổi license).

## Tham khảo

- https://www.apache.org/licenses/LICENSE-2.0
- https://developercertificate.org/
- `YTuongChung.txt` — mô hình cấp phép Community Edition v2.0
