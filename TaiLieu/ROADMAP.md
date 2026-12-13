# ROADMAP — LIBRARUST

**Phiên bản:** 0.1  
**Trạng thái:** Draft — Phase 0  
**Cập nhật:** 2026-12-13  
**Tài liệu liên quan:** [`PRODUCT_REQUIREMENTS.md`](./PRODUCT_REQUIREMENTS.md), [`ARCHITECTURE.md`](./ARCHITECTURE.md), [`TEST_PLAN.md`](./TEST_PLAN.md), [`YTuongChung.txt`](./YTuongChung.txt)

---

## 0. CÁCH ĐỌC LỘ TRÌNH

- Lộ trình chia theo **Phase**, mỗi phase có mục tiêu, công việc, sản phẩm bàn giao và tiêu chí thoát.
- Thời lượng là **ước tính định hướng** cho 1 lập trình viên toàn thời gian + AI hỗ trợ, không phải cam kết hợp đồng.
- Ưu tiên **dọc**: mỗi phase tạo ra luồng sử dụng được, không chỉ hoàn thành từng tầng kỹ thuật.
- Không bắt đầu phase sau khi tiêu chí thoát phase trước chưa đạt, trừ khi có quyết định bằng văn bản.
- Các mốc cộng đồng tham chiếu `YTuongChung.txt`; mọi tính năng vẫn miễn phí, không có bản trả phí.

### Nguyên tắc điều chỉnh

1. Cắt scope trước khi cắt chất lượng.
2. Không bỏ qua bất biến dữ liệu để kịp tiến độ.
3. Mọi thay đổi lớn về scope/kiến trúc phải có ADR.
4. Nếu một phase kéo dài quá 30% ước tính, review lại scope và rủi ro.
5. Không công bố ngày phát hành cố định trước khi phase tương ứng hoàn thành.

---

## 1. TỔNG QUAN

```text
Phase 0  Product Foundation        [2–4 tuần]
Phase 1  Desktop Foundation        [3–4 tuần]
Phase 2  Core Library              [5–6 tuần]
Phase 3  PDF Management            [6–8 tuần]
Phase 4  Search Engine             [4–6 tuần]
Phase 5  OCR & QC                  [6–8 tuần]
──────────────────────────────────────────────
ALPHA: cuối Phase 5 (mục tiêu tháng 6)
──────────────────────────────────────────────
Phase 6  Advanced Library & Data   [5–7 tuần]
Phase 7  AI Knowledge System       [8–10 tuần]
──────────────────────────────────────────────
BETA / 1.0: cuối Phase 7 (mục tiêu tháng 12)
──────────────────────────────────────────────
Phase 8  Ecosystem & Scale         [liên tục, năm 2]
```

Thời lượng không cộng tuyến vì có thể làm song song một phần (ví dụ: export và QC UI), nhưng nhân lực nhỏ nên mặc định tuần tự.

---

## 2. PHASE 0 — PRODUCT FOUNDATION

**Thời lượng:** 2–4 tuần  
**Mục tiêu:** Chốt thiết kế, giảm rủi ro kỹ thuật trước khi viết nhiều code.

### Công việc

- Hoàn thiện bộ tài liệu Phase 0:
  - PRD, Architecture, Data Model, Modules, UI/UX, Coding Guidelines, Test Plan, Roadmap.
  - AGENTS.md, CONTRIBUTING, SECURITY, Glossary, References.
- Viết ADR cho các quyết định lớn.
- Spike kỹ thuật:
  - S1: Dioxus Desktop + custom asset protocol cho ảnh PDF runtime.
  - S2: đóng gói PDFium DLL trên máy Windows sạch.
  - S3: Tantivy + hai analyzer tiếng Việt, test `đ`.
  - S4: Tesseract 5 + tessdata vie, đo CER trên 30–50 trang.
  - S5: SQLite 1M page_text/job queue/WAL.
  - S6: Dioxus grid/table 10k item + keyboard.
