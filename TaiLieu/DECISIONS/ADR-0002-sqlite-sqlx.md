# ADR-0002 — SQLITE + SQLX LÀM DATABASE CHÍNH

- **Trạng thái:** Accepted
- **Ngày:** 2026-12-13
- **Liên quan:** `DATA_MODEL.md`, `ARCHITECTURE.md` §7, `MODULES.md` M1/M2/M11

## Bối cảnh

Ứng dụng desktop local-first cần database nhúng, không server, giao dịch ACID, hỗ trợ hàng trăm nghìn tài liệu/triệu trang, chạy tốt trên Windows, dễ backup và di chuyển theo thư viện.

Các lựa chọn:

- SQLite + SQLx.
- SQLite + rusqlite.
- PostgreSQL nhúng/container.
- DuckDB.
- Redb/sled (KV).
- File JSON/JSONL.

## Quyết định

Dùng **SQLite** (bundled) làm database chính, truy cập qua **SQLx 0.9** với async runtime Tokio.

- `journal_mode=WAL`, `synchronous=NORMAL`, `foreign_keys=ON`, `busy_timeout=5000`.
- Một writer connection có kiểm soát; read pool nhỏ (2–4).
- Migration forward-only bằng SQLx, snapshot trước migration.
- Metadata, job queue, audit, AI usage, import batch đều trong SQLite.
- Search full-text **không** dùng SQLite FTS5; dùng Tantivy (ADR-0003).
- Vector search tùy chọn ở DB riêng (ADR-0007).

## Hệ quả

### Tích cực

- Không cần server; database là một file trong library, dễ backup/di chuyển.
- ACID, transaction, foreign key, index đủ cho mô hình quan hệ.
- SQLx compile-time checked query, migration, pool.
- Cộng đồng lớn, tài liệu nhiều, Windows ổn định.
- WAL cho phép đọc trong khi ghi; phù hợp desktop.
- Dễ kiểm thử với temp file/in-memory.

### Tiêu cực / rủi ro

- Một writer; cần quản lý contention và `SQLITE_BUSY`.
- Không phù hợp multi-user/server quy mô lớn.
- `page_text`/`page_blocks` có thể làm DB lớn; cần chiến lược nén/archive.
- SQLite không có kiểu ngày/boolean/enum chuẩn; phải quy ước.
- Migration phức tạp (rebuild bảng) cần cẩn thận.
- SQLx 0.9 yêu cầu MSRV cao (1.94+), workspace có thể cao hơn do Wasmtime.

### Trung tính

- Phải bật foreign_keys trên từng connection.
- Cần `VACUUM`/`ANALYZE` định kỳ sau thao tác lớn.

## Các lựa chọn thay thế

| Lựa chọn | Ưu | Nhược | Kết luận |
|---|---|---|---|
| rusqlite | Nhẹ, đồng bộ, ổn định | Không async; tự viết query layer | Không chọn vì SQLx tiện hơn |
| PostgreSQL | Mạnh, multi-user | Cần server, cài đặt, backup phức tạp | Ngoài phạm vi local-first |
| DuckDB | Phân tích cột tốt | Kém phù hợp OLTP/metadata, ít kinh nghiệm desktop | Không chọn |
| Redb/sled | Nhúng, nhanh | Không có SQL/query quan hệ, tự xây index | Không chọn |
| JSON file | Đơn giản | Không transaction, khó scale | Không chọn |

## Điều kiện xem xét lại

- Multi-user/server mode cần đồng thời ghi nhiều nơi (Phase 8).
- DB > 50 GB hoặc query metadata thường xuyên > 1 s.
- SQLite không đáp ứng đồng thời đọc/ghi khi import/OCR lớn.
- Cần full-text search hợp nhất trong SQL (khi đó cân nhắc FTS5 hoặc server search).

## Tham khảo

- https://sqlite.org/wal.html
- https://crates.io/crates/sqlx
- https://docs.rs/sqlx/latest/sqlx/
- https://sqlite.org/lang_vacuum.html
