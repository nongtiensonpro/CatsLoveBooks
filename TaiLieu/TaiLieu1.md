# KẾ HOẠCH PHÁT TRIỂN PHẦN MỀM
# LIBRARUST — DIGITAL LIBRARY & KNOWLEDGE MANAGEMENT

**Phiên bản:** 0.1 — Kế hoạch định hướng sản phẩm và kỹ thuật  
**Nền tảng:** Windows 10 / Windows 11 x64  
**Ngôn ngữ chính:** Rust  
**Định hướng:** Rust-first, Local-first, Modular Architecture, AI-assisted Development  
**Hình thức:** Ứng dụng Desktop độc lập, có khả năng mở rộng thành hệ thống nhiều người dùng.

---

# 1. TỔNG QUAN DỰ ÁN

## 1.1. Mục tiêu

Xây dựng một ứng dụng quản lý thư viện số và tài liệu PDF chuyên nghiệp trên Windows, sử dụng Rust làm ngôn ngữ phát triển chủ đạo.

Ứng dụng không đơn thuần là phần mềm lưu trữ và đọc PDF mà hướng đến một nền tảng quản lý tri thức số, có khả năng:

- Quản lý sách, tài liệu PDF và nhiều định dạng tài liệu khác.
- Quản lý metadata, tác giả, nhà xuất bản, chủ đề và bộ sưu tập.
- Đọc tài liệu trực tiếp trên ứng dụng.
- Tìm kiếm nội dung bên trong tài liệu.
- Nhận dạng văn bản từ tài liệu scan bằng OCR.
- Kiểm soát chất lượng và tính toàn vẹn của tài liệu số hóa.
- Tích hợp AI để phân tích, hỏi đáp và tổng hợp nội dung.
- Quản lý tài liệu hình ảnh, bản đồ và tài liệu khổ lớn.
- Xuất dữ liệu và báo cáo sang Excel, Word và các định dạng thông dụng.

## 1.2. Triết lý phát triển

Dự án tuân theo năm nguyên tắc:

**Rust-first:** Ưu tiên Rust cho nghiệp vụ, xử lý dữ liệu, lập chỉ mục, điều phối OCR, quản lý file và tích hợp AI.

**Local-first:** Dữ liệu được lưu trữ trên máy tính hoặc thiết bị lưu trữ do người dùng quản lý. Không yêu cầu kết nối Internet đối với các chức năng thư viện cơ bản.

**Modular:** Phân chia thành các module độc lập, hạn chế phụ thuộc chéo, cho phép thay thế công nghệ mà không phải viết lại toàn bộ ứng dụng.

**AI-ready:** Thiết kế các giao diện tích hợp AI ngay từ đầu nhưng không bắt buộc phải triển khai AI trong phiên bản đầu tiên.

**Data integrity:** Bản gốc của tài liệu luôn được bảo vệ. Các thao tác OCR, chuyển đổi hoặc tạo bản xem trước không được làm thay đổi dữ liệu gốc.

## 1.3. Định hướng quy mô

Hệ thống phải được thiết kế với khả năng mở rộng từ một thư viện cá nhân lên kho lưu trữ có số lượng lớn tài liệu.

Mục tiêu kiểm thử quy mô:

| Quy mô | Mục tiêu |
|---|---|
| Ban đầu | 100–500 tài liệu |
| Trung hạn | 10.000–50.000 tài liệu |
| Nâng cao | Hàng trăm nghìn tài liệu |
| Quy mô lớn | Kho dữ liệu khoảng một triệu trang trở lên |

Các ngưỡng trên là mục tiêu kiểm thử, không phải cam kết hiệu năng. Cần benchmark trên phần cứng thực tế trước khi xác nhận.

---

# 2. NỀN TẢNG VÀ CÔNG NGHỆ

## 2.1. Lựa chọn giao diện

### Công nghệ chính: Dioxus Desktop

Dioxus là framework giao diện phát triển bằng Rust, hỗ trợ xây dựng ứng dụng desktop thông qua hệ thống WebView.

Lý do lựa chọn:

- UI được mô tả bằng Rust.
- Có kiến trúc component.
- Có cơ chế quản lý trạng thái.
- Hỗ trợ giao diện có nhiều trang và thành phần.
- Có thể tận dụng HTML/CSS trong WebView.
- Hạn chế phải duy trì một codebase frontend JavaScript riêng.

**Định hướng:** Sử dụng Dioxus Desktop làm giao diện chính, không sử dụng React hoặc Vue trong giai đoạn đầu.

Lưu ý: Dioxus Desktop vẫn sử dụng WebView để hiển thị giao diện. Trên Windows cần kiểm tra yêu cầu WebView2 và môi trường build MSVC. Không coi đây là ứng dụng UI thuần Win32.

### Công nghệ thay thế: Slint

Slint là lựa chọn dự phòng nếu yêu cầu giao diện native quan trọng hơn khả năng tùy biến giao diện kiểu web.

Ưu điểm:

