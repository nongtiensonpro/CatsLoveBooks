# CODING GUIDELINES — LIBRARUST

**Phiên bản:** 0.1  
**Trạng thái:** Draft — Phase 0  
**Cập nhật:** 2026-12-13  
**Áp dụng cho:** Toàn bộ workspace Rust, tài liệu, script và cấu hình

---

## 1. NGUYÊN TẮC CHUNG

1. **Đúng trước, nhanh sau:** ưu tiên correctness, an toàn dữ liệu, dễ hiểu.
2. **Thay đổi nhỏ:** PR nhỏ, một mục đích, dễ review và revert.
3. **Rõ ràng hơn thông minh:** tránh macro/abstraction khi chưa cần.
4. **Không phá vỡ ranh giới module:** xem `ARCHITECTURE.md` và `MODULES.md`.
5. **Không bỏ qua lỗi:** không tắt cảnh báo, không `unwrap` liều, không bỏ test đỏ.
6. **Đo lường:** tối ưu dựa trên benchmark, không dựa trên cảm giác.
7. **An toàn mặc định:** không network/telemetry, không log secret, không tin dữ liệu đầu vào.
8. **Tài liệu đi cùng code:** thay đổi hành vi/schema/API phải cập nhật tài liệu.

---

## 2. TOOLCHAIN VÀ ĐỊNH DẠNG

### 2.1. Toolchain

```toml
# rust-toolchain.toml
[toolchain]
channel = "1.98.0"
components = ["rustfmt", "clippy", "rust-analyzer"]
targets = ["x86_64-pc-windows-msvc"]
profile = "minimal"
```

- Edition: **2024**.
- MSRV workspace: **1.98** (do Wasmtime 51; nếu tách plugin feature có thể hạ, nhưng phải ghi ADR).
- Không dùng nightly cho code sản phẩm trừ khi có ADR và feature flag rõ ràng.
- Pin toolchain bằng `rust-toolchain.toml`; CI dùng cùng phiên bản.

### 2.2. rustfmt

```toml
# rustfmt.toml
edition = "2024"
max_width = 100
use_field_init_shorthand = true
use_try_shorthand = true
newline_style = "Unix"
```

- Chạy `cargo fmt --all` trước khi commit.
- Không format lại file không liên quan trong cùng PR.

### 2.3. Clippy

```toml
# Cargo.toml [workspace.lints.clippy]
all = { level = "deny", priority = -1 }
pedantic = { level = "warn", priority = -1 }
module_name_repetitions = "allow"
must_use_candidate = "allow"
missing_errors_doc = "allow"
```

- CI chạy `cargo clippy --workspace --all-targets -- -D warnings`.
- `#[allow(...)]` phải có comment lý do ngay trên.
- Không dùng `#[allow(clippy::all)]` toàn file.

### 2.4. Cấu hình chung

- `unsafe` chỉ trong adapter native (PDFium FFI, Windows API) và phải có comment `// SAFETY:`.
- `#![forbid(unsafe_code)]` ở các crate không cần unsafe.
- `#![deny(missing_debug_implementations)]` cho public type nếu phù hợp.
- Không dùng `#[macro_use]` toàn cục.

---

## 3. ĐẶT TÊN VÀ CẤU TRÚC

| Thành phần | Quy ước | Ví dụ |
|---|---|---|
| Crate | `lr-<domain>` | `lr-store-sqlite` |
| Module | snake_case, theo nghiệp vụ | `library::work` |
| Struct/Enum/Trait | PascalCase | `DigitalAsset`, `PdfEngine` |
| Function/method | snake_case, động từ | `create_work`, `render_page` |
| Biến | snake_case, tránh viết tắt mơ hồ | `page_index`, `asset_id` |
| Hằng | SCREAMING_SNAKE_CASE | `MAX_PAGE_SIZE` |
| Type alias | PascalCase | `type AssetId = Uuid;` |
| Feature flag | kebab-case | `plugin-host`, `vault` |
| Bảng DB | snake_case số nhiều | `digital_assets` |
| Job kind | snake_case | `pdf_text`, `ocr` |

**Quy tắc:**
- Tên theo nghiệp vụ, không theo công nghệ: `DocumentImporter`, không `SqliteInserter`.
- Boolean bắt đầu bằng `is_`, `has_`, `can_`.
- Tránh `data`, `info`, `manager`, `helper`, `util` nếu có thể đặt tên cụ thể hơn.
- Page index luôn là `page_index`, 0-based; UI dùng `page_number` (1-based) và ghi rõ.

---

## 4. ERROR HANDLING

### 4.1. Quy tắc

