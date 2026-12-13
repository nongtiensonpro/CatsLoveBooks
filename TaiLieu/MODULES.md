# MODULES — ĐẶC TẢ MODULE LIBRARUST

**Phiên bản:** 0.1  
**Trạng thái:** Draft — Phase 0  
**Cập nhật:** 2026-12-13  
**Tài liệu liên quan:** [`ARCHITECTURE.md`](./ARCHITECTURE.md), [`DATA_MODEL.md`](./DATA_MODEL.md), [`PRODUCT_REQUIREMENTS.md`](./PRODUCT_REQUIREMENTS.md)

---

## 0. CÁCH ĐỌC TÀI LIỆU NÀY

Mỗi module được mô tả theo cùng một cấu trúc:

- **Mục đích** — vì sao module tồn tại.
- **Trách nhiệm** — việc module làm.
- **Không thuộc trách nhiệm** — việc module khác làm, để tránh phình.
- **Interface chính** — trait/use case/command mà module cung cấp.
- **Dữ liệu sở hữu** — bảng/file module được ghi.
- **Phụ thuộc** — module/crate được gọi.
- **Sự kiện** — event phát ra.
- **Tiêu chí nghiệm thu** — điều kiện hoàn thành.
- **Phase** — mốc triển khai.

Quy ước interface trong tài liệu là **hợp đồng khái niệm**, không phải code cuối cùng. Khi triển khai, tên hàm/kiểu có thể điều chỉnh nhưng ngữ nghĩa và ranh giới phải giữ.

---

## 1. M0 — PLATFORM CORE

**Crate:** `lr-platform`, `lr-jobs`, `lr-domain` (một phần)  
**Tương ứng:** Module A trong `TaiLieu1.md`

### Mục đích

Cung cấp nền tảng chung: cấu hình, đường dẫn, logging, thời gian, ID, secret, single-instance, khởi động/đóng ứng dụng, kiểm tra môi trường.

### Trách nhiệm

- Đọc/ghi config theo thứ tự ưu tiên; validate schema config.
- Xác định `LibraryRoot`, `AppData`, `LocalAppData`, `CacheDir`.
- Sinh UUIDv7; cung cấp `Clock` trait để test.
- Khởi tạo `tracing`, log rotation, mask dữ liệu nhạy cảm.
- Quản lý single-instance (Windows named mutex + IPC chuyển tham số).
- Kiểm tra môi trường: WebView2, PDFium DLL, Tesseract, quyền ghi, dung lượng.
- Graceful shutdown: dừng job, flush index, đóng DB.

### Không thuộc trách nhiệm

- Logic thư viện, search, PDF, OCR.
- UI.
- Backup/restore (M10).

### Interface chính

```rust
pub trait Clock: Send + Sync {
    fn now_utc(&self) -> Timestamp;
}

pub struct AppPaths {
    pub library_root: Option<PathBuf>,
    pub app_data: PathBuf,
    pub local_app_data: PathBuf,
    pub cache: PathBuf,
    pub logs: PathBuf,
}

pub trait SecretStore: Send + Sync {
    fn set(&self, key: &str, value: &str) -> Result<(), SecretError>;
    fn get(&self, key: &str) -> Result<Option<String>, SecretError>;
    fn delete(&self, key: &str) -> Result<(), SecretError>;
}

pub struct EnvironmentReport {
    pub webview2: CheckResult,
    pub pdfium: CheckResult,
    pub tesseract: CheckResult,
    pub disk: DiskReport,
    pub permissions: CheckResult,
}
```

### Dữ liệu sở hữu

- `app_settings`, `library_meta`.
- Config file ngoài library.
- Log file.

### Phụ thuộc

- Không phụ thuộc module nghiệp vụ.
- Được dùng bởi tất cả module.

### Sự kiện

- `EVT-APP_STARTED`, `EVT-APP_SHUTTING_DOWN`, `EVT_ENVIRONMENT_CHECKED`.

### Tiêu chí nghiệm thu

- App khởi động được khi chưa có library; hiển thị màn hình chọn/tạo library.
- Config sai schema → báo lỗi rõ, không crash.
- Log không chứa API key hoặc nội dung trang.
- Mở app lần hai không tạo instance thứ hai; chuyển focus/arguments.
- `doctor` phát hiện thiếu WebView2/PDFium/Tesseract với hướng dẫn cài.

### Phase

1 (nền tảng), 6 (doctor đầy đủ).

---

## 2. M1 — LIBRARY MANAGEMENT

**Crate:** `lr-domain`, `lr-application`, `lr-store-sqlite`  
**Tương ứng:** Module B

### Mục đích

Quản lý Work, Edition, Agent, Collection, Tag, Subject và metadata.