- UI native.
- Hỗ trợ Fluent Design.
- Có khả năng tùy chỉnh giao diện.
- Tích hợp với Rust.
- Có hỗ trợ Windows.

Cần đánh giá giấy phép GPLv3, royalty-free và thương mại trước khi quyết định sử dụng cho sản phẩm phân phối rộng rãi.

**Quyết định:** Chọn Dioxus Desktop cho MVP. Không đồng thời phát triển hai frontend.

## 2.2. Công nghệ backend và xử lý

| Thành phần | Công nghệ đề xuất | Vai trò |
|---|---|---|
| Ngôn ngữ chính | Rust | Logic toàn hệ thống |
| Desktop UI | Dioxus | Giao diện |
| Async Runtime | Tokio | Tác vụ bất đồng bộ |
| Database | SQLite | Metadata và trạng thái |
| Database Access | SQLx | Truy cập dữ liệu |
| Full-text Search | Tantivy | Tìm kiếm toàn văn |
| PDF Engine | PDFium / pdfium-render | Đọc, render và trích xuất PDF |
| OCR | Tesseract | Nhận dạng văn bản |
| Document Parsing | Apache Tika hoặc bộ parser phù hợp | Trích xuất tài liệu |
| Hashing | SHA-256 | Kiểm tra trùng lặp và toàn vẹn |
| Image Processing | image crate | Xử lý ảnh và thumbnail |
| Logging | tracing | Theo dõi hoạt động |
| Serialization | Serde | Trao đổi dữ liệu |
| AI Integration | Rust HTTP client | Kết nối API và LLM |

Không bắt buộc sử dụng tất cả các thư viện ngay trong MVP. Mỗi thư viện phải qua đánh giá phiên bản, giấy phép, mức độ duy trì và khả năng biên dịch trên Windows.

## 2.3. Nguyên tắc chọn công nghệ

Ưu tiên:

1. Thư viện có tài liệu rõ ràng.
2. Hỗ trợ Windows x64.
3. Có lịch sử phát triển và bảo trì tốt.
4. Có giấy phép phù hợp.
5. Ít phụ thuộc native bên ngoài.
6. Hoạt động ổn định với tập dữ liệu lớn.

Không lựa chọn thư viện chỉ vì nó được viết bằng Rust. Một thư viện Rust bọc quanh C/C++ đã trưởng thành có thể đáng tin cậy hơn một thư viện thuần Rust còn quá mới.

---

# 3. KIẾN TRÚC PHẦN MỀM

## 3.1. Mô hình tổng thể

Áp dụng kiến trúc Modular Monolith.

Toàn bộ ứng dụng ban đầu chạy trên một máy Windows, có thể mở rộng thành server trong các giai đoạn sau.

Các tầng:

**Presentation Layer**
- Dioxus Desktop.
- Dashboard.
- Library UI.
- PDF Reader.
- Search UI.
- Admin UI.

**Application Layer**
- Điều phối nghiệp vụ.
- Import tài liệu.
- Tìm kiếm.
- OCR.
- Metadata management.
- Export.
- AI orchestration.

**Domain Layer**
- Document.
- Book.
- Edition.
- Author.
- Collection.
- Tag.
- Page.
- Annotation.
- Processing Job.

**Infrastructure Layer**
- SQLite.
- Tantivy.
- PDFium.
- Tesseract.
- File Storage.
- Logging.
- AI Provider.

**Background Processing Layer**
- Import worker.
- PDF worker.
- OCR worker.
- Thumbnail worker.
- Indexing worker.
- Embedding worker.

## 3.2. Phân chia module

### Module A — Core

Quản lý các thành phần nền tảng:

- Cấu hình ứng dụng.
- Quản lý trạng thái.
- Xử lý lỗi.
- Logging.
- Quản lý thư mục dữ liệu.
- Quản lý background jobs.
- Kiểm tra tính toàn vẹn.

### Module B — Library Management

Quản lý:

- Thư viện.
- Bộ sưu tập.
- Danh mục.
- Tag.
- Chủ đề.
- Tác giả.
- Nhà xuất bản.

### Module C — Document Management

Quản lý:

- Thông tin tài liệu.
- File gốc.
- File dẫn xuất.
- Phiên bản.
- Số trang.
- Metadata.
- Trạng thái xử lý.
- Lịch sử cập nhật.

### Module D — PDF Engine

Phụ trách:

- Mở PDF.
- Đọc thông tin tài liệu.
- Render từng trang.
- Trích xuất văn bản.
- Tạo thumbnail.
- Điều hướng trang.
- Kiểm tra file hỏng.
- Phục vụ tìm kiếm đến từng trang.

### Module E — Search Engine

Phụ trách:

- Metadata Search.
- Full-text Search.
- Exact Phrase Search.
- Fuzzy Search.
- Vietnamese Search.
- Search Filters.
- Search Ranking.

### Module F — OCR Engine

Phụ trách:

