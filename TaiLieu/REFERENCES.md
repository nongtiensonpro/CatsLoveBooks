# REFERENCES — NGUỒN THAM KHẢO KỸ THUẬT

**Phiên bản:** 0.1  
**Khảo sát lần cuối:** 2026-12-13  
**Mục đích:** Ghi lại các nguồn chính thức và phiên bản đã được xem xét khi xây dựng tài liệu Phase 0.

> **Lưu ý:** Phiên bản trong tài liệu là mốc khảo sát, không phải cam kết pin vĩnh viễn. Trước khi nâng cấp dependency, phải kiểm tra lại license, MSRV, breaking changes và chạy `cargo deny` + test suite.

---

## 1. NGÔN NGỮ VÀ RUNTIME

| Thành phần | Phiên bản khảo sát | Nguồn |
|---|---|---|
| Rust | stable, MSRV workspace dự kiến 1.98 | https://www.rust-lang.org/ |
| Tokio | 1.x | https://tokio.rs/ |
| Dioxus | 0.7.10 (stable line 0.7; 0.8 còn alpha) | https://dioxuslabs.com/blog/release-070/ · https://crates.io/crates/dioxus-desktop |
| Dioxus Desktop | 0.7.x, WebView2 trên Windows | https://dioxuslabs.com/learn/0.7/guides/platforms/desktop/ |
| Wry / Tao | theo Dioxus Desktop | https://github.com/tauri-apps/wry · https://github.com/tauri-apps/tao |

**Ghi chú:**
- Dioxus 0.7 có Subsecond hot-patching, Dioxus Native/Blitz (chưa dùng làm renderer chính), Dioxus Primitives, bundling cải thiện.
- Ứng dụng vẫn dùng WebView2, không phải renderer native thuần.
- Dioxus Desktop hỗ trợ custom asset handler/protocol để phục vụ file runtime; cần spike ở Phase 3.

---

## 2. DATABASE VÀ STORAGE

| Thành phần | Phiên bản khảo sát | Nguồn |
|---|---|---|
| SQLite | 3.4x/3.5x, bundled qua SQLx | https://sqlite.org/ |
| SQLx | 0.9.1 | https://crates.io/crates/sqlx |
| SQLx SQLite | 0.9.x | https://docs.rs/sqlx/latest/sqlx/ |
| `sqlite-vec` | 0.1.9 (pre-v1) | https://alexgarcia.xyz/sqlite-vec/ · https://crates.io/crates/sqlite_vec |
| `keyring` | 3.6.x | https://crates.io/crates/keyring |
| `aes-gcm` | 0.10.x | https://crates.io/crates/aes-gcm |
| `argon2` | 0.5.x | https://crates.io/crates/argon2 |

**Ghi chú:**
- SQLx 0.9 yêu cầu Rust 1.94+; workspace có thể cao hơn do Wasmtime.
- `sqlite-vec` là brute-force KNN, phù hợp thư viện cá nhân/nghiên cứu; chưa dùng cho hàng chục triệu vector.
- Windows Credential Manager là nơi lưu API key; database chỉ lưu `key_ref`.

---

## 3. TÌM KIẾM

| Thành phần | Phiên bản khảo sát | Nguồn |
|---|---|---|
| Tantivy | 0.27.0, MSRV 1.88 | https://crates.io/crates/tantivy · https://docs.rs/tantivy/ |
| Tantivy tokenizer API | 0.7.x | https://docs.rs/tantivy/latest/tantivy/tokenizer/ |
| `vn-nlp` | 0.1.x (thử nghiệm) | https://docs.rs/vn-nlp/latest/vn_nlp/ |

**Ghi chú kỹ thuật:**
- `AsciiFoldingFilter` của Tantivy xử lý phần lớn dấu tiếng Việt nhưng **không** chuyển `đ`/`Đ` thành `d`; phải viết filter riêng trước folding.
- Custom tokenizer phải được đăng ký lại mỗi lần mở index, vì Tantivy chỉ lưu tên analyzer trong metadata.
- Nên dùng `parse_query_lenient` để tránh lỗi cú pháp với ký tự đặc biệt.
- Tham khảo thực chiến: https://viblo.asia/p/series-xay-dung-profile-bai-hoc-30-xay-dung-bo-may-tim-kiem-toan-van-toc-do-cao-cho-du-an-va-bai-viet-bang-rust-ZoJjeO8z4Y7

---

## 4. PDF VÀ TÀI LIỆU

| Thành phần | Phiên bản khảo sát | Nguồn |
|---|---|---|
| PDFium | build 8179 (theo `pdfium_latest`) | https://pdfium.googlesource.com/pdfium/ |
| `pdfium-render` | 0.9.7 | https://crates.io/crates/pdfium-render |
| PDFium binaries | bblanchon/pdfium-binaries | https://github.com/bblanchon/pdfium-binaries/releases |
| `rbook` (EPUB 2/3) | 0.7.10 | https://crates.io/crates/rbook |
| `lopdf` | 0.3x (dự phòng đọc/ghi cấu trúc PDF) | https://crates.io/crates/lopdf |
| `image` | 0.25.x | https://crates.io/crates/image |

**Ghi chú:**
- `pdfium-render` không kèm PDFium; phải đóng gói `pdfium.dll` đúng kiến trúc.
- Hỗ trợ bind runtime từ thư mục ứng dụng, fallback system library.
- `FPDF_GetPageLabel` tồn tại trong API PDFium; dùng để đọc page label.
- PDFium là native library; cần kiểm thử trên máy Windows sạch và có cơ chế báo thiếu DLL.

---

## 5. OCR

