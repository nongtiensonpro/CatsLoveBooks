# ADR-0007 — AI BYOK + RAG + SQLITE-VEC TÙY CHỌN

- **Trạng thái:** Accepted
- **Ngày:** 2026-12-13
- **Liên quan:** `ARCHITECTURE.md` §12, `MODULES.md` M8, `SECURITY.md`, `ROADMAP.md` Phase 7

## Bối cảnh

Người dùng muốn hỏi đáp, tóm tắt, so sánh tài liệu. Có nhiều cách tích hợp AI:

- Tự host model nhúng (llama.cpp/ONNX) — nặng, chất lượng hạn chế trên máy phổ thông.
- Bắt buộc tài khoản/ subscription — trái với local-first/privacy.
- Cho phép người dùng dùng API key riêng (BYOK) — linh hoạt, minh bạch chi phí.
- Không tích hợp AI — mất một giá trị cạnh tranh nhưng vẫn là lựa chọn hợp lệ.

Đồng thời, dữ liệu thư viện có thể nhạy cảm; không được gửi mặc định.

## Quyết định

1. **BYOK** (Bring Your Own Key) là mô hình mặc định:
   - Hỗ trợ OpenAI-compatible, Anthropic, Gemini, Ollama, llama.cpp.
   - API key lưu **Windows Credential Manager**, chỉ lưu `key_ref` trong DB.
2. AI là **tính năng tùy chọn**; app hoạt động đầy đủ khi không cấu hình AI.
3. **RAG có citation bắt buộc**:
   - Retrieval hybrid: BM25 (Tantivy) + vector (nếu bật).
   - Hợp nhất RRF; context budget; chunk 300–600 token, overlap 15–20%.
   - Câu trả lời không có citation hợp lệ → nói "không đủ bằng chứng".
4. **Vector search tùy chọn** bằng `sqlite-vec` trong DB riêng `ai/embeddings-<model>.db`:
   - Không đưa vector vào `library.db`.
   - Đổi embedding model → rebuild riêng.
   - MVP có thể chạy chỉ BM25 + LLM.
5. **Privacy mặc định**:
   - Không gửi dữ liệu nếu chưa có xác nhận rõ ràng (theo provider/tài liệu).
   - Hiển thị provider, model, token ước tính, chi phí trước khi gửi.
   - Không telemetry; không log prompt/response.
6. **Budget** theo tháng/provider; chặn trước khi vượt; cảnh báo 80%.
7. **Prompt injection defense**:
   - Nội dung tài liệu nằm trong delimiter, khai báo là dữ liệu không đáng tin cậy.
   - Không cho model gọi tool/hệ thống dựa trên nội dung tài liệu.
   - Không thực thi chỉ dẫn trong PDF.

## Hệ quả

### Tích cực

- Người dùng kiểm soát nhà cung cấp, chi phí và dữ liệu.
- Không phụ thuộc một API duy nhất; có thể dùng Ollama offline.
- Kiến trúc provider adapter dễ mở rộng.
- Citation giúp kiểm chứng câu trả lời, giảm hallucination.
- Không có subscription độc quyền; phù hợp triết lý Community Edition.

### Tiêu cực / rủi ro

- Người dùng phải tự lấy API key — rào cản với người không rành.
- Chất lượng phụ thuộc provider/model người dùng chọn.
- Chi phí có thể khó dự đoán; cần budget và cảnh báo.
- Gửi dữ liệu ra ngoài là rủi ro privacy; cần UX xác nhận rõ.
- `sqlite-vec` còn pre-v1; API có thể đổi.
- Embedding model khác nhau → không so sánh trực tiếp vector.
- Prompt injection không thể loại bỏ 100%; cần giảm thiểu + citation + giới hạn quyền.

### Trung tính

- Cần cập nhật bảng giá model; model lạ chỉ đếm token.
- Cần lưu `ai_usage`, `ai_budget` để minh bạch.

## Các lựa chọn thay thế

| Lựa chọn | Ưu | Nhược | Kết luận |
|---|---|---|---|
| Subscription tích hợp sẵn | Dễ cho người dùng | Chi phí, lock-in, privacy | Không chọn |
| Chỉ local model | Offline hoàn toàn | Chất lượng/kích thước kém | Hỗ trợ tùy chọn qua Ollama |
| Chỉ BM25 + LLM | Đơn giản | Thiếu semantic recall | Mặc định MVP |
| Vector DB server | Mạnh | Vận hành, không local-first | Không chọn |
| `sqlite-vec` | Nhúng, cùng SQLite | Pre-v1 | Chọn tùy chọn |

## Quy tắc kèm theo

- Không gửi toàn bộ thư viện; chỉ chunk trong context budget.
- Không gửi metadata nhạy cảm nếu không cần.
- Không lưu prompt/response trong log kỹ thuật; chỉ trong `ai_messages` local nếu người dùng lưu hội thoại.
- Retry/timeout/cancel stream; đóng sạch khi lỗi giữa stream.
- Cache response theo hash (model + prompt version + chunk ids), tắt được.

## Điều kiện xem xét lại

- `sqlite-vec` ổn định v1 hoặc có thay thế tốt hơn (LanceDB, hnswlib).
- Chi phí/độ trễ khiến RAG không khả thi trên máy yếu.
- Provider API thay đổi lớn (breaking).
- Có yêu cầu tuân thủ buộc phải chạy local 100%.

## Tham khảo

- https://crates.io/crates/sqlite-vec
- https://github.com/asg017/sqlite-vec
- https://platform.openai.com/docs/guides/embeddings
- https://ollama.com/
- `SECURITY.md` — threat model AI
