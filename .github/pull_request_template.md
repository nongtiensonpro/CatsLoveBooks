## Task

<!-- Mô tả ngắn + mã yêu cầu (FR-*, NFR-*, issue). -->

## Đã làm

-

## File thay đổi

-

## Kiểm chứng

- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] `cargo deny check` (nếu thêm/đổi dependency)

## Ảnh hưởng dữ liệu và UI

<!-- Schema/migration? Tương thích thư viện cũ? Chuỗi UI tiếng Việt? -->

## Quyết định / ADR

<!-- Link ADR hoặc giải thích nếu không cần. -->

## Chưa làm / Known issue

-

## Checklist

- [ ] Thay đổi nhỏ, đúng phạm vi, không refactor ngoài yêu cầu.
- [ ] Không phá bất biến trong `TaiLieu/AGENTS.md` §5.
- [ ] Có test cho hành vi mới và edge case chính.
- [ ] Không log/cam kết secret, nội dung sách hoặc dữ liệu cá nhân.
- [ ] Migration forward-only, không sửa migration đã phát hành.
- [ ] Tài liệu/schema/API đã cập nhật nếu hành vi đổi.