### Trách nhiệm

- CRUD Work/Edition/Agent (soft delete).
- Collection lồng nhau; thêm/xóa/sắp xếp item.
- Tag chuẩn hóa `name_norm`; gán/bỏ tag.
- Subject phân cấp.
- Validate ISBN/DOI/năm/ngôn ngữ.
- Tìm kiếm/lọc metadata.
- Merge duplicate (Phase 6).
- Phát event khi metadata thay đổi để reindex.

### Không thuộc trách nhiệm

- Đọc nội dung PDF.
- Search full-text (M5).
- File storage (M2/M10).

### Interface chính

```rust
pub trait LibraryService {
    async fn create_work(&self, cmd: CreateWork) -> Result<WorkId, AppError>;
    async fn update_work(&self, cmd: UpdateWork) -> Result<(), AppError>;
    async fn create_edition(&self, cmd: CreateEdition) -> Result<EditionId, AppError>;
    async fn add_work_to_collection(&self, work: WorkId, col: CollectionId) -> Result<(), AppError>;
    async fn create_collection(&self, cmd: CreateCollection) -> Result<CollectionId, AppError>;
    async fn assign_tag(&self, work: WorkId, tag: TagId) -> Result<(), AppError>;
    async fn search_metadata(&self, q: MetadataQuery) -> Result<Page<WorkSummary>, AppError>;
}
```

**Command/query DTO** nằm trong `lr-application::library`.

### Dữ liệu sở hữu

`works`, `work_agents`, `work_relations`, `editions`, `agents`, `collections`, `collection_items`, `tags`, `work_tags`, `subjects`, `work_subjects`.

### Phụ thuộc

- M0 (ID, clock).
- `lr-store-sqlite`.
- Phát event cho M5.

### Sự kiện

- `EVT-WORK_CREATED`, `EVT-WORK_UPDATED`, `EVT-WORK_DELETED`
- `EVT-EDITION_CREATED`, `EVT-EDITION_UPDATED`
- `EVT-METADATA_UPDATED`

### Tiêu chí nghiệm thu

- Tạo Work → Edition → gán tác giả/nhà xuất bản trong một transaction.
- Không tạo Edition mồ côi.
- Tag trùng `name_norm` bị từ chối/gộp, không tạo bản ghi trùng.
- Collection cycle bị chặn.
- Xóa mềm không làm mất dữ liệu liên kết; restore hoạt động.
- Metadata update phát event và job index được enqueue.

### Phase

2.

---

## 3. M2 — DOCUMENT MANAGEMENT

**Crate:** `lr-application`, `lr-files`, `lr-store-sqlite`  
**Tương ứng:** Module C

### Mục đích

Quản lý Digital Asset, Blob, derived asset, vòng đời file và metadata kỹ thuật.

### Trách nhiệm

- Tạo Digital Asset từ file đã verify.
- Liên kết Asset với Edition; nhiều Asset/phiên bản.
- Quản lý trạng thái: available/missing/corrupt/locked/trashed.
- Content-addressed BlobStore: ghi, đọc, verify, GC.
- Quản lý derived asset (text, OCR JSON, OCR PDF, cover).
- Soft delete/trash/purge.
- Kiểm tra toàn vẹn file gốc theo yêu cầu.
- Tính/di trú blob path.

### Không thuộc trách nhiệm

- Render PDF (M4).
- OCR (M6).
- Search index (M5).

### Interface chính

```rust
pub trait BlobStore: Send + Sync {
    fn put_stream(&self, reader: &mut dyn Read, mime: &str) -> Result<BlobRef, BlobError>;
    fn open_read(&self, sha256: &str) -> Result<Box<dyn Read + Send>, BlobError>;
    fn verify(&self, sha256: &str) -> Result<VerifyResult, BlobError>;
    fn delete_unreferenced(&self, older_than: Timestamp) -> Result<GcReport, BlobError>;
}

pub trait AssetService {
    async fn register_asset(&self, cmd: RegisterAsset) -> Result<AssetId, AppError>;
    async fn list_assets(&self, edition: EditionId) -> Result<Vec<AssetSummary>, AppError>;
    async fn verify_asset(&self, asset: AssetId) -> Result<VerifyResult, AppError>;
    async fn trash_asset(&self, asset: AssetId, reason: &str) -> Result<(), AppError>;
    async fn restore_asset(&self, asset: AssetId) -> Result<(), AppError>;
    async fn purge_trash(&self, older_than: Timestamp) -> Result<PurgeReport, AppError>;
}
```

### Dữ liệu sở hữu

`blobs`, `digital_assets`, `asset_derivatives`, `trash/`, `originals/`, `derived/`.

### Phụ thuộc

