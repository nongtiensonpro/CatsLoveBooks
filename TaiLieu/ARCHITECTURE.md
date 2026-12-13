# ARCHITECTURE — LIBRARUST

**Phiên bản:** 0.1  
**Trạng thái:** Draft — Phase 0  
**Cập nhật:** 2026-12-13  
**Phạm vi:** Ứng dụng desktop Windows x64, kiến trúc modular monolith  
**Tài liệu liên quan:** [`PRODUCT_REQUIREMENTS.md`](./PRODUCT_REQUIREMENTS.md), [`DATA_MODEL.md`](./DATA_MODEL.md), [`MODULES.md`](./MODULES.md), [`DECISIONS/`](./DECISIONS/)

---

## 1. NGUYÊN TẮC KIẾN TRÚC

1. **Một tiến trình, nhiều module:** modular monolith; không microservice trong MVP.
2. **Phụ thuộc hướng vào trong:** domain không biết SQLite, Tantivy, PDFium, HTTP.
3. **Local-first:** mọi dữ liệu chuẩn nằm trên máy; không server bắt buộc.
4. **Original bất biến:** file gốc chỉ đọc; mọi biến đổi ghi ra derived.
5. **Index có thể rebuild:** search index và derived asset không phải nguồn sự thật.
6. **Tác vụ nặng chạy nền:** UI thread không block; job có trạng thái, progress, cancel, retry.
7. **Adapter thay thế được:** PDFium, Tesseract, Tantivy, provider AI đều sau port.
8. **An toàn dữ liệu:** transaction, snapshot trước migration, kiểm tra toàn vẹn.
9. **Privacy by default:** không telemetry; network chỉ khi người dùng chủ động.
10. **Đo lường trước tối ưu:** benchmark trên dữ liệu thật, không tối ưu cảm tính.

---

## 2. BỐI CẢNH HỆ THỐNG

```text
┌─────────────────────────────────────────────────────────────────────┐
│                         Windows 10/11 x64                           │
│                                                                     │
│  ┌───────────────────────────┐        ┌──────────────────────────┐  │
│  │  LibraRust Desktop        │        │  Công cụ bên ngoài       │  │
│  │  (Dioxus + WebView2)      │        │  Zotero / Obsidian / ... │  │
│  └─────────────┬─────────────┘        └────────────┬─────────────┘  │
│                │                                    │ localhost    │
│                │ IPC/in-process                     │ REST + token │
│  ┌─────────────▼────────────────────────────────────▼─────────────┐  │
│  │                    LibraRust Core (Rust)                       │  │
│  │  Application · Domain · Jobs · Search · PDF · OCR · AI         │  │
│  └───────┬───────────────┬───────────────┬───────────────┬────────┘  │
│          │               │               │               │           │
│  ┌───────▼──────┐ ┌──────▼───────┐ ┌─────▼──────┐ ┌──────▼───────┐  │
│  │ SQLite (WAL) │ │ Tantivy      │ │ Filesystem │ │ Windows      │  │
│  │ metadata/job │ │ full-text    │ │ originals/ │ │ Credential   │  │
│  │ audit/usage  │ │ index        │ │ derived    │ │ Manager      │  │
│  └──────────────┘ └──────────────┘ └────────────┘ └──────────────┘  │
│                                                                     │
│  Tùy chọn: Tesseract sidecar, PDFium DLL, Ollama/llama.cpp local    │
│  Tùy chọn: AI provider qua HTTPS (chỉ khi người dùng xác nhận)      │
└─────────────────────────────────────────────────────────────────────┘
```

### 2.1. Thành phần bên ngoài

| Thành phần | Bắt buộc | Vai trò |
|---|---|---|
| WebView2 Runtime | Có (Windows 10 thường có sẵn) | Renderer UI Dioxus |
| `pdfium.dll` | Có | Render/trích xuất PDF |
| Tesseract + tessdata | Có cho OCR | OCR tiếng Việt/Anh |
| AI provider | Không | LLM/embedding theo BYOK |
| Ollama/llama.cpp | Không | AI local |
| Zotero/Obsidian/script | Không | Tích hợp qua REST/CLI |

---

## 3. KIẾN TRÚC PHÂN TẦNG

