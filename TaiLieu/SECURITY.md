# SECURITY — CHÍNH SÁCH BẢO MẬT VÀ THREAT MODEL LIBRARUST

**Phiên bản:** 1.0  
**Cập nhật:** 2026-12-13  
**Áp dụng cho:** Ứng dụng desktop, CLI, local API, plugin, backup  
**Tài liệu liên quan:** [`ARCHITECTURE.md`](./ARCHITECTURE.md) §18, [`DATA_MODEL.md`](./DATA_MODEL.md), [`TEST_PLAN.md`](./TEST_PLAN.md) §10, ADR-0004/0007/0010

---

## 1. MÔ HÌNH MỐI ĐE DỌA TÓM TẮT

LibraRust là ứng dụng **local-first** trên máy cá nhân. Tài sản cần bảo vệ:

| Tài sản | Mức nhạy cảm | Nơi lưu |
|---|---|---|
| File gốc (PDF, EPUB) | Cao — nội dung riêng tư | `originals/` |
| Metadata thư viện | Trung bình–cao | `library.db` |
| Text/OCR/annotation | Cao | `page_text`, `page_blocks`, `annotations` |
| API key AI | Rất cao | Windows Credential Manager |
| Audit/usage | Trung bình | `library.db` |
| Backup | Cao | `backups/` |
| Plugin | Không tin cậy | `plugins/` |

**Giả định:**

- Máy người dùng có thể bị malware/ransomware; app không thay thế antivirus/EDR.
- Người dùng có quyền truy cập filesystem của mình; app không chống được người dùng local độc hại có toàn quyền.
- Mạng có thể bị nghe lén; AI provider dùng HTTPS.
- PDF/plugin là dữ liệu **không tin cậy**.

---

## 2. NGUYÊN TẮC BẢO MẬT

1. **Local-first, không telemetry:** không gửi dữ liệu ra ngoài mặc định.
2. **Least privilege:** app/plugin chỉ có quyền cần thiết.
3. **Defense in depth:** validate ở nhiều lớp (UI, application, adapter).
4. **Không tin input:** đường dẫn, PDF, plugin, response AI.
5. **Secret tách khỏi dữ liệu:** key ở Credential Manager, không trong DB/log.
6. **Fail closed:** lỗi bảo mật → từ chối, không đoán.
7. **Minh bạch:** người dùng biết dữ liệu nào được gửi, cho ai.
8. **Cập nhật có kiểm soát:** kiểm tra chữ ký/checksum, backup trước update.

---

## 3. BÁO CÁO LỖ HỔNG

### 3.1. Kênh

- **Không** mở issue công khai cho lỗ hổng chưa vá.
- Email: `security@librarust.example` (địa chỉ thật công bố khi repo mở).
- Hoặc GitHub Security Advisory (private) khi repository công khai.
- Mã hóa PGP nếu có public key (công bố trong repo).

### 3.2. Nội dung

- Phiên bản app/commit.
- Mô tả lỗ hổng, tác động.
- Bước tái hiện tối thiểu (không kèm dữ liệu thật).
- Proof of concept nếu có.
- Đề xuất vá (tùy chọn).

### 3.3. Cam kết

| Giai đoạn | Thời gian mục tiêu |
|---|---|
| Xác nhận đã nhận | 72 giờ |
| Đánh giá sơ bộ | 7 ngày |
| Vá cho lỗi Critical/High | 30 ngày |
| Vá cho lỗi Medium | 90 ngày |
| Công bố sau vá | Theo thỏa thuận |

- Không trả đũa người báo cáo.
- Ghi công nếu người báo cáo đồng ý.
- Không yêu cầu ký NDA rộng.

### 3.4. Phạm vi

**Trong phạm vi:**

- Rò rỉ API key/secret.
- Path traversal ghi/đọc ngoài library root.
- Command injection qua Tesseract/CLI.
- Vượt sandbox plugin (đọc file/mạng không quyền, infinite loop).
- Local API không auth hoặc bind sai.
- Backup/restore ghi đè ngoài ý muốn.
- PDF độc hại gây crash/hỏng dữ liệu.
- XSS trong WebView2 ảnh hưởng app (không chỉ trang web ngoài).
- Prompt injection dẫn đến gửi dữ liệu ngoài phạm vi hoặc thực thi hành động.

**Ngoài phạm vi:**

- Người dùng có quyền admin tự sửa file/DB của mình.
- Malware/ransomware cấp hệ điều hành.
- Lỗi trong dependency chưa có bản vá (báo upstream, ghi nhận).
- Tấn công vật lý.
- Nội dung do AI trả lời sai (không phải lỗ hổng bảo mật; là vấn đề chất lượng).

---

## 4. KIỂM SOÁT THEO THÀNH PHẦN

### 4.1. PDF

