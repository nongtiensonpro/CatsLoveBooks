# LIBRARUST — BỘ TÀI LIỆU DỰ ÁN

**Phiên bản:** 0.1  
**Cập nhật:** 2026-12-13  
**Trạng thái:** Phase 0 — Product Foundation  
**Ngôn ngữ tài liệu:** Tiếng Việt (thuật ngữ kỹ thuật giữ tiếng Anh khi cần)

---

## 1. TÓM TẮT

LibraRust là ứng dụng desktop quản lý thư viện số và tri thức, định hướng:

- **Rust-first**, **local-first**, **offline-first**.
- Windows 10/11 x64 là nền tảng chính thức đầu tiên.
- Quản lý Work → Edition → Digital Asset, không coi mỗi file PDF là một cuốn sách.
- PDF reader, tìm kiếm toàn văn tiếng Việt, OCR, quản lý chất lượng số hóa.
- AI theo mô hình **BYOK** (Bring Your Own Key), không bắt buộc và không gửi dữ liệu mặc định.
- **Community Edition:** miễn phí, mã nguồn mở, không feature gating, không telemetry.
- Giấy phép dự kiến: **Apache License 2.0**.

Thư mục làm việc `CatsLoveBooks` chứa cả workspace Rust và bộ tài liệu thiết kế. Tên sản phẩm và repository chính thức là **LibraRust**.

---

## 2. BẢN ĐỒ TÀI LIỆU

### 2.1. Tài liệu nguồn

| Tài liệu | Nội dung | Trạng thái |
|---|---|---|
| [`YTuongChung.txt`](./YTuongChung.txt) | Mô hình cấp phép LibraRust Community Edition v2.0 | Final |
| [`TaiLieu1.md`](./TaiLieu1.md) | Kế hoạch định hướng sản phẩm và kỹ thuật v0.1 | Draft |

### 2.2. Tài liệu Phase 0

| Tài liệu | Mục đích | Trạng thái |
|---|---|---|
| [`PRODUCT_REQUIREMENTS.md`](./PRODUCT_REQUIREMENTS.md) | Yêu cầu sản phẩm, persona, phạm vi, tiêu chí nghiệm thu | Draft 0.1 |
| [`ARCHITECTURE.md`](./ARCHITECTURE.md) | Kiến trúc tổng thể, workspace crate, luồng dữ liệu, runtime | Draft 0.1 |
| [`DATA_MODEL.md`](./DATA_MODEL.md) | Mô hình dữ liệu, DDL SQLite, quy tắc lưu trữ và migration | Draft 0.1 |
| [`MODULES.md`](./MODULES.md) | Đặc tả từng module, interface, tiêu chí nghiệm thu | Draft 0.1 |
| [`UI_UX_SPEC.md`](./UI_UX_SPEC.md) | Screen map, design system, trạng thái UI, accessibility | Draft 0.1 |
| [`CODING_GUIDELINES.md`](./CODING_GUIDELINES.md) | Quy tắc code Rust, async, DB, UI, bảo mật, dependency | Draft 0.1 |
| [`TEST_PLAN.md`](./TEST_PLAN.md) | Chiến lược test, fixture, benchmark, release gate | Draft 0.1 |
| [`ROADMAP.md`](./ROADMAP.md) | Lộ trình Phase 0–8, mốc bàn giao, tiêu chí thoát phase | Draft 0.1 |
| [`AGENTS.md`](./AGENTS.md) | Quy tắc làm việc với AI coding agent | 1.0 |
| [`DECISIONS/`](./DECISIONS/) | Architecture Decision Records (ADR) | Đang duy trì |
| [`REFERENCES.md`](./REFERENCES.md) | Nguồn tham khảo kỹ thuật và phiên bản đã khảo sát | 0.1 |
| [`GLOSSARY.md`](./GLOSSARY.md) | Thuật ngữ thống nhất toàn dự án | 1.0 |

### 2.3. Tài liệu cộng đồng

| Tài liệu | Mục đích | Trạng thái |
|---|---|---|
| [`CONTRIBUTING.md`](./CONTRIBUTING.md) | Hướng dẫn đóng góp, môi trường dev, quy trình PR | 1.0 |
| [`CODE_OF_CONDUCT.md`](./CODE_OF_CONDUCT.md) | Quy tắc ứng xử cộng đồng | 1.0 |
| [`SECURITY.md`](./SECURITY.md) | Chính sách báo lỗi bảo mật, threat model | 1.0 |

---

## 3. THỨ TỰ ĐỌC ĐỀ XUẤT

### Cho người mới tham gia dự án

1. `README.md` — mục lục và bức tranh tổng thể.
2. `PRODUCT_REQUIREMENTS.md` — sản phẩm giải quyết vấn đề gì, phạm vi MVP.
3. `GLOSSARY.md` — thống nhất thuật ngữ Work / Edition / Digital Asset.
4. `ARCHITECTURE.md` — hệ thống được chia như thế nào.
5. `MODULES.md` — module mình sẽ làm việc.
6. `CODING_GUIDELINES.md` — cách viết code.
7. `TEST_PLAN.md` — cách chứng minh code đúng.

