# GLOSSARY — THUẬT NGỮ DỰ ÁN LIBRARUST

**Phiên bản:** 1.0  
**Cập nhật:** 2026-12-13

Tài liệu này là nguồn thống nhất thuật ngữ cho tài liệu, code, UI và thảo luận. Khi một thuật ngữ có thể gây nhầm lẫn, dùng đúng định nghĩa tại đây thay vì tự đặt cách hiểu mới.

---

## 1. MÔ HÌNH TÀI LIỆU

| Thuật ngữ | Tiếng Việt | Định nghĩa |
|---|---|---|
| **Work** | Tác phẩm | Nội dung trí tuệ trừu tượng, độc lập với một lần xuất bản hoặc một file cụ thể. Ví dụ: “Truyện Kiều”. |
| **Edition** | Ấn bản | Một lần xuất bản cụ thể của Work: nhà xuất bản, năm, ISBN, ngôn ngữ, số trang. Một Work có thể có nhiều Edition. |
| **Digital Asset** | Tài sản số | Một file cụ thể thuộc Edition: PDF scan, PDF OCR, EPUB, TIFF, ảnh. Một Edition có thể có nhiều Digital Asset. |
| **Original** | Bản gốc | File người dùng nhập vào. **Không bao giờ bị sửa, ghi đè hoặc di chuyển bởi ứng dụng.** |
| **Derived Asset** | Tài sản dẫn xuất | File do ứng dụng tạo từ Original: thumbnail, text, OCR JSON, PDF có text layer. Có thể xóa và tạo lại. |
| **Blob** | Khối nhị phân | Nội dung file gốc, định danh duy nhất bằng SHA-256, lưu content-addressed. Nhiều Digital Asset có thể trỏ tới cùng Blob nếu nội dung giống hệt. |
| **Page** | Trang | Một trang vật lý trong Digital Asset, định danh bằng `(asset_id, page_index)`. |
| **Page Index** | Chỉ số trang | Vị trí trang trong file, **0-based**, khớp PDFium và API nội bộ. |
| **Printed Page Number** | Số trang in | Số hoặc ký hiệu in trên trang giấy (có thể là “xii”, “A-12”, “1”). Không được giả định trùng `page_index`. |
| **Page Label** | Nhãn trang | Nhãn do PDF khai báo qua `/PageLabels`, ví dụ “i”, “ii”, “1”, “2”. Có thể NULL. |
| **Page Mapping** | Ánh xạ trang | Quan hệ giữa `page_index`, `page_label` và `printed_page_number`. Được lưu và hiển thị riêng. |

---

## 2. QUẢN LÝ THƯ VIỆN

| Thuật ngữ | Định nghĩa |
|---|---|
| **Collection** | Bộ sưu tập do người dùng tạo, có thể lồng nhau, chứa Work. Khác với thư mục vật lý. |
| **Tag** | Nhãn ngang, dùng chung toàn thư viện, không phân cấp. |
| **Subject** | Chủ đề có phân cấp, thường dùng cho phân loại thư viện. |
| **Category** | Danh mục do người dùng hoặc hệ thống định nghĩa; có thể ánh xạ tới Subject. |
| **Agent** | Tác nhân sáng tạo/tổ chức: cá nhân hoặc tổ chức (tác giả, dịch giả, nhà xuất bản, họa sĩ). |
| **Contributor Role** | Vai trò của Agent với Work/Edition: author, editor, translator, illustrator, compiler, publisher. |
| **Import Batch** | Một lần nhập nhiều file, có thống kê và trạng thái riêng. |
| **Duplicate** | File có cùng SHA-256 với Blob đã tồn tại. Có thể là duplicate vật lý hoặc cùng nội dung nhưng metadata khác. |
| **Reading Progress** | Trạng thái đọc: trang cuối, vị trí cuộn, zoom. |
| **Annotation** | Chú thích trên tài liệu: highlight, note, bookmark, drawing. |
| **Bookmark** | Một loại Annotation đánh dấu trang; có nhãn và thứ tự. |

---