| Thành phần | Phiên bản khảo sát | Nguồn |
|---|---|---|
| Tesseract | 5.5.x | https://github.com/tesseract-ocr/tesseract |
| `tesseract-rs` | 0.6.1 | https://crates.io/crates/tesseract-rs |
| tessdata | `tessdata_fast`, `tessdata_best`, legacy | https://github.com/tesseract-ocr/tessdata · https://tesseract-ocr.github.io/tessdoc/Data-Files.html |
| OCRmyPDF | 16.x (chỉ tham khảo) | https://ocrmypdf.readthedocs.io/ |

**Ghi chú:**
- Tiếng Việt dùng `vie.traineddata`; có thể kết hợp `vie+eng`.
- `tessdata_fast` nhanh, nhỏ; `tessdata_best` chính xác hơn nhưng chậm và nặng.
- MVP ưu tiên gọi `tesseract` CLI như sidecar để cô lập crash; `tesseract-rs` là phương án nhúng được đánh giá sau.
- OCRmyPDF phụ thuộc Python/Ghostscript, không bắt buộc trong MVP.

---

## 6. AI VÀ HTTP

| Thành phần | Phiên bản khảo sát | Nguồn |
|---|---|---|
| `reqwest` | 0.12.x | https://crates.io/crates/reqwest |
| `axum` | 0.8.9 | https://crates.io/crates/axum |
| `tower-http` | 0.7.x | https://crates.io/crates/tower-http |
| OpenAI API | theo tài liệu hiện hành | https://platform.openai.com/docs |
| Anthropic API | theo tài liệu hiện hành | https://docs.anthropic.com/ |
| Gemini API | theo tài liệu hiện hành | https://ai.google.dev/gemini-api/docs |
| Ollama API | theo tài liệu hiện hành | https://github.com/ollama/ollama/blob/main/docs/api.md |
| llama.cpp server | OpenAI-compatible | https://github.com/ggml-org/llama.cpp |

**Ghi chú:**
- Provider adapter phải cô lập format request/response; application layer chỉ làm việc với DTO chung.
- Streaming dùng SSE; phải hỗ trợ hủy giữa chừng.
- Không gửi dữ liệu nếu người dùng chưa xác nhận (trừ khi bật “always allow” cho provider đó).

---

## 7. EXPORT VÀ PLUGIN

| Thành phần | Phiên bản khảo sát | Nguồn |
|---|---|---|
| `rust_xlsxwriter` | 0.105.0 | https://crates.io/crates/rust_xlsxwriter |
| `docx-rs` | 0.4.22 | https://crates.io/crates/docx-rs |
| `zip` | 8.x/9.x (theo dependency) | https://crates.io/crates/zip |
| Wasmtime | 51.0.1 stable; 52 đang RC | https://crates.io/crates/wasmtime |
| WASI / Component Model | WASI Preview 2, `wasm32-wasip2` | https://docs.wasmtime.dev/ |
| `clap` | 4.5.x | https://crates.io/crates/clap |
| `tracing` | 0.1.x | https://crates.io/crates/tracing |

**Ghi chú:**
- `docx-rs` phù hợp xuất báo cáo; không dùng để đọc DOCX phức tạp.
- Wasmtime 51 yêu cầu MSRV 1.98; nếu chưa dùng plugin ở MVP, có thể tách feature để giảm MSRV.
- Plugin dùng Component Model + WIT; cấp quyền theo capability; giới hạn fuel/epoch/memory.

---

## 8. KIỂM THỬ VÀ CHẤT LƯỢNG

| Thành phần | Nguồn |
|---|---|
| `criterion` | https://crates.io/crates/criterion |
| `insta` (snapshot testing) | https://crates.io/crates/insta |
| `proptest` | https://crates.io/crates/proptest |
| `cargo-nextest` | https://nexte.st/ |
| `cargo-deny` | https://github.com/EmbarkStudios/cargo-deny |
| `cargo-audit` | https://github.com/RustSec/rustsec |
| `cargo-llvm-cov` | https://github.com/taiki-e/cargo-llvm-cov |
| GitHub Actions | https://docs.github.com/actions |

---

## 9. TIÊU CHUẨN VÀ TÀI LIỆU THAM KHẢO KHÁC

| Chủ đề | Nguồn |
|---|---|
| Semantic Versioning | https://semver.org/ |
| Conventional Commits | https://www.conventionalcommits.org/ |
| Contributor Covenant | https://www.contributor-covenant.org/ |
| RFC 2119 | https://www.rfc-editor.org/rfc/rfc2119 |
| WCAG 2.2 | https://www.w3.org/TR/WCAG22/ |
| ISBN | https://www.isbn-international.org/ |
| DOI | https://www.doi.org/ |
| BibTeX | https://bibtex.org/ |
| IIIF | https://iiif.io/ |
| OpenSeadragon | https://openseadragon.github.io/ |
| Windows App SDK / WebView2 | https://learn.microsoft.com/microsoft-edge/webview2/ |
| Windows Credential Manager | https://learn.microsoft.com/windows/win32/secauthn/credential-manager |

---

## 10. QUY TRÌNH CẬP NHẬT TÀI LIỆU NÀY

1. Chỉ ghi nguồn chính thức hoặc bài viết kỹ thuật có thể kiểm chứng.
2. Ghi ngày khảo sát và phiên bản thực tế.
3. Khi nâng cấp dependency lớn, cập nhật bảng và ghi chú breaking change.
4. Không đưa số liệu benchmark từ bài viết bên ngoài vào như cam kết của dự án; chỉ dùng làm tham khảo.
5. Các quyết định chọn công nghệ phải được ghi thành ADR, không chỉ nằm trong danh sách nguồn.
