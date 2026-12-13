# TEST PLAN — LIBRARUST

**Phiên bản:** 0.1  
**Trạng thái:** Draft — Phase 0  
**Cập nhật:** 2026-12-13  
**Tài liệu liên quan:** [`PRODUCT_REQUIREMENTS.md`](./PRODUCT_REQUIREMENTS.md), [`ARCHITECTURE.md`](./ARCHITECTURE.md), [`CODING_GUIDELINES.md`](./CODING_GUIDELINES.md), [`ROADMAP.md`](./ROADMAP.md)

---

## 1. MỤC TIÊU KIỂM THỬ

1. Chứng minh các yêu cầu **PHẢI** trong PRD hoạt động.
2. Bảo vệ các bất biến dữ liệu: file gốc không đổi, không mất dữ liệu, index rebuild được.
3. Phát hiện regression sớm trên Windows.
4. Đo hiệu năng và chất lượng OCR/search bằng số liệu, không bằng cảm nhận.
5. Đảm bảo app vẫn dùng được offline, không telemetry, không rò rỉ secret.
6. Cung cấp bằng chứng cho release gate.

---

## 2. CHIẾN LƯỢC

### 2.1. Test pyramid

```text
        ┌────────────────────┐
        │ E2E / UI smoke     │  ít, chậm, giá trị cao
        ├────────────────────┤
        │ Integration        │  adapter + DB + job + search
        ├────────────────────┤
        │ Unit               │  domain, application, parser
        └────────────────────┘
```

| Tầng | Tỷ lệ mục tiêu | Chạy khi |
|---|---|---|
| Unit | ~70% số test | Mỗi commit/PR |
| Integration | ~25% | Mỗi PR, nightly cho bộ lớn |
| E2E/UI smoke | ~5% | PR quan trọng, nightly, release |

### 2.2. Nguyên tắc

- Test hành vi, không test implementation detail.
- Test phải deterministic; không phụ thuộc mạng/thời gian thực.
- Mỗi bug fix có test tái hiện.
- Fixture có license rõ ràng; không commit tài liệu có bản quyền.
- Không dùng `sleep`; dùng channel/condition/clock giả.
- Test isolation: mỗi test có temp library riêng.
- CI chạy trên Windows thật, không chỉ Linux.

---

## 3. MÔI TRƯỜNG

### 3.1. Ma trận tối thiểu

| Môi trường | Mục đích |
|---|---|
| Windows 11 x64, SSD, 16 GB RAM | Dev/CI chính |
| Windows 10 22H2 x64, 8 GB RAM | Tương thích tối thiểu |
| Windows 11 x64, màn hình 125%/150% DPI | UI scaling |
| Windows 11 x64, không có Tesseract/PDFium | Test lỗi cấu hình |
| Windows 11 x64, ổ NTFS còn < 1 GB | Test dung lượng |
| Windows Server Core (nếu hỗ trợ CLI) | Headless CLI |

### 3.2. Toolchain

- Rust pinned theo `rust-toolchain.toml`.
- `cargo-nextest` cho test song song.
- `cargo-llvm-cov` cho coverage.
- `cargo-deny`, `cargo-audit`.
- `insta` cho snapshot.
- `criterion` cho benchmark.
- Playwright/WebDriver hoặc automation UI nếu khả thi; nếu không, checklist thủ công có ảnh chụp.

### 3.3. Máy tham chiếu benchmark

Ghi rõ cấu hình mỗi lần chạy:

```text
CPU: ...
RAM: ...
SSD: ...
Windows: ...
Rust: ...
Build: release, lto=thin, codegen-units=1
```

Không so sánh benchmark giữa các máy khác nhau mà không ghi cấu hình.

---

## 4. BỘ DỮ LIỆU KIỂM THỬ

### 4.1. PDF fixture