## 3. XỬ LÝ TÀI LIỆU

| Thuật ngữ | Định nghĩa |
|---|---|
| **Text Layer** | Lớp văn bản có sẵn trong PDF, trích xuất được mà không cần OCR. |
| **Scanned PDF** | PDF chỉ chứa ảnh trang, không có text layer hữu ích. |
| **OCR** | Optical Character Recognition — nhận dạng ký tự từ ảnh trang. |
| **OCR Confidence** | Điểm tin cậy 0–100 do Tesseract trả về cho từ/khối/trang. |
| **Block** | Vùng văn bản hoặc hình ảnh trên trang, có bounding box và thứ tự đọc. |
| **Bounding Box (bbox)** | Hình chữ nhật `(x0, y0, x1, y1)` trong hệ tọa độ trang PDF (point). |
| **Deskew** | Hiệu chỉnh trang bị nghiêng trước khi OCR. |
| **DPI** | Số điểm ảnh trên inch khi render trang để OCR. |
| **Quality Control (QC)** | Tập kiểm tra phát hiện trang trắng, trang mờ, trang thiếu, OCR lỗi, metadata thiếu. |
| **Perceptual Hash** | Mã băm ảnh (ví dụ dHash) dùng phát hiện trang trùng gần đúng. |
| **Searchable PDF** | PDF dẫn xuất có thêm text layer từ OCR. Không thay thế Original. |

---

## 4. TÌM KIẾM

| Thuật ngữ | Định nghĩa |
|---|---|
| **Full-text Search (FTS)** | Tìm kiếm trên nội dung văn bản, không chỉ metadata. |
| **BM25** | Thuật toán xếp hạng kết quả dựa trên tần suất từ và độ dài tài liệu. |
| **Tokenizer** | Bộ tách văn bản thành token. |
| **Analyzer** | Chuỗi tokenizer + các token filter (lowercase, folding, stemming…). |
| **Diacritics-preserving** | Chỉ mục giữ nguyên dấu tiếng Việt. |
| **Diacritics-folded** | Chỉ mục chuẩn hóa không dấu; phải xử lý riêng `đ`/`Đ` vì Unicode NFD không tách được. |
| **Fuzzy Search** | Tìm gần đúng, cho phép sai khác ký tự (Levenshtein). |
| **Phrase Search** | Tìm chính xác cụm từ, cần thông tin vị trí token. |
| **Snippet** | Đoạn trích quanh từ khóa, có highlight. |
| **RRF** | Reciprocal Rank Fusion — hợp nhất nhiều danh sách xếp hạng. |
| **Recall@k** | Tỷ lệ tài liệu liên quan nằm trong top-k kết quả. |
| **Index** | Chỉ mục Tantivy. Luôn có thể xây dựng lại từ database + file gốc. |

---

## 5. AI VÀ TRI THỨC

| Thuật ngữ | Định nghĩa |
|---|---|
| **BYOK** | Bring Your Own Key — người dùng tự cung cấp API key và trả chi phí. |
| **LLM** | Large Language Model. |
| **Provider** | Dịch vụ hoặc endpoint cung cấp LLM/embedding: OpenAI, Anthropic, Gemini, OpenRouter, Ollama, llama.cpp… |
| **Embedding** | Vector biểu diễn ngữ nghĩa của đoạn văn bản. |
| **Chunk** | Đoạn văn bản được chia nhỏ để embedding và retrieval, thường 300–600 token, có overlap. |
| **RAG** | Retrieval-Augmented Generation — truy xuất ngữ cảnh rồi mới sinh câu trả lời. |
| **Retrieval** | Bước tìm chunk liên quan bằng BM25, vector hoặc kết hợp. |
| **Hybrid Search** | Kết hợp full-text và vector search. |
| **Rerank** | Xếp hạng lại kết quả sau retrieval bằng mô hình hoặc heuristic. |
| **Citation** | Trích dẫn nguồn: `asset_id`, `page_index`, đoạn trích. |
| **Prompt Injection** | Nội dung độc hại trong tài liệu cố gắng điều khiển AI. Tài liệu luôn là dữ liệu không đáng tin cậy. |
| **Budget** | Giới hạn chi phí/token theo tháng hoặc theo tác vụ. |
| **Context Window** | Số token tối đa mô hình nhận trong một lần gọi. |