| Nguy cơ | Kiểm soát |
|---|---|
| PDF độc hại gây crash | Parse trong worker/blocking pool; không tin PDFium; không JavaScript |
| Path traversal | Mở theo đường dẫn blob đã canonicalize, chỉ trong library root |
| PDF mật khẩu | Trả lỗi `Locked`; không brute force |
| PDF khổng lồ gây OOM | Giới hạn kích thước/kích thước trang render; scale theo viewport |
| PDF sửa file gốc | Mở read-only; hash kiểm tra sau thao tác |
| PDF nhúng link/launch | Không thực thi action; link ngoài yêu cầu xác nhận |

### 4.2. OCR / Tesseract

| Nguy cơ | Kiểm soát |
|---|---|
| Command injection qua tên file/đường dẫn | Dùng `Command::arg`, không shell; temp path do app sinh |
| Tesseract treo | Timeout 120 s/trang; kill process tree |
| Tesseract crash | Sidecar cô lập; job failed, app tiếp tục |
| tessdata độc hại | Chỉ dùng tessdata từ nguồn tin cậy; kiểm tra hash khi đóng gói |
| Temp file rò rỉ nội dung | Temp trong `cache/tmp`, xóa sau job; quyền user hiện tại |

### 4.3. Local REST API

| Nguy cơ | Kiểm soát |
|---|---|
| Truy cập trái phép | Bearer token 256-bit; lưu Credential Manager |
| Truy cập từ LAN | Bind `127.0.0.1`; không `0.0.0.0` |
| CSRF từ trình duyệt | Không CORS; yêu cầu header auth; kiểm tra Origin nếu cần |
| Body lớn gây OOM | Giới hạn body; timeout; rate limit nhẹ |
| Endpoint nguy hiểm | Không upload/exec tùy ý; export/read-only mặc định |
| Token rò rỉ qua log | Không log header auth |

### 4.4. AI Provider

| Nguy cơ | Kiểm soát |
|---|---|
| Gửi dữ liệu ngoài ý muốn | Xác nhận trước; hiển thị provider/model/chunk |
| API key rò rỉ | Credential Manager; không log/DB/export |
| MITM | HTTPS; kiểm tra chứng chỉ mặc định |
| Prompt injection từ tài liệu | Delimiter + system prompt; không cho tool call từ nội dung; citation |
| Chi phí vượt | Budget, ước tính trước, chặn |
| Response độc hại hiển thị | Render markdown an toàn; không HTML thô; không thực thi link tự động |
| Conversation lưu nhạy cảm | Local; có thể xóa/export; mã hóa vault tùy chọn |

### 4.5. Plugin

| Nguy cơ | Kiểm soát |
|---|---|
| Đọc file/mạng trái phép | WASI không cấp; host API theo capability |
| Infinite loop/resource exhaustion | Fuel/epoch, memory limit, timeout |
| Plugin giả mạo | Manifest + SHA-256; từ chối hash sai |
| Leo thang quyền | Capability tối thiểu; UI hiển thị quyền |
| Plugin output độc hại | Validate schema/size; escape khi render |
| Plugin chạy UI thread | Chỉ chạy trong job/worker |

### 4.6. Filesystem và Blob