| Nhóm | Nội dung | Số lượng |
|---|---|---|
| Text layer | PDF text tiếng Việt/Anh, 1–500 trang | 10 |
| Scan sạch | 300 DPI, tiếng Việt có dấu | 10 |
| Scan mờ/nghiêng | 150–200 DPI, skew 2–5° | 10 |
| Nhiều cột | 2–3 cột, bảng, chú thích | 5 |
| Có ảnh | Trang có hình, bản đồ nhỏ | 5 |
| Lỗi | File hỏng, truncate, PDF lạ | 5 |
| Mật khẩu | User password, owner password | 3 |
| Khóa | File đang bị process khác giữ | 2 |
| Dung lượng lớn | 100–500 MB, 1.000+ trang | 3 |
| Khổ lớn | A0/A1, ảnh phân giải cao | 3 |
| Page label | PDF có `/PageLabels` phức tạp | 3 |
| EPUB | EPUB 2/3, metadata đầy đủ/thiếu | 5 |
| Unicode | Tên file tiếng Việt, emoji, đường dẫn dài | 5 |

### 4.2. Bộ đánh giá OCR

- 30–50 trang tiếng Việt, có ground truth do người kiểm tra.
- Chia 3 mức: sạch 300 DPI, trung bình 200 DPI, kém (mờ/nghiêng/ánh sáng).
- Ground truth lưu `fixtures/ocr/<case>/ground-truth.txt`.
- Đo CER/WER; ghi kết quả theo engine/tessdata/DPI/PSM.

### 4.3. Bộ đánh giá search

- 50–100 query tiếng Việt có dấu/không dấu/cụm từ/fuzzy.
- Mỗi query có danh sách tài liệu/trang liên quan do người tạo.
- Gồm query có `đ`, từ viết tắt, tên riêng, số, ký tự đặc biệt.
- Đo recall@10, MRR, latency.

### 4.4. Dữ liệu tổng hợp quy mô

- Generator tạo 100k/1M page metadata + text giả.
- Không commit dữ liệu lớn; script tạo tại chỗ.
- Dùng cho benchmark DB/search/job/backup.

### 4.5. Quy tắc fixture

- Ưu tiên public domain, CC0, hoặc tài liệu tự tạo.
- Ghi nguồn/license trong `fixtures/README.md`.
- Không chứa dữ liệu cá nhân thật.
- File lớn dùng Git LFS hoặc tải bằng script có checksum.

---

## 5. UNIT TEST

### 5.1. Domain

- Work/Edition/Asset validation.
- ISBN-10/13, DOI, language code.
- Page index/label mapping.
- Collection cycle.
- Tag normalization (NFC, lowercase, trim, Unicode).
- State transition job.
- Permission/capability plugin.

### 5.2. Application

- Use case với fake repository/port.
- Transaction boundary (rollback khi lỗi).
- Validation DTO.
- Event phát ra đúng.
- Budget AI (ước tính, chặn).
- Import mapping rule.

### 5.3. Parsing/format

- Vietnamese analyzer/folding (`đ`, dấu, NFD/NFC).
- Query parser lenient.
- OCR TSV/hOCR parser.
- BibTeX escape.
- CSV/Excel header.
- Backup manifest schema.

### 5.4. Property-based

- Chuẩn hóa tiếng Việt: `fold(fold(x)) == fold(x)`.
- ISBN normalize idempotent.
- Page mapping round-trip khi có label.
- Hash streaming chia chunk ngẫu nhiên cho cùng kết quả.
- Job retry không làm mất state.

---

## 6. INTEGRATION TEST

### 6.1. Database

- Migration từ DB trống → schema hiện tại.
- Migration từ DB phiên bản trước (lưu fixture schema cũ).
- Foreign key, unique, check constraint.
- Transaction rollback.
- Concurrent read/write với WAL.
- Job claim đồng thời: không trùng job.
- Query plan của search metadata có index.

### 6.2. Blob store

- Ghi file mới, verify hash.
- Ghi file trùng → không tạo blob mới.
- File gốc read-only.
- GC không xóa blob đang dùng.
- Trash/restore/purge.
- Đường dẫn dài/Unicode.
- Đĩa đầy giữa ghi → file tạm được dọn, DB không ghi.

### 6.3. PDF

- Mở/render/extract text trên fixture.
- Page label.
- PDF mật khẩu/lỗi.
- Render cache hit/miss/eviction.
- Đóng tài liệu giải phóng.
- So sánh ảnh render với golden image (SSIM/pixel diff có ngưỡng).