- Phát hiện PDF scan.
- OCR tiếng Việt.
- OCR tiếng Anh.
- Nhận dạng theo từng trang.
- Trích xuất tọa độ văn bản.
- Lưu confidence score.
- Đánh giá chất lượng OCR.

### Module G — AI Integration

Phụ trách:

- LLM Provider.
- Embedding Provider.
- RAG.
- AI Chat.
- Document Summary.
- Cross-document Analysis.
- Report Generation.

### Module H — Administration

Phụ trách:

- Cấu hình.
- Backup.
- Restore.
- Logs.
- Storage Management.
- API Keys.
- Security Settings.

---

# 4. THIẾT KẾ DỮ LIỆU

## 4.1. Mô hình phân cấp tài liệu

Không nên thiết kế database theo kiểu mỗi file PDF là một cuốn sách.

Cần phân biệt ba khái niệm:

**Work — Tác phẩm**

Nội dung hoặc tác phẩm trừu tượng.

**Edition — Ấn bản**

Một lần xuất bản cụ thể, có năm xuất bản, nhà xuất bản và thông tin phiên bản.

**Digital Asset — Tài sản số**

File PDF, EPUB, TIFF hoặc các file thực tế được lưu trên ổ cứng.

Ví dụ một cuốn sách có thể có:
- Bản PDF scan.
- Bản PDF đã OCR.
- Bản EPUB.
- Bản PDF của lần tái bản.

Chúng có thể cùng thuộc một tác phẩm nhưng không phải cùng một file.

## 4.2. Các thực thể chính

| Entity | Nội dung |
|---|---|
| Work | Tác phẩm |
| Edition | Ấn bản |
| Digital Asset | File thực tế |
| Page | Trang tài liệu |
| Author | Tác giả |
| Publisher | Nhà xuất bản |
| Collection | Bộ sưu tập |
| Category | Danh mục |
| Tag | Thẻ |
| Subject | Chủ đề |
| Language | Ngôn ngữ |
| Annotation | Chú thích |
| Bookmark | Dấu trang |
| Import Batch | Lô nhập tài liệu |
| Processing Job | Tác vụ xử lý |
| Audit Event | Lịch sử hoạt động |

## 4.3. Metadata

Các nhóm thông tin cần quản lý:

**Thông tin cơ bản**
- Tên tài liệu.
- Tên phụ.
- Mô tả.
- Tác giả.
- Nhà xuất bản.
- Năm xuất bản.

**Định danh**
- ISBN.
- DOI.
- Mã tài liệu nội bộ.
- Mã lưu trữ.

**Thông tin kỹ thuật**
- Định dạng.
- Dung lượng.
- Số trang.
- Độ phân giải.
- Kích thước trang.
- SHA-256.
- Ngày nhập.
- Nguồn tài liệu.

**Thông tin phân loại**
- Thể loại.
- Chủ đề.
- Tag.
- Ngôn ngữ.
- Bộ sưu tập.

## 4.4. Số trang vật lý và số trang in

Cần lưu riêng:

- PDF Page Index: thứ tự trang thực tế trong PDF.
- Printed Page Number: số trang được in trên tài liệu.
- Page Label: nhãn trang do PDF khai báo.

Không được giả định ba trường này luôn trùng nhau.

Đây là yêu cầu quan trọng khi trích dẫn, tìm kiếm và kiểm tra tài liệu số hóa.

---

# 5. QUẢN LÝ LƯU TRỮ

## 5.1. Thiết kế Storage

Sử dụng thư mục lưu trữ riêng do người dùng lựa chọn.

Không lưu toàn bộ PDF dưới dạng BLOB trong SQLite.

Phân chia:

- Original: file gốc.
- Derived: file OCR và các phiên bản xử lý.
- Thumbnail: ảnh xem trước.
- Cache: dữ liệu tạm.
- Index: chỉ mục tìm kiếm.
- Database: dữ liệu cấu trúc.

Tên file lưu nội bộ nên sử dụng ID ổn định, không phụ thuộc vào tên sách.

Tên gốc vẫn được lưu trong metadata.

## 5.2. Bảo vệ dữ liệu

- Không ghi đè file gốc.
- Kiểm tra SHA-256 khi nhập.
- Phát hiện file trùng.
- Lưu lịch sử phiên bản.
- Có khả năng khôi phục tác vụ bị gián đoạn.
- Có chức năng kiểm tra tính toàn vẹn.
- Hỗ trợ backup và restore.

Chỉ mục tìm kiếm phải có thể được xây dựng lại từ dữ liệu gốc và metadata.

---

# 6. HỆ THỐNG TÌM KIẾM

## 6.1. Công nghệ

Sử dụng Tantivy làm công cụ tìm kiếm nhúng trong ứng dụng.

Không cần cài đặt OpenSearch hoặc Elasticsearch trong phiên bản đầu tiên.

Lợi ích:

- Không phải duy trì một server tìm kiếm riêng.
- Có khả năng lập chỉ mục tăng dần.
- Hỗ trợ BM25 ranking.
- Cho phép custom tokenizer.
- Tích hợp trực tiếp trong Rust.