```text
┌──────────────────────────────────────────────────────────────┐
│ Presentation                                                 │
│  Dioxus components · ViewModels · i18n · Design system       │
└──────────────────────────────┬───────────────────────────────┘
                               │ gọi use case / đọc view model
┌──────────────────────────────▼───────────────────────────────┐
│ Application                                                  │
│  Use cases · DTO · validation · ports (traits) · events      │
└──────────────────────────────┬───────────────────────────────┘
                               │ chỉ phụ thuộc domain
┌──────────────────────────────▼───────────────────────────────┐
│ Domain                                                       │
│  Work · Edition · DigitalAsset · Page · Annotation · Job     │
│  Value objects · domain rules · domain errors · events       │
└──────────────────────────────▲───────────────────────────────┘
                               │ implement port
┌──────────────────────────────┴───────────────────────────────┐
│ Infrastructure / Adapters                                    │
│  SQLite · Tantivy · PDFium · Tesseract · HTTP AI · Export    │
│  Filesystem blob store · Keyring · Axum API · Wasmtime       │
└──────────────────────────────────────────────────────────────┘
```

**Quy tắc phụ thuộc:**

- `lr-domain` không phụ thuộc crate nội bộ nào khác, không I/O, không async runtime.
- `lr-application` chỉ phụ thuộc `lr-domain`; định nghĩa port trait.
- Adapter phụ thuộc `lr-application` + `lr-domain`; không được gọi chéo adapter.
- `apps/*` là composition root, được phép phụ thuộc tất cả.
- UI không gọi trực tiếp adapter; chỉ gọi application service hoặc đọc view model.

---

## 4. WORKSPACE CRATE

```text
librarust/
├── Cargo.toml                     # workspace, profile, lint config
├── rust-toolchain.toml            # pin stable + components
├── rustfmt.toml
├── clippy.toml
├── deny.toml
├── migrations/                    # SQLx migrations, forward-only
├── apps/
│   ├── librarust-desktop/         # Dioxus app + composition root
│   └── librarust-cli/             # clap CLI + composition root
├── crates/
│   ├── lr-domain/                 # entity, value object, rule, event
│   ├── lr-application/            # use case, port, DTO, validation
│   ├── lr-platform/               # config, paths, logging, clock, keyring
│   ├── lr-store-sqlite/           # repository, migration, job store
│   ├── lr-files/                  # blob store, trash, backup archive
│   ├── lr-pdf/                    # PDFium adapter, render cache, text
│   ├── lr-ocr/                    # Tesseract sidecar, preprocess, QC
│   ├── lr-search/                 # Tantivy index, analyzer, query
│   ├── lr-ai/                     # provider, RAG, budget, citation
│   ├── lr-export/                 # xlsx, docx, bibtex, csv
│   ├── lr-jobs/                   # queue supervisor, worker, handler
│   ├── lr-api/                    # Axum local API
│   ├── lr-plugins/                # Wasmtime host (Phase 8)
│   ├── lr-ui/                     # component, design system, view model
│   └── lr-testkit/                # fixture, temp library, fake adapter
├── fixtures/                      # PDF/ảnh mẫu, license rõ ràng
├── docs/                          # mirror tài liệu (hoặc trỏ TaiLieu/)
├── scripts/                       # dev.ps1, benchmark.ps1, package.ps1
└── .github/                       # CI, issue/PR template
```

### 4.1. Quy ước dependency

| Crate | Được phụ thuộc | Không được phụ thuộc |
|---|---|---|
| `lr-domain` | `serde`, `uuid`, `thiserror`, `jiff` | `sqlx`, `tokio`, `dioxus`, `tantivy`, `pdfium-render` |
| `lr-application` | `lr-domain`, `async-trait`, `serde` | adapter cụ thể |
| `lr-ui` | `lr-application`, `dioxus` | `lr-store-sqlite`, `lr-pdf` |
| `lr-jobs` | `lr-application`, `tokio-util` | UI |
| `lr-api` | `lr-application`, `axum` | `lr-ui` |
| `apps/*` | tất cả | — |

Nếu cần chia sẻ type giữa adapter và application mà không phá quy tắc, đặt DTO vào `lr-application` hoặc một crate `lr-contracts` riêng; không import chéo adapter.

---

## 5. MÔ HÌNH RUNTIME

### 5.1. Luồng chính

