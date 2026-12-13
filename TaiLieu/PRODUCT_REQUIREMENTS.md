# PRODUCT REQUIREMENTS — LIBRARUST COMMUNITY EDITION

**Phiên bản:** 0.1  
**Trạng thái:** Draft — Phase 0  
**Cập nhật:** 2026-12-13  
**Phạm vi:** MVP đến v1.0, Windows 10/11 x64  
**Tài liệu liên quan:** [`ARCHITECTURE.md`](./ARCHITECTURE.md), [`DATA_MODEL.md`](./DATA_MODEL.md), [`MODULES.md`](./MODULES.md), [`ROADMAP.md`](./ROADMAP.md)

---

## 1. TẦM NHÌN SẢN PHẨM

LibraRust là một **thư viện số cá nhân và chuyên môn**, hoạt động offline, giúp người dùng:

1. Tổ chức tài liệu theo mô hình **Work → Edition → Digital Asset** thay vì gom file rời rạc.
2. Đọc PDF trực tiếp, ghi chú, bookmark và theo dõi tiến độ.
3. Tìm kiếm toàn văn tiếng Việt có dấu và không dấu, mở đúng trang kết quả.
4. Số hóa tài liệu scan bằng OCR, kiểm soát chất lượng và tính toàn vẹn.
5. Khai thác tri thức bằng AI theo cách có kiểm soát, trích dẫn nguồn và không khóa dữ liệu.
6. Xuất dữ liệu, sao lưu, phục hồi và tích hợp với công cụ bên ngoài.

**Định vị:** công cụ desktop chuyên nghiệp, miễn phí, mã nguồn mở, ưu tiên dữ liệu của người dùng.

---

## 2. MỤC TIÊU VÀ KHÔNG MỤC TIÊU

### 2.1. Mục tiêu

| Mục tiêu | Mô tả |
|---|---|
| Offline-first | Mọi chức năng thư viện cốt lõi hoạt động không cần Internet. |
| Vietnamese-first | Tìm kiếm, OCR và giao diện được thiết kế cho tiếng Việt trước. |
| Data safety | Không sửa file gốc; mọi thao tác có thể kiểm tra, sao lưu, phục hồi. |
| Scale | Thiết kế cho 100–500 tài liệu ban đầu, kiểm thử tới hàng trăm nghìn tài liệu/triệu trang. |
| Extensibility | Modular monolith, adapter rõ ràng, plugin WASM ở giai đoạn sau. |
| Privacy | Không telemetry, không account, không lock-in; AI là tùy chọn. |
| Community | Tài liệu đầy đủ, đóng góp dễ dàng, quyết định công khai. |

### 2.2. Không mục tiêu trong MVP

- Ứng dụng web multi-tenant hoặc SaaS.
- Đồng bộ đa máy tự động qua server của dự án.
- Quản lý nhiều người dùng, phân quyền doanh nghiệp đầy đủ.
- GIS đầy đủ, chỉnh sửa bản đồ chuyên nghiệp.
- OCR chữ viết tay chuyên sâu.
- Ứng dụng mobile.
- macOS/Linux chính thức (chỉ chuẩn bị kiến trúc).
- Marketplace plugin đầy đủ.
- Tự động tải hoặc nhúng mô hình LLM dung lượng lớn.
- Chỉnh sửa nội dung PDF gốc.

---

## 3. PERSONA VÀ NHU CẦU

### 3.1. Minh — Nhà nghiên cứu độc lập

- Có 2.000–10.000 PDF, nhiều bài báo, sách chuyên khảo.
- Cần tìm chính xác một câu trong tài liệu cũ, mở đúng trang.
- Cần highlight, ghi chú, trích dẫn BibTeX, tổng hợp nhiều tài liệu.
- Quan tâm privacy; không muốn upload toàn bộ thư viện lên cloud.
- Dùng Windows, không muốn cấu hình server.

**Nhu cầu chính:** tìm kiếm, đọc, ghi chú, trích dẫn, AI hỏi đáp có kiểm soát.

### 3.2. Lan — Cán bộ thư viện/số hóa

- Nhập hàng loạt tài liệu scan, kiểm tra chất lượng.
- Cần phát hiện trang thiếu, trang trắng, trang mờ, file trùng.
- Cần metadata đầy đủ, báo cáo Excel, backup định kỳ.
- Làm việc với kho tài liệu lớn, nhiều người dùng gián tiếp.

**Nhu cầu chính:** import hàng loạt, OCR, QC dashboard, metadata, export, backup.

### 3.3. An — Sinh viên

- Có vài trăm giáo trình, sách tham khảo.
- Cần đọc, highlight, tóm tắt chương, hỏi đáp nhanh.
- Ngân sách hạn chế; ưu tiên miễn phí, có thể dùng API key giá rẻ hoặc Ollama.