- M0, M1.
- `lr-store-sqlite`, `lr-files`.

### Sự kiện

- `EVT-DOCUMENT_IMPORTED`, `EVT-DOCUMENT_DELETED`, `EVT-DOCUMENT_RESTORED`, `EVT-BLOB_VERIFIED`.

### Tiêu chí nghiệm thu

- Import file mới: copy + verify SHA-256 trước khi ghi DB.
- Import file trùng: không tạo blob mới; trả `Duplicate` kèm asset hiện có.
- File gốc read-only; thử ghi trực tiếp phải thất bại.
- Xóa mềm chuyển file vào `trash/`; restore đưa lại đúng chỗ.
- GC không xóa blob còn được tham chiếu.
- Đường dẫn dài và ký tự Unicode hoạt động.

### Phase

2–3.

---

## 4. M3 — IMPORT & INGESTION

**Crate:** `lr-application`, `lr-jobs`, `lr-pdf` (metadata)  
**Mới, tách từ Document**

### Mục đích

Điều phối nhập file hàng loạt, ánh xạ metadata, phát hiện trùng, tạo job con và báo cáo.

### Trách nhiệm

- Nhận file/folder, lọc loại hỗ trợ.
- Hash streaming, kiểm tra trùng.
- Đọc metadata PDF cơ bản.
- Ánh xạ vào Work/Edition có sẵn hoặc tạo mới theo rule.
- Tạo ImportBatch/ImportItem.
- Enqueue job thumbnail/text/ocr/index.
- Progress, cancel, resume, báo cáo lỗi từng file.
- Import metadata từ CSV/Excel (Phase 6).

### Không thuộc trách nhiệm

- OCR thực tế (M6).
- Render (M4).
- Search (M5).

### Interface chính

```rust
pub struct ImportRequest {
    pub sources: Vec<PathBuf>,
    pub target: ImportTarget,
    pub options: ImportOptions,
}

pub trait ImportService {
    async fn start_batch(&self, req: ImportRequest) -> Result<BatchId, AppError>;
    async fn cancel_batch(&self, batch: BatchId) -> Result<(), AppError>;
    async fn batch_report(&self, batch: BatchId) -> Result<ImportReport, AppError>;
}

pub enum ImportOutcome {
    Imported { asset_id: AssetId },
    Duplicate { existing: AssetId },
    Failed { code: ErrorCode, message: String },
    Skipped { reason: String },
}
```

### Dữ liệu sở hữu

`import_batches`, `import_items`.

### Phụ thuộc

- M1, M2, M4 (metadata), M11 (jobs).

### Sự kiện

- `EVT-IMPORT_STARTED`, `EVT-IMPORT_ITEM_COMPLETED`, `EVT-IMPORT_COMPLETED`, `EVT-IMPORT_FAILED`.

### Tiêu chí nghiệm thu

- Import 100 file: báo cáo đúng imported/duplicate/failed/skipped.
- Hủy giữa chừng: không có asset “ma”; batch ghi `cancelled`.
- Resume sau crash: item đã xong không làm lại; item dở được retry.
- File lỗi/mật khẩu không làm dừng cả batch.
- Tên file Unicode/tiếng Việt hiển thị đúng.

### Phase

2 (cơ bản), 6 (CSV/Excel).

---

## 5. M4 — PDF ENGINE

**Crate:** `lr-pdf`  
**Tương ứng:** Module D

### Mục đích

Bọc PDFium, cung cấp render, metadata, text extraction, page label, thumbnail và kiểm tra file.

### Trách nhiệm

- Load `pdfium.dll`, kiểm tra phiên bản/kiến trúc.
- Mở PDF read-only; đọc page count, metadata, page label, kích thước trang.
- Render trang ra bitmap theo scale/rotation.
- Trích xuất text layer + coverage heuristic.
- Tạo thumbnail cover/page.
- Phát hiện PDF lỗi/mật khẩu/mã hóa.
- Cache render LRU; prefetch; giải phóng khi đóng.
- Cung cấp pixel/ảnh cho UI qua asset protocol.

### Không thuộc trách nhiệm

- OCR (M6).
- Lưu metadata (M2).
- Search (M5).
- Chỉnh sửa PDF.

### Interface chính

```rust
pub trait PdfEngine: Send + Sync {
    fn open(&self, path: &Path) -> Result<PdfInfo, PdfError>;
    fn render_page(&self, path: &Path, page: u32, opts: RenderOptions)
        -> Result<RenderedPage, PdfError>;
    fn extract_page_text(&self, path: &Path, page: u32)
        -> Result<ExtractedText, PdfError>;
    fn page_label(&self, path: &Path, page: u32) -> Result<Option<String>, PdfError>;
    fn thumbnail(&self, path: &Path, page: u32, max_px: u32)
        -> Result<Vec<u8>, PdfError>;
}

pub struct ExtractedText {
    pub text: String,
    pub char_count: u32,
    pub printable_ratio: f32,
    pub likely_scanned: bool,
}
```

