# ADR-0010 — PLUGIN WASM QUA WASMTIME

- **Trạng thái:** Proposed
- **Ngày:** 2026-12-13
- **Liên quan:** `ARCHITECTURE.md` §14, `MODULES.md` M15, `ROADMAP.md` Phase 8

## Bối cảnh

LibraRust muốn mở rộng chức năng (export định dạng lạ, tích hợp dịch vụ, báo cáo tùy chỉnh) mà không phải nhúng mọi thứ vào core. Cần cân bằng:

- An toàn: plugin không được đọc file/network tùy tiện.
- Ổn định: plugin lỗi không làm sập app.
- Đa ngôn ngữ: contributor có thể viết bằng Rust/C#/Go/JS (nếu hỗ trợ).
- Hiệu năng đủ cho tác vụ metadata/export.
- Không yêu cầu cài runtime bên ngoài.

Các lựa chọn:

- Plugin native DLL (C ABI).
- Script engine nhúng (Lua/Rhai/JS).
- WebAssembly qua Wasmtime.
- Chỉ plugin Rust biên dịch cùng core (static).
- Không hỗ trợ plugin.

## Quyết định

1. Dùng **WebAssembly component** qua **Wasmtime** (phiên bản stable tại thời điểm triển khai; dự kiến 51.x) với **WIT** interface.
2. Plugin đóng gói:
   ```toml
   id = "com.example.citation-export"
   version = "0.1.0"
   api_version = "1"
   wasm = "plugin.wasm"
   sha256 = "..."
   permissions = ["read:metadata", "read:search"]
   ```
3. **Capability-based permissions**, mặc định không có quyền:
   - `read:metadata`, `read:search`, `read:annotations`, `write:annotations`, `write:export`.
   - Không filesystem/network trừ khi có quyền riêng và người dùng xác nhận.
4. Giới hạn tài nguyên: fuel/epoch, memory limit, timeout.
5. Chạy plugin trong worker/job, **không** trên UI thread.
6. Validate manifest + SHA-256 trước khi load; từ chối plugin hash sai.
7. MVP plugin host chỉ cài thủ công; marketplace để sau.
8. Plugin lỗi → log + disable, không làm hỏng dữ liệu.

## Hệ quả

### Tích cực

- Sandbox mạnh: plugin không có quyền hệ thống mặc định.
- Đa ngôn ngữ nhờ WASM (Rust, C#, Go, AssemblyScript…).
- Crash/loop bị giới hạn bởi epoch/fuel, không treo app.
- Có thể chạy cùng plugin trên Windows/macOS/Linux sau này.
- Không cần cài runtime ngoài; Wasmtime nhúng trong app.
- API version + WIT cho hợp đồng rõ ràng.

### Tiêu cực / rủi ro

- Component model/WASI còn phát triển; API có thể đổi.
- Hiệu năng thấp hơn native cho tác vụ nặng.
- Kích thước binary tăng (Wasmtime).
- Viết plugin khó hơn script Lua/JS.
- Cần thiết kế host API cẩn thận để không mở quá nhiều quyền.
- Chưa có hệ sinh thái plugin/thư viện.
- Cần tài liệu + SDK mẫu để contributor dùng được.

### Trung tính

- Cần pin Wasmtime version; nâng cấp theo nhịp riêng.
- Cần test plugin độc hại/infinite loop.

## Các lựa chọn thay thế

| Lựa chọn | Ưu | Nhược | Kết luận |
|---|---|---|---|
| Native DLL | Nhanh, đơn giản | Không sandbox, crash/app, ABI | Không chọn |
| Lua/Rhai | Nhẹ, dễ viết | Ít đa ngôn ngữ, quyền hạn khó kiểm soát | Cân nhắc cho script nhỏ |
| JS engine | Phổ biến | Nặng, bảo mật phức tạp | Không chọn |
| Static Rust plugin | Đơn giản, nhanh | Phải rebuild app, không cô lập | Không chọn |
| Không plugin | Ít rủi ro | Hạn chế mở rộng | Không chọn dài hạn |

## Quy tắc kèm theo

- Host API chỉ expose DTO ổn định, không expose handle nội bộ.
- Plugin không nhận API key; nếu cần network, dùng host-mediated request có allowlist.
- Giới hạn output size; validate schema trước khi ghi.
- Không load plugin từ thư mục không tin cậy; kiểm tra quyền file.
- UI hiển thị quyền + hash trước khi bật plugin.
- Audit event khi cài/bật/tắt/chạy plugin.

## Điều kiện xem xét lại

- Component model chưa ổn định gây breaking liên tục.
- Hiệu năng plugin không đủ cho use case thực tế.
- Không có contributor viết plugin sau 6 tháng.
- Cần plugin UI/theme (khi đó cân nhắc sandbox iframe/CSS riêng).

## Tham khảo

- https://wasmtime.dev/
- https://component-model.bytecodealliance.org/
- https://crates.io/crates/wasmtime
- https://github.com/bytecodealliance/wit-bindgen
