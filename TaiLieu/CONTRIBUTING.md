# CONTRIBUTING — HƯỚNG DẪN ĐÓNG GÓP LIBRARUST

**Phiên bản:** 1.0  
**Cập nhật:** 2026-12-13  
**Áp dụng cho:** Toàn bộ repository LibraRust

---

## 1. TRƯỚC KHI BẮT ĐẦU

Cảm ơn bạn quan tâm đến LibraRust. Dự án là **Community Edition**: miễn phí, mã nguồn mở, không feature gating, không telemetry.

Trước khi đóng góp:

1. Đọc [`README.md`](./README.md) và [`AGENTS.md`](./AGENTS.md) nếu bạn dùng AI hỗ trợ.
2. Đọc [`ARCHITECTURE.md`](./ARCHITECTURE.md) và module liên quan trong [`MODULES.md`](./MODULES.md).
3. Tuân thủ [`CODE_OF_CONDUCT.md`](./CODE_OF_CONDUCT.md).
4. Kiểm tra issue/PR hiện có để tránh trùng lặp.

### Cách đóng góp

| Hình thức | Cách làm |
|---|---|
| Báo lỗi | Mở issue với mẫu bug report |
| Đề xuất tính năng | Mở issue với mẫu feature request, gắn nhãn `proposal` |
| Sửa tài liệu | PR nhỏ, ghi rõ phần thay đổi |
| Sửa code | Issue → PR, tuân thủ quy trình bên dưới |
| Dịch thuật | PR cập nhật i18n, giữ thuật ngữ nhất quán |
| Fixture/test | Đảm bảo license rõ ràng, không dữ liệu cá nhân |
| Báo lỗi bảo mật | **Không** mở issue công khai; xem [`SECURITY.md`](./SECURITY.md) |

---

## 2. MÔI TRƯỜNG PHÁT TRIỂN

### 2.1. Yêu cầu

| Thành phần | Phiên bản | Ghi chú |
|---|---|---|
| Windows | 10 22H2 / 11 x64 | Nền tảng chính |
| Rust | 1.98+ (pinned) | `rust-toolchain.toml` |
| Visual Studio Build Tools | 2022, MSVC | C++ workload; bắt buộc cho CI/release |
| WebView2 Runtime | Evergreen | Có sẵn trên Windows 10/11 |
| Git | 2.40+ | — |
| PowerShell | 7+ | Script dev |

Tùy chọn:

- `cargo-nextest`, `cargo-llvm-cov`, `cargo-deny`, `cargo-audit`.
- Tesseract 5.5.x + `tessdata` (vie, eng) cho test OCR.
- PDFium DLL (đóng gói hoặc tải theo script).

### 2.2. Thiết lập

```powershell
git clone <repo-url> librarust
cd librarust

# Toolchain được pin tự động
rustc --version
cargo --version

# Build lần đầu
cargo build --workspace

# Chạy app desktop
cargo run -p librarust-desktop

# Chạy CLI
cargo run -p librarust-cli -- --help
```

#### 2.2.1. Máy không có MSVC (fallback GNU)

CI và bản phát hành luôn build bằng **MSVC**. Máy dev không có Visual Studio
Build Tools và không có quyền admin có thể dùng host GNU cho vòng lặp cục bộ:

```powershell
rustup toolchain install 1.98.0-x86_64-pc-windows-gnu --profile minimal --component rustfmt --component clippy
rustup default 1.98.0-x86_64-pc-windows-gnu

# Tải WinLibs GCC portable (x86_64 POSIX SEH UCRT) từ https://winlibs.com/
# và giải nén để có:
#   .tools\winlibs\mingw64\bin\gcc.exe

. .\scripts\dev-env.ps1
cargo build --workspace
```

`sqlx` dùng SQLite bundled nên cần một C compiler; WinLibs cung cấp `gcc` cho
host GNU. Không trộn artifact giữa hai target: thư mục `target/` của GNU và MSVC
không tương thích. Nếu có MSVC, dùng MSVC.

### 2.3. Biến môi trường