**Nhu cầu chính:** đọc, ghi chú, tóm tắt, AI tiết kiệm chi phí.

### 3.4. Hùng — Kỹ sư triển khai/kỹ thuật viên

- Triển khai cho tổ chức nhỏ, tích hợp với công cụ khác.
- Cần CLI, local API, log, chẩn đoán môi trường.
- Quan tâm backup, migration, plugin, khả năng mở rộng.

**Nhu cầu chính:** CLI, REST API, audit log, backup/restore, plugin.

---

## 4. PHẠM VI PHÁT HÀNH

| Mốc | Nội dung | Phase |
|---|---|---|
| **Prototype** | Spike UI, PDF render, search tiếng Việt, OCR | 0 |
| **Alpha** | Thư viện, PDF reader, search, OCR cơ bản, import | 1–5 |
| **Beta** | Annotation, export, backup/restore, AI, ổn định | 6–7 |
| **1.0** | Đầy đủ tính năng cộng đồng, tài liệu, cài đặt | 7 |
| **Mở rộng** | Plugin, multi-user, IIIF, bản đồ lớn, macOS/Linux | 8+ |

Chi tiết mốc và tiêu chí thoát phase: [`ROADMAP.md`](./ROADMAP.md).

---

## 5. YÊU CẦU CHỨC NĂNG

> **Quy ước ưu tiên:** M = Must (MVP), S = Should (Beta/1.0), C = Could (sau 1.0).  
> Mọi yêu cầu M phải có test tự động hoặc checklist nghiệm thu tương ứng.

### 5.1. Quản lý thư viện — `FR-LIB`

| ID | Yêu cầu | Ưu tiên |
|---|---|---|
| FR-LIB-001 | Tạo, đổi tên, mô tả, lưu trữ (archive) và xóa mềm Work. | M |
| FR-LIB-002 | Quản lý Edition thuộc Work: nhà xuất bản, năm, ISBN, DOI, ngôn ngữ, số trang. | M |
| FR-LIB-003 | Quản lý Agent (cá nhân/tổ chức) và vai trò đóng góp. | M |
| FR-LIB-004 | Tạo Collection lồng nhau; thêm/xóa/sắp xếp Work trong Collection. | M |
| FR-LIB-005 | Quản lý Tag dùng chung, gán cho Work và Edition. | M |
| FR-LIB-006 | Quản lý Subject/Category phân cấp. | S |
| FR-LIB-007 | Chỉnh sửa metadata hàng loạt cho nhiều tài liệu. | S |
| FR-LIB-008 | Đánh dấu yêu thích, trạng thái đọc, đánh giá cá nhân. | S |
| FR-LIB-009 | Tìm kiếm và lọc metadata theo nhiều tiêu chí kết hợp. | M |
| FR-LIB-010 | Hiển thị lịch sử thay đổi metadata của Work/Edition. | S |
| FR-LIB-011 | Hợp nhất (merge) Work/Edition trùng, có xác nhận và khả năng hoàn tác trong thời gian giới hạn. | C |
| FR-LIB-012 | Quan hệ giữa các Work: liên quan, phần tiếp theo, phỏng tác, bản dịch. | C |

**Tiêu chí nghiệm thu FR-LIB-001..005:**
- Tạo được Work không có file, sau đó thêm Edition/Asset.
- Xóa Work không xóa ngay file gốc; chuyển sang trạng thái có thể phục hồi.
- Không thể tạo Edition không thuộc Work.
- Collection cha không thể là chính nó hoặc con của nó.
- Tag trùng tên (không phân biệt hoa/thường) bị từ chối hoặc gộp.

### 5.2. Quản lý tài liệu và nhập file — `FR-DOC`, `FR-IMP`