```text
Main thread
  └─ Dioxus VirtualDom + WebView2 event loop
       ├─ render UI, nhận input
       ├─ gửi lệnh qua channel tới application
       └─ nhận event/progress qua channel, cập nhật signal

Tokio runtime (multi-thread)
  ├─ application use cases (async)
  ├─ job supervisor
  ├─ local REST API (nếu bật)
  └─ AI streaming / HTTP

Dedicated blocking pools
  ├─ PDF pool (1–2 thread): render, text extraction
  ├─ OCR pool (1–2 process worker): gọi Tesseract
  ├─ Index writer (1 thread): Tantivy commit
  └─ Export pool (1 thread): xlsx/docx
```

### 5.2. Quy tắc thread

- **UI thread không được** thực hiện I/O, hash file lớn, render PDF, OCR, query DB đồng bộ.
- Tác vụ > 16 ms phải chuyển sang async hoặc blocking pool.
- PDFium: mỗi thread có binding/instance riêng hoặc dùng cơ chế thread-safe của `pdfium-render`; không chia sẻ document handle giữa thread.
- Tantivy: **một writer duy nhất**; commit theo batch; reader reload sau commit.
- SQLite: WAL; một writer connection có kiểm soát; read pool nhỏ (2–4). `busy_timeout = 5000 ms`.
- AI streaming: async task, gửi từng chunk qua channel; hủy bằng `CancellationToken`.

### 5.3. Backpressure

| Nguồn | Cơ chế |
|---|---|
| Import hàng loạt | Giới hạn batch, queue trong SQLite, không nạp toàn bộ file vào RAM |
| OCR | Semaphore giới hạn số process; queue theo priority |
| Index | Batch 200–500 doc hoặc 2 giây; writer heap giới hạn |
| UI event | Coalesce progress 5–10 Hz; không gửi từng byte |
| AI | Giới hạn concurrent request theo provider; timeout |

---

## 6. LUỒNG DỮ LIỆU CHÍNH

### 6.1. Import tài liệu

```text
Chọn file
  → tính SHA-256 (streaming)
  → kiểm tra blobs.sha256
      ├─ tồn tại: tạo Digital Asset liên kết hoặc báo duplicate
      └─ mới: copy vào originals/<aa>/<bb>/<sha256>.<ext>
  → đọc metadata PDF (PDFium)
  → tạo Work/Edition nếu cần
  → insert DB trong transaction
  → enqueue jobs: thumbnail, text_extract, ocr (nếu scan), index
  → emit event cho UI
```

**Bất biến:**
- Copy file xong, verify SHA-256 trước khi ghi DB.
- Nếu DB insert thất bại, file mới trong blob store trở thành unreferenced; GC job dọn sau.
- Không ghi đè blob đã tồn tại; nếu hash trùng nhưng nội dung khác → lỗi nghiêm trọng, quarantine.

### 6.2. Trích xuất text và OCR

```text
JOB-TEXT_EXTRACT
  → mở PDF read-only
  → với từng trang: lấy text layer
  → nếu text hữu ích: lưu page_text(source=pdf)
  → nếu không: đánh dấu needs_ocr
  → enqueue JOB-OCR nếu được yêu cầu
  → enqueue JOB-INDEX

JOB-OCR
  → render trang 300 DPI
  → tiền xử lý (grayscale, deskew, threshold)
  → gọi tesseract sidecar (vie+eng), lấy TSV/hOCR
  → parse word/block/bbox/confidence
  → lưu page_text(source=ocr), page_blocks, quality flags
  → cập nhật pages
  → enqueue JOB-INDEX
```

### 6.3. Search

```text
Query
  → normalize NFC, xác định có dấu/không dấu
  → query metadata index (work docs)
  → query page index (preserved + folded)
  → RRF merge + filter
  → load metadata/snippet từ SQLite
  → trả về groups theo Work, page hits
```

### 6.4. AI RAG

```text
Câu hỏi + phạm vi
  → ước tính token/chi phí
  → xác nhận gửi dữ liệu (nếu cần)
  → retrieval: BM25 top 50 + vector top 50 (nếu bật)
  → RRF + dedupe + chọn chunk trong context budget
  → gọi provider (streaming)
  → validate citation
  → lưu conversation + usage
  → hiển thị câu trả lời + citation chip
```

### 6.5. Backup

```text
JOB-BACKUP
  → khóa ghi ngắn hoặc dùng snapshot
  → VACUUM INTO temp/library.db
  → tạo manifest.json (version, counts, checksums)
  → (full) copy blobs theo manifest
  → zip .lrbak
  → verify zip + checksum
  → ghi audit event
```

---