- Chuẩn bị fixture PDF/OCR/search có license.
- Thiết lập repo, CI Windows, template issue/PR.
- Chốt phạm vi MVP và tiêu chí Alpha.

### Sản phẩm bàn giao

- Bộ tài liệu Phase 0 được review.
- Báo cáo spike + quyết định go/no-go.
- Repo skeleton build được.
- CI chạy fmt/clippy/test trên Windows.
- Fixture ban đầu.

### Tiêu chí thoát

- [ ] PRD và Architecture không còn mâu thuẫn lớn.
- [ ] Mỗi quyết định công nghệ chính có ADR.
- [ ] Spike S1/S2/S3/S4 có kết quả và tiêu chí đạt/không đạt rõ.
- [ ] Ước tính Phase 1–3 được cập nhật theo kết quả spike.
- [ ] Có thể build app "hello world" Dioxus trên Windows sạch.
- [ ] Fixture và benchmark harness chạy được.

### Rủi ro cần đóng

- Dioxus có đáp ứng PDF viewer/ảnh runtime không.
- PDFium đóng gói có ổn không.
- Search tiếng Việt có đạt chất lượng tối thiểu không.
- OCR tiếng Việt có đủ tốt để tiếp tục không.

---

## 3. PHASE 1 — DESKTOP FOUNDATION

**Thời lượng:** 3–4 tuần  
**Mục tiêu:** Ứng dụng Windows có khung UI, database, config, logging, job queue.

### Công việc

- Khởi tạo workspace crate theo `ARCHITECTURE.md`.
- Dioxus Desktop app, navigation, design system cơ bản.
- Config/paths/single-instance/logging.
- SQLite + SQLx + migration 0001.
- BlobStore skeleton.
- Job queue + worker supervisor + progress.
- Settings cơ bản.
- Doctor cơ bản (WebView2/PDFium/Tesseract).
- Tạo/chọn library; màn hình Dashboard trống.
- CI build release; đóng gói thử.

### Sản phẩm bàn giao

- App chạy, tạo library, mở lại library.
- DB và migration hoạt động.
- Job queue chạy job giả; progress hiển thị.
- Log file, config, doctor.
- Design system: button/input/table/modal/toast/empty/error.

### Tiêu chí thoát

- [ ] Tạo library mới trên máy sạch, không cần admin.
- [ ] Mở app lần hai không tạo instance mới.
- [ ] Kill app giữa job giả → restart phục hồi.
- [ ] Không có network call/telemetry khi khởi động.
- [ ] CI Windows pass; installer thử nghiệm chạy được.
- [ ] UI keyboard cơ bản; light/dark.

---

## 4. PHASE 2 — CORE LIBRARY MANAGEMENT

**Thời lượng:** 5–6 tuần  
**Mục tiêu:** Quản lý thư viện thực tế: Work/Edition/Asset, import, metadata.

### Công việc

- Work/Edition/Agent CRUD.
- Collection/Tag/Subject.
- Import một/nhiều file; hash; duplicate detection.
- BlobStore hoàn chỉnh: verify, trash, GC.
- Metadata từ PDF; cover thumbnail.
- Library browser grid/table, filter/sort.
- Document detail.
- Inline edit metadata; bulk edit cơ bản.
- Audit event import/update/delete.
- Dashboard số liệu cơ bản.

### Sản phẩm bàn giao

- Người dùng import 100+ PDF, tổ chức collection/tag, sửa metadata.
- Phát hiện trùng, xem báo cáo import.
- Dashboard có số liệu thật.
- CLI `init`/`import` cơ bản.

### Tiêu chí thoát

- [ ] Import 100 PDF không mất file; hash khớp.
- [ ] Duplicate trả đúng, không tạo blob mới.
- [ ] Xóa mềm/restore/trash hoạt động.
- [ ] Tìm/lọc metadata < 100 ms với 10k work.
- [ ] Audit event đầy đủ cho import/update/delete.
- [ ] UI grid 10k item ảo hóa.
- [ ] Integration test BlobStore/import pass.