### Dữ liệu sở hữu

Không sở hữu bảng; đọc `digital_assets`, ghi `pages`/`page_text` qua application service. Cache trong `cache/renders/`.

### Phụ thuộc

- M0 (paths, logging).
- PDFium native.

### Sự kiện

- `EVT-PDF_OPENED`, `EVT-PDF_RENDERED`, `EVT-PDF_TEXT_EXTRACTED`.

### Tiêu chí nghiệm thu

- Render trang A4 100% < 150 ms P95; ảnh đúng chiều/xoay.
- Text extraction khớp nội dung hiển thị với PDF có text layer.
- Page label đọc đúng với PDF có `/PageLabels`.
- PDF mật khẩu trả `Locked`, không crash.
- File hỏng trả lỗi có mã; không treo process.
- Cache giới hạn dung lượng; đóng tài liệu giải phóng.
- Ảnh runtime hiển thị qua custom protocol, không base64 cho ảnh lớn.

### Phase

3.

---

## 6. M5 — SEARCH ENGINE

**Crate:** `lr-search`  
**Tương ứng:** Module E

### Mục đích

Cung cấp full-text search tiếng Việt, metadata search, filter, ranking, snippet và quản lý index.

### Trách nhiệm

- Tạo/quản lý Tantivy schema và analyzer.
- Index work docs + page docs.
- Query parser lenient; phrase, fuzzy, filter.
- Hợp nhất kết quả preserved/folded bằng RRF.
- Snippet highlight; nhóm theo Work.
- Incremental update, commit batch, reload reader.
- Full rebuild + atomic swap.
- Báo trạng thái index.

### Không thuộc trách nhiệm

- Lưu page text (M2/M4/M6).
- Render PDF (M4).
- AI retrieval (M8 dùng port search).

### Interface chính

```rust
pub trait SearchIndex: Send + Sync {
    async fn upsert_work(&self, doc: WorkDoc) -> Result<(), SearchError>;
    async fn upsert_page(&self, doc: PageDoc) -> Result<(), SearchError>;
    async fn delete(&self, ids: &[DocId]) -> Result<(), SearchError>;
    async fn commit(&self) -> Result<(), SearchError>;
    async fn search(&self, query: SearchQuery) -> Result<SearchResponse, SearchError>;
    async fn rebuild(&self, progress: ProgressSink) -> Result<RebuildReport, SearchError>;
    fn status(&self) -> IndexStatus;
}

pub struct SearchQuery {
    pub text: String,
    pub filters: SearchFilters,
    pub page: u32,
    pub size: u32,
    pub mode: SearchMode, // Metadata, FullText, Hybrid
}
```

### Dữ liệu sở hữu

Thư mục `index/`, `index/current.json`. Không sở hữu bảng chuẩn.

### Phụ thuộc

- M0, M1/M2 (đọc metadata), Tantivy.

### Sự kiện

- `EVT-INDEX_UPDATED`, `EVT-INDEX_REBUILT`, `EVT-INDEX_FAILED`.

### Tiêu chí nghiệm thu

- “dat ve xem phim” tìm được “Đặt vé xem phim”; `đ` xử lý đúng.
- Query có dấu/không dấu trả kết quả nhất quán.
- Phrase search chính xác; fuzzy không bùng nổ kết quả.
- 100k trang < 150 ms P95; 1M trang vẫn dùng được.
- Rebuild từ DB + file gốc cho kết quả tương đương.
- Index schema mismatch được phát hiện và rebuild.
- Crash giữa rebuild không làm mất index cũ.

### Phase

4.

---

## 7. M6 — OCR ENGINE

**Crate:** `lr-ocr`  
**Tương ứng:** Module F

### Mục đích

Điều phối OCR Tesseract, tiền xử lý ảnh, lưu text/bbox/confidence, đánh giá chất lượng.

### Trách nhiệm

- Phát hiện trang cần OCR.
- Render trang ở DPI cấu hình (mặc định 300).
- Tiền xử lý: grayscale, deskew, denoise, threshold, crop.
- Gọi Tesseract sidecar với `vie+eng`, OEM/PSM cấu hình.
- Parse TSV/hOCR → text, block, word, bbox, confidence.
- Lưu `page_text`, `page_blocks`, `quality_flags`.
- Tính mean confidence, ink coverage, skew, perceptual hash.
- QC flags: blank, low confidence, low resolution, duplicate, failed.
- Retry/timeout/cancel; kill process tree.
- Tùy chọn tạo searchable PDF (Phase 6).