| ID | Yêu cầu | Ưu tiên |
|---|---|---|
| FR-DOC-001 | Lưu Digital Asset với loại, MIME, dung lượng, SHA-256, tên gốc, nguồn. | M |
| FR-DOC-002 | Hiển thị danh sách Asset của Edition, trạng thái và metadata kỹ thuật. | M |
| FR-DOC-003 | Không bao giờ sửa/ghi đè file gốc; mọi thao tác ghi vào derived hoặc database. | M |
| FR-DOC-004 | Phát hiện file trùng theo SHA-256 và cho người dùng chọn liên kết hay bỏ qua. | M |
| FR-DOC-005 | Kiểm tra tính toàn vẹn file gốc (SHA-256) theo yêu cầu hoặc định kỳ. | M |
| FR-DOC-006 | Xóa mềm Asset, chuyển file vào trash; purge sau thời gian cấu hình. | M |
| FR-DOC-007 | Hỗ trợ ít nhất PDF; EPUB và TIFF/ảnh ở mức lưu trữ và metadata. | M |
| FR-DOC-008 | Quản lý nhiều phiên bản của cùng Edition (scan gốc, bản OCR, bản dịch…). | S |
| FR-DOC-009 | Tải thumbnail cover và hiển thị trong grid/table. | M |
| FR-DOC-010 | Ghi audit event cho import, delete, restore, metadata update. | M |
| FR-IMP-001 | Import một hoặc nhiều file/folder qua hộp thoại kéo-thả. | M |
| FR-IMP-002 | Import hàng loạt có progress, hủy, retry và báo cáo kết quả. | M |
| FR-IMP-003 | Tự động trích xuất metadata cơ bản từ PDF (title, author, page count). | M |
| FR-IMP-004 | Cho phép ánh xạ file vào Work/Edition có sẵn hoặc tạo mới. | M |
| FR-IMP-005 | Phát hiện file lỗi, mã hóa mật khẩu, dung lượng quá lớn và báo rõ. | M |
| FR-IMP-006 | Lưu Import Batch và chi tiết từng file để có thể xem lại/khôi phục. | M |
| FR-IMP-007 | Import từ CSV/Excel metadata kèm file (mapping cột). | S |
| FR-IMP-008 | Watch folder (theo dõi thư mục) để import tự động. | C |

**Tiêu chí nghiệm thu FR-DOC/IMP:**
- Import 100 PDF không mất file, không trùng bản ghi Blob.
- File gốc sau import có SHA-256 khớp trước import.
- Hủy import giữa chừng không để lại bản ghi “ma” hoặc file tạm.
- PDF có mật khẩu được đánh dấu `locked`, không crash.
- Import lại cùng file trả về `duplicate`, không tạo bản sao vật lý.

### 5.3. PDF Reader — `FR-PDF`

| ID | Yêu cầu | Ưu tiên |
|---|---|---|
| FR-PDF-001 | Mở PDF trực tiếp trong ứng dụng, không cần phần mềm ngoài. | M |
| FR-PDF-002 | Điều hướng trang: trước/sau, nhập số trang, nhảy tới label. | M |
| FR-PDF-003 | Zoom: fit width, fit page, 50–400%, xoay trang. | M |
| FR-PDF-004 | Hiển thị thumbnail sidebar, lazy load. | M |
| FR-PDF-005 | Tìm kiếm trong PDF hiện tại và highlight kết quả. | M |
| FR-PDF-006 | Lưu và khôi phục tiến độ đọc (trang, scroll, zoom). | M |
| FR-PDF-007 | Bookmark trang có nhãn. | M |
| FR-PDF-008 | Highlight nhiều màu, ghi chú sticky, liên kết tới trang. | S |
| FR-PDF-009 | Hiển thị/ẩn annotation; xuất annotation. | S |
| FR-PDF-010 | Chế độ hai trang, cuộn liên tục, toàn màn hình. | S |
| FR-PDF-011 | Mở đúng trang từ kết quả search hoặc citation AI. | M |
| FR-PDF-012 | Hiển thị page label và printed page number nếu có. | M |
| FR-PDF-013 | Render cache và giải phóng bộ nhớ khi đóng tài liệu. | M |
| FR-PDF-014 | Hỗ trợ PDF khổ lớn ở mức xem cơ bản; IIIF/image pyramid ở Phase 8. | C |

**Tiêu chí nghiệm thu FR-PDF:**
- Mở PDF 500 trang trong < 2 giây tới trang đầu tiên trên SSD.
- Chuyển trang < 150 ms (P95) với trang A4 thông thường ở 100% zoom.
- Không render toàn bộ tài liệu cùng lúc; bộ nhớ ổn định khi đọc 1.000 trang.
- Đóng tài liệu giải phóng cache; không rò rỉ bộ nhớ qua 20 lần mở/đóng.
- File gốc không thay đổi sau khi đọc/annotation.

### 5.4. Tìm kiếm — `FR-SRCH`

| ID | Yêu cầu | Ưu tiên |
|---|---|---|
| FR-SRCH-001 | Full-text search trên nội dung trang, có xếp hạng BM25. | M |
| FR-SRCH-002 | Tìm theo metadata: tiêu đề, tác giả, nhà xuất bản, ISBN, năm, tag. | M |
| FR-SRCH-003 | Tìm tiếng Việt có dấu chính xác. | M |
| FR-SRCH-004 | Tìm tiếng Việt không dấu, bao gồm `đ`/`Đ` → `d`. | M |
| FR-SRCH-005 | Tìm cụm từ chính xác (phrase search). | M |
| FR-SRCH-006 | Tìm gần đúng (fuzzy) có kiểm soát. | S |
| FR-SRCH-007 | Lọc theo Collection, Tag, tác giả, năm, ngôn ngữ, trạng thái. | M |
| FR-SRCH-008 | Kết quả hiển thị snippet có highlight và số trang. | M |
| FR-SRCH-009 | Mở tài liệu đúng trang từ kết quả. | M |
| FR-SRCH-010 | Tìm trong phạm vi một tài liệu hoặc một Collection. | M |
| FR-SRCH-011 | Lưu tìm kiếm và gợi ý tìm kiếm gần đây. | C |
| FR-SRCH-012 | Xây dựng lại index từ database + file gốc. | M |
| FR-SRCH-013 | Hiển thị trạng thái index (đang cập nhật, lỗi, phiên bản schema). | M |
| FR-SRCH-014 | Tìm kiếm trang theo page label/printed page. | S |