---

## 6. KIẾN TRÚC VÀ VẬN HÀNH

| Thuật ngữ | Định nghĩa |
|---|---|
| **Modular Monolith** | Một tiến trình duy nhất nhưng chia module rõ ràng, có ranh giới phụ thuộc. |
| **Hexagonal Architecture** | Domain/application ở giữa, adapter ở ngoài; phụ thuộc hướng vào trong. |
| **Port** | Trait do application định nghĩa cho hạ tầng (repository, search, OCR…). |
| **Adapter** | Cài đặt port bằng công nghệ cụ thể (SQLite, Tantivy, PDFium…). |
| **Composition Root** | Nơi duy nhất lắp ráp adapter và application service: `main.rs` của desktop/CLI. |
| **Job** | Tác vụ nền có trạng thái, tiến độ, retry và hủy. |
| **Worker** | Thành phần thực thi Job. |
| **Lease** | Thời hạn một worker giữ Job; hết hạn thì Job có thể được worker khác nhận. |
| **Backpressure** | Cơ chế giới hạn hàng đợi/tốc độ khi tác vụ đến nhanh hơn khả năng xử lý. |
| **WAL** | SQLite Write-Ahead Logging, cho phép đọc trong khi ghi. |
| **Migration** | Thay đổi schema có kiểm soát, forward-only. |
| **Snapshot** | Bản sao database tại một thời điểm (`VACUUM INTO`). |
| **Content-addressed Storage** | Lưu file theo hash nội dung; cùng nội dung chỉ lưu một lần. |
| **Atomically Swap** | Thay thế thư mục/index bằng rename + con trỏ `current`, tránh trạng thái nửa vời. |
| **Graceful Degradation** | Giảm tính năng khi thiếu thành phần (ví dụ không có AI key vẫn dùng thư viện bình thường). |

---

## 7. BẢO MẬT VÀ RIÊNG TƯ

| Thuật ngữ | Định nghĩa |
|---|---|
| **Telemetry** | Dữ liệu sử dụng gửi về server. LibraRust **không có** telemetry. |
| **Crash Report** | Báo cáo lỗi tùy chọn, opt-in, không chứa nội dung tài liệu. |
| **Credential Manager** | Kho bí mật của Windows, dùng lưu API key. |
| **Vault** | Kho tài liệu nhạy cảm được mã hóa. |
| **AES-256-GCM** | Mã hóa có xác thực, dùng cho Vault. |
| **Argon2id** | Hàm dẫn xuất khóa từ mật khẩu, dùng cho Vault. |
| **DEK / KEK** | Data Encryption Key / Key Encryption Key. |
| **Capability** | Quyền cụ thể cấp cho plugin (đọc metadata, tìm kiếm…). |
| **Sandbox** | Môi trường cách ly plugin hoặc tác vụ không đáng tin cậy. |
| **Supply Chain** | Rủi ro từ dependency, build script, binary bên thứ ba. |

---

## 8. QUY ƯỚC VIẾT TẮT

| Viết tắt | Đầy đủ |
|---|---|
| ADR | Architecture Decision Record |
| API | Application Programming Interface |
| CER / WER | Character Error Rate / Word Error Rate |
| CLI | Command-Line Interface |
| DB | Database |
| DTO | Data Transfer Object |
| FTS | Full-text Search |
| GUI | Graphical User Interface |
| ID | Identifier |
| IPC | Inter-Process Communication |
| OCR | Optical Character Recognition |
| PRD | Product Requirements Document |
| QC | Quality Control |
| RAG | Retrieval-Augmented Generation |
| RRF | Reciprocal Rank Fusion |
| UI / UX | User Interface / User Experience |
| WASM | WebAssembly |
| WAL | Write-Ahead Logging |