---

## 5. PHASE 3 — PDF MANAGEMENT

**Thời lượng:** 6–8 tuần  
**Mục tiêu:** Đọc PDF hoàn chỉnh ở mức cơ bản, ổn định và nhanh.

### Công việc

- Tích hợp PDFium, load DLL, error handling.
- Render trang, zoom, fit, rotate, thumbnail.
- Page label/printed page mapping.
- Text extraction; đánh dấu scan.
- Render cache, prefetch, memory management.
- Custom asset protocol cho ảnh runtime (từ spike S1).
- PDF reader UI: sidebar, toolbar, page navigation.
- Reading progress, bookmark.
- Mở từ Library/document detail.
- Kiểm tra PDF lỗi/mật khẩu/khổ lớn.

### Sản phẩm bàn giao

- PDF reader dùng được hàng ngày.
- Mở đúng trang, lưu tiến độ, bookmark.
- Text layer được trích xuất và lưu.
- Ảnh render không base64; cache hoạt động.

### Tiêu chí thoát

- [ ] Mở PDF 500 trang < 2 s tới trang đầu.
- [ ] Render trang < 150 ms P95.
- [ ] Không rò rỉ bộ nhớ qua 20 lần mở/đóng.
- [ ] PDF lỗi/mật khẩu không crash.
- [ ] Page label hiển thị đúng.
- [ ] File gốc không thay đổi (test hash).
- [ ] UI scroll/zoom mượt trên Windows 10 8 GB RAM.

---

## 6. PHASE 4 — SEARCH ENGINE

**Thời lượng:** 4–6 tuần  
**Mục tiêu:** Tìm kiếm toàn văn tiếng Việt, mở đúng trang.

### Công việc

- Tantivy schema, analyzer preserve/fold, `đ` filter.
- Index work/page docs; incremental update.
- Query parser lenient; phrase/fuzzy.
- RRF merge; filter; ranking.
- Snippet + highlight.
- Search UI: command palette, result groups, filters.
- Search within document/collection.
- Index status, rebuild, atomic swap.
- Benchmark search trên 100k/1M page.
- Search relevance fixture.

### Sản phẩm bàn giao

- Search box hoạt động; kết quả nhóm theo Work.
- Click kết quả mở đúng trang.
- Rebuild index từ DB.
- Báo cáo benchmark.

### Tiêu chí thoát

- [ ] “dat ve xem phim” tìm được “Đặt vé xem phim”.
- [ ] Query có dấu/không dấu nhất quán.
- [ ] 100k page < 150 ms P95.
- [ ] Recall@10 > 0,80 trên fixture.
- [ ] Rebuild cho kết quả tương đương; crash giữa rebuild không mất index cũ.
- [ ] Query ký tự đặc biệt không lỗi.
- [ ] Index schema mismatch được xử lý.

---

## 7. PHASE 5 — OCR & QUALITY CONTROL

**Thời lượng:** 6–8 tuần  
**Mục tiêu:** Số hóa PDF scan, kiểm soát chất lượng, đưa vào search.

### Công việc

- Tesseract sidecar, detect/install path, tessdata.
- Render 300 DPI, tiền xử lý ảnh.
- OCR theo trang/batch; progress/cancel/retry.
- Parse TSV/hOCR; lưu text/block/bbox/confidence.
- QC flags; dashboard; xem overlay.
- Batch OCR queue, giới hạn tài nguyên.
- Cập nhật search index sau OCR.
- Bộ đánh giá CER/WER; chọn tessdata/DPI mặc định.
- Cải thiện UI import scan.

### Sản phẩm bàn giao

- OCR được PDF scan tiếng Việt; QC dashboard.
- Tìm kiếm nội dung OCR.
- Báo cáo chất lượng trên fixture.

### Tiêu chí thoát

