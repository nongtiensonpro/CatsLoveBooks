# ADR-0004 — PDFIUM QUA PDFIUM-RENDER

- **Trạng thái:** Accepted
- **Ngày:** 2026-12-13
- **Liên quan:** `ARCHITECTURE.md` §10, `MODULES.md` M4, `ROADMAP.md` Phase 3

## Bối cảnh

Cần render PDF, trích xuất text, đọc metadata/page label, thumbnail, hoạt động trên Windows, không phụ thuộc phần mềm ngoài, xử lý được PDF phức tạp (nhiều cột, ảnh, khổ lớn) và lỗi/mật khẩu một cách an toàn.

Các lựa chọn:

- PDFium qua `pdfium-render`.
- MuPDF (`mupdf-rs`).
- Poppler (`poppler-rs`).
- pdf-rs (thuần Rust).
- `lopdf` (chỉ cấu trúc, không render).
- Gọi SummatraPDF/Adobe bên ngoài.

## Quyết định

Dùng **PDFium** (build 8179) qua **`pdfium-render` 0.9.7**, bind runtime từ `pdfium.dll` đóng gói cạnh ứng dụng.

- Mở read-only; không sửa file gốc.
- Render trang ra bitmap; chuyển WebP/PNG; cache LRU.
- Trích xuất text layer; page label qua `FPDF_GetPageLabel`.
- PDFium chạy trong worker/blocking pool; không chia sẻ document handle giữa thread.
- Có cơ chế báo lỗi thiếu DLL/phiên bản/sai kiến trúc.
- Không dùng JavaScript/action từ PDF.

## Hệ quả

### Tích cực

- PDFium là engine của Chromium, xử lý PDF thực tế tốt.
- Render chất lượng cao, text extraction, page label.
- `pdfium-render` API Rust khá đầy đủ, bind runtime linh hoạt.
- Có prebuilt DLL cho Windows từ pdfium-binaries.
- License BSD-3 (PDFium) tương thích Apache-2.0.

### Tiêu cực / rủi ro

- Native library, không phải pure Rust; đóng gói/phiên bản DLL phức tạp.
- Không thread-safe tuyệt đối; cần quản lý instance/thread.
- Kích thước DLL lớn.
- Hành vi khác nhau giữa build; cần pin build.
- PDFium có thể crash với file độc hại; cần cô lập worker.
- Không hỗ trợ mọi tính năng PDF nâng cao (form, JS, 3D).

### Trung tính

- Phải kiểm tra DLL trên máy Windows sạch.
- Cần test PDF lỗi/mật khẩu/khổ lớn.

## Các lựa chọn thay thế

| Lựa chọn | Ưu | Nhược | Kết luận |
|---|---|---|---|
| MuPDF | Chất lượng cao, nhẹ | License AGPL/commercial; không phù hợp | Không chọn |
| Poppler | Ổn định, open | Phụ thuộc nhiều native lib, build Windows khó | Không chọn |
| pdf-rs | Thuần Rust | Render/text chưa đủ mạnh | Không chọn |
| lopdf | Thuần Rust, sửa cấu trúc | Không render | Chỉ dùng phụ trợ |
| Adobe/Sumatra | Có sẵn | Không kiểm soát, không nhúng | Không chọn |

## Điều kiện xem xét lại

- PDFium không render đúng một nhóm PDF quan trọng.
- Crash native không thể cô lập/khắc phục.
- MuPDF có license phù hợp hoặc PDFium có Rust binding tốt hơn.
- Cần chỉnh sửa PDF (khi đó bổ sung `lopdf` hoặc engine khác, không thay renderer).

## Tham khảo

- https://pdfium.googlesource.com/pdfium/
- https://crates.io/crates/pdfium-render
- https://github.com/bblanchon/pdfium-binaries/releases
- https://pdfium.googlesource.com/pdfium/+/refs/heads/main/public/fpdf_doc.h