### Cho AI coding agent

1. `AGENTS.md`
2. `ARCHITECTURE.md`
3. `DATA_MODEL.md`
4. Module liên quan trong `MODULES.md`
5. `CODING_GUIDELINES.md` và `TEST_PLAN.md`
6. ADR liên quan trong `DECISIONS/`

### Cho người đánh giá kỹ thuật

1. `ARCHITECTURE.md`
2. `DECISIONS/`
3. `DATA_MODEL.md`
4. `TEST_PLAN.md`
5. `ROADMAP.md`

---

## 4. QUY ƯỚC TÀI LIỆU

### 4.1. Mức độ bắt buộc

Tài liệu dùng các từ khóa theo tinh thần RFC 2119:

| Từ khóa | Ý nghĩa |
|---|---|
| **PHẢI** | Yêu cầu bắt buộc, không được bỏ qua |
| **KHÔNG ĐƯỢC** | Điều cấm tuyệt đối |
| **NÊN** | Khuyến nghị mạnh; nếu bỏ qua phải ghi lý do |
| **KHÔNG NÊN** | Không khuyến khích; nếu làm phải ghi lý do |
| **CÓ THỂ** | Tùy chọn, không bắt buộc |

### 4.2. Định danh

| Loại | Định dạng | Ví dụ |
|---|---|---|
| Yêu cầu chức năng | `FR-<AREA>-NNN` | `FR-SRCH-004` |
| Yêu cầu phi chức năng | `NFR-<AREA>-NNN` | `NFR-PERF-002` |
| Quyết định kiến trúc | `ADR-NNNN` | `ADR-0003` |
| Loại job | `JOB-<KIND>` | `JOB-OCR` |
| Sự kiện miền | `EVT-<NAME>` | `EVT-DOCUMENT_IMPORTED` |
| Mã lỗi | `E-<AREA>-NNN` | `E-OCR-002` |

### 4.3. Quy ước dữ liệu

- **ID:** UUIDv7 dạng chuỗi 36 ký tự, sinh tại application layer.
- **Thời gian:** UTC, ISO-8601 có milliseconds, ví dụ `2026-12-13T08:30:00.000Z`.
- **Trang:** `page_index` **0-based** trong code và database, khớp PDFium. UI hiển thị **1-based**.
- **Nhãn trang:** `page_label` là chuỗi do PDF khai báo hoặc người dùng nhập; không phải số nguyên.
- **Kích thước:** byte. **Thời lượng:** millisecond, trừ khi ghi rõ.
- **Tiền:** micro-USD (`cost_micros`) để tránh sai số dấu phẩy động.

### 4.4. Ngôn ngữ

- Tài liệu và chuỗi UI mặc định: tiếng Việt.
- Tên biến, hàm, kiểu, commit message, comment kỹ thuật: tiếng Anh.
- Chuỗi UI phải đi qua lớp i18n; không hard-code trong component.
- Thuật ngữ chuyên ngành giữ tiếng Anh nếu dịch sang tiếng Việt dễ gây nhầm lẫn (Work, Edition, Blob, RAG, embedding).

---

## 5. CÁC QUYẾT ĐỊNH ĐÃ CHỐT

| Quyết định | Lựa chọn | ADR |
|---|---|---|
| Ngôn ngữ chính | Rust | — |
| UI desktop | Dioxus Desktop 0.7 (WebView2) | ADR-0001 |
| Database | SQLite + SQLx | ADR-0002 |
| Full-text search | Tantivy, hai analyzer tiếng Việt | ADR-0003 |
| PDF engine | PDFium qua `pdfium-render` | ADR-0004 |
| Giấy phép | Apache-2.0 | ADR-0005 |
| Kiến trúc | Modular monolith + job queue trong SQLite | ADR-0006 |
| AI | BYOK, RAG tùy chọn, `sqlite-vec` tùy chọn | ADR-0007 |
| OCR | Tesseract 5 sidecar | ADR-0008 |
| Lưu trữ gốc | Content-addressed theo SHA-256 + UUIDv7 | ADR-0009 |
| Plugin | WebAssembly component qua Wasmtime | ADR-0010 |

---

## 6. TRẠNG THÁI VÀ CÁCH CẬP NHẬT

### 6.1. Trạng thái tài liệu

| Trạng thái | Ý nghĩa |
|---|---|
| Draft | Đang soạn, có thể thay đổi lớn |
| Review | Đã đủ nội dung, đang được review |
| Accepted | Đã được chấp thuận cho triển khai |
| Final | Đã chốt cho phiên bản hiện tại |
| Superseded | Đã bị thay thế bởi tài liệu/ADR khác |

### 6.2. Quy trình thay đổi

1. Mở issue mô tả vấn đề và phạm vi ảnh hưởng.
2. Nếu thay đổi kiến trúc, schema, bảo mật hoặc phạm vi sản phẩm: tạo ADR mới hoặc cập nhật ADR liên quan.
3. Cập nhật tài liệu và tăng số phiên bản.
4. Cập nhật `README.md` nếu thêm/bớt tài liệu.
5. Review bởi maintainer.
6. Các tài liệu bị thay thế phải được đánh dấu `Superseded`, không xóa lịch sử.