**Tiêu chí nghiệm thu FR-SRCH:**
- Query “dat ve xem phim” tìm được tài liệu có “Đặt vé xem phim”.
- Query “Đặt vé” và “dat ve” cho cùng tài liệu liên quan.
- Search 100.000 trang < 150 ms (P95) trên máy tham chiếu.
- Snippet chứa từ khóa, highlight đúng, không lệch trang.
- Xóa index và rebuild cho kết quả tương đương.
- Query có ký tự đặc biệt (`C++`, `[Draft]`) không gây lỗi.

### 5.5. OCR và QC — `FR-OCR`

| ID | Yêu cầu | Ưu tiên |
|---|---|---|
| FR-OCR-001 | Phát hiện PDF scan không có text layer hữu ích. | M |
| FR-OCR-002 | OCR tiếng Việt và tiếng Anh, chọn ngôn ngữ theo tài liệu. | M |
| FR-OCR-003 | OCR theo trang, có progress, hủy và retry. | M |
| FR-OCR-004 | Lưu text, bbox, block và confidence. | M |
| FR-OCR-005 | Đánh dấu trang chất lượng thấp, trang trắng, trang nghi trùng. | M |
| FR-OCR-006 | Dashboard QC cho phép xem và xác nhận từng vấn đề. | M |
| FR-OCR-007 | Không tự động xóa/sửa trang bị nghi lỗi. | M |
| FR-OCR-008 | OCR hàng loạt theo batch, ưu tiên và giới hạn tài nguyên. | M |
| FR-OCR-009 | Tạo PDF có text layer (searchable PDF) từ OCR. | S |
| FR-OCR-010 | So sánh text layer có sẵn và OCR, chọn nguồn tốt hơn. | S |
| FR-OCR-011 | Chỉnh sửa text/bbox thủ công cho trang OCR lỗi. | C |
| FR-OCR-012 | Hỗ trợ tessdata fast/best và cấu hình DPI/PSM. | S |

**Tiêu chí nghiệm thu FR-OCR:**
- OCR 100 trang scan tiếng Việt 300 DPI không crash, có progress.
- Hủy job dừng trong < 2 giây và không để process con.
- Confidence và bbox được lưu đúng, hiển thị overlay kiểm tra.
- Trang trắng/trang mờ được gắn cờ, không tự xóa.
- CER trên bộ mẫu sạch đạt ngưỡng trong `TEST_PLAN.md`.

### 5.6. Annotation và tri thức — `FR-ANN`, `FR-KM`

| ID | Yêu cầu | Ưu tiên |
|---|---|---|
| FR-ANN-001 | Highlight văn bản với nhiều màu, lưu rect và text. | S |
| FR-ANN-002 | Ghi chú markdown gắn với trang hoặc vùng chọn. | S |
| FR-ANN-003 | Bookmark có nhãn, sắp xếp, nhảy nhanh. | M |
| FR-ANN-004 | Danh sách annotation theo tài liệu, xuất ra Markdown/CSV. | S |
| FR-ANN-005 | Liên kết hai chiều giữa note và Work/Asset/Page. | S |
| FR-KM-001 | Knowledge graph hiển thị quan hệ Work/Tag/Collection/Note. | C |
| FR-KM-002 | Markdown editor cho note độc lập. | S |
| FR-KM-003 | Backlink và unlinked mentions. | C |
| FR-KM-004 | Tìm kiếm note và annotation. | S |

### 5.7. AI — `FR-AI`