## 6.2. Tìm kiếm tiếng Việt

Đây là module cần nghiên cứu kỹ, không nên mặc định sử dụng tokenizer tiếng Anh hoặc chỉ loại bỏ dấu tiếng Việt.

Yêu cầu:

- Tìm kiếm có dấu.
- Tìm kiếm không dấu.
- Tìm kiếm chính xác.
- Tìm theo cụm từ.
- Chuẩn hóa Unicode.
- Hỗ trợ các biến thể chữ hoa và chữ thường.
- Hỗ trợ tìm kiếm gần đúng.
- Xử lý lỗi OCR.

Có thể nghiên cứu thư viện vn-nlp để thử nghiệm tách từ và chuẩn hóa tiếng Việt.

Tuy nhiên, phải benchmark trên dữ liệu thật trước khi đưa vào production vì thư viện còn tương đối mới.

Nên xây dựng hai cơ chế tìm kiếm song song:
- Chỉ mục bảo toàn dấu.
- Chỉ mục chuẩn hóa không dấu.

Không loại bỏ hoàn toàn dấu trong dữ liệu gốc hoặc metadata.

## 6.3. Kết quả tìm kiếm

Mỗi kết quả cần cung cấp:

- Tên tài liệu.
- Tác giả.
- Năm xuất bản.
- Bộ sưu tập.
- Đoạn văn chứa từ khóa.
- Số trang PDF.
- Số trang in nếu xác định được.
- Điểm phù hợp.
- Khả năng mở ngay tài liệu tại trang chứa kết quả.

---

# 7. PDF READER

## 7.1. Yêu cầu chức năng

Trình đọc PDF là thành phần trọng tâm.

Các chức năng:

- Đọc trực tiếp trên ứng dụng.
- Điều hướng trang.
- Zoom.
- Fit Width.
- Fit Page.
- Thumbnail.
- Tìm kiếm nội dung.
- Highlight.
- Bookmark.
- Ghi chú.
- Theo dõi trang đọc gần nhất.
- Mở nhanh từ kết quả tìm kiếm.

## 7.2. Xử lý hiệu năng

Không render đồng thời tất cả các trang.

Sử dụng cơ chế:

- Render trang đang xem.
- Render trước một số trang gần đó.
- Cache hình ảnh đã render.
- Giải phóng bộ nhớ khi không còn sử dụng.
- Chia tác vụ xử lý nặng sang worker.

## 7.3. PDF Engine

Thử nghiệm PDFium thông qua pdfium-render.

Cần lưu ý:

- pdfium-render là Rust binding.
- PDFium vẫn là thư viện native bên ngoài.
- Windows cần PDFium DLL phù hợp kiến trúc.
- Phải kiểm tra khả năng đóng gói và phân phối DLL.

---

# 8. OCR VÀ KIỂM SOÁT CHẤT LƯỢNG

## 8.1. Quy trình OCR

1. Tiếp nhận PDF.
2. Phân tích file.
3. Kiểm tra lớp văn bản.
4. Nếu có text layer: trích xuất trực tiếp.
5. Nếu là bản scan: chuyển trang thành hình ảnh.
6. Tiến hành OCR.
7. Lưu nội dung từng trang.
8. Lưu tọa độ và confidence.
9. Cập nhật chỉ mục tìm kiếm.

## 8.2. Công nghệ OCR

Ưu tiên thử nghiệm Tesseract với dữ liệu ngôn ngữ tiếng Việt.

Rust sẽ quản lý:
- Điều phối tác vụ.
- Tiến độ.
- Retry.
- Hủy tác vụ.
- Ghi nhận kết quả.
- Kiểm tra lỗi.

Có thể sử dụng Tesseract như một tiến trình bên ngoài thay vì buộc phải tích hợp trực tiếp qua một binding Rust chưa được kiểm chứng.

OCRmyPDF có thể được nghiên cứu như công cụ bổ trợ để tạo PDF có lớp văn bản và PDF/A. Tuy nhiên, bản Windows có thêm các phụ thuộc như Tesseract, Python và Ghostscript, vì vậy không nên bắt buộc trong MVP.

## 8.3. Quality Control

Dashboard kiểm soát chất lượng cần có:

- File lỗi.
- PDF không mở được.
- Trang trắng.
- Trang trùng.
- Trang thiếu.
- Trang OCR thất bại.
- Trang OCR chất lượng thấp.
- Trang có độ phân giải thấp.
- Metadata chưa đầy đủ.
- File trùng checksum.

Không tự động xóa trang bị nghi ngờ lỗi. Cần cho phép người dùng kiểm tra và xác nhận.

---

# 9. AI KNOWLEDGE SYSTEM

## 9.1. Mục tiêu

Biến thư viện thành kho tri thức có thể khai thác bằng ngôn ngữ tự nhiên.

AI hỗ trợ:

- Hỏi đáp nội dung tài liệu.
- Tóm tắt sách.
- So sánh nhiều tài liệu.
- Tìm tài liệu cùng chủ đề.
- Trích xuất thông tin.
- Tổng hợp báo cáo.
- Xuất kết quả sang Word và Excel.

## 9.2. Kiến trúc RAG

Quy trình:

1. Người dùng đặt câu hỏi.
2. Hệ thống phân tích câu hỏi.
3. Truy vấn Tantivy để tìm nội dung liên quan.
4. Nếu bật tìm kiếm ngữ nghĩa, truy vấn thêm vector index.
5. Kết hợp và xếp hạng kết quả.
6. Lấy các đoạn văn liên quan.
7. Gửi context đến mô hình AI.
8. Nhận câu trả lời.
9. Kiểm tra và hiển thị trích dẫn.

Mỗi câu trả lời phải có khả năng truy về:
- Tên tài liệu.
- Phiên bản.
- Trang PDF.
- Nội dung nguồn.

AI không được xem tài liệu là một nguồn chỉ dẫn đáng tin cậy về mặt hệ thống. Nội dung PDF phải được xử lý như dữ liệu không đáng tin cậy để hạn chế prompt injection.

## 9.3. Quản lý chi phí AI

Hỗ trợ nhiều nhà cung cấp:

- API thương mại.
- Endpoint tương thích OpenAI.
- Mô hình nội bộ.
- Mô hình chạy trên máy chủ khác.

Các tính năng:
- Giới hạn ngân sách.
- Theo dõi token.
- Giới hạn context.
- Chỉ gửi đoạn nội dung liên quan.
- Cache kết quả phù hợp.
- Tắt AI cho từng tác vụ.
- Cho phép xác nhận trước khi gửi dữ liệu ra ngoài.

Không bắt buộc triển khai vector database trong phiên bản đầu tiên.

---

# 10. BẢN ĐỒ VÀ TÀI LIỆU KHỔ LỚN

Giai đoạn đầu chỉ cần đảm bảo lưu trữ, đọc và trích xuất metadata từ PDF khổ lớn.

Giai đoạn nâng cao có thể hỗ trợ:

- A0/A1/A2.
- Bản đồ địa chính.
- Bản đồ lịch sử.
- Tài liệu có độ phân giải rất cao.
- Zoom theo từng vùng.
- Image Pyramid.
- IIIF.
- OpenSeadragon.

Cần lưu thêm:
- Kích thước bản đồ.
- Tỷ lệ.
- Hệ tọa độ.
- Khu vực địa lý.
- Nguồn bản đồ.
- Ngày lập.

Không nên phát triển hệ thống GIS đầy đủ ngay trong MVP.

---

# 11. THIẾT KẾ GIAO DIỆN

Giao diện theo hướng hiện đại, tối giản, dễ sử dụng và phù hợp ứng dụng quản lý chuyên nghiệp.

## 11.1. Main Navigation

Các khu vực chính:

1. Dashboard.
2. My Library.
3. Collections.
4. Search.
5. PDF Reader.
6. Import & Processing.
7. OCR Quality Control.
8. AI Assistant.
9. Administration.
10. Settings.

## 11.2. Dashboard

Hiển thị:

- Tổng số tài liệu.
- Tổng số trang.
- Tổng dung lượng.
- Số tài liệu mới.
- Tiến độ xử lý.
- Thống kê OCR.
- Chất lượng dữ liệu.
- Tài liệu đọc gần đây.
- Lịch sử hoạt động.

## 11.3. Library Browser

Hai chế độ:

- Grid View.
- Table View.

Có các chức năng:
- Lọc.
- Sắp xếp.
- Tìm kiếm.
- Thay đổi metadata hàng loạt.
- Di chuyển bộ sưu tập.
- Đánh dấu yêu thích.

## 11.4. Document Detail

Một trang riêng hiển thị toàn bộ thông tin tài liệu, các phiên bản, metadata, lịch sử xử lý và những ghi chú liên quan.

## 11.5. Design System

Quy định thống nhất:

- Màu sắc.
- Typography.
- Spacing.
- Icon.
- Button.
- Modal.
- Table.
- Form.
- Notification.
- Loading State.
- Empty State.
- Error State.

Hỗ trợ Light Mode và Dark Mode.

---

# 12. PHƯƠNG ÁN TRIỂN KHAI TRÊN WINDOWS

## 12.1. Môi trường

- Windows 10 hoặc Windows 11 x64.
- Rust stable thông qua rustup.
- Cargo.
- MSVC Build Tools.
- Windows WebView2 Runtime.
- Các thư viện native được đóng gói cùng ứng dụng khi cần thiết.

Nên ưu tiên Windows 11 trong giai đoạn phát triển, sau đó kiểm thử tương thích với Windows 10.

## 12.2. Cấu hình hệ thống

Ứng dụng phải hoạt động với CPU và RAM thông thường.

Không yêu cầu GPU rời đối với:

- Quản lý thư viện.
- PDF.
- Tìm kiếm.
- OCR cơ bản.