| Nguy cơ | Kiểm soát |
|---|---|
| Path traversal | Canonicalize; kiểm tra prefix library root/cache |
| Ghi đè file ngoài ý muốn | Blob content-addressed; temp + rename; không ghi đè |
| Symlink escape | Không theo symlink khi ghi; kiểm tra reparse point |
| Tên file Unicode/độ dài | Không dùng tên gốc làm path; prefix `\\?\` khi cần |
| File gốc bị sửa | Read-only; verify hash định kỳ |
| Đĩa đầy | Kiểm tra trước; ghi temp; dọn khi lỗi |

### 4.7. Backup / Restore

| Nguy cơ | Kiểm soát |
|---|---|
| Archive giả mạo/hỏng | Manifest + SHA-256 từng blob; verify trước restore |
| Ghi đè library đang mở | Từ chối; yêu cầu thư mục trống |
| Zip slip | Kiểm tra mọi entry path; không extract ngoài target |
| Backup chứa secret | Không backup key; DB không chứa key |
| Backup không mã hóa bị lộ | Tùy chọn mã hóa; cảnh báo |
| Restore làm mất dữ liệu hiện có | Không ghi đè; backup hiện tại trước nếu người dùng chọn |

### 4.8. WebView2 / UI

| Nguy cơ | Kiểm soát |
|---|---|
| XSS từ nội dung tài liệu/AI | Escape text; không render HTML thô; CSP nếu khả thi |
| Custom protocol path traversal | Chỉ serve cache/derived; canonicalize; allowlist |
| Link ngoài tự mở | Yêu cầu xác nhận; hiển thị URL |
| DevTools production | Tắt mặc định; bật bằng flag dev |

### 4.9. Vault (nếu bật)

| Nguy cơ | Kiểm soát |
|---|---|
| Mật khẩu yếu | Argon2id, salt ngẫu nhiên, tham số theo RAM/CPU |
| Nonce tái sử dụng | Nonce ngẫu nhiên 96-bit cho mỗi bản ghi; không tái sử dụng |
| Khóa trong RAM | Zeroize sau dùng; không swap nếu có thể |
| Mất mật khẩu | Không có backdoor; cảnh báo rõ; recovery key tùy chọn |
| Metadata rò rỉ | Xem xét mã hóa cả tên file/metadata nếu cần |

---

## 5. QUẢN LÝ SECRET

1. API key/token lưu **Windows Credential Manager**, target `LibraRust/<provider_id>`.
2. DB chỉ lưu `key_ref` (tên target), không lưu giá trị.
3. Không log, không đưa vào error message, không export.
4. Không gửi key trong URL/query; dùng header.
5. Khi xóa provider → xóa credential tương ứng.
6. Test tự động kiểm tra log/DB/backup không chứa key mẫu.
7. CLI/API dùng cùng secret store; không có file plaintext fallback.

---

## 6. CHUỖI CUNG ỨNG

- Pin dependency trong `Cargo.lock`; commit lockfile.
- `cargo deny` cho license/advisory/ban.
- `cargo audit` trong CI.
- Review dependency mới: license, maintainer, release gần nhất, native code.
- Không dùng git dependency trừ khi pin rev + lý do.
- Kiểm tra binary PDFium/Tesseract: nguồn, phiên bản, checksum.
- Ký số executable/installer khi phát hành.
- SBOM + checksum cho mỗi release.
- Không tự động update im lặng; thông báo + xác nhận.

---

## 7. MÃ HÓA

| Dữ liệu | Mặc định | Tùy chọn |
|---|---|---|
| File gốc | Không mã hóa (dựa OS/disk) | Vault |
| `library.db` | Không mã hóa | Vault/OS encryption |
| Backup | Không mã hóa | Mã hóa AES-256-GCM |
| API key | Credential Manager | — |
| Log | Không chứa secret | — |

- Khuyến nghị BitLocker/OS encryption cho dữ liệu nhạy cảm.
- Vault dùng AES-256-GCM + Argon2id; không tự viết crypto.
- Không tuyên bố "an toàn tuyệt đối"; ghi rõ giới hạn.

---

## 8. QUYỀN RIÊNG TƯ

- Không telemetry, không analytics, không crash upload mặc định.
- Không kiểm tra update tự động gửi thông tin máy; nếu có, chỉ version + opt-in.
- AI chỉ gửi khi người dùng xác nhận; hiển thị phạm vi.
- Audit không lưu nội dung tài liệu/query thô nếu privacy bật.
- Người dùng xuất/xóa dữ liệu của mình bất kỳ lúc nào.
- Không bán/chia sẻ dữ liệu; không quảng cáo.

---

## 9. ỨNG PHÓ SỰ CỐ

1. **Xác nhận:** đánh giá mức độ, phiên bản ảnh hưởng.
2. **Giảm thiểu:** bản vá tạm, hướng dẫn workaround.
3. **Vá:** phát hành bản vá, kiểm thử hồi quy.
4. **Công bố:** advisory sau khi phần lớn người dùng có thể cập nhật; ghi credit.
5. **Rút kinh nghiệm:** cập nhật threat model/test/ADR nếu cần.

Với rò rỉ secret của người dùng (ví dụ key bị lộ do log): hướng dẫn thu hồi/rotate key ngay.

---

## 10. CHECKLIST BẢO MẬT CHO TÍNH NĂNG MỚI

- [ ] Dữ liệu vào nào là không tin cậy? Đã validate chưa?
- [ ] Có đường dẫn file/URL/command nào từ input không? Đã canonicalize/allowlist?
- [ ] Có secret nào bị log/lưu/export không?
- [ ] Có network call nào? Có opt-in/xác nhận không?
- [ ] Có render HTML/markdown từ nguồn ngoài không? Đã escape?
- [ ] Có chạy code/plugin không? Đã sandbox/giới hạn?
- [ ] Có thao tác ghi file/DB ngoài phạm vi không?
- [ ] Có test bảo mật tương ứng trong `TEST_PLAN.md` §10 chưa?
- [ ] Có cập nhật threat model/ADR nếu bề mặt tấn công đổi?

---

## 11. TÀI LIỆU LIÊN QUAN

- [`ARCHITECTURE.md`](./ARCHITECTURE.md) §18
- [`TEST_PLAN.md`](./TEST_PLAN.md) §10
- [`DECISIONS/ADR-0004-pdfium.md`](./DECISIONS/ADR-0004-pdfium.md)
- [`DECISIONS/ADR-0007-ai-byok-rag.md`](./DECISIONS/ADR-0007-ai-byok-rag.md)
- [`DECISIONS/ADR-0010-wasm-plugins.md`](./DECISIONS/ADR-0010-wasm-plugins.md)
- [`CONTRIBUTING.md`](./CONTRIBUTING.md)
- https://owasp.org/www-project-top-ten/
- https://learn.microsoft.com/en-us/windows/win32/secauthn/credentials-management
