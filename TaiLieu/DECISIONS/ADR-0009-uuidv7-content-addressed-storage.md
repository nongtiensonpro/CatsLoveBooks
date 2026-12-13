# ADR-0009 — UUIDv7 + CONTENT-ADDRESSED BLOB STORAGE

- **Trạng thái:** Accepted
- **Ngày:** 2026-12-13
- **Liên quan:** `DATA_MODEL.md` §2, §4.5, §6, `ARCHITECTURE.md` §7

## Bối cảnh

Cần định danh bản ghi và lưu file gốc an toàn, chống trùng, dễ backup, không phụ thuộc tên file người dùng.

Các lựa chọn ID:

- Auto-increment integer.
- UUIDv4 ngẫu nhiên.
- UUIDv7 (time-ordered).
- ULID.
- Hash nội dung làm ID.

Các lựa chọn lưu file:

- Lưu BLOB trong SQLite.
- Lưu theo tên gốc trong thư mục.
- Content-addressed theo SHA-256.
- Object store (S3/MinIO) — không hợp desktop.

## Quyết định

1. **ID bản ghi:** UUIDv7 dạng TEXT 36 ký tự, sinh ở application layer.
   - Sắp xếp theo thời gian, index B-tree thân thiện.
   - Không lộ số lượng bản ghi như auto-increment.
   - Không phụ thuộc SQLite extension.
2. **Blob gốc:** content-addressed theo **SHA-256**:
   - Đường dẫn: `originals/<aa>/<bb>/<sha256>.<ext>`.
   - `blobs.sha256` là khóa chính; `blobs.rel_path` tương đối từ library root.
   - Ghi qua temp file → fsync → rename; verify hash trước khi ghi DB.
3. **Không lưu PDF trong SQLite.** DB chỉ lưu metadata và tham chiếu.
4. File gốc **read-only** sau khi ghi; không sửa/ghi đè.
5. **Dedupe:** cùng SHA-256 → không tạo blob mới; tạo Digital Asset mới chỉ khi người dùng xác nhận.
6. **Xóa mềm trước:** chuyển `trash/`, đánh dấu; purge sau grace period; GC blob khi không còn tham chiếu.
7. Derived asset và index **không** content-addressed bắt buộc; có thể rebuild.

## Hệ quả

### Tích cực

- Chống trùng file tự nhiên; tiết kiệm dung lượng.
- Tên file gốc không ảnh hưởng đường dẫn; an toàn Unicode/độ dài.
- Verify toàn vẹn dễ: hash lại file.
- Backup/manifest dựa trên hash rõ ràng.
- UUIDv7 giảm phân mảnh index so với UUIDv4.
- Không phụ thuộc tên thư mục người dùng.

### Tiêu cực / rủi ro

- Hash file lớn tốn thời gian lần đầu (streaming, chấp nhận được).
- Cùng nội dung nhưng khác định dạng/metadata → hash khác, không dedupe.
- Nếu hash trùng nhưng nội dung khác → sự cố nghiêm trọng; cần quarantine.
- UUIDv7 lộ thời gian tạo (chấp nhận được cho thư viện cá nhân).
- Content-addressed khó đọc bằng mắt; cần công cụ/DB để map.
- Di chuyển file thủ công trong `originals/` phá vỡ tham chiếu.

### Trung tính

- Cần GC định kỳ cho blob mồ côi.
- Cần integrity job kiểm tra hash định kỳ/tùy chọn.
- Extension lấy từ MIME/lần import đầu, không từ tên gốc.

## Các lựa chọn thay thế

| Lựa chọn | Ưu | Nhược | Kết luận |
|---|---|---|---|
| Auto-increment | Đơn giản, nhỏ | Lộ số lượng, khó merge/import | Không chọn |
| UUIDv4 | Phổ biến, ngẫu nhiên | Phân mảnh index, không sort theo thời gian | Không chọn |
| ULID | Sortable, ngắn hơn | Ít chuẩn/hệ sinh thái hơn UUID | Không chọn |
| Hash làm ID bản ghi | Dedupe | Đổi metadata phải đổi ID; xung đột khái niệm | Không chọn |
| BLOB trong SQLite | Một file | DB phình, backup chậm, khó stream | Không chọn |
| Tên gốc trong thư mục | Dễ hiểu | Trùng tên, Unicode, path traversal | Không chọn |

## Quy tắc kèm theo

- Hash streaming theo chunk 1–8 MB; không nạp cả file vào RAM.
- Ghi temp trong `cache/tmp/` cùng ổ đĩa để rename atomic.
- Nếu DB insert thất bại sau khi ghi blob → blob thành unreferenced; GC dọn sau 7 ngày.
- Không ghi đè blob đã tồn tại; nếu hash trùng nhưng byte size/MIME lệch → quarantine + audit.
- `blobs` chỉ cập nhật `verified_at`; không UPDATE nội dung.
- `digital_assets.byte_size` phải khớp `blobs.byte_size`.

## Điều kiện xem xét lại

- Cần đồng bộ đa máy với dedupe xuyên máy (content-addressed vẫn phù hợp).
- Cần lưu trữ object store từ xa (khi đó thêm adapter, giữ hash làm khóa).
- UUIDv7 gây vấn đề tương thích thư viện (hiện `uuid` crate hỗ trợ).

## Tham khảo

- https://www.rfc-editor.org/rfc/rfc9562 (UUIDv7)
- https://crates.io/crates/uuid
- https://sqlite.org/lang_vacuum.html
- `DATA_MODEL.md` §6