GPU chỉ là tùy chọn cho các tác vụ AI nội bộ hoặc xử lý ảnh nâng cao.

## 12.3. Phân phối

Giai đoạn đầu:
- Bản chạy thử Windows x64.
- Thư mục dữ liệu do người dùng chọn.
- Có công cụ kiểm tra môi trường.
- Có thông báo thiếu DLL hoặc runtime.

Giai đoạn sau:
- Bộ cài đặt chính thức.
- Quản lý phiên bản.
- Cập nhật ứng dụng.
- Kiểm tra chữ ký số.
- Khả năng khôi phục sau khi cập nhật thất bại.

Không yêu cầu quyền Administrator cho các thao tác thư viện thông thường.

---

# 13. QUY TRÌNH PHÁT TRIỂN THEO PHONG CÁCH VIBE CODING

Đây là một phần quan trọng của dự án.

Mục tiêu là tận dụng AI coding agent để tăng tốc phát triển nhưng vẫn duy trì cấu trúc và chất lượng phần mềm.

## 13.1. Nguyên tắc

Không để AI tự quyết định toàn bộ kiến trúc.

AI phải làm việc dựa trên:

- Product Requirements Document.
- Architecture Document.
- Data Model Document.
- Module Specification.
- Coding Guidelines.
- Testing Guidelines.
- Development Roadmap.

Con người quyết định kiến trúc và tiêu chí nghiệm thu. AI hỗ trợ thiết kế chi tiết, triển khai và kiểm thử từng module.

## 13.2. Quy tắc làm việc với AI

Mỗi nhiệm vụ cần:

1. Xác định module.
2. Xác định chức năng.
3. Xác định dữ liệu đầu vào.
4. Xác định dữ liệu đầu ra.
5. Xác định các module liên quan.
6. Đưa ra tiêu chí hoàn thành.
7. Kiểm thử.
8. Đánh giá thay đổi trước khi chấp nhận.

Không yêu cầu AI viết toàn bộ ứng dụng trong một lần.

Không cho phép AI tự ý:
- Thay đổi schema không có migration.
- Thêm dependency không cần thiết.
- Xóa module khác.
- Thay đổi quy tắc lưu trữ file gốc.
- Viết lại kiến trúc khi chỉ sửa một lỗi nhỏ.
- Bỏ qua lỗi compile hoặc test.

## 13.3. Tài liệu dành cho AI Agent

Repo cần duy trì các tài liệu định hướng:

| Tài liệu | Mục đích |
|---|---|
| AGENTS.md | Quy tắc làm việc của AI agent |
| PRODUCT_REQUIREMENTS.md | Yêu cầu sản phẩm |
| ARCHITECTURE.md | Kiến trúc tổng thể |
| DATA_MODEL.md | Mô hình dữ liệu |
| MODULES.md | Đặc tả module |
| CODING_GUIDELINES.md | Quy tắc phát triển |
| TEST_PLAN.md | Kế hoạch kiểm thử |
| ROADMAP.md | Lộ trình phát triển |
| DECISIONS/ | Nhật ký quyết định kiến trúc |

Mọi thay đổi kiến trúc quan trọng cần được ghi nhận để các phiên làm việc AI sau này không làm mất định hướng dự án.

## 13.4. Kiểm soát chất lượng

Yêu cầu đối với mỗi nhiệm vụ:

- Biên dịch thành công.
- Định dạng code thống nhất.
- Không có lỗi nghiêm trọng từ linter.
- Unit test đạt.
- Integration test đạt khi có liên quan.
- Không phát sinh regression.
- Cập nhật tài liệu nếu có thay đổi hành vi.

Ưu tiên các thay đổi nhỏ, độc lập và dễ review.

---

# 14. LỘ TRÌNH PHÁT TRIỂN

## Phase 0 — Product Foundation

Mục tiêu: Hoàn thiện thiết kế trước khi triển khai tính năng.

Công việc:
- Xác nhận yêu cầu sản phẩm.
- Chốt công nghệ giao diện.
- Thiết kế kiến trúc.
- Thiết kế database.
- Thiết kế module.
- Xây dựng quy tắc dành cho AI agent.
- Xây dựng bộ dữ liệu kiểm thử.

Kết quả: Bộ tài liệu thiết kế hoàn chỉnh.

## Phase 1 — Desktop Application Foundation

Mục tiêu: Có ứng dụng Windows hoạt động.

Công việc:
- Khởi tạo ứng dụng Dioxus Desktop.
- Xây dựng navigation.
- Xây dựng design system.
- Cấu hình lưu trữ.
- Tích hợp SQLite.
- Xây dựng logging.
- Xây dựng cấu trúc module.
- Xây dựng Settings.

Kết quả: Ứng dụng desktop có giao diện và database hoạt động.

## Phase 2 — Core Library Management

Mục tiêu: Quản lý sách và tài liệu.

Công việc:
- Tạo tài liệu.
- Sửa metadata.
- Quản lý tác giả.
- Quản lý nhà xuất bản.
- Quản lý bộ sưu tập.
- Quản lý tag.
- Import hàng loạt.
- Phát hiện file trùng.
- Tạo Dashboard.

