# ADR-0001 — DIOXUS DESKTOP CHO UI WINDOWS

- **Trạng thái:** Accepted
- **Ngày:** 2026-12-13
- **Liên quan:** `ARCHITECTURE.md` §3–4, `UI_UX_SPEC.md`, `ROADMAP.md` Phase 0/1

## Bối cảnh

LibraRust cần giao diện desktop phức tạp: library grid/table hàng nghìn item, PDF reader, panel annotation, settings nhiều form, command palette, dark mode. Đội ngũ nhỏ, ưu tiên Rust và muốn hạn chế codebase JavaScript riêng.

Các lựa chọn chính:

- Dioxus Desktop (Rust + WebView2).
- Tauri + frontend web (React/Vue/Svelte).
- Slint (native Rust UI).
- egui / Iced (immediate-mode / native Rust).

## Quyết định

Dùng **Dioxus Desktop 0.7.x** làm UI chính cho MVP, render bằng WebView2 trên Windows. Không phát triển song song frontend JavaScript.

- UI mô tả bằng RSX/Rust, component hóa.
- Tận dụng HTML/CSS trong WebView2 cho layout phức tạp.
- Dùng custom asset handler/protocol cho ảnh PDF runtime (spike S1).
- Dùng Dioxus Primitives/design system nội bộ; không phụ thuộc nặng vào một UI kit bên ngoài.
- Không dùng Dioxus Native/Blitz làm renderer chính trong MVP; theo dõi và đánh giá lại.

## Hệ quả

### Tích cực

- Một codebase Rust cho UI + logic; giảm context switching.
- Hệ sinh thái component/HTML/CSS quen thuộc; dễ đạt giao diện hiện đại.
- Dioxus 0.7 có hot-patching (Subsecond), tooling `dx`, desktop toasts, primitives.
- WebView2 có sẵn trên Windows 10/11, kích thước app nhỏ.
- Có thể tái sử dụng kiến thức web cho layout/accessibility.

### Tiêu cực / rủi ro

- Vẫn là WebView, không phải native thuần; hiệu năng phụ thuộc WebView2.
- Một số API desktop (menu bar, global shortcut, custom protocol) phải dùng wry/Tao hoặc spike.
- Dioxus còn trẻ; breaking changes giữa các minor version.
- Render ảnh lớn/scroll PDF cần kiểm chứng kỹ.
- Debug UI phức tạp hơn native.

### Trung tính

- Cần đóng gói WebView2 Runtime/kiểm tra phiên bản.
- Cần học RSX/signal model.

## Các lựa chọn thay thế

| Lựa chọn | Ưu | Nhược | Kết luận |
|---|---|---|---|
| Tauri + React/Vue | Hệ sinh thái web mạnh, nhiều UI kit | Phải duy trì 2 ngôn ngữ; team muốn Rust-first | Không chọn MVP |
| Slint | Native, nhẹ, Rust | Hệ sinh thái component nhỏ hơn; license cần đánh giá | Phương án dự phòng |
| egui | Đơn giản, thuần Rust | Không phù hợp UI tài liệu nhiều form/typography | Không chọn |
| Iced | Thuần Rust, Elm-style | Hệ sinh thái nhỏ, PDF viewer khó | Không chọn |

## Điều kiện xem xét lại

- Spike S1 thất bại (không phục vụ ảnh runtime ổn định, scroll/page render không đạt).
- Dioxus 0.8/1.0 có breaking change lớn hoặc bỏ desktop WebView.
- Yêu cầu native menu/accessibility vượt khả năng WebView.
- Hiệu năng UI không đạt mục tiêu trên Windows 10 8 GB RAM.

## Tham khảo

- https://dioxuslabs.com/blog/release-070/
- https://dioxuslabs.com/learn/0.7/guides/platforms/desktop/
- https://crates.io/crates/dioxus-desktop
- https://github.com/DioxusLabs/dioxus/blob/main/packages/desktop/src/protocol.rs
