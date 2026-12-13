# ARCHITECTURE DECISION RECORDS (ADR)

**Cập nhật:** 2026-12-13

Thư mục này lưu các quyết định kiến trúc quan trọng của LibraRust. Mỗi ADR ghi lại **bối cảnh**, **quyết định**, **hệ quả** và **các lựa chọn thay thế** để các phiên làm việc sau không làm mất định hướng.

---

## 1. DANH SÁCH ADR

| ADR | Tiêu đề | Trạng thái | Ngày |
|---|---|---|---|
| [ADR-0001](./ADR-0001-dioxus-desktop.md) | Dioxus Desktop cho UI Windows | Accepted | 2026-12-13 |
| [ADR-0002](./ADR-0002-sqlite-sqlx.md) | SQLite + SQLx làm database chính | Accepted | 2026-12-13 |
| [ADR-0003](./ADR-0003-tantivy-vietnamese-search.md) | Tantivy + hai analyzer tiếng Việt | Accepted | 2026-12-13 |
| [ADR-0004](./ADR-0004-pdfium.md) | PDFium qua pdfium-render | Accepted | 2026-12-13 |
| [ADR-0005](./ADR-0005-apache-2-community.md) | Apache-2.0 + Community Edition | Accepted | 2026-12-13 |
| [ADR-0006](./ADR-0006-modular-monolith-jobs.md) | Modular monolith + job queue trong SQLite | Accepted | 2026-12-13 |
| [ADR-0007](./ADR-0007-ai-byok-rag.md) | AI BYOK + RAG + sqlite-vec tùy chọn | Accepted | 2026-12-13 |
| [ADR-0008](./ADR-0008-tesseract-sidecar.md) | Tesseract 5 sidecar cho OCR | Proposed | 2026-12-13 |
| [ADR-0009](./ADR-0009-uuidv7-content-addressed-storage.md) | UUIDv7 + content-addressed blob storage | Accepted | 2026-12-13 |
| [ADR-0010](./ADR-0010-wasm-plugins.md) | Plugin WASM qua Wasmtime | Proposed | 2026-12-13 |

---

## 2. KHI NÀO TẠO ADR

Tạo ADR mới khi quyết định:

- Thay đổi kiến trúc, ranh giới module, mô hình dữ liệu.
- Chọn/thay thế công nghệ quan trọng (UI, DB, search, PDF, OCR, AI, plugin).
- Thay đổi cách lưu trữ, migration, backup, bảo mật.
- Thay đổi phạm vi sản phẩm hoặc mô hình phân phối.
- Có nhiều lựa chọn hợp lý và cần ghi lại lý do.

Không cần ADR cho thay đổi nhỏ, bug fix, refactor nội bộ không đổi hành vi.

---

## 3. QUY ƯỚC

- Mỗi ADR có số 4 chữ số, không tái sử dụng.
- Trạng thái: `Proposed`, `Accepted`, `Rejected`, `Superseded`, `Deprecated`.
- ADR đã `Accepted` không sửa nội dung quyết định; nếu đổi, tạo ADR mới và đánh dấu ADR cũ `Superseded`.
- Liên kết ADR từ tài liệu liên quan.
- Ngôn ngữ: tiếng Việt, thuật ngữ kỹ thuật giữ tiếng Anh khi cần.

---

## 4. MẪU ADR

```markdown
# ADR-NNNN — Tiêu đề

- **Trạng thái:** Proposed | Accepted | Rejected | Superseded
- **Ngày:** YYYY-MM-DD
- **Người đề xuất:** ...
- **Liên quan:** ...

## Bối cảnh
...

## Quyết định
...

## Hệ quả
### Tích cực
- ...
### Tiêu cực / rủi ro
- ...
### Trung tính
- ...

## Các lựa chọn thay thế
| Lựa chọn | Ưu | Nhược | Kết luận |
|---|---|---|---|

## Điều kiện xem xét lại
...

## Tham khảo
...
```