## 7. LƯU TRỮ

### 7.1. Thư mục thư viện

```text
<LibraryRoot>/
├── library.json                  # manifest: app version, schema, library id
├── library.db                    # SQLite metadata/job/audit
├── library.db-wal
├── library.db-shm
├── originals/
│   └── <aa>/<bb>/<sha256>.<ext> # content-addressed, read-only
├── derived/
│   ├── text/<asset_id>.jsonl.zst
│   ├── ocr/<asset_id>/page-<n>.json
│   ├── ocr_pdf/<asset_id>.pdf
│   └── thumbnails/<asset_id>/<page>.webp
├── index/
│   ├── current.json              # trỏ tới thư mục index hiện tại
│   └── v<schema>-<uuid>/
├── cache/
│   ├── renders/                  # LRU, có thể xóa
│   └── tmp/
├── trash/                        # file chờ purge
├── backups/
├── logs/                         # có thể đặt ngoài library root
└── plugins/
```

### 7.2. Ngoài thư mục thư viện

| Dữ liệu | Vị trí mặc định |
|---|---|
| Config máy | `%APPDATA%\LibraRust\config.json` |
| Cache/log tạm | `%LOCALAPPDATA%\LibraRust\` |
| API key | Windows Credential Manager |
| Crash report (opt-in) | `%LOCALAPPDATA%\LibraRust\crashes\` |
| Backup mặc định | `<LibraryRoot>\backups\` |

### 7.3. Nguyên tắc

- Tên file gốc lưu trong DB, không dùng làm định danh.
- Blob gốc chỉ đọc; quyền ghi tối thiểu.
- Derived và index có thể xóa/rebuild.
- Không lưu PDF dưới dạng BLOB trong SQLite.
- Đường dẫn dài: dùng prefix `\\?\` khi cần; giới hạn độ sâu thư mục.
- Kiểm tra dung lượng trước import/backup; cảnh báo khi < 10% trống.

---

## 8. JOB SYSTEM

### 8.1. Trạng thái

```text
queued ──► running ──► succeeded
  ▲           ├──────► failed ──► queued (retry)
  │           ├──────► cancelled
  │           └──────► interrupted ──► queued (recovery)
  └─────────────────────────────────────┘
```

### 8.2. Quy tắc

- Job lưu trong SQLite, không chỉ trong RAM.
- Worker nhận job bằng lease (`lease_owner`, `lease_until`); hết hạn có thể nhận lại.
- Attempts tối đa cấu hình theo loại job; backoff lũy thừa.
- Progress 0–100, cập nhật throttled.
- Cancel là cooperative: handler kiểm tra `CancellationToken` ở điểm an toàn; process con bị kill.
- Startup recovery: job `running` quá lease → `interrupted` → `queued`.
- Job idempotent hoặc có bước kiểm tra trạng thái trước khi ghi.
- Priority: interactive (mở tài liệu) > user-initiated (OCR) > background (index/thumbnail/backup).

### 8.3. Loại job

| Kind | Input | Output |
|---|---|---|
| `import` | batch/file | Work/Edition/Asset, job con |
| `pdf_text` | asset_id | pages, page_text |
| `ocr` | asset_id/pages | page_text, blocks, QC flags |
| `thumbnail` | asset_id | cover/page thumb |
| `index` | asset_ids/document ids | search index updated |
| `embedding` | chunk ids | vector index |
| `export` | query/selection | file |
| `backup` | options | .lrbak |
| `restore` | archive | library |
| `integrity` | scope | report |
| `gc` | — | xóa blob/trash hết hạn |

---

## 9. SEARCH ARCHITECTURE

### 9.1. Index

- Một Tantivy index cho mỗi thư viện, gồm hai loại document:
  - `doc_type=work`: metadata Work/Edition/Agent/Tag.
  - `doc_type=page`: nội dung trang, `asset_id`, `page_index`, `work_id`.
- Trường text quan trọng có hai phiên bản: `_vi` (giữ dấu) và `_fold` (không dấu).
- `page_text` không lưu trong index; chỉ lưu ID và thông tin định vị. Snippet lấy từ SQLite.
- Index schema có `schema_version`; mismatch → rebuild.

### 9.2. Analyzer tiếng Việt

```text
vi_preserve:
  SimpleTokenizer
  → LowerCaser
  → RemoveLongFilter(40)

