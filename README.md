# LibraRust

Ứng dụng desktop quản lý thư viện số và tri thức: Rust-first, local-first, offline-first, dành cho Windows 10/11 x64.

- Quản lý **Work → Edition → Digital Asset**, không coi mỗi PDF là một cuốn sách.
- PDF reader, tìm kiếm toàn văn tiếng Việt (có dấu/không dấu), OCR, quản lý chất lượng số hóa.
- AI **BYOK** tùy chọn, không gửi dữ liệu mặc định.
- **Community Edition:** miễn phí, mã nguồn mở, không feature gating, không telemetry.
- Giấy phép: **Apache-2.0**.

## Trạng thái

| Giai đoạn | Trạng thái |
|---|---|
| Phase 0 — tài liệu thiết kế | Hoàn thành bản nháp trong [`TaiLieu/`](./TaiLieu/) |
| Phase 1 — desktop foundation | Đang triển khai: workspace, domain, blob store, SQLite migration, CLI `init`/`doctor` |

Bộ tài liệu đầy đủ bắt đầu tại [`TaiLieu/README.md`](./TaiLieu/README.md). Trước khi đóng góp, đọc [`TaiLieu/CONTRIBUTING.md`](./TaiLieu/CONTRIBUTING.md) và [`TaiLieu/AGENTS.md`](./TaiLieu/AGENTS.md) nếu dùng AI agent.

## Cấu trúc repository

```text
.
├── Cargo.toml                 # workspace
├── crates/
│   ├── lr-domain/             # entity, value object, bất biến (không I/O)
│   ├── lr-application/        # port trait, use case, lỗi ứng dụng
│   ├── lr-platform/           # paths, config, logging, clock, manifest
│   ├── lr-store-sqlite/       # SQLx pool, migration runner
│   ├── lr-files/              # content-addressed blob store
│   ├── lr-jobs/               # trạng thái job, state machine
│   └── ...                    # pdf, ocr, search, ai, export, api, plugins, ui
├── apps/
│   ├── librarust-cli/         # CLI (init, doctor, info)
│   └── librarust-desktop/     # desktop shell (Dioxus ở bước tiếp theo)
├── migrations/                # SQLx forward-only migrations
├── TaiLieu/                   # tài liệu thiết kế
└── .github/                   # CI, issue/PR template
```

## Yêu cầu

- Windows 10 22H2 / 11 x64.
- Rust **1.98** (pin bởi `rust-toolchain.toml`).
- **MSVC Build Tools 2022** (khuyến nghị, dùng cho CI và release).
- WebView2 Runtime (có sẵn trên Windows 10/11).

Nếu máy không có MSVC và không thể cài (ví dụ không có quyền admin), có thể dùng host GNU cho phát triển cục bộ:

```powershell
rustup toolchain install 1.98.0-x86_64-pc-windows-gnu --profile minimal --component rustfmt --component clippy
rustup default 1.98.0-x86_64-pc-windows-gnu

# SQLite bundled cần C compiler: tải WinLibs GCC portable vào .tools\winlibs
# (xem TaiLieu/CONTRIBUTING.md §2.2.1), rồi nạp môi trường:
. .\scripts\dev-env.ps1
cargo build --workspace
```

CI và bản phát hành vẫn build bằng MSVC. Không trộn artifact giữa hai target.

## Bắt đầu

```powershell
cargo build --workspace
cargo test --workspace
cargo run -p librarust-cli -- --help
```

Tạo thư viện thử:

```powershell
cargo run -p librarust-cli -- init D:\LibraRustLibrary
cargo run -p librarust-cli -- doctor --library D:\LibraRustLibrary
cargo run -p librarust-cli -- info --library D:\LibraRustLibrary
```

Kết quả `init`:

```text
D:\LibraRustLibrary\
├── library.json
├── library.db
├── originals/
├── derived/
├── index/
├── cache/
├── trash/
├── backups/
├── logs/
├── plugins/
└── ai/
```

## Kiểm tra chất lượng

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Tài liệu

- [`TaiLieu/README.md`](./TaiLieu/README.md) — mục lục và quy ước.
- [`TaiLieu/PRODUCT_REQUIREMENTS.md`](./TaiLieu/PRODUCT_REQUIREMENTS.md) — phạm vi, yêu cầu, tiêu chí MVP.
- [`TaiLieu/ARCHITECTURE.md`](./TaiLieu/ARCHITECTURE.md) — kiến trúc và workspace crate.
- [`TaiLieu/DATA_MODEL.md`](./TaiLieu/DATA_MODEL.md) — schema SQLite.
- [`TaiLieu/DECISIONS/`](./TaiLieu/DECISIONS/) — 10 ADR đã chốt.

## Giấy phép

Apache License 2.0. Xem [`LICENSE`](./LICENSE) và [`NOTICE`](./NOTICE).