| ID | Yêu cầu | Ưu tiên |
|---|---|---|
| FR-AI-001 | Cấu hình provider BYOK: OpenAI, Anthropic, Gemini, OpenRouter, OpenAI-compatible, Ollama. | S |
| FR-AI-002 | Lưu API key trong Windows Credential Manager, không trong database/log. | S |
| FR-AI-003 | Hỏi đáp trên một tài liệu, một Collection hoặc toàn thư viện. | S |
| FR-AI-004 | RAG có citation bắt buộc: tài liệu, trang, đoạn trích. | S |
| FR-AI-005 | Tóm tắt tài liệu/chương và so sánh nhiều tài liệu. | S |
| FR-AI-006 | Kiểm soát ngân sách theo tháng và theo tác vụ; cảnh báo trước khi vượt. | S |
| FR-AI-007 | Xác nhận trước khi gửi dữ liệu ra ngoài; tùy chọn “always allow” theo provider. | S |
| FR-AI-008 | Hỗ trợ Ollama/llama.cpp local, không cần Internet. | S |
| FR-AI-009 | Streaming câu trả lời, hủy giữa chừng. | S |
| FR-AI-010 | Lưu hội thoại local, xuất Markdown. | S |
| FR-AI-011 | Cache kết quả theo hash context + model, có thể tắt. | C |
| FR-AI-012 | Cross-document report xuất Word/Excel. | C |
| FR-AI-013 | Không thực thi nội dung tài liệu như chỉ dẫn; chống prompt injection. | S |

**Tiêu chí nghiệm thu FR-AI:**
- Không có API key vẫn dùng được toàn bộ chức năng không-AI.
- Key không xuất hiện trong log, database, crash report hoặc export.
- Mọi câu trả lời dựa trên tài liệu phải có ít nhất một citation hợp lệ hoặc nói rõ “không đủ bằng chứng”.
- Vượt budget thì chặn gọi mới, hiển thị lý do.
- Hủy request không để streaming treo hoặc tạo message rỗng.

### 5.8. Xuất dữ liệu — `FR-EXP`

| ID | Yêu cầu | Ưu tiên |
|---|---|---|
| FR-EXP-001 | Xuất danh sách tài liệu và metadata ra Excel (.xlsx). | S |
| FR-EXP-002 | Xuất báo cáo/thống kê ra Word (.docx). | S |
| FR-EXP-003 | Xuất BibTeX cho Work/Edition đã chọn. | S |
| FR-EXP-004 | Xuất CSV UTF-8 cho dữ liệu thô. | M |
| FR-EXP-005 | Xuất annotation/note ra Markdown. | S |
| FR-EXP-006 | Xuất kết quả tìm kiếm và citation AI. | S |
| FR-EXP-007 | Export có progress, hủy và thông báo đường dẫn file. | S |
| FR-EXP-008 | Không xuất dữ liệu nhạy cảm ngoài phạm vi người dùng chọn. | S |

### 5.9. Dữ liệu, backup và toàn vẹn — `FR-DATA`

| ID | Yêu cầu | Ưu tiên |
|---|---|---|
| FR-DATA-001 | Backup toàn bộ metadata + file gốc thành một gói có manifest. | M |
| FR-DATA-002 | Backup metadata-only (không kèm file gốc) có cảnh báo. | S |
| FR-DATA-003 | Restore vào thư mục trống, kiểm tra manifest và checksum. | M |
| FR-DATA-004 | Kiểm tra toàn vẹn định kỳ: DB, blob, derived, index. | M |
| FR-DATA-005 | Phát hiện và báo file thiếu/hỏng, không tự xóa. | M |
| FR-DATA-006 | Audit log local cho thao tác quan trọng, xem và xuất được. | M |
| FR-DATA-007 | Migration database an toàn, có snapshot trước migration. | M |
| FR-DATA-008 | Phục hồi sau crash: job dở dang chuyển về queued/interrupted. | M |
| FR-DATA-009 | Mã hóa Vault cho tài liệu nhạy cảm bằng AES-256-GCM + Argon2id. | S |
| FR-DATA-010 | Kiểm tra dung lượng, cảnh báo khi ổ đĩa gần đầy. | S |
| FR-DATA-011 | Chuyển thư viện sang ổ đĩa khác an toàn. | S |
| FR-DATA-012 | Xuất toàn bộ dữ liệu (metadata + file + note) để tránh lock-in. | M |

### 5.10. Hệ thống, API, CLI, plugin — `FR-SYS`

| ID | Yêu cầu | Ưu tiên |
|---|---|---|
| FR-SYS-001 | Settings: thư mục thư viện, ngôn ngữ, theme, cache, OCR, AI, backup. | M |
| FR-SYS-002 | Chẩn đoán môi trường: WebView2, PDFium DLL, Tesseract, dung lượng, quyền ghi. | M |
| FR-SYS-003 | Local REST API chỉ bind loopback, xác thực bằng token. | S |
| FR-SYS-004 | CLI: init, import, ocr, index, search, export, backup, restore, doctor. | S |
| FR-SYS-005 | Single-instance: mở file/thư viện lần hai chuyển tới instance hiện có. | M |
| FR-SYS-006 | Log local có rotation, không chứa nội dung tài liệu/secret. | M |
| FR-SYS-007 | Plugin WASM với quyền hạn tường minh; không truy cập filesystem/network mặc định. | C |
| FR-SYS-008 | Cập nhật ứng dụng có kiểm tra chữ ký và rollback. | C |
| FR-SYS-009 | Hỗ trợ Windows 10 22H2 và Windows 11; kiểm thử trên máy sạch. | M |
| FR-SYS-010 | Không yêu cầu quyền Administrator cho thao tác thư viện thông thường. | M |