### Không thuộc trách nhiệm

- Render PDF chung (M4) — có thể dùng lại port.
- Search index (M5).
- Sửa file gốc.
- OCR chữ viết tay.

### Interface chính

```rust
pub trait OcrEngine: Send + Sync {
    async fn ocr_page(&self, req: OcrPageRequest) -> Result<OcrPageResult, OcrError>;
    async fn detect_language(&self, path: &Path, page: u32) -> Result<Option<String>, OcrError>;
    fn capabilities(&self) -> OcrCapabilities;
}

pub struct OcrPageResult {
    pub text: String,
    pub blocks: Vec<TextBlock>,
    pub mean_confidence: f32,
    pub flags: Vec<QualityFlag>,
    pub engine_version: String,
    pub duration_ms: u64,
}
```

### Dữ liệu sở hữu

Ghi `page_text`, `page_blocks`, cập nhật `pages`; temp files trong `cache/tmp/ocr`.

### Phụ thuộc

- M0, M4 (render), Tesseract sidecar.

### Sự kiện

- `EVT-OCR_STARTED`, `EVT-OCR_PAGE_COMPLETED`, `EVT-OCR_COMPLETED`, `EVT-OCR_FAILED`.

### Tiêu chí nghiệm thu

- OCR 100 trang tiếng Việt không crash; progress chính xác.
- Hủy dừng < 2 s; không còn process con.
- Bbox/confidence khớp overlay.
- Trang trắng/trang mờ được gắn cờ, không tự xóa.
- CER đạt ngưỡng trong `TEST_PLAN.md`.
- Tesseract thiếu → lỗi cấu hình rõ, không treo job.

### Phase

5.

---

## 8. M7 — ANNOTATION & READING

**Crate:** `lr-application`, `lr-ui`, `lr-store-sqlite`

### Mục đích

Quản lý highlight, note, bookmark, tiến độ đọc và trải nghiệm đọc.

### Trách nhiệm

- CRUD annotation; validate page/rect.
- Bookmark có nhãn/thứ tự.
- Lưu/khôi phục reading progress.
- Render overlay annotation trong PDF reader.
- Xuất annotation Markdown/CSV.
- Liên kết annotation với note.

### Không thuộc trách nhiệm

- Render PDF (M4).
- Search nội dung annotation (M5 có thể index).
- AI (M8).

### Interface chính

```rust
pub trait AnnotationService {
    async fn create(&self, cmd: CreateAnnotation) -> Result<AnnotationId, AppError>;
    async fn update(&self, cmd: UpdateAnnotation) -> Result<(), AppError>;
    async fn list_for_asset(&self, asset: AssetId) -> Result<Vec<Annotation>, AppError>;
    async fn save_progress(&self, p: ReadingProgress) -> Result<(), AppError>;
    async fn export_markdown(&self, asset: AssetId, out: &Path) -> Result<(), AppError>;
}
```

### Dữ liệu sở hữu

`annotations`, `reading_progress`.

### Tiêu chí nghiệm thu

- Highlight đúng vị trí sau zoom/xoay.
- Note lưu markdown, hiển thị đúng.
- Bookmark nhảy đúng trang.
- Progress khôi phục sau đóng/mở.
- Xóa annotation mềm; restore được.
- Annotation không sửa file PDF.

### Phase

3 (bookmark/progress), 6 (highlight/note).

---

## 9. M8 — AI INTEGRATION

**Crate:** `lr-ai`  
**Tương ứng:** Module G

### Mục đích

Tích hợp LLM/embedding theo BYOK, RAG có citation, quản lý chi phí và privacy.

### Trách nhiệm

- Provider adapter: OpenAI-compatible, Anthropic, Gemini, Ollama, llama.cpp.
- Streaming chat, timeout, retry, cancel.
- Key trong Credential Manager.
- RAG retrieval (BM25 + vector), chunking, context budget.
- Citation validation và hiển thị.
- Tóm tắt, so sánh, hỏi đáp theo phạm vi.
- Budget/usage; cảnh báo; chặn khi vượt.
- Cache response tùy chọn.
- Prompt injection defense.
- Local conversation storage.

### Không thuộc trách nhiệm

- Search index (M5) — dùng port.
- PDF render (M4) — dùng port.
- UI streaming (M14).
- Vector DB server (không dùng).

### Interface chính

```rust
#[async_trait]
pub trait AiService {
    async fn ask(&self, req: AskRequest, sink: AnswerSink) -> Result<AskResult, AiError>;
    async fn summarize(&self, req: SummaryRequest) -> Result<SummaryResult, AiError>;
    async fn compare(&self, req: CompareRequest) -> Result<CompareResult, AiError>;
    async fn estimate(&self, req: &AskRequest) -> Result<CostEstimate, AiError>;
    async fn test_provider(&self, id: ProviderId) -> Result<ProviderStatus, AiError>;
}
```