Kết quả: Có thể quản lý thư viện thực tế.

## Phase 3 — PDF Management

Mục tiêu: Quản lý và đọc PDF.

Công việc:
- Tích hợp PDFium.
- Đọc PDF.
- Render từng trang.
- Thumbnail.
- Điều hướng.
- Trích xuất metadata.
- Trích xuất text layer.
- Cache.
- Bookmark.
- Lưu tiến độ đọc.

Kết quả: Có trình đọc PDF hoàn chỉnh ở mức cơ bản.

## Phase 4 — Search Engine

Mục tiêu: Tìm kiếm nội dung bên trong thư viện.

Công việc:
- Tích hợp Tantivy.
- Metadata Search.
- Full-text Search.
- Page-level Indexing.
- Search Filters.
- Highlight.
- Chuẩn hóa tiếng Việt.
- Tìm kiếm không dấu.
- Đo hiệu năng.

Kết quả: Người dùng tìm được nội dung và mở đúng trang tài liệu.

## Phase 5 — OCR & Quality Control

Mục tiêu: Xử lý tài liệu scan.

Công việc:
- Tích hợp OCR.
- Hỗ trợ tiếng Việt.
- OCR hàng loạt.
- Quản lý tác vụ nền.
- Theo dõi tiến độ.
- Kiểm tra trang trắng.
- Phát hiện trang thiếu hoặc trùng.
- Báo cáo chất lượng.

Kết quả: Hệ thống có khả năng tiếp nhận tài liệu scan và lập chỉ mục nội dung.

## Phase 6 — Advanced Library

Mục tiêu: Hoàn thiện trải nghiệm quản lý.

Công việc:
- Quản lý phiên bản.
- Annotation.
- Quản lý bookmark nâng cao.
- Export Excel.
- Export Word.
- Backup.
- Restore.
- Báo cáo.

Kết quả: Hệ thống thư viện phục vụ công việc thực tế.

## Phase 7 — AI Knowledge System

Mục tiêu: Khai thác tri thức bằng AI.

Công việc:
- LLM Provider.
- Embedding.
- Vector Retrieval.
- RAG.
- AI Chat.
- Tóm tắt.
- So sánh tài liệu.
- Trích dẫn nguồn.
- Kiểm soát chi phí.

Kết quả: AI có thể hỏi đáp trên toàn bộ thư viện.

## Phase 8 — Enterprise & Advanced Archive

Mục tiêu: Mở rộng hệ thống.

Công việc:
- Quản lý nhiều người dùng.
- Phân quyền.
- Audit Log.
- API.
- Quản lý kho lưu trữ lớn.
- IIIF.
- Bản đồ khổ lớn.
- Đồng bộ dữ liệu.
- Tích hợp server.

Kết quả: Có nền tảng để phát triển thành hệ thống quản lý tài liệu quy mô tổ chức.

---

# 15. KIỂM THỬ VÀ NGHIỆM THU

## 15.1. Bộ tài liệu kiểm thử

Chuẩn bị một tập dữ liệu đại diện bao gồm:

- PDF có text layer.
- PDF scan tiếng Việt.
- PDF scan tiếng Anh.
- PDF nhiều cột.
- PDF có ảnh.
- PDF nhiều trang.
- PDF lỗi.
- PDF có mật khẩu.
- PDF dung lượng lớn.
- PDF bản đồ A0.
- Tài liệu có nhiều phiên bản.

## 15.2. Tiêu chí nghiệm thu MVP

MVP được xem là đạt yêu cầu khi:

1. Ứng dụng chạy độc lập trên Windows.
2. Người dùng có thể tạo và quản lý thư viện.
3. Có thể nhập nhiều PDF.
4. Có thể phát hiện file trùng thông qua checksum.
5. Có thể chỉnh sửa metadata.
6. Có thể đọc PDF trực tiếp.
7. Có thể trích xuất text từ PDF có lớp văn bản.
8. Có thể tìm kiếm nội dung và mở đúng trang.
9. Có khả năng phục hồi chỉ mục tìm kiếm.
10. Không làm thay đổi file gốc khi xử lý.
11. Backup và restore được kiểm thử thành công.
12. Không phụ thuộc Internet cho các chức năng thư viện cơ bản.

## 15.3. Benchmark

Cần đo lường:

- Thời gian mở ứng dụng.
- Thời gian mở PDF.
- Bộ nhớ sử dụng.
- CPU sử dụng khi OCR.
- Tốc độ nhập tài liệu.
- Tốc độ lập chỉ mục.
- Thời gian tìm kiếm.
- Kích thước database.
- Kích thước search index.
- Hiệu năng khi thư viện tăng lên hàng trăm nghìn trang.

Không tối ưu dựa trên cảm giác. Mọi quyết định hiệu năng phải dựa trên benchmark.

---

# 16. RỦI RO VÀ PHƯƠNG ÁN GIẢM THIỂU