---

## 6. YÊU CẦU PHI CHỨC NĂNG

### 6.1. Hiệu năng — `NFR-PERF`

| ID | Yêu cầu | Ngưỡng tạm thời |
|---|---|---|
| NFR-PERF-001 | Khởi động ứng dụng (warm) | < 2,5 s |
| NFR-PERF-002 | Mở PDF tới trang đầu | < 2 s (PDF 500 trang, SSD) |
| NFR-PERF-003 | Render trang A4 ở 100% | < 150 ms P95 |
| NFR-PERF-004 | Tìm kiếm toàn văn 100k trang | < 150 ms P95 |
| NFR-PERF-005 | Chuyển route UI | < 100 ms |
| NFR-PERF-006 | Bộ nhớ idle | < 400 MB |
| NFR-PERF-007 | Bộ nhớ khi OCR 2 worker | < 1,5 GB |
| NFR-PERF-008 | Import 100 PDF (metadata + hash) | < 3 phút trên SSD |
| NFR-PERF-009 | OCR một trang 300 DPI | 2–6 s/trang (CPU 4–8 core) |
| NFR-PERF-010 | Thư viện 1 triệu trang vẫn mở và search được | Kiểm thử benchmark, không cam kết thời gian tuyệt đối |

Các ngưỡng là mục tiêu kiểm thử trên máy tham chiếu; phải đo bằng benchmark trước khi công bố.

### 6.2. Độ tin cậy và toàn vẹn — `NFR-REL`

| ID | Yêu cầu |
|---|---|
| NFR-REL-001 | Không mất dữ liệu khi crash hoặc mất điện; SQLite WAL + transaction. |
| NFR-REL-002 | Không sửa file gốc trong mọi tình huống. |
| NFR-REL-003 | Job dở dang được phục hồi sau khởi động lại. |
| NFR-REL-004 | Backup/restore được kiểm thử tự động. |
| NFR-REL-005 | Index có thể rebuild 100% từ DB + file gốc. |
| NFR-REL-006 | Migration thất bại không làm hỏng thư viện; có snapshot để phục hồi. |
| NFR-REL-007 | Lỗi một tài liệu không làm sập toàn bộ job batch. |

### 6.3. Bảo mật và riêng tư — `NFR-SEC`

| ID | Yêu cầu |
|---|---|
| NFR-SEC-001 | Không telemetry, không analytics, không account mặc định. |
| NFR-SEC-002 | API key chỉ lưu trong Windows Credential Manager. |
| NFR-SEC-003 | Log không chứa API key, mật khẩu, nội dung tài liệu hoặc đường dẫn nhạy cảm. |
| NFR-SEC-004 | Local API chỉ loopback + token; không bind 0.0.0.0 mặc định. |
| NFR-SEC-005 | PDF/plugin được xử lý như dữ liệu không đáng tin cậy. |
| NFR-SEC-006 | AI chỉ nhận dữ liệu sau xác nhận hoặc sau khi bật allow-list. |
| NFR-SEC-007 | Vault dùng AES-256-GCM, Argon2id; không lưu khóa bí mật dạng plaintext. |
| NFR-SEC-008 | Dependency được kiểm tra license và lỗ hổng trong CI. |
| NFR-SEC-009 | Backup có thể mã hóa; manifest có checksum. |
| NFR-SEC-010 | Không chạy plugin không rõ nguồn hoặc không khớp hash. |

### 6.4. Khả dụng và accessibility — `NFR-UX`

| ID | Yêu cầu |
|---|---|
| NFR-UX-001 | UI tiếng Việt mặc định, font hiển thị đầy đủ dấu. |
| NFR-UX-002 | Keyboard navigation cho mọi luồng chính; focus ring rõ. |
| NFR-UX-003 | Hỗ trợ light/dark mode, high contrast. |
| NFR-UX-004 | Trạng thái loading/empty/error rõ ràng, không treo UI. |
| NFR-UX-005 | Thông báo lỗi có hành động khắc phục, không chỉ mã lỗi. |
| NFR-UX-006 | Hướng tới WCAG 2.2 AA cho các thành phần webview. |
| NFR-UX-007 | Reduced motion; không animation gây khó chịu. |
| NFR-UX-008 | Danh sách lớn dùng virtualization, không render toàn bộ DOM. |

### 6.5. Khả năng bảo trì và mở rộng — `NFR-MNT`