### 6.4. OCR

- Gọi Tesseract thật trên fixture nhỏ (CI có thể skip nếu thiếu).
- Parse TSV/hOCR, bbox/confidence.
- Cancel job kill process.
- Timeout.
- Tesseract thiếu → lỗi rõ.

### 6.5. Search

- Index/commit/search.
- Tiếng Việt có dấu/không dấu/`đ`.
- Phrase/fuzzy.
- Filter.
- Incremental update/delete.
- Rebuild + swap.
- Index schema mismatch.
- Crash giữa rebuild.

### 6.6. AI (không gọi mạng thật)

- Fake provider trả streaming chunk.
- Timeout/cancel/error.
- Citation validation.
- Budget chặn.
- Prompt injection fixture: tài liệu chứa chỉ dẫn độc hại; kiểm tra system prompt vẫn thắng (test logic prompt/guard, không test model thật).
- Key không xuất hiện trong log/DB.

### 6.7. Backup/restore

- Full backup → restore → integrity ok → search rebuild.
- Metadata-only backup.
- Backup thiếu blob → fail.
- Restore vào thư mục không trống → từ chối.
- Restore archive hỏng → lỗi rõ, không ghi đè.
- Backup trong khi có job ghi → snapshot nhất quán.

### 6.8. API/CLI

- Auth token.
- Endpoint search/works/jobs.
- Body limit, timeout.
- CLI exit code, JSON schema.
- CLI và desktop cùng mở library (WAL).

---

## 7. END-TO-END / UI

### 7.1. Luồng bắt buộc

1. Tạo library mới.
2. Import 5 PDF (1 trùng, 1 lỗi, 1 scan).
3. Sửa metadata, gán tag/collection.
4. Tìm kiếm có dấu/không dấu, mở đúng trang.
5. Bookmark, highlight, note, đóng/mở lại → progress còn.
6. Chạy OCR, xem QC, xác nhận một cờ.
7. Backup, xóa library, restore.
8. Cấu hình AI giả/local, hỏi đáp, kiểm tra citation.
9. Xuất Excel/BibTeX.
10. Kiểm tra log không có secret.

### 7.2. UI checklist

- [ ] Keyboard-only hoàn thành luồng chính.
- [ ] Focus ring, tab order, Escape đóng modal.
- [ ] Light/dark/high contrast.
- [ ] 100%/125%/150% DPI.
- [ ] Loading/empty/error.
- [ ] Tiếng Việt có dấu hiển thị đúng.
- [ ] Cửa sổ nhỏ 1024×720 không vỡ layout.
- [ ] Reduced motion.
- [ ] Screen reader đọc label chính (nếu có thể test).

### 7.3. UI automation

- Ưu tiên test application service + view model; UI automation chỉ cho luồng smoke.
- Nếu dùng WebDriver/Playwright, pin version và chạy nightly.
- Chụp ảnh golden cho màn hình chính; so sánh có ngưỡng.

---

## 8. PERFORMANCE BENCHMARK

### 8.1. Chỉ số

| Benchmark | Công cụ | Ngưỡng tạm thời |
|---|---|---|
| Startup warm | stopwatch/log | < 2,5 s |
| Open PDF first page | Criterion/log | < 2 s (500 trang) |
| Render page A4 100% | Criterion | < 150 ms P95 |
| Search 100k pages | Criterion | < 150 ms P95 |
| Search 1M pages | Criterion | ghi nhận, không chặn MVP |
| Hash 100 MB | Criterion | > 200 MB/s |
| Import 100 PDF metadata | integration | < 3 phút |
| OCR page 300 DPI | integration | 2–6 s/trang |
| Index 100k pages | benchmark | < 10 phút |
| Memory idle | profiler | < 400 MB |
| Memory OCR 2 worker | profiler | < 1,5 GB |
| DB size 100k pages | đo | ghi nhận |
| Index size 100k pages | đo | ghi nhận |

### 8.2. Quy tắc