vi_fold:
  SimpleTokenizer
  → VietnameseDFilter (đ/Đ → d)
  → LowerCaser
  → AsciiFoldingFilter
  → RemoveLongFilter(40)
```

- Không stemming tiếng Việt trong MVP; benchmark `vn-nlp` sau.
- Query có dấu: tìm cả hai field, RRF merge.
- Query không dấu: ưu tiên `_fold`, vẫn thử `_vi` cho exact.
- Fuzzy: Levenshtein 1 cho token ≥ 4 ký tự, 2 cho token ≥ 7; giới hạn expansion.
- Phrase: dùng position; query parser lenient.

### 9.3. Ranking

- BM25 với boost: title 3.0, author 2.0, tag 1.5, body 1.0.
- Hợp nhất metadata + page bằng RRF (k = 60) để tránh so sánh score khác thang.
- Filter theo collection/tag/year/language/status ở SQLite hoặc fast field.
- Kết quả nhóm theo Work; mở rộng hiển thị page hits.

### 9.4. Rebuild và swap

```text
index/v2026-12-<uuid>/   # build mới
index/current.json       # { "dir": "v2026-12-<uuid>" }
```

- Build vào thư mục mới; commit; đóng writer.
- Ghi `current.json` atomically (write temp + rename).
- Reader mở theo con trỏ; index cũ xóa sau khi không còn ai dùng.
- Nếu crash giữa swap, startup kiểm tra `current.json` và dọn thư mục mồ côi.

---

## 10. PDF ARCHITECTURE

### 10.1. Adapter

```rust
pub trait PdfEngine: Send + Sync {
    fn open(&self, path: &Path) -> Result<PdfDocumentInfo, PdfError>;
    fn page_count(&self, path: &Path) -> Result<u32, PdfError>;
    fn page_label(&self, path: &Path, page: u32) -> Result<Option<String>, PdfError>;
    fn render_page(&self, path: &Path, page: u32, scale: f32) -> Result<RenderedPage, PdfError>;
    fn extract_text(&self, path: &Path, page: u32) -> Result<PageText, PdfError>;
}
```

- `pdfium-render` 0.9.x, PDFium build 8179.
- Bind runtime từ `pdfium.dll` cạnh executable; fallback system; lỗi rõ nếu thiếu.
- Render ra RGBA/BGRA, chuyển WebP/PNG; cache theo `(asset_id, page, scale, rotation)`.
- Text extraction trả plain text + char count + coverage heuristic.
- Page label đọc qua `FPDF_GetPageLabel`, fallback parse `/PageLabels` nếu cần.
- Không sửa file gốc; PDFium mở read-only.
- File lỗi/mật khẩu: trả lỗi có mã, không panic.

### 10.2. Hiển thị ảnh trong Dioxus

- **Không** nhúng base64 cho ảnh lớn.
- Dùng custom asset handler/protocol của Dioxus Desktop (wry) để phục vụ `lr://render/<key>` hoặc file trong cache.
- Handler chỉ phục vụ path trong cache/derived, kiểm tra canonicalize để chống path traversal.
- Fallback base64 cho ảnh nhỏ/thumbnail nếu protocol gặp vấn đề trên WebView2.
- Spike bắt buộc ở Phase 0/3; nếu thất bại, cân nhắc Dioxus Native/Blitz hoặc custom renderer.

### 10.3. Render cache

- LRU theo dung lượng (mặc định 512 MB) + giới hạn số trang.
- Prefetch trang ±2; hủy prefetch khi chuyển trang nhanh.
- Xóa cache khi đóng tài liệu; không đưa cache vào backup.
- Ảnh render dùng WebP lossy q=80 cho trang thường; PNG cho trang có text nhỏ/nét.

---

## 11. OCR ARCHITECTURE

### 11.1. Sidecar

```text
lr-ocr
  → tạo temp dir
  → render page PNG (300 DPI)
  → spawn tesseract.exe
       --tessdata-dir <dir> -l vie+eng --oem 1 --psm 3
       -c tessedit_create_tsv=1 -c tessedit_create_hocr=1
  → đọc TSV/hOCR
  → parse word/block/bbox/conf
  → cleanup temp
```

- Sidecar cô lập crash; kill process tree trên Windows nếu hủy/timeout.
- Tesseract path cấu hình được; auto-detect từ bundled hoặc system.
- `tessdata_fast` mặc định; cho phép chọn `best`.
- Timeout mỗi trang 120 s; retry 1 lần với PSM khác nếu rỗng.
- Giới hạn 1–2 process đồng thời mặc định; cấu hình theo CPU/RAM.
- Không dùng OCRmyPDF trong MVP.