| Biến | Mục đích |
|---|---|
| `LIBRARUST_LOG` | Mức log (`info`, `debug`, `trace`) |
| `LIBRARUST_LIBRARY` | Đường dẫn library test |
| `LIBRARUST_TESSERACT` | Đường dẫn `tesseract.exe` |
| `LIBRARUST_PDFIUM` | Đường dẫn `pdfium.dll` |

Không commit file `.env` hoặc secret.

### 2.4. Script

| Script | Mục đích |
|---|---|
| `scripts/dev-env.ps1` | Thêm cargo và WinLibs GCC vào PATH cho host GNU |
| `scripts/test.ps1` | Chạy fmt + clippy + test như CI |
| `scripts/dev.ps1` | Chạy app với log debug |
| `scripts/test.ps1` | fmt + clippy + test |
| `scripts/benchmark.ps1` | Chạy Criterion |
| `scripts/package.ps1` | Đóng gói installer |
| `scripts/fetch-fixtures.ps1` | Tải fixture có checksum |

---

## 3. QUY TRÌNH ĐÓNG GÓP

### 3.1. Issue trước, code sau

- **Bug:** mô tả bước tái hiện, phiên bản, log (đã lọc dữ liệu nhạy cảm).
- **Feature:** mô tả vấn đề người dùng, phạm vi, ảnh hưởng schema/UI/API.
- Thay đổi lớn (schema, kiến trúc, dependency native, license) cần thảo luận và ADR trước khi code.
- Không bắt đầu PR lớn khi chưa có issue được chấp nhận.

### 3.2. Nhánh

```text
main                 # ổn định, luôn build được
feat/<slug>          # tính năng
fix/<slug>           # sửa lỗi
docs/<slug>          # tài liệu
chore/<slug>         # hạ tầng, dependency
```

- Nhánh ngắn, một mục đích.
- Rebase lên `main` trước khi mở PR.
- Không force-push lên nhánh người khác.

### 3.3. Commit

Conventional Commits:

```text
feat(search): add Vietnamese diacritics folding analyzer
fix(pdf): handle encrypted PDF without panic
docs(adr): record Tesseract sidecar decision
test(jobs): cover lease expiry recovery
chore(deps): bump tantivy to 0.27.0
```

- Tiêu đề ≤ 72 ký tự, tiếng Anh.
- Body giải thích **why**, không lặp diff.
- Một commit logic; tránh commit rác.
- Không commit file build, DB, PDF lớn không có lý do.

### 3.4. Pull Request

PR phải có:

1. **Mô tả:** vấn đề, cách giải, ảnh hưởng.
2. **Liên kết:** issue, ADR, tài liệu liên quan.
3. **Cách test:** lệnh đã chạy, kết quả.
4. **Ảnh chụp** nếu thay đổi UI.
5. **Checklist** trong template.

Điều kiện merge:

- [ ] CI Windows pass (fmt, clippy, test, deny/audit).
- [ ] Ít nhất 1 approval từ maintainer.
- [ ] Không còn conversation chưa giải quyết.
- [ ] Tài liệu/schema/ADR cập nhật nếu cần.
- [ ] Không có secret/dữ liệu người dùng trong diff.
- [ ] Commit history sạch (squash mặc định).

### 3.5. Review

- Review tập trung vào correctness, an toàn dữ liệu, ranh giới module, test.
- Không block vì sở thích cá nhân nếu code đúng quy ước.
- Tác giả phản hồi mọi comment hoặc resolve có lý do.
- Maintainer có thể yêu cầu tách PR nếu quá lớn.

---

## 4. TIÊU CHUẨN CODE

Chi tiết: [`CODING_GUIDELINES.md`](./CODING_GUIDELINES.md). Tóm tắt:

- Rust edition 2024, MSRV 1.98.
- `cargo fmt` + `cargo clippy -D warnings` sạch.
- Không `unwrap`/`expect` trong production path.
- Không giữ lock qua `.await`.
- Không `unsafe` ngoài adapter native; phải có `// SAFETY:`.
- Domain không phụ thuộc SQLite/PDFium/Dioxus.
- Mọi thay đổi schema qua migration.
- UI có loading/empty/error/a11y.
- Chuỗi UI qua i18n.