- [ ] OCR 100 trang không crash; hủy < 2 s.
- [ ] CER sạch < 8%, trung bình < 12% (mục tiêu).
- [ ] Trang trắng/mờ/trùng được gắn cờ, không tự xóa.
- [ ] Bbox/confidence hiển thị đúng.
- [ ] Search index cập nhật sau OCR.
- [ ] Tesseract thiếu → doctor báo rõ.
- [ ] Benchmark OCR/RAM có số liệu.

### Mốc Alpha

- Tất cả tiêu chí MVP trong PRD §8.
- Phát hành Alpha trên GitHub (portable + installer thử nghiệm).
- Tài liệu build/run/known issues.

---

## 8. PHASE 6 — ADVANCED LIBRARY & DATA

**Thời lượng:** 5–7 tuần  
**Mục tiêu:** Hoàn thiện trải nghiệm thư viện, dữ liệu và xuất báo cáo.

### Công việc

- Highlight/note/annotation đầy đủ; bookmark nâng cao.
- Note markdown + liên kết hai chiều.
- Export Excel/Word/BibTeX/CSV/Markdown.
- Backup/restore full/metadata-only.
- Integrity check; storage report; GC/trash UI.
- Audit log UI + export.
- Migration tooling/snapshot.
- Local REST API + token.
- CLI mở rộng.
- Import CSV/Excel metadata.
- Searchable PDF (tùy chọn).
- Vault (nếu đủ thời gian; nếu không, Phase 7).

### Sản phẩm bàn giao

- Thư viện dùng cho công việc thực tế.
- Backup/restore được kiểm thử.
- Export báo cáo.
- API/CLI cho tích hợp.

### Tiêu chí thoát

- [ ] Backup full → restore → search rebuild pass.
- [ ] Integrity phát hiện file thiếu/hỏng.
- [ ] Export Excel/Word mở được, tiếng Việt đúng.
- [ ] Annotation không sửa PDF gốc.
- [ ] API auth/loopback pass.
- [ ] Migration snapshot/restore pass.
- [ ] Không còn S1/S2.

---

## 9. PHASE 7 — AI KNOWLEDGE SYSTEM

**Thời lượng:** 8–10 tuần  
**Mục tiêu:** Hỏi đáp/tóm tắt/so sánh tài liệu có citation, chi phí kiểm soát.

### Công việc

- Provider adapter: OpenAI-compatible, Anthropic, Gemini, Ollama, llama.cpp.
- Key trong Credential Manager; test provider.
- Chunking + embedding (tùy chọn) + `sqlite-vec` DB riêng.
- Hybrid retrieval + RRF; context budget.
- RAG chat streaming; citation UI.
- Summary, compare, cross-document report.
- Budget/usage UI; privacy confirmation.
- Prompt injection defense; citation validation.
- Conversation history/export.
- Cache (tùy chọn).
- Local AI với Ollama.

### Sản phẩm bàn giao

- AI Assistant dùng được với ít nhất 2 provider + Ollama.
- Citation mở đúng trang.
- Budget chặn đúng.
- Không key → app vẫn hoạt động.

### Tiêu chí thoát

- [ ] Key không lộ trong log/DB/backup/export.
- [ ] Mọi câu trả lời tài liệu có citation hoặc nói không đủ bằng chứng.
- [ ] Prompt injection test pass ở mức logic/guard.
- [ ] Vượt budget bị chặn trước khi gọi.
- [ ] Hủy stream không treo.
- [ ] Ollama local hoạt động offline.
- [ ] Chi phí hiển thị khớp usage provider (sai số chấp nhận).

### Mốc Beta / 1.0

- Beta công khai; phản hồi cộng đồng.
- 1.0 khi release gate trong `TEST_PLAN.md` đạt.
- Installer ký số; tài liệu người dùng/API/plugin.

---

## 10. PHASE 8 — ECOSYSTEM & SCALE

**Thời lượng:** Liên tục, năm 2  
**Mục tiêu:** Mở rộng hệ sinh thái, quy mô tổ chức, nền tảng khác.

### Công việc