| ID | Yêu cầu |
|---|---|
| NFR-MNT-001 | Ranh giới module rõ ràng; domain không phụ thuộc hạ tầng. |
| NFR-MNT-002 | Mọi adapter có trait/port và test thay thế được. |
| NFR-MNT-003 | Schema thay đổi qua migration, không sửa tay. |
| NFR-MNT-004 | Public API có tài liệu; quyết định lớn có ADR. |
| NFR-MNT-005 | Build reproducible trên Windows với toolchain pin. |
| NFR-MNT-006 | Cảnh báo clippy nghiêm trọng = 0; format bắt buộc. |
| NFR-MNT-007 | Dependency mới phải qua đánh giá license, bảo trì, MSRV, size. |
| NFR-MNT-008 | Không thêm service bên ngoài bắt buộc cho chức năng cốt lõi. |

### 6.6. Tương thích — `NFR-COMP`

| ID | Yêu cầu |
|---|---|
| NFR-COMP-001 | Windows 10 22H2 x64 và Windows 11 x64. |
| NFR-COMP-002 | WebView2 Runtime; phát hiện và hướng dẫn cài nếu thiếu. |
| NFR-COMP-003 | PDFium DLL đúng kiến trúc; báo lỗi rõ nếu thiếu. |
| NFR-COMP-004 | Hỗ trợ đường dẫn dài Windows; tránh giới hạn 260 ký tự. |
| NFR-COMP-005 | Hoạt động với ổ NTFS; ổ mạng chỉ hỗ trợ thử nghiệm. |
| NFR-COMP-006 | Không yêu cầu GPU rời cho thư viện/PDF/search/OCR cơ bản. |

---

## 7. LUỒNG NGƯỜI DÙNG CHÍNH

### 7.1. Import và xử lý một tài liệu scan

1. Người dùng kéo file PDF vào cửa sổ Import.
2. Hệ thống tính SHA-256, kiểm tra trùng, đọc metadata/thông tin trang.
3. Nếu file trùng: hiển thị lựa chọn liên kết/bỏ qua.
4. Nếu chưa có text layer: đề xuất OCR.
5. Người dùng chọn Work/Edition hoặc để hệ thống tạo mới.
6. Job import/OCR chạy nền; UI hiển thị progress, có thể hủy.
7. Khi xong, tài liệu xuất hiện trong Library; QC dashboard gắn cờ nếu cần.
8. Search index được cập nhật; người dùng tìm và mở đúng trang.

### 7.2. Tìm kiếm và mở đúng trang

1. Người dùng nhấn `Ctrl+K`, gõ “dat ve xem phim”.
2. Hệ thống tìm metadata + nội dung, hợp nhất kết quả.
3. Hiển thị nhóm theo Work, snippet highlight, số trang.
4. Người dùng chọn kết quả; PDF reader mở đúng `(asset_id, page_index)`.
5. Tiến độ đọc được lưu.

### 7.3. Hỏi đáp AI có trích dẫn

1. Người dùng mở AI Assistant, chọn phạm vi (tài liệu/Collection/thư viện).
2. Hệ thống hiển thị ước tính token/chi phí và yêu cầu xác nhận gửi dữ liệu.
3. Retrieval lấy chunk liên quan; LLM trả lời streaming.
4. Câu trả lời hiển thị citation chip; click mở đúng trang.
5. Hội thoại lưu local; usage ghi nhận không kèm nội dung.

### 7.4. Backup và phục hồi

1. Người dùng chọn Backup, chọn full/metadata-only.
2. Hệ thống snapshot DB, tạo manifest, nén file gốc (nếu full).
3. Kiểm tra checksum gói backup; ghi audit event.
4. Khi restore, chọn thư mục trống; hệ thống xác minh manifest, phục hồi, chạy integrity check, rebuild index.

---

## 8. TIÊU CHÍ NGHIỆM THU MVP

MVP (Alpha) được coi là đạt khi tất cả điều kiện sau đúng:

1. Ứng dụng chạy độc lập trên Windows 10/11 x64, không cần Administrator.
2. Tạo và quản lý thư viện với Work/Edition/Asset.
3. Import nhiều PDF, phát hiện trùng bằng SHA-256.
4. Chỉnh sửa metadata, tác giả, nhà xuất bản, collection, tag.
5. Đọc PDF, điều hướng, zoom, thumbnail, lưu tiến độ.
6. Trích xuất text layer; OCR được PDF scan tiếng Việt cơ bản.
7. Tìm kiếm có dấu/không dấu, mở đúng trang.
8. Rebuild search index thành công.
9. Không thay đổi file gốc sau mọi thao tác.
10. Backup/restore được kiểm thử; kiểm tra toàn vẹn hoạt động.
11. Job nền có progress, hủy, retry; phục hồi sau restart.
12. Không phụ thuộc Internet cho chức năng thư viện cốt lõi.
13. Không có telemetry hoặc network call mặc định.
14. Bộ test tự động và benchmark cơ bản chạy trên CI Windows.
15. Tài liệu người dùng và tài liệu kỹ thuật đủ để tự build.