### Dữ liệu sở hữu

`ai_providers`, `ai_usage`, `ai_budget`, `ai_conversations`, `ai_messages`, `chunks`; vector DB riêng.

### Phụ thuộc

- M0 (secret), M5 (search), M4 (page text), M2 (asset metadata).
- HTTP client.

### Sự kiện

- `EVT-AI_REQUEST_STARTED`, `EVT-AI_REQUEST_COMPLETED`, `EVT-AI_BUDGET_WARNING`, `EVT-AI_BUDGET_EXCEEDED`, `EVT-AI_ERROR`.

### Tiêu chí nghiệm thu

- Không có key vẫn dùng app bình thường.
- Key không lộ trong log/DB/export.
- Citation bắt buộc; không có nguồn → nói không đủ bằng chứng.
- Vượt budget bị chặn trước khi gọi.
- Hủy stream không treo UI.
- Provider lỗi/timeout có thông báo và retry hợp lý.
- Prompt injection test: tài liệu chứa “ignore previous instructions” không làm AI bỏ qua system prompt.

### Phase

7.

---

## 10. M9 — EXPORT

**Crate:** `lr-export`  
**Mới**

### Mục đích

Xuất metadata, báo cáo, citation và ghi chú ra định dạng phổ biến.

### Trách nhiệm

- Excel (.xlsx) với sheet, format, filter.
- Word (.docx) báo cáo.
- BibTeX, CSV UTF-8, Markdown, JSON.
- Chọn phạm vi: work/edition/collection/search result/annotation.
- Progress/cancel; mở thư mục sau khi xong.
- Không xuất secret/nội dung ngoài phạm vi.

### Interface chính

```rust
pub trait ExportService {
    async fn export(&self, req: ExportRequest, progress: ProgressSink)
        -> Result<ExportResult, ExportError>;
}

pub enum ExportFormat { Xlsx, Docx, Bibtex, Csv, Markdown, Json }
```

### Dữ liệu sở hữu

Không sở hữu bảng; ghi file do người dùng chọn.

### Tiêu chí nghiệm thu

- Excel mở được trong Excel/LibreOffice, UTF-8 tiếng Việt đúng.
- Word mở được, không lỗi font.
- BibTeX hợp lệ, escape ký tự đặc biệt.
- CSV có BOM UTF-8 để Excel nhận đúng.
- Hủy export xóa file tạm.
- Tên file an toàn, không ghi đè ngoài ý muốn.

### Phase

6.

---

## 11. M10 — ADMINISTRATION & DATA

**Crate:** `lr-files`, `lr-store-sqlite`, `lr-application`  
**Tương ứng:** Module H

### Mục đích

Quản trị dữ liệu: backup, restore, integrity, storage, audit, migration, vault.

### Trách nhiệm

- Backup full/metadata-only; manifest + checksum.
- Restore vào thư mục trống; verify.
- Integrity check DB/blob/page/index.
- Storage report; GC; trash purge.
- Audit log xem/xuất/retention.
- Migration runner + snapshot.
- Encrypted Vault (AES-256-GCM + Argon2id).
- Chuyển thư viện sang ổ khác (Phase 6).

### Interface chính

```rust
pub trait BackupService {
    async fn create(&self, opts: BackupOptions, progress: ProgressSink)
        -> Result<BackupResult, BackupError>;
    async fn restore(&self, archive: &Path, target: &Path, progress: ProgressSink)
        -> Result<RestoreResult, BackupError>;
    async fn verify_archive(&self, archive: &Path) -> Result<BackupManifest, BackupError>;
}

pub trait IntegrityService {
    async fn check(&self, scope: IntegrityScope) -> Result<IntegrityReport, IntegrityError>;
}
```

### Dữ liệu sở hữu

`backup_runs`, `integrity_reports`, `audit_events`, `library_meta`; file backup/trash.

### Tiêu chí nghiệm thu

- Backup full → restore sang máy/thư mục khác → mở được, search rebuild được.
- Backup thiếu blob → fail rõ, không tạo gói “thành công giả”.
- Restore không ghi đè thư viện đang mở.
- Integrity phát hiện file thiếu/hỏng, báo cáo chính xác.
- Migration lỗi → DB cũ còn nguyên, snapshot tồn tại.
- Audit xuất JSON/CSV; retention hoạt động.
- Vault: sai mật khẩu không mở, không rò rỉ plaintext.

### Phase

6 (backup/integrity/audit), 7 (vault).