### 11.2. Chất lượng

- Lưu mean confidence, số word, tỷ lệ word < 60, ink coverage, skew angle.
- Cờ QC: `blank_suspected`, `low_confidence`, `low_resolution`, `skewed`, `duplicate_page`, `ocr_failed`, `text_missing`.
- Không tự động xóa/sửa; người dùng xác nhận.
- Bộ đánh giá CER/WER cố định trong `fixtures/ocr/`.

---

## 12. AI ARCHITECTURE

### 12.1. Port

```rust
#[async_trait]
pub trait LlmProvider: Send + Sync {
    fn id(&self) -> &str;
    async fn chat_stream(&self, req: ChatRequest, sink: ChunkSink) -> Result<ChatUsage, AiError>;
    async fn embed(&self, req: EmbedRequest) -> Result<Vec<Vec<f32>>, AiError>;
}
```

- Adapter: OpenAI-compatible, Anthropic, Gemini, Ollama, llama.cpp.
- DTO chung: messages, temperature, max_tokens, tools (không dùng cho RAG MVP), response_format.
- Streaming qua channel; lỗi giữa stream phải đóng sạch và lưu partial có đánh dấu.

### 12.2. Key và privacy

- API key lưu Credential Manager với target `LibraRust/<provider_id>`.
- DB chỉ lưu `key_ref`; không log key.
- Trước khi gửi: hiển thị provider, model, số chunk/page, token ước tính, loại dữ liệu.
- Tùy chọn allow theo provider + tài liệu; có thể thu hồi.
- Không gửi metadata nhạy cảm nếu không cần.
- Telemetry: không.

### 12.3. RAG

- Chunk theo heading/paragraph/page; 300–600 token, overlap 15–20%.
- Retrieval hybrid: BM25 top 50 + vector top 50; RRF; MMR tùy chọn.
- Context budget: trừ system prompt, câu hỏi, lịch sử gần nhất; chọn chunk theo rank.
- Citation bắt buộc; nếu không có citation hợp lệ → trả lời “không đủ bằng chứng”.
- Nội dung tài liệu đặt trong delimiter, system prompt nói rõ là dữ liệu không đáng tin cậy.
- Không cho model gọi tool/hệ thống dựa trên nội dung tài liệu.
- Vector store: `sqlite-vec` trong DB riêng `ai/embeddings-<model>.db`; rebuild khi đổi model.
- Không bắt buộc vector; MVP AI có thể chỉ BM25 + LLM.

### 12.4. Budget

- Bảng `ai_budget` theo tháng/provider; `ai_usage` ghi token/cost.
- Ước tính trước; chặn khi vượt; cảnh báo 80%.
- Model pricing cấu hình; model lạ chỉ đếm token, không bịa giá.
- Cache response theo hash (model + prompt version + chunk ids), TTL; tắt được.

---

## 13. LOCAL API VÀ CLI

### 13.1. REST API

- Axum 0.8, bind `127.0.0.1:47821` mặc định.
- Token ngẫu nhiên 256-bit, lưu Credential Manager; header `Authorization: Bearer`.
- Không CORS mặc định; chỉ loopback.
- Endpoint nhóm: `/api/v1/works`, `/editions`, `/assets`, `/search`, `/jobs`, `/export`, `/health`.
- Giới hạn body; timeout; rate limit nhẹ; không cho upload tùy ý nếu chưa bật.
- OpenAPI (utoipa) ở Phase 6.
- API là optional; tắt mặc định? Cân nhắc: bật nhưng chỉ loopback + token. MVP có thể tắt.

### 13.2. CLI

```text
librarust init <path>
librarust import <path> --into <collection>
librarust ocr <asset-id|--all-pending>
librarust index rebuild
librarust search "câu hỏi" --json
librarust export --format bibtex --collection <id>
librarust backup --full --out <file>
librarust restore <file> --to <path>
librarust doctor
librarust api
```

- CLI dùng cùng application service; không duplicate logic.
- Output có `--json` cho scripting.
- Exit code: 0 thành công, 1 lỗi người dùng, 2 lỗi hệ thống, 3 job thất bại.

---

## 14. PLUGIN ARCHITECTURE (PHASE 8)

