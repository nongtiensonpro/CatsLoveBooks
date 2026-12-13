# ADR-0006 — MODULAR MONOLITH + JOB QUEUE TRONG SQLITE

- **Trạng thái:** Accepted
- **Ngày:** 2026-12-13
- **Liên quan:** `ARCHITECTURE.md` §3–8, `MODULES.md` M11, `DATA_MODEL.md` §4.11

## Bối cảnh

LibraRust là ứng dụng desktop chạy trên một máy. Có nhiều tác vụ dài: import hàng loạt, hash file lớn, render PDF, OCR, index, backup. Cần:

- Kiến trúc dễ hiểu cho đội nhỏ.
- Tách biệt domain khỏi hạ tầng để test được.
- Tác vụ nền sống sót qua crash/restart.
- Không cần vận hành server, message broker hay database phụ.
- Có đường nâng cấp lên multi-user/server mode sau này mà không viết lại.

Các lựa chọn kiến trúc:

- Microservice + message broker.
- Modular monolith, job queue trong bộ nhớ.
- Modular monolith, job queue lưu trong SQLite.
- Actor model (Actix) toàn bộ ứng dụng.
- Event sourcing.

## Quyết định

1. Dùng **modular monolith** với **hexagonal ports/adapters**:
   - `lr-domain` — không I/O, không async runtime.
   - `lr-application` — use case + port trait.
   - Adapter crate — SQLite, Tantivy, PDFium, Tesseract, HTTP, Wasmtime.
   - `apps/*` — composition root.
2. Job queue **bền vững trong SQLite** (`processing_jobs`), không chỉ trong RAM.
3. Worker claim job bằng **lease** (`lease_owner`, `lease_until`), có retry/backoff, cancel cooperative.
4. Chạy nhiều worker theo loại tác vụ nhưng **một writer SQLite** và **một Tantivy writer**.
5. UI giao tiếp với application layer qua channel/command, không gọi adapter trực tiếp.

## Hệ quả

### Tích cực

- Không cần broker/server; job sống qua restart.
- Transaction nghiệp vụ + enqueue job có thể nằm cùng transaction.
- Dễ debug: một process, một DB, log tập trung.
- Domain/application test được bằng fake port.
- Ranh giới module rõ, có thể tách service sau nếu thật cần.
- Ít vận hành: người dùng chỉ cần chạy app.

### Tiêu cực / rủi ro

- SQLite chỉ một writer; job queue và nghiệp vụ tranh chấp ghi.
- Lease/claim cần cẩn thận để tránh chạy trùng job.
- Không có broker sẵn: phải tự làm supervisor, backoff, dead-letter, recovery.
- Một process chết kéo theo mọi thứ (PDFium crash có thể hạ app nếu không cô lập).
- Khó scale ngang; phù hợp desktop, không phù hợp cluster.

### Trung tính

- Job handler phải idempotent hoặc kiểm tra trạng thái trước khi ghi.
- Cần job retention/cleanup để bảng không phình.

## Các lựa chọn thay thế

| Lựa chọn | Ưu | Nhược | Kết luận |
|---|---|---|---|
| Microservice + broker | Scale, cô lập | Vận hành nặng, không hợp desktop | Không chọn |
| Queue trong RAM | Đơn giản, nhanh | Mất job khi crash | Không chọn |
| Actor model toàn bộ | Cô lập state | Khó test, khó lần theo luồng | Không chọn |
| Event sourcing | Audit tự nhiên | Phức tạp cho CRUD thường | Không chọn cho MVP |
| Sidecar process cho toàn bộ core | Cô lập crash | IPC, đóng gói, debug phức tạp | Cân nhắc nếu PDFium crash |

## Quy tắc kèm theo

- Enqueue job trong cùng transaction với thay đổi nghiệp vụ khi có thể.
- Worker không gọi UI; phát event qua channel.
- Priority: `0` interactive, `100` mặc định, `200+` background.
- Giới hạn concurrency theo loại job; OCR 1–2 process, PDF 1–2 thread.
- Startup: job `running` quá lease → `interrupted` → `queued` nếu còn attempts.
- Job lỗi permanent không retry; lỗi tạm thời backoff lũy thừa.

## Điều kiện xem xét lại

- Job queue gây nghẽn ghi DB có đo lường (claim > 50 ms thường xuyên).
- Cần nhiều máy cùng xử lý một thư viện.
- PDFium/Tesseract crash thường xuyên đến mức cần sidecar riêng cho core.
- Multi-user mode (Phase 8) cần hàng đợi chia sẻ qua mạng.

## Tham khảo

- `ARCHITECTURE.md` §8
- `DATA_MODEL.md` §4.11
- https://sqlite.org/lang_returning.html
- https://sqlite.org/wal.html