- Chạy release build, cùng máy, cùng fixture.
- Ghi CPU/RAM/SSD/OS/Rust version.
- So sánh baseline trước/sau; PR chạm đường nóng phải có số liệu.
- Không tối ưu dựa trên microbenchmark không đại diện.
- Benchmark search phải đo cả cold/warm cache.
- Benchmark UI dùng frame time, không chỉ stopwatch.

---

## 9. CHẤT LƯỢNG OCR VÀ SEARCH

### 9.1. OCR

- CER = (substitution + deletion + insertion) / ground-truth characters.
- WER = tương tự theo từ.
- Mục tiêu:
  - Sạch 300 DPI: CER < 8%, WER < 12%.
  - Trung bình 200 DPI: CER < 12%, WER < 18%.
  - Kém: CER < 20%, WER < 30% (mục tiêu, không cam kết).
- Báo cáo theo `tessdata_fast`/`best`, DPI, PSM.
- Không dùng chỉ số trung bình che giấu trang tệ; báo cáo phân bố và worst-case.

### 9.2. Search

- Recall@10 > 0,80 trên bộ query.
- MRR > 0,65.
- Không có query trả 0 kết quả ngoài dự kiến.
- Kiểm tra thủ công top-3 cho 20 query quan trọng.
- Đo cả trường hợp không dấu gõ thiếu dấu.

---

## 10. BẢO MẬT

### 10.1. Test case

- API không token/sai token → 401.
- API bind loopback; quét port từ máy khác không thấy.
- Path traversal trong asset handler/plugin → bị chặn.
- Command injection qua tên file/đường dẫn Tesseract → không xảy ra.
- PDF độc hại (JavaScript, launch action) không thực thi.
- Plugin không quyền không đọc file/mạng.
- Plugin infinite loop bị dừng.
- Secret không có trong log/DB/backup/export.
- AI request không gửi khi chưa xác nhận.
- Backup archive không chứa key.
- Dependency audit sạch hoặc có ngoại lệ được ghi.

### 10.2. Công cụ

- `cargo-audit`, `cargo-deny`.
- `cargo-geiger` (đo unsafe) nếu cần.
- Kiểm tra thủ công Windows ACL/quyền file.
- Kiểm tra network bằng firewall/proxy capture khi chạy offline.

---

## 11. MIGRATION VÀ KHẢ NĂNG PHỤC HỒI

### 11.1. Migration

- Test mỗi migration trên:
  - DB trống.
  - DB có dữ liệu mẫu.
  - DB phiên bản ngay trước.
- Migration lỗi giữa chừng → DB cũ còn nguyên.
- Snapshot trước migration tồn tại và restore được.
- App cũ mở DB mới → chặn, báo rõ.

### 11.2. Crash recovery

- Kill app trong lúc: import, OCR, index commit, backup, migration.
- Restart → job `running` quá lease chuyển `interrupted/queued`.
- Không có asset “ma”, không mất blob đã ghi.
- Index không hỏng; nếu hỏng → rebuild.
- DB `integrity_check` ok sau crash.

### 11.3. Backup/restore

- Test trên máy khác/đường dẫn khác.
- Restore archive lớn (10 GB) có progress/cancel.
- Restore thiếu dung lượng → fail trước khi ghi dở.
- Restore archive có blob sai hash → fail, không mở library.

---

## 12. CI PIPELINE

### 12.1. PR pipeline (Windows)

```text
1. checkout + cache (cargo registry, target)
2. cargo fmt --all --check
3. cargo clippy --workspace --all-targets -- -D warnings
4. cargo test --workspace --all-targets
5. cargo test --workspace --features plugin-host,vault (nếu có)
6. cargo deny check
7. cargo audit
8. cargo doc --no-deps (warnings denied)
9. upload test artifacts/log
```

### 12.2. Nightly

- Benchmark Criterion (search/render/hash).
- OCR quality suite (nếu Tesseract có sẵn).
- Search relevance suite.
- Migration matrix.
- Backup/restore large.
- UI smoke.
- `cargo llvm-cov` báo cáo.

### 12.3. Release pipeline