- Wasmtime 51 component model, WIT interface.
- Plugin manifest:
  ```toml
  id = "com.example.citation-export"
  version = "0.1.0"
  api_version = "1"
  wasm = "plugin.wasm"
  sha256 = "..."
  permissions = ["read:metadata", "read:search"]
  ```
- Host API: read-only metadata/search; write annotation qua lệnh được cấp quyền; không filesystem/network mặc định.
- Giới hạn fuel/epoch, memory, thời gian; validate input/output.
- Không load plugin không khớp hash; UI hiển thị quyền trước khi bật.
- Plugin không được chạy trên UI thread; gọi từ job/worker.
- Marketplace để sau; MVP chỉ cài thủ công.

---

## 15. ERROR HANDLING

### 15.1. Phân tầng lỗi

| Tầng | Kiểu | Ví dụ |
|---|---|---|
| Domain | `DomainError` (thiserror) | `InvalidIsbn`, `DuplicatePage` |
| Application | `AppError` | `NotFound`, `Conflict`, `Validation` |
| Adapter | lỗi riêng, map sang AppError | `SqlxError`, `PdfError`, `OcrError`, `SearchError` |
| UI | message + action | “Không mở được PDF: file bị mã hóa” |

- Không dùng `anyhow` trong `lr-domain`/`lr-application`; `anyhow` chỉ ở binary/CLI hoặc script.
- Không `unwrap()`/`expect()` trong đường chạy production, trừ bất biến đã chứng minh và có comment.
- Mỗi lỗi có mã ổn định (`E-PDF-002`), message tiếng Việt, gợi ý hành động.
- Lỗi Adapter phải giữ `source()` để debug.
- Không đưa nội dung tài liệu/secret vào message trả UI.

### 15.2. Crash boundary

- Worker job bọc `catch_unwind` ở boundary; panic → job failed + log, không sập app.
- UI panic → error boundary hiển thị phục hồi, ghi log local.
- Native library crash (PDFium/Tesseract) → cô lập process nếu có thể; ít nhất không làm hỏng DB.
- Startup kiểm tra DB integrity nhanh; nếu lỗi, đề xuất restore backup.

---

## 16. OBSERVABILITY

- `tracing` + `tracing-subscriber`, JSON log file + pretty console khi dev.
- Span theo use case/job: `job.id`, `job.kind`, `asset.id`, `duration_ms`, `result`.
- Không log nội dung trang, API key, token, đường dẫn nhạy cảm đầy đủ (mask home dir).
- Metrics local (không gửi đi): import count, OCR throughput, search latency, cache hit, job failures.
- Audit log khác log kỹ thuật: audit là sự kiện nghiệp vụ, lưu DB, xem/xuất được.
- Log rotation 10 MB × 5 file mặc định; cấu hình được.

---

## 17. CONFIGURATION

Thứ tự ưu tiên:

1. CLI flag.
2. Biến môi trường `LIBRARUST_*`.
3. `%APPDATA%\LibraRust\config.json`.
4. Giá trị mặc định trong code.

Các nhóm cấu hình:

| Nhóm | Ví dụ |
|---|---|
| Library | root path, recent libraries, auto-open |
| UI | theme, language, font size, layout |
| PDF | render cache MB, prefetch, default zoom |
| OCR | tesseract path, tessdata, languages, DPI, workers |
| Search | index dir, batch size, fuzzy |
| AI | provider, model, budget, privacy |
| Jobs | max workers, retries, timeouts |
| API | enabled, port, token ref |
| Backup | schedule, include originals, encryption |
| Logging | level, retention |

- Config schema có version; migration khi đổi.
- Không lưu secret trong config JSON.

---

## 18. SECURITY BOUNDARIES

| Boundary | Kiểm soát |
|---|---|
| PDF không tin cậy | Parse trong worker, giới hạn thời gian/bộ nhớ, không thực thi JavaScript PDF |
| Plugin | WASM sandbox, capability, fuel/epoch, memory limit |
| Local API | Loopback + bearer token + body limit |
| AI provider | HTTPS, key trong Credential Manager, xác nhận dữ liệu |
| Filesystem | Canonicalize path, chặn traversal, chỉ ghi trong library root/cache |
| Backup | Manifest + checksum; mã hóa tùy chọn |
| Vault | AES-256-GCM, Argon2id, khóa từ mật khẩu/Credential Manager |
| Supply chain | `cargo deny`, lockfile, review dependency mới |