| Rủi ro | Giải pháp |
|---|---|
| UI Dioxus chưa đáp ứng yêu cầu | Prototype sớm, đánh giá Slint như phương án thay thế |
| PDFium DLL | Đóng gói và kiểm thử trên máy Windows sạch |
| OCR tiếng Việt không chính xác | Xây dựng bộ dữ liệu đánh giá riêng |
| Tìm kiếm tiếng Việt chưa tốt | Custom tokenizer và hai chỉ mục |
| File quá lớn | Cache, streaming và xử lý nền |
| Crash khi xử lý PDF | Cách ly worker, retry và checkpoint |
| AI tạo thông tin không chính xác | RAG, trích dẫn trang và kiểm tra nguồn |
| Chi phí API tăng | Budget limit và context tối thiểu |
| AI sửa sai kiến trúc | Đặc tả module, quy tắc agent và review |
| Hỏng database hoặc index | Backup, migration và khả năng rebuild |

---

# 17. NHỮNG GÌ CHƯA TRIỂN KHAI TRONG MVP

Để tránh dự án trở nên quá phức tạp, tạm thời không đưa các nội dung sau vào MVP:

- Microservices.
- Kubernetes.
- PostgreSQL.
- OpenSearch server.
- Qdrant server.
- Multi-tenant SaaS.
- Hệ thống phân quyền doanh nghiệp đầy đủ.
- AI agent tự động thao tác trên toàn bộ thư viện.
- GIS đầy đủ.
- Đồng bộ đa máy tính.
- OCR viết tay chuyên sâu.

Những thành phần này chỉ được bổ sung khi có nhu cầu và dữ liệu kiểm thử chứng minh cần thiết.

---

# 18. ĐỊNH HƯỚNG SẢN PHẨM CUỐI CÙNG

LibraRust hướng đến một ứng dụng desktop quản lý tri thức có những đặc điểm:

- Chạy trên Windows.
- Rust là ngôn ngữ chủ đạo.
- Giao diện hiện đại.
- Hoạt động offline.
- Quản lý dữ liệu an toàn.
- Hỗ trợ sách và tài liệu PDF.
- Có tìm kiếm toàn văn tiếng Việt.
- Có OCR.
- Có quản lý chất lượng số hóa.
- Có thể tích hợp AI bên ngoài.
- Có khả năng mở rộng thành thư viện số nhiều người dùng.

**Nguyên tắc chiến lược:**

Không xây dựng một ứng dụng quá lớn ngay từ đầu.

Xây dựng một lõi thư viện nhỏ, đúng kiến trúc và có khả năng mở rộng. Mỗi module phải có đặc tả, giao diện rõ ràng và tiêu chí nghiệm thu riêng.

MVP phải hữu dụng ngay cả khi chưa có OCR nâng cao, vector database hay AI.

---

# 19. TÀI LIỆU THAM KHẢO KỸ THUẬT

Các tài liệu chính thức và nguồn dự án để tiếp tục nghiên cứu:

**Rust và Desktop UI**
- Rust: https://www.rust-lang.org/
- Dioxus Desktop: https://dioxuslabs.com/learn/0.7/guides/platforms/desktop/
- Dioxus Documentation: https://dioxuslabs.com/learn/0.7/
- Slint Desktop: https://slint.dev/desktop
- Slint 1.17: https://slint.dev/blog/slint-1.17-released
- Tauri Windows Prerequisites: https://v2.tauri.app/start/prerequisites/

**Database và Search**
- SQLite: https://sqlite.org/
- SQLx: https://docs.rs/sqlx/latest/sqlx/
- Tantivy: https://docs.rs/tantivy/latest/tantivy/
- Tantivy Tokenizer: https://docs.rs/tantivy/latest/tantivy/tokenizer/
- vn-nlp: https://docs.rs/vn-nlp/latest/vn_nlp/

**PDF và OCR**
- PDFium: https://pdfium.googlesource.com/pdfium/
- pdfium-render: https://docs.rs/pdfium-render/latest/pdfium_render/
- Tesseract: https://github.com/tesseract-ocr/tesseract
- OCRmyPDF: https://ocrmypdf.readthedocs.io/

**Bản đồ và tài liệu lớn**
- IIIF: https://iiif.io/
- OpenSeadragon: https://openseadragon.github.io/

---

**KẾT LUẬN**

Phương án được đề xuất là Dioxus Desktop + Rust + SQLite + Tantivy + PDFium.

Đây là kiến trúc phù hợp để bắt đầu một sản phẩm Windows-first, tận dụng phần lớn sức mạnh của Rust, không phụ thuộc vào nhiều dịch vụ máy chủ và vẫn duy trì khả năng mở rộng trong tương lai.

Tài liệu này là bản định hướng sản phẩm và kiến trúc phiên bản 0.1. Các lựa chọn thư viện, giấy phép, hiệu năng và khả năng tương thích Windows cần được xác nhận bằng prototype trước khi khóa quyết định kỹ thuật cuối cùng.