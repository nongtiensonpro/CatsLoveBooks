# ADR-0003 — TANTIVY + HAI ANALYZER TIẾNG VIỆT

- **Trạng thái:** Accepted
- **Ngày:** 2026-12-13
- **Liên quan:** `ARCHITECTURE.md` §9, `MODULES.md` M5, `TEST_PLAN.md` §9

## Bối cảnh

Cần full-text search nhúng, không server, hỗ trợ tiếng Việt có dấu và không dấu, phrase, fuzzy, page-level results, ranking BM25 và index hàng trăm nghìn đến hàng triệu trang.

Các lựa chọn:

- Tantivy + custom analyzer.
- SQLite FTS5.
- Lucene/OpenSearch/Elasticsearch.
- Meilisearch/Typesense (server).
- Tự viết inverted index.

## Quyết định

Dùng **Tantivy 0.27** làm search engine nhúng, với **hai analyzer** cho mỗi trường văn bản:

1. `vi_preserve`: giữ dấu, lowercase, loại token quá dài.
2. `vi_fold`: chuyển `đ/Đ → d`, lowercase, `AsciiFoldingFilter`, loại token quá dài.

Bổ sung:

- Một index chứa `work` docs và `page` docs.
- RRF hợp nhất kết quả metadata/page và preserve/fold.
- Page text không lưu trong index; lấy từ SQLite để tạo snippet.
- Full rebuild + atomic swap qua `index/current.json`.
- Query parser lenient; fuzzy có giới hạn.

## Hệ quả

### Tích cực

- Nhúng, không server; index là thư mục trong library.
- BM25, phrase, fuzzy, custom tokenizer.
- Hiệu năng cao, index incremental.
- Kiểm soát hoàn toàn analyzer tiếng Việt.
- Index rebuild được từ DB + file gốc.

### Tiêu cực / rủi ro

- Phải tự viết `VietnameseDFilter` vì `AsciiFoldingFilter` không xử lý `đ`.
- Phải đăng ký lại tokenizer mỗi lần mở index.
- Tantivy schema thay đổi → rebuild.
- Không có truy vấn SQL join trực tiếp; phải merge ở application.
- Snippet cần text từ SQLite; thêm round-trip.
- Fuzzy/ngram có thể tăng index size và false positive.

### Trung tính

- Cần benchmark trên dữ liệu tiếng Việt thật.
- `vn-nlp` chỉ là thử nghiệm, không bắt buộc.

## Các lựa chọn thay thế

| Lựa chọn | Ưu | Nhược | Kết luận |
|---|---|---|---|
| SQLite FTS5 | Cùng DB, đơn giản | Tokenizer tiếng Việt hạn chế, ranking/merge kém linh hoạt | Không chọn |
| Elasticsearch | Mạnh, có plugin | Server, nặng, không local-first | Ngoài phạm vi |
| Meilisearch | Dễ dùng | Server, ít kiểm soát analyzer | Không chọn |
| Tự viết index | Kiểm soát | Tốn thời gian, dễ sai | Không chọn |

## Quyết định chi tiết về tiếng Việt

- Chuẩn hóa NFC trước khi index/query.
- Không stemming tiếng Việt trong MVP (tiếng Việt là ngôn ngữ đơn âm tiết; stemming dễ sai).
- `đ` phải được xử lý trước `AsciiFoldingFilter`.
- Query không dấu tìm trên `_fold`; query có dấu tìm cả hai và RRF.
- Phrase search dùng position; fuzzy Levenshtein 1–2 tùy độ dài token.
- Giữ nguyên dấu trong dữ liệu gốc và metadata; chỉ fold trong index phụ.

## Điều kiện xem xét lại

- Recall@10 < 0,80 trên bộ đánh giá sau khi tối ưu analyzer/boost.
- Index 1M trang > 5 GB hoặc search > 500 ms P95.
- Tantivy breaking schema quá thường xuyên.
- Cần semantic search làm mặc định (khi đó hybrid với vector).

## Tham khảo

- https://crates.io/crates/tantivy
- https://docs.rs/tantivy/latest/tantivy/tokenizer/
- https://docs.rs/tantivy/latest/tantivy/query/struct.QueryParser.html
- https://viblo.asia/p/series-xay-dung-profile-bai-hoc-30-xay-dung-bo-may-tim-kiem-toan-van-toc-do-cao-cho-du-an-va-bai-viet-bang-rust-ZoJjeO8z4Y7