### 4.1. Trước khi mở PR

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
```

Nếu chạm đường nóng (search/render/import), kèm số liệu benchmark.

### 4.2. Test

- Bug fix phải có test tái hiện.
- Tính năng mới có unit + integration test.
- Không dùng mạng/thời gian thực trong test.
- Fixture có license rõ, không dữ liệu cá nhân.
- Chi tiết: [`TEST_PLAN.md`](./TEST_PLAN.md).

---

## 5. TÀI LIỆU VÀ ADR

- Thay đổi hành vi/schema/API → cập nhật tài liệu tương ứng.
- Quyết định kiến trúc → ADR mới trong `DECISIONS/`.
- ADR đã `Accepted` không sửa quyết định; tạo ADR mới và đánh dấu `Superseded`.
- Tài liệu tiếng Việt, thuật ngữ kỹ thuật giữ tiếng Anh khi cần.
- Không thêm tài liệu trùng lặp; cập nhật tài liệu hiện có.

---

## 6. GIẤY PHÉP VÀ DCO

### 6.1. Giấy phép

- Dự án phát hành theo **Apache License 2.0**.
- Bằng việc gửi PR, bạn đồng ý cấp phép đóng góp theo Apache-2.0.
- Không đóng góp code có license không tương thích (GPL, AGPL, proprietary).
- Không đóng góp tài sản (PDF, ảnh, font) không có quyền phân phối.

### 6.2. DCO

Mỗi commit phải có sign-off:

```text
feat(search): add Vietnamese folding

Signed-off-by: Your Name <you@example.com>
```

Dùng `git commit -s`. Không yêu cầu CLA.

### 6.3. Nhãn hiệu

- Không dùng tên/logo LibraRust cho fork gây nhầm lẫn.
- Ghi rõ nếu là bản fork/sửa đổi.

---

## 7. CỘNG ĐỒNG

- Thảo luận: GitHub Discussions (hoặc kênh được công bố).
- Chat: kênh cộng đồng (nếu có).
- Báo lỗi bảo mật: xem [`SECURITY.md`](./SECURITY.md).
- Tuân thủ [`CODE_OF_CONDUCT.md`](./CODE_OF_CONDUCT.md).

### 7.1. Được hoan nghênh

- Báo lỗi có tái hiện rõ.
- PR nhỏ, có test.
- Cải thiện tài liệu, dịch thuật.
- Fixture/test case mới.
- Đánh giá hiệu năng trên máy thật.
- Phản hồi UX từ người dùng thực.

### 7.2. Không được chấp nhận

- Thêm telemetry/analytics/network mặc định.
- Feature gating hoặc paywall.
- Dependency không rõ license.
- Code phá bất biến dữ liệu (sửa file gốc, xóa audit).
- Prompt/LLM thực thi chỉ dẫn từ nội dung tài liệu.
- Nội dung quấy rối, công kích cá nhân.

---

## 8. CHECKLIST PR

- [ ] Issue liên kết (nếu có).
- [ ] Mô tả vấn đề + cách giải.
- [ ] `cargo fmt --all --check` pass.
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` pass.
- [ ] `cargo test --workspace` pass.
- [ ] `cargo deny check` pass (nếu dependency đổi).
- [ ] Test mới cho hành vi mới/bug fix.
- [ ] Tài liệu/schema/ADR cập nhật.
- [ ] Không secret/dữ liệu cá nhân trong diff.
- [ ] Commit có sign-off.
- [ ] UI có ảnh chụp (nếu áp dụng).
- [ ] Benchmark (nếu chạm đường nóng).

---

## 9. TÀI LIỆU LIÊN QUAN

- [`AGENTS.md`](./AGENTS.md)
- [`CODING_GUIDELINES.md`](./CODING_GUIDELINES.md)
- [`TEST_PLAN.md`](./TEST_PLAN.md)
- [`ARCHITECTURE.md`](./ARCHITECTURE.md)
- [`SECURITY.md`](./SECURITY.md)
- [`CODE_OF_CONDUCT.md`](./CODE_OF_CONDUCT.md)
- [`DECISIONS/`](./DECISIONS/)