- Plugin WASM + WIT + capability; plugin settings/UI.
- Plugin marketplace (tùy chọn).
- Multi-user/local server mode; phân quyền cơ bản.
- Audit nâng cao; chính sách retention.
- IIIF, image pyramid, bản đồ khổ lớn, OpenSeadragon.
- macOS/Linux (đánh giá Dioxus/Slint, PDFium/Tesseract).
- Đồng bộ qua Syncthing/Nextcloud (không server riêng).
- Tích hợp Zotero/Obsidian qua API.
- Tối ưu 1M+ trang; partition/archive.
- Accessibility nâng cao; i18n tiếng Anh.

### Tiêu chí thoát

- Plugin chạy sandbox, không quyền không truy cập tài nguyên.
- Ít nhất 3 plugin mẫu.
- Multi-user không phá mô hình local-first.
- Tài liệu plugin/API công khai.
- Benchmark 1M trang có số liệu.

---

## 11. MỐC CỘNG ĐỒNG

| Mốc | Thời điểm | Mục tiêu |
|---|---|---|
| Repo công khai | Cuối Phase 0 | Tài liệu + skeleton |
| Alpha | Cuối Phase 5 | 10–50 early adopters |
| Beta | Cuối Phase 7 | 100+ người dùng, 10+ contributor |
| 1.0 | Sau Beta hardening | 1.000+ stars, tài liệu đầy đủ |
| Ecosystem | Năm 2 | 5.000+ stars, 20+ plugin |

Các con số là mục tiêu định hướng, không phải cam kết.

---

## 12. BACKLOG ƯU TIÊN SAU 1.0

- OCR chữ viết tay / bảng biểu nâng cao.
- Sync đa máy có conflict resolution.
- Mobile viewer.
- Hosted/self-hosted server cho nhóm.
- Tìm kiếm ngữ nghĩa đa ngôn ngữ.
- Tự động trích xuất metadata từ web/DOI.
- So sánh phiên bản tài liệu (diff).
- Chữ ký số/DRM (cân nhắc pháp lý).
- Marketplace plugin có review.
- Themes/plugin UI.

---

## 13. QUẢN LÝ RỦI RO LỘ TRÌNH

| Rủi ro | Dấu hiệu | Hành động |
|---|---|---|
| Dioxus không đáp ứng | UI chậm, ảnh runtime lỗi | Spike S1; fallback Slint/Dioxus Native |
| PDFium đóng gói khó | Máy sạch thiếu DLL | Bundle + doctor + CI VM |
| OCR kém | CER vượt ngưỡng | Đổi tessdata/DPI, tiền xử lý, cho phép sửa |
| Search sai | Recall thấp | Điều chỉnh analyzer/boost/RRF |
| Scope creep | Phase kéo dài | Cắt scope, ghi ADR, không thêm feature giữa phase |
| Migration hỏng | Test fail | Snapshot, forward-only, restore |
| AI chi phí/bịa | Budget vượt, citation sai | Chặn budget, citation bắt buộc, test guard |
| Burnout/nhân sự | Tiến độ chậm | Chia task nhỏ, tài liệu hóa, tuyển contributor |

---

## 14. QUY TRÌNH CHUYỂN PHASE

1. Review tiêu chí thoát phase.
2. Chạy release gate tương ứng.
3. Cập nhật tài liệu/ADR nếu có thay đổi.
4. Ghi retrospective ngắn: điều gì tốt, điều gì chậm, điều gì cắt.
5. Cập nhật roadmap và ước tính phase tiếp theo.
6. Chỉ bắt đầu phase mới khi maintainer xác nhận.

---

## 15. TÀI LIỆU LIÊN QUAN

- [`YTuongChung.txt`](./YTuongChung.txt) — roadmap cộng đồng cấp cao
- [`PRODUCT_REQUIREMENTS.md`](./PRODUCT_REQUIREMENTS.md)
- [`TEST_PLAN.md`](./TEST_PLAN.md)
- [`ARCHITECTURE.md`](./ARCHITECTURE.md)
- [`DECISIONS/`](./DECISIONS/)