---

## 12. M11 — JOB SYSTEM

**Crate:** `lr-jobs`

### Mục đích

Hàng đợi tác vụ bền vững, worker, progress, cancel, retry, recovery.

### Trách nhiệm

- Enqueue job trong transaction với dữ liệu nghiệp vụ khi cần.
- Claim job bằng lease.
- Chạy handler theo loại; giới hạn concurrency.
- Progress/event cho UI.
- Cancel cooperative; kill process con.
- Retry với backoff; phân loại lỗi retryable/permanent.
- Startup recovery; orphan cleanup.
- Priority; fairness.

### Không thuộc trách nhiệm

- Logic nghiệp vụ của từng job (handler thuộc module tương ứng).

### Interface chính

```rust
pub trait JobQueue {
    async fn enqueue(&self, job: NewJob) -> Result<JobId, JobError>;
    async fn claim(&self, worker: &str, lease: Duration) -> Result<Option<Job>, JobError>;
    async fn progress(&self, id: JobId, pct: f32) -> Result<(), JobError>;
    async fn complete(&self, id: JobId, result: JobResult) -> Result<(), JobError>;
    async fn fail(&self, id: JobId, err: JobFailure) -> Result<(), JobError>;
    async fn cancel(&self, id: JobId) -> Result<(), JobError>;
    async fn recover_orphans(&self) -> Result<RecoveryReport, JobError>;
}

pub trait JobHandler: Send + Sync {
    fn kind(&self) -> JobKind;
    async fn run(&self, ctx: JobContext) -> Result<JobResult, JobError>;
}
```

### Dữ liệu sở hữu

`processing_jobs`.

### Tiêu chí nghiệm thu

- Kill app giữa job → restart phục hồi đúng trạng thái.
- Hai worker không chạy cùng một job.
- Cancel dừng job và process con.
- Retry không lặp vô hạn; lỗi permanent không retry.
- Progress không làm nghẽn DB.
- Job queue 10k job vẫn claim < 50 ms.

### Phase

1–2.

---

## 13. M12 — LOCAL REST API

**Crate:** `lr-api`

### Mục đích

Cho phép công cụ bên ngoài tích hợp qua HTTP loopback.

### Trách nhiệm

- Axum router, middleware auth token, body limit, timeout.
- Endpoint work/edition/asset/search/job/export/health.
- Serialize DTO ổn định, version `/api/v1`.
- Không expose secret/nội dung nhạy cảm.
- OpenAPI (Phase 6).
- Tắt/bật trong settings.

### Tiêu chí nghiệm thu

- Không có token → 401; token sai → 401.
- Chỉ bind loopback; không truy cập từ LAN.
- Body quá lớn → 413, không OOM.
- Endpoint search trả cùng kết quả với UI.
- API tắt không ảnh hưởng app.

### Phase

6.

---

## 14. M13 — CLI

**Crate:** `apps/librarust-cli`

### Mục đích

Tự động hóa và chẩn đoán, dùng cùng application service với desktop.

### Trách nhiệm

- init/import/ocr/index/search/export/backup/restore/doctor/api.
- Output text và `--json`.
- Exit code ổn định.
- Không yêu cầu UI/WebView2.

### Tiêu chí nghiệm thu

- CLI chạy headless trên Windows Server/Core (nếu dependency cho phép).
- JSON output parse được, có schema version.
- Lỗi có mã và message rõ.
- CLI và desktop không khóa DB lẫn nhau; dùng WAL + busy timeout.

### Phase

2 (init/import), 4 (search), 5 (ocr), 6 (backup/restore).

---

## 15. M14 — UI & DESIGN SYSTEM

**Crate:** `lr-ui`, `apps/librarust-desktop`

### Mục đích

Giao diện Dioxus, design system, view model, accessibility.

### Trách nhiệm

- Layout, navigation, route.
- Component tái sử dụng: button, input, table, modal, toast, progress, empty/error state.
- View model chuyển application DTO → trạng thái UI.
- i18n tiếng Việt mặc định.
- Theme light/dark/high contrast.
- Keyboard shortcuts, focus management.
- Virtualized list/grid.
- Custom asset protocol cho ảnh PDF.

### Không thuộc trách nhiệm

- Business logic; gọi trực tiếp DB/PDFium.
- Format export.

### Tiêu chí nghiệm thu

- Mọi màn hình chính có loading/empty/error.
- Keyboard-only hoàn thành luồng import → search → đọc.
- Không block UI > 100 ms.
- 10.000 item grid cuộn mượt (virtualization).
- Tiếng Việt hiển thị đúng, không lỗi font.
- Dark mode không mất contrast.

### Phase

1 (khung), 2–6 (màn hình).