### 6.3. Nguyên tắc

- Tài liệu là nguồn sự thật cho phạm vi và quyết định, không phải code.
- Khi tài liệu và code khác nhau, coi đó là bug; sửa một trong hai và ghi lại.
- Không đưa chi tiết triển khai dễ thay đổi vào tài liệu cấp sản phẩm nếu có thể đặt trong ADR hoặc module spec.
- Mọi yêu cầu **PHẢI** có tiêu chí nghiệm thu kiểm chứng được.

---

## 7. LIÊN KẾT NHANH

- Sản phẩm: [`PRODUCT_REQUIREMENTS.md`](./PRODUCT_REQUIREMENTS.md)
- Kiến trúc: [`ARCHITECTURE.md`](./ARCHITECTURE.md)
- Dữ liệu: [`DATA_MODEL.md`](./DATA_MODEL.md)
- Module: [`MODULES.md`](./MODULES.md)
- Giao diện: [`UI_UX_SPEC.md`](./UI_UX_SPEC.md)
- Lộ trình: [`ROADMAP.md`](./ROADMAP.md)
- Quyết định: [`DECISIONS/README.md`](./DECISIONS/README.md)
- Đóng góp: [`CONTRIBUTING.md`](./CONTRIBUTING.md)
- Bảo mật: [`SECURITY.md`](./SECURITY.md)

---

## 8. CẤU TRÚC THƯ MỤC TÀI LIỆU

```text
TaiLieu/
├── README.md                     # mục lục, quy ước, quyết định đã chốt
├── YTuongChung.txt               # triết lý Community Edition (nguồn)
├── TaiLieu1.md                   # kế hoạch định hướng v0.1 (nguồn)
├── PRODUCT_REQUIREMENTS.md       # PRD: FR/NFR, tiêu chí MVP
├── ARCHITECTURE.md               # kiến trúc, crate, runtime, luồng dữ liệu
├── DATA_MODEL.md                 # ERD, DDL SQLite, migration, backup
├── MODULES.md                    # đặc tả M0–M17
├── UI_UX_SPEC.md                 # screen map, design system, a11y
├── CODING_GUIDELINES.md          # quy tắc code Rust/UI/DB
├── TEST_PLAN.md                  # test pyramid, benchmark, release gate
├── ROADMAP.md                    # Phase 0–8, mốc Alpha/Beta/1.0
├── AGENTS.md                     # quy tắc cho AI coding agent
├── CONTRIBUTING.md               # môi trường dev, quy trình PR
├── CODE_OF_CONDUCT.md            # quy tắc ứng xử
├── SECURITY.md                   # threat model, báo lỗi bảo mật
├── GLOSSARY.md                   # thuật ngữ thống nhất
├── REFERENCES.md                 # nguồn, phiên bản, ghi chú kỹ thuật
└── DECISIONS/
    ├── README.md                 # chỉ mục ADR, quy ước
    ├── ADR-0001-dioxus-desktop.md
    ├── ADR-0002-sqlite-sqlx.md
    ├── ADR-0003-tantivy-vietnamese-search.md
    ├── ADR-0004-pdfium.md
    ├── ADR-0005-apache-2-community.md
    ├── ADR-0006-modular-monolith-jobs.md
    ├── ADR-0007-ai-byok-rag.md
    ├── ADR-0008-tesseract-sidecar.md
    ├── ADR-0009-uuidv7-content-addressed-storage.md
    └── ADR-0010-wasm-plugins.md
```

### 8.1. Trạng thái repo code (đầu Phase 1)

Repository đã có workspace Rust. Trạng thái:

- [x] Workspace `Cargo.toml`, `rust-toolchain.toml`, `rustfmt.toml`, `clippy.toml`, `deny.toml`.
- [x] Crate lõi: `lr-domain`, `lr-application`, `lr-platform`, `lr-store-sqlite`, `lr-files`, `lr-jobs`; app `librarust-cli` và placeholder `librarust-desktop`.
- [x] Migration `0001_init.sql` từ `DATA_MODEL.md` (đã sửa `note_links` cho SQLite).
- [x] CI Windows MSVC (fmt, clippy, test) + cargo-deny.
- [x] Template issue/PR, `LICENSE`, `NOTICE`.
- [ ] Crate/port cho PDF, OCR, search, AI, export, API, plugins, UI Dioxus.
- [ ] Chạy spike S1–S6 và ghi báo cáo vào `docs/spikes/` hoặc ADR.
- [ ] Fixture PDF/OCR/search có license.

---

## 9. GIẤY PHÉP

Dự án dự kiến phát hành theo **Apache License 2.0**. Xem [`YTuongChung.txt`](./YTuongChung.txt) cho triết lý và mô hình phân phối Community Edition.

Đóng góp vào dự án được hiểu là đồng ý cấp phép theo Apache-2.0 và tuân thủ [`CONTRIBUTING.md`](./CONTRIBUTING.md), [`CODE_OF_CONDUCT.md`](./CODE_OF_CONDUCT.md).