- `thiserror` cho error type ở domain/application/adapter.
- `anyhow` chỉ ở binary, CLI, test, script.
- Không `unwrap()`/`expect()` trong production path.
  - Ngoại lệ: bất biến đã chứng minh, có comment; hoặc test.
- Không trả `String` làm error; dùng error type có mã.
- Map lỗi adapter → application error, giữ `source()`.
- Không đưa nội dung tài liệu/secret vào message.
- Mỗi lỗi user-facing có: mã, message tiếng Việt, gợi ý hành động.

### 4.2. Mẫu

```rust
#[derive(Debug, thiserror::Error)]
pub enum PdfError {
    #[error("PDF không mở được: {0}")]
    Open(String),
    #[error("PDF bị mã hóa hoặc yêu cầu mật khẩu")]
    Locked,
    #[error("Trang {page} nằm ngoài phạm vi 0..{page_count}")]
    PageOutOfRange { page: u32, page_count: u32 },
    #[error("Không tải được PDFium: {0}")]
    LibraryUnavailable(String),
}
```

```rust
// Adapter → application
impl From<PdfError> for AppError {
    fn from(e: PdfError) -> Self {
        match e {
            PdfError::Locked => AppError::validation("E-PDF-002", "PDF bị khóa bằng mật khẩu"),
            other => AppError::internal("E-PDF-001", other),
        }
    }
}
```

### 4.3. Panic boundary

- Job handler bọc `catch_unwind`; panic → job failed + log + không sập app.
- UI component không panic vì dữ liệu người dùng; dùng `Option`/`Result` và fallback.
- Native callback không được unwind qua FFI; dùng `catch_unwind` ở boundary.

---

## 5. ASYNC VÀ CONCURRENCY

### 5.1. Quy tắc

- Không block async runtime bằng I/O đồng bộ; dùng `spawn_blocking` hoặc worker riêng.
- Không giữ `MutexGuard`/`RwLockGuard` qua `.await`.
- Ưu tiên `tokio::sync` cho async; `std::sync` cho vùng ngắn không await.
- Mọi task dài hạn phải có `CancellationToken` và timeout.
- Không spawn task vô hạn không theo dõi; dùng `JoinSet`/supervisor.
- Giới hạn concurrency bằng `Semaphore`.
- Không dùng `tokio::spawn` cho tác vụ cần thứ tự ghi DB; dùng một writer.

### 5.2. Mẫu cancel

```rust
tokio::select! {
    _ = cancel.cancelled() => return Err(JobError::Cancelled),
    result = do_work() => result?,
}
```

### 5.3. Blocking pool

```rust
let result = tokio::task::spawn_blocking(move || {
    pdf.render_page(&path, page, scale)
}).await??;
```

- PDF render, OCR process, hash file lớn, export: chạy ngoài async executor.
- Đặt tên thread (`thread::Builder::new().name(...)`) để debug.

---

## 6. DATABASE

### 6.1. Quy tắc

- Mọi thay đổi schema qua migration; không sửa DB người dùng bằng tay.
- Dùng transaction cho thao tác ghi nhiều bảng.
- Không giữ transaction qua `.await` dài hoặc gọi network.
- Dùng prepared statement/SQLx query; không nối chuỗi SQL từ input.
- Bật `foreign_keys=ON` mỗi connection.
- WAL; một writer; read pool nhỏ.
- `busy_timeout` 5000 ms; retry lỗi `SQLITE_BUSY` có backoff.
- Timestamp/ID sinh ở application, không dựa vào `datetime('now')` rải rác.
- Không `SELECT *` trong code production; liệt kê cột.
- Pagination bắt buộc cho query có thể lớn.

### 6.2. SQLx

- Dùng `sqlx::query_as!`/`query!` với offline metadata nếu CI không có DB.
- Lưu `.sqlx/` trong repo để build offline.
- Migration đặt tên có thứ tự; không sửa migration đã merge.
- Test migration trên DB trống + DB mẫu.

### 6.3. Mẫu repository

```rust
pub struct SqliteWorkRepository {
    pool: SqlitePool,
}

#[async_trait]
impl WorkRepository for SqliteWorkRepository {
    async fn insert(&self, work: &Work) -> Result<(), RepoError> {
        sqlx::query!(
            r#"INSERT INTO works
               (id, title, subtitle, sort_title, language_code, created_at, updated_at)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)"#,
            work.id, work.title, work.subtitle, work.sort_title,
            work.language_code, work.created_at, work.updated_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
```

---

## 7. DOMAIN VÀ APPLICATION

- Domain type bất biến khi có thể; constructor validate.
- Không expose field public tùy tiện; dùng accessor hoặc `pub(crate)`.
- Value object cho ISBN, DOI, LanguageCode, PageIndex, Sha256.
- Domain không biết `sqlx`, `serde`? Có thể derive serde cho DTO, nhưng không dùng SQLx.
- Application use case là một hàm/struct rõ ràng, nhận command/query, trả DTO.
- Không đặt business rule trong UI hoặc repository.
- Port trait đặt ở application, không đặt ở adapter.
- Tránh `Arc<dyn Trait>` nếu generic đủ; nhưng ưu tiên đơn giản, dễ test.

---

## 8. UI (DIOXUS)

### 8.1. Quy tắc

- Component chỉ render và xử lý interaction; logic ở application/view model.
- Không gọi DB/PDFium trực tiếp từ component.
- Không block UI thread; dùng `spawn`/`use_future` và trạng thái loading.
- Mọi chuỗi UI qua i18n; không hard-code tiếng Việt trong component (trừ prototype).
- Dùng design token, không hard-code màu/spacing.
- Danh sách lớn dùng virtualization; không render 10k DOM node.
- Ảnh PDF dùng asset protocol; không base64 ảnh lớn.
- Accessibility: label, role, focus, keyboard, aria-live cho progress/error.

### 8.2. State

- State cục bộ cho UI; state chia sẻ qua context/store.
- Không duplicate state giữa server và UI nếu có thể; dùng ID + query.
- Xử lý race khi chuyển trang/nếu request cũ trả về muộn: dùng request id/cancel.
- Loading/empty/error là trạng thái bắt buộc, không phải “happy path + sau”.

### 8.3. Mẫu

```rust
#[component]
fn SearchPage() -> Element {
    let mut query = use_signal(String::new);
    let results = use_resource(move || async move {
        search_service().search(query()).await
    });

    rsx! {
        SearchInput { value: query, oninput: move |e| query.set(e.value()) }
        match &*results.read_unchecked() {
            Some(Ok(page)) => rsx! { SearchResults { page: page.clone() } },
            Some(Err(err)) => rsx! { ErrorState { error: err.clone() } },
            None => rsx! { LoadingState {} },
        }
    }
}
```

---

## 9. LOGGING VÀ AUDIT

### 9.1. Logging

- Dùng `tracing`; span theo use case/job.
- Log level: ERROR cho lỗi cần can thiệp; WARN cho bất thường; INFO cho sự kiện nghiệp vụ; DEBUG cho chi tiết dev.
- Không log:
  - API key, token, mật khẩu.
  - Nội dung trang, prompt, response AI.
  - Đường dẫn đầy đủ chứa username (mask `C:\Users\<user>`).
  - Query tìm kiếm nếu người dùng bật privacy.
- Log file JSON; console pretty khi dev.
- Rotation 10 MB × 5 file mặc định.

### 9.2. Audit

- Audit là sự kiện nghiệp vụ, lưu DB, khác log kỹ thuật.
- Ghi audit cho import/delete/restore/metadata update/OCR/backup/restore/migration/AI request.
- Không ghi nội dung tài liệu.
- Audit append-only; retention job được phép xóa theo chính sách.

---

## 10. BẢO MẬT

- Không tin đường dẫn từ người dùng/plugin: canonicalize, kiểm tra prefix library root.
- Không shell-interpolate command; dùng `Command::arg`, không `cmd /c` với input.
- Không mở URL từ tài liệu.
- Không thực thi JavaScript từ PDF.
- API key qua `SecretStore`, không đọc/ghi file plaintext.
- AI: xác nhận trước khi gửi; không gửi toàn bộ thư viện mặc định.
- Plugin: capability tối thiểu; validate output.
- Dependency: `cargo deny` + `cargo audit`; review crate mới.
- Backup: manifest + checksum; mã hóa tùy chọn.
- Vault: AES-256-GCM, nonce ngẫu nhiên; Argon2id; không tái sử dụng nonce.

---

## 11. TESTING

- Mỗi bug fix phải có test tái hiện.
- Unit test cho domain/application; integration test cho adapter.
- Không test implementation detail; test hành vi.
- Dùng `lr-testkit` cho temp library/DB/fixture.
- Không phụ thuộc mạng/thời gian thực; dùng `Clock` giả.
- Snapshot test cho output ổn định (export, search snippet) bằng `insta`.
- Property test cho chuẩn hóa tiếng Việt, ISBN, page mapping.
- Benchmark Criterion cho đường nóng.
- Test names mô tả hành vi: `import_duplicate_returns_existing_asset`.
- Không sleep để chờ; dùng channel/condition.

Chi tiết: [`TEST_PLAN.md`](./TEST_PLAN.md).

---

## 12. TÀI LIỆU CODE

- Public item có doc comment `///`; giải thích **vì sao**, không lặp tên hàm.
- Module doc `//!` ở đầu file cho module phức tạp.
- Comment `// SAFETY:` bắt buộc trước `unsafe`.
- Comment `// TODO(name):` có owner và lý do; không để TODO vô thời hạn.
- Không comment code cũ; xóa hoặc dùng git history.
- README của crate (nếu public) có ví dụ chạy được.
- Cập nhật ADR khi thay đổi quyết định kiến trúc.

---

## 13. DEPENDENCY

### 13.1. Tiêu chí thêm dependency

1. Giấy phép tương thích Apache-2.0.
2. Được bảo trì tích cực; có release trong 12 tháng gần nhất.
3. Hỗ trợ Windows x64/MSVC.
4. Không kéo theo native library khó đóng gói (trừ PDFium/Tesseract đã chấp nhận).
5. Kích thước build/binary hợp lý.
6. Không trùng chức năng với crate đã có.
7. Có test/benchmark nếu là dependency quan trọng.

### 13.2. Quy trình

- Ghi lý do trong PR/ADR.
- Chạy `cargo deny check`, `cargo audit`.
- Kiểm tra feature flags; tắt default feature nếu kéo quá nhiều.
- Pin major version; commit `Cargo.lock`.
- Không dùng git dependency trừ khi có lý do đặc biệt và pin rev.
- Không thêm dependency chỉ để tiết kiệm vài dòng code.

### 13.3. Danh sách đã chấp nhận

Xem `REFERENCES.md` và ADR. Các dependency chính:

- `dioxus` 0.7, `tokio`, `sqlx` 0.9, `tantivy` 0.27, `pdfium-render` 0.9, `tesseract` sidecar, `axum` 0.8, `wasmtime` 51, `rust_xlsxwriter`, `docx-rs`, `keyring`, `aes-gcm`, `argon2`, `serde`, `thiserror`, `tracing`, `uuid`, `jiff`, `clap`.

---

## 14. GIT VÀ REVIEW

### 14.1. Commit

- Conventional Commits: `feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`, `perf:`, `build:`, `ci:`.
- Tiêu đề ≤ 72 ký tự, tiếng Anh; body giải thích **why**.
- Một commit/PR một mục đích.
- Không commit file build, database, PDF fixture lớn nếu không có LFS/ghi chú.
- Không commit secret; dùng `.gitignore` và kiểm tra trước.

### 14.2. PR

- Mô tả: vấn đề, cách giải, ảnh hưởng, cách test.
- Liên kết issue/ADR.
- Checklist: fmt, clippy, test, docs, migration, security.
- Không merge khi CI đỏ hoặc chưa review.
- Squash merge mặc định; giữ lịch sử sạch.

### 14.3. Review checklist

- [ ] Đúng module/ranh giới, không circular dependency.
- [ ] Không sửa file gốc, không phá bất biến dữ liệu.
- [ ] Error handling đầy đủ, không unwrap liều.
- [ ] Async không block, có cancel/timeout.
- [ ] DB có migration/transaction/index.
- [ ] Test bao phủ hành vi mới và edge case.
- [ ] Không log secret/nội dung.
- [ ] UI có loading/empty/error/a11y.
- [ ] Tài liệu/ADR cập nhật.

---

## 15. PERFORMANCE

- Đo trước/sau bằng benchmark; ghi số liệu vào PR.
- Tránh clone lớn; dùng borrowing/Arc hợp lý.
- Không tối ưu vi mô khi chưa có profile.
- Dùng `Vec::with_capacity`, `String::with_capacity` ở vòng lặp lớn khi biết kích thước.
- Không giữ toàn bộ PDF/page text trong RAM.
- Cache có giới hạn và metric hit/miss.
- Query DB có index; kiểm tra `EXPLAIN QUERY PLAN`.
- UI virtualization, lazy image, debounce search input.

---

## 16. CHECKLIST TRƯỚC KHI KẾT THÚC TASK

- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] `cargo test --workspace --features ...` nếu có feature
- [ ] `cargo deny check`
- [ ] Benchmark nếu chạm đường nóng
- [ ] Cập nhật tài liệu/schema/ADR
- [ ] Không còn TODO vô chủ, debug print, code chết
- [ ] Commit message rõ ràng

---

## 17. TÀI LIỆU LIÊN QUAN

- [`AGENTS.md`](./AGENTS.md)
- [`TEST_PLAN.md`](./TEST_PLAN.md)
- [`ARCHITECTURE.md`](./ARCHITECTURE.md)
- [`DATA_MODEL.md`](./DATA_MODEL.md)
- [`CONTRIBUTING.md`](./CONTRIBUTING.md)