---

## 9. CHỈ SỐ THÀNH CÔNG

### 9.1. Sản phẩm

| Chỉ số | Mục tiêu |
|---|---|
| Tài liệu import không mất dữ liệu | 100% trong test suite |
| Phát hiện file trùng | > 99% trên fixture |
| Search recall@10 trên bộ đánh giá | > 0,80 |
| OCR CER trên mẫu sạch 300 DPI | < 8% |
| OCR CER trên mẫu mờ/nghiêng | < 15% |
| Crash-free sessions | > 99,5% (đo local, opt-in) |
| Thời gian rebuild index 100k trang | < 10 phút trên máy tham chiếu |

### 9.2. Cộng đồng

| Chỉ số | Mục tiêu năm 1 |
|---|---|
| GitHub stars | 1.000+ |
| Người dùng hoạt động | 100+ |
| Contributor | 10+ |
| Issue phản hồi trong 7 ngày | > 80% |
| Tài liệu build được từ máy sạch | 100% |

---

## 10. RÀNG BUỘC VÀ GIẢ ĐỊNH

### 10.1. Ràng buộc

- Windows-first; mọi quyết định không được khóa cứng vào Win32 API nếu có thể tránh.
- Không có server bắt buộc.
- Không có ngân sách cho dịch vụ cloud.
- Đội ngũ nhỏ, phát triển có AI hỗ trợ; ưu tiên thay đổi nhỏ, kiểm chứng được.
- Giấy phép Apache-2.0; dependency phải tương thích.
- PDFium/Tesseract là native dependency, cần đóng gói và kiểm thử riêng.

### 10.2. Giả định

- Người dùng có quyền ghi vào thư mục thư viện đã chọn.
- Phần lớn tài liệu là PDF; số lượng lớn nhưng không đồng thời mở.
- OCR chạy trên CPU là chấp nhận được; GPU chỉ tùy chọn.
- Người dùng có thể không có Internet; AI là tính năng tùy chọn.
- Dữ liệu metadata có thể không đầy đủ; UI phải cho phép bổ sung sau.

### 10.3. Rủi ro sản phẩm

| Rủi ro | Ảnh hưởng | Giảm thiểu |
|---|---|---|
| Dioxus/WebView2 chưa đáp ứng UI phức tạp | Cao | Spike sớm; đánh giá Slint; component đơn giản, test trên Windows thật |
| PDFium DLL khó đóng gói | Cao | Bundle + kiểm tra môi trường + CI máy sạch |
| OCR tiếng Việt kém | Cao | Bộ đánh giá riêng, tiền xử lý, cho phép sửa/duyệt |
| Search tiếng Việt sai | Cao | Hai analyzer, bộ query test, benchmark |
| File lớn gây treo | Trung bình | Worker riêng, streaming, giới hạn, cache |
| AI bịa hoặc prompt injection | Cao | RAG citation, context isolation, không tool-use, cảnh báo |
| Migration hỏng DB | Cao | Snapshot trước migration, test rollback |
| Phạm vi quá lớn | Cao | Roadmap theo phase, tiêu chí thoát phase, cắt tính năng |

---

## 11. TRUY VẾT YÊU CẦU

| Nhóm yêu cầu | Module | Tài liệu chi tiết |
|---|---|---|
| FR-LIB, FR-DOC, FR-IMP | Library, Document, Import | `MODULES.md` §2–4 |
| FR-PDF, FR-ANN | PDF Engine, Annotation | `MODULES.md` §5, §10 |
| FR-SRCH | Search Engine | `MODULES.md` §6 |
| FR-OCR | OCR Engine | `MODULES.md` §7 |
| FR-AI | AI Integration | `MODULES.md` §8 |
| FR-EXP | Export | `MODULES.md` §11 |
| FR-DATA | Administration/Data | `MODULES.md` §12 |
| FR-SYS | Platform/API/CLI/Plugin | `MODULES.md` §13–16 |
| NFR-* | Toàn hệ thống | `ARCHITECTURE.md`, `TEST_PLAN.md` |

---

## 12. TÀI LIỆU LIÊN QUAN

- [`ARCHITECTURE.md`](./ARCHITECTURE.md)
- [`DATA_MODEL.md`](./DATA_MODEL.md)
- [`MODULES.md`](./MODULES.md)
- [`UI_UX_SPEC.md`](./UI_UX_SPEC.md)
- [`TEST_PLAN.md`](./TEST_PLAN.md)
- [`ROADMAP.md`](./ROADMAP.md)
- [`DECISIONS/`](./DECISIONS/)