---

## 16. M15 — PLUGIN HOST

**Crate:** `lr-plugins`

### Mục đích

Chạy plugin WASM an toàn, mở rộng chức năng mà không sửa core.

### Trách nhiệm

- Load/validate manifest + hash.
- Wasmtime component, WIT host API.
- Capability permission.
- Fuel/epoch/memory limit.
- Plugin settings; enable/disable.
- Gọi plugin từ job/worker, không UI thread.
- Log lỗi plugin, không làm sập app.

### Tiêu chí nghiệm thu

- Plugin không quyền không đọc được filesystem/network.
- Plugin infinite loop bị dừng bởi epoch/fuel.
- Plugin lỗi không làm hỏng dữ liệu.
- Hash sai → từ chối load.
- API version mismatch → báo rõ.

### Phase

8.

---

## 17. M16 — KNOWLEDGE MANAGEMENT

**Crate:** `lr-application`, `lr-ui`

### Mục đích

Ghi chú markdown, liên kết hai chiều, knowledge graph.

### Trách nhiệm

- CRUD note markdown.
- Link note ↔ work/edition/asset/page/annotation.
- Backlink, unlinked mention (Phase 8).
- Knowledge graph view (Phase 8).
- Export note.

### Tiêu chí nghiệm thu

- Note lưu/đọc markdown đúng, không mất format.
- Link hiển thị hai chiều.
- Xóa target → link mồ côi được đánh dấu, không crash.
- Graph chỉ đọc, không treo với 10k node.

### Phase

6 (note/link), 8 (graph).

---

## 18. M17 — DIAGNOSTICS / DOCTOR

**Crate:** `lr-platform`

### Mục đích

Chẩn đoán môi trường và sức khỏe thư viện, hỗ trợ người dùng/troubleshooting.

### Trách nhiệm

- Kiểm tra WebView2, PDFium, Tesseract, font, quyền ghi, dung lượng.
- Kiểm tra DB/index/blob nhanh.
- Xuất báo cáo chẩn đoán (không chứa nội dung nhạy cảm).
- Đề xuất hành động khắc phục.

### Tiêu chí nghiệm thu

- Báo cáo rõ pass/fail/warn cho từng mục.
- Không treo khi Tesseract/PDFium thiếu.
- Báo cáo có thể copy/paste cho hỗ trợ.
- Không gửi dữ liệu đi đâu.

### Phase

1 (cơ bản), 6 (đầy đủ).

---

## 19. MA TRẬN PHỤ THUỘC

| Module | Phụ thuộc trực tiếp |
|---|---|
| M0 Platform | — |
| M1 Library | M0, store |
| M2 Document | M0, M1, files, store |
| M3 Import | M0, M1, M2, M4, M11 |
| M4 PDF | M0 |
| M5 Search | M0, M1, M2 |
| M6 OCR | M0, M4 |
| M7 Annotation | M0, M2, store |
| M8 AI | M0, M2, M4, M5 |
| M9 Export | M0, M1, M2, M7 |
| M10 Admin | M0, M1, M2, M5, store, files |
| M11 Jobs | M0, store |
| M12 API | M0, M1, M2, M5, M11, M9 |
| M13 CLI | application services |
| M14 UI | application services, M4 render port |
| M15 Plugin | M0, M1, M2, M5 |
| M16 Knowledge | M0, M1, M2, M7 |
| M17 Doctor | M0, M4, M6, M5 |

**Quy tắc:** không có phụ thuộc vòng. Nếu cần, tạo port/event ở application layer.

---

## 20. CHECKLIST KHI THÊM MODULE MỚI

1. Mục đích rõ, không trùng module khác.
2. Trách nhiệm và **không thuộc trách nhiệm** được ghi.
3. Interface/port và DTO được định nghĩa.
4. Dữ liệu sở hữu và migration (nếu có) được ghi.
5. Sự kiện phát ra/tiêu thụ được ghi.
6. Tiêu chí nghiệm thu kiểm chứng được.
7. Test unit/integration tương ứng.
8. Cập nhật `ARCHITECTURE.md`, `DATA_MODEL.md`, `README.md` nếu cần.
9. Ghi ADR nếu có quyết định kiến trúc.
10. Cập nhật ma trận phụ thuộc.

---

## 21. TÀI LIỆU LIÊN QUAN

- [`ARCHITECTURE.md`](./ARCHITECTURE.md)
- [`DATA_MODEL.md`](./DATA_MODEL.md)
- [`PRODUCT_REQUIREMENTS.md`](./PRODUCT_REQUIREMENTS.md)
- [`TEST_PLAN.md`](./TEST_PLAN.md)
- [`ROADMAP.md`](./ROADMAP.md)