Chi tiết threat model: [`SECURITY.md`](./SECURITY.md).

---

## 19. PACKAGING VÀ PHÂN PHỐI

### 19.1. Thành phần gói

```text
LibraRust/
├── LibraRust.exe
├── pdfium.dll
├── tesseract/
│   ├── tesseract.exe
│   ├── *.dll
│   └── tessdata/
│       ├── vie.traineddata
│       └── eng.traineddata
├── WebView2Loader.dll (nếu cần)
└── resources/
```

- WebView2 Runtime: kiểm tra; hướng dẫn cài Evergreen Bootstrapper nếu thiếu.
- PDFium/Tesseract: đóng gói theo license và kiểm tra phiên bản.
- Ký số executable/installer ở giai đoạn phát hành chính thức.
- MSI/NSIS: đánh giá `dx bundle` và WiX v4; ưu tiên installer per-user, không cần admin.
- Cập nhật: kiểm tra chữ ký, backup trước update, rollback nếu lỗi.

### 19.2. Kích thước

- Mục tiêu installer < 150 MB (không gồm tessdata_best).
- Tessdata `fast` cho vie+eng khoảng vài MB; `best` lớn hơn đáng kể → tải riêng tùy chọn.

---

## 20. TESTABILITY

- Mọi adapter có trait; test application bằng fake adapter.
- `lr-testkit` tạo temp library, DB, blob store, fixture PDF.
- Benchmark Criterion cho search, render, hash, import.
- E2E qua CLI/API trên thư viện mẫu.
- UI smoke test: mở app, tạo library, import, search, mở PDF (thủ công/automation).
- Test migration trên DB của phiên bản trước.
- Test crash recovery: kill worker, restart, kiểm tra job.

---

## 21. CÁC QUYẾT ĐỊNH LIÊN QUAN

| Chủ đề | ADR |
|---|---|
| Dioxus Desktop | ADR-0001 |
| SQLite + SQLx | ADR-0002 |
| Tantivy + analyzer tiếng Việt | ADR-0003 |
| PDFium | ADR-0004 |
| Apache-2.0 | ADR-0005 |
| Modular monolith + job queue | ADR-0006 |
| AI BYOK + sqlite-vec | ADR-0007 |
| Tesseract sidecar | ADR-0008 |
| UUIDv7 + content-addressed blob | ADR-0009 |
| WASM plugin | ADR-0010 |

---

## 22. SPIKE KỸ THUẬT BẮT BUỘC (PHASE 0)

| Spike | Câu hỏi cần trả lời | Tiêu chí đạt |
|---|---|---|
| S1 — Dioxus + ảnh runtime | Custom protocol có phục vụ ảnh trang ổn định trên WebView2? | Ảnh 2000×3000 load < 100 ms, không base64, scroll mượt |
| S2 — PDFium packaging | DLL nào cần, load từ đâu, lỗi thiếu DLL thế nào? | Chạy trên máy Windows sạch; error message rõ |
| S3 — Vietnamese search | Hai analyzer + RRF có đạt recall/mục tiêu? | Bộ query test đạt recall@10 > 0.8; `đ` xử lý đúng |
| S4 — OCR tiếng Việt | Tesseract 5 + tessdata fast/best đạt CER nào? | Đo trên 30–50 trang mẫu; chọn default |
| S5 — SQLite scale | 1M page_text + job queue + WAL có ổn? | Query/search metadata < 50 ms; DB không phình bất thường |
| S6 — Dioxus UI phức tạp | Grid/table ảo hóa, PDF viewer, keyboard? | 10k item cuộn mượt; không tràn RAM |

Kết quả spike ghi vào `DECISIONS/` hoặc `docs/spikes/` và cập nhật tài liệu liên quan.

---

## 23. TÀI LIỆU LIÊN QUAN

- [`PRODUCT_REQUIREMENTS.md`](./PRODUCT_REQUIREMENTS.md)
- [`DATA_MODEL.md`](./DATA_MODEL.md)
- [`MODULES.md`](./MODULES.md)
- [`UI_UX_SPEC.md`](./UI_UX_SPEC.md)
- [`TEST_PLAN.md`](./TEST_PLAN.md)
- [`ROADMAP.md`](./ROADMAP.md)
- [`SECURITY.md`](./SECURITY.md)
- [`REFERENCES.md`](./REFERENCES.md)