- Build release (`lto=thin`, `codegen-units=1`, `strip` hợp lý).
- Ký số executable/installer.
- Tạo installer per-user.
- Chạy E2E trên VM Windows sạch (không có Rust/Tesseract).
- Kiểm tra WebView2/PDFium/Tesseract.
- Tạo SBOM/checksum.
- Ghi release notes + migration notes.

### 12.4. Quy tắc CI

- Không skip test đỏ; nếu flaky, đánh dấu và sửa trong 1 tuần.
- Cache không che giấu lỗi build sạch; định kỳ chạy clean build.
- Artifact lưu 30 ngày; release artifact lâu hơn.
- Không upload dữ liệu người dùng/fixture nhạy cảm.

---

## 13. COVERAGE VÀ CHẤT LƯỢNG

- Không đặt mục tiêu coverage toàn repo thay cho chất lượng test.
- Mục tiêu:
  - `lr-domain`: ≥ 85% line.
  - `lr-application`: ≥ 75%.
  - Adapter quan trọng (store, search, pdf parser, ocr parser): ≥ 60% + integration.
  - UI: smoke + view model test, không ép coverage.
- Review test: có assertion thật, không chỉ “chạy không panic”.
- Mutation testing (tùy chọn) cho domain.

---

## 14. DEFECT SEVERITY

| Mức | Định nghĩa | Ví dụ | Xử lý |
|---|---|---|---|
| S1 — Critical | Mất dữ liệu, hỏng file gốc, lộ secret | Ghi đè PDF gốc | Chặn release, hotfix |
| S2 — High | Không dùng được chức năng chính, crash thường xuyên | Không mở được PDF | Chặn release |
| S3 — Medium | Sai kết quả, workaround tồn tại | Search thiếu dấu sai | Sửa trước release hoặc ghi known issue |
| S4 — Low | UI nhỏ, typo, hiệu năng nhẹ | Lệch spacing | Có thể lùi |

---

## 15. RELEASE GATE

### 15.1. Alpha

- [ ] Tất cả test unit/integration pass trên Windows.
- [ ] 12 tiêu chí MVP trong PRD pass.
- [ ] Không còn S1/S2.
- [ ] Backup/restore + migration test pass.
- [ ] Search/OCR benchmark có số liệu.
- [ ] Tài liệu build/run đầy đủ.
- [ ] Không telemetry/network mặc định.

### 15.2. Beta

- [ ] Alpha gate + AI/RAG test (fake provider + 1 provider thật).
- [ ] UI E2E chính pass.
- [ ] Export Excel/Word/BibTeX pass.
- [ ] Accessibility checklist pass.
- [ ] Crash recovery test pass.
- [ ] Ít nhất 5 người dùng ngoài nhóm thử trên dữ liệu thật.

### 15.3. 1.0

- [ ] Beta gate + không còn S1/S2/S3 nghiêm trọng.
- [ ] Installer ký số, cài trên máy sạch.
- [ ] Migration từ Beta → 1.0 pass.
- [ ] Tài liệu người dùng, API, plugin đầy đủ.
- [ ] Security review + dependency audit sạch.
- [ ] SBOM/checksum công bố.

---

## 16. CHECKLIST TEST CHO TÍNH NĂNG MỚI

1. Có yêu cầu/ID tương ứng.
2. Có unit test cho logic.
3. Có integration test cho adapter/DB.
4. Có test lỗi/edge case (file lỗi, quyền, dung lượng, Unicode).
5. Có test cancel/retry nếu là job.
6. Có test migration nếu đổi schema.
7. Có test bảo mật nếu chạm input/network/secret.
8. Có benchmark nếu chạm đường nóng.
9. Có cập nhật tài liệu/known issue.
10. Có bằng chứng chạy trên Windows.

---

## 17. TÀI LIỆU LIÊN QUAN

- [`PRODUCT_REQUIREMENTS.md`](./PRODUCT_REQUIREMENTS.md) §8
- [`ARCHITECTURE.md`](./ARCHITECTURE.md) §20
- [`CODING_GUIDELINES.md`](./CODING_GUIDELINES.md) §11
- [`ROADMAP.md`](./ROADMAP.md)
- [`SECURITY.md`](./SECURITY.md)
