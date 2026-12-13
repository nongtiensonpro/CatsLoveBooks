# UI/UX SPEC — LIBRARUST

**Phiên bản:** 0.1  
**Trạng thái:** Draft — Phase 0  
**Cập nhật:** 2026-12-13  
**Nền tảng:** Dioxus Desktop 0.7 + WebView2, Windows 10/11  
**Tài liệu liên quan:** [`PRODUCT_REQUIREMENTS.md`](./PRODUCT_REQUIREMENTS.md), [`ARCHITECTURE.md`](./ARCHITECTURE.md), [`MODULES.md`](./MODULES.md)

---

## 1. NGUYÊN TẮC THIẾT KẾ

1. **Thư viện là trung tâm:** mọi màn hình xoay quanh tìm, mở, đọc, tổ chức tài liệu.
2. **Ít ma sát:** thao tác phổ biến trong 1–3 click hoặc có phím tắt.
3. **Không giấu trạng thái:** loading, tiến độ, lỗi, hủy phải rõ.
4. **Không phá dữ liệu:** hành động nguy hiểm cần xác nhận, có undo/restore.
5. **Tiếng Việt là công dân hạng nhất:** font, dấu, tìm kiếm, thông báo.
6. **Nhất quán:** cùng component, cùng spacing, cùng cách hiển thị lỗi.
7. **Truy cập được:** keyboard, focus, contrast, screen reader.
8. **Nhanh:** UI phản hồi < 100 ms; tác vụ nặng chạy nền.

---

## 2. CẤU TRÚC ĐIỀU HƯỚNG

### 2.1. Layout chính

```text
┌──────────────────────────────────────────────────────────────┐
│ Top Bar: Library selector · Global search (Ctrl+K) · Actions │
├────────────┬─────────────────────────────────────────────────┤
│ Sidebar    │ Content                                         │
│ Dashboard  │                                                 │
│ Library    │                                                 │
│ Collections│                                                 │
│ Search     │                                                 │
│ Import     │                                                 │
│ Jobs       │                                                 │
│ OCR QC     │                                                 │
│ Assistant  │                                                 │
│ Settings   │                                                 │
└────────────┴─────────────────────────────────────────────────┘
```

- Sidebar thu gọn được; trạng thái lưu theo người dùng.
- Top bar luôn có search; command palette `Ctrl+K`.
- Content có breadcrumb khi đi sâu.

### 2.2. Screen map

| Route | Màn hình | Phase |
|---|---|---|
| `/` | Dashboard | 1 |
| `/library` | Library browser (grid/table) | 2 |
| `/works/:id` | Work detail | 2 |
| `/editions/:id` | Edition detail | 2 |
| `/assets/:id` | Asset detail | 2 |
| `/reader/:assetId/:page?` | PDF Reader | 3 |
| `/collections` | Collections | 2 |
| `/collections/:id` | Collection detail | 2 |
| `/search` | Search results | 4 |
| `/import` | Import wizard | 2 |
| `/jobs` | Job center | 1 |
| `/ocr-qc` | OCR Quality Control | 5 |
| `/assistant` | AI Assistant | 7 |
| `/notes` | Notes | 6 |
| `/notes/:id` | Note editor | 6 |
| `/settings` | Settings | 1 |
| `/admin/logs` | Audit log | 6 |
| `/admin/storage` | Storage/integrity | 6 |
| `/plugins` | Plugins | 8 |
| `/doctor` | Diagnostics | 1/6 |

---

## 3. LUỒNG CHÍNH

### 3.1. First run

1. Chào mừng + giải thích offline/privacy.
2. Chọn **Tạo thư viện mới** hoặc **Mở thư viện có sẵn**.
3. Chọn thư mục; kiểm tra quyền ghi/dung lượng.
4. Tạo DB + thư mục; chạy doctor nhẹ.
5. Vào Dashboard với hướng dẫn import.

**Không** yêu cầu account, email, telemetry.

### 3.2. Import

1. Kéo-thả hoặc chọn file/folder.
2. Hiển thị danh sách, loại file, dung lượng, trạng thái hash.
3. Chọn đích: Work/Edition có sẵn, tạo mới, hoặc để trống.
4. Tùy chọn: OCR nếu scan, tạo thumbnail, index ngay.
5. Chạy job; hiển thị progress tổng + từng file.
6. Kết quả: imported/duplicate/failed; action “Xem lỗi”, “Mở thư viện”.

### 3.3. Search

1. `Ctrl+K` mở command palette.
2. Gõ query; debounce 150–250 ms; hiển thị kết quả gần đây.
3. Kết quả nhóm theo Work; snippet highlight; filter chip.
4. Enter mở kết quả đầu; click mở đúng trang.
5. Có thể lưu query (Phase 6).

### 3.4. Đọc PDF

1. Mở từ Library/Search.
2. Sidebar thumbnail; toolbar page/zoom/search.
3. Phím tắt: `←/→` chuyển trang, `+/-` zoom, `Ctrl+F` tìm trong tài liệu, `B` bookmark.
4. Annotation overlay; panel ghi chú bên phải.
5. Tự lưu progress sau 500 ms idle.

### 3.5. OCR QC

1. Danh sách tài liệu có cờ; filter theo loại cờ.
2. Chọn tài liệu → xem trang lỗi, ảnh + text + confidence.
3. Hành động: chấp nhận, đánh dấu đã xem, chạy lại OCR, sửa text (Phase 6).
4. Không tự xóa trang.

### 3.6. AI Assistant

1. Chọn phạm vi: tài liệu hiện tại / collection / toàn thư viện.
2. Hiển thị provider/model, ước tính token/chi phí.
3. Xác nhận gửi dữ liệu (nếu chưa allow).
4. Stream câu trả lời; citation chip.
5. Click citation mở PDF đúng trang; lưu hội thoại local.

---

## 4. DESIGN SYSTEM

### 4.1. Token

```text
Spacing:  4, 8, 12, 16, 24, 32, 48, 64
Radius:   4 (small), 8 (medium), 12 (large), 999 (pill)
Font:     "Segoe UI", "Inter", "Noto Sans", system-ui, sans-serif
Mono:     "Cascadia Code", "JetBrains Mono", monospace
Base:     14px body, 16px comfortable, 12px caption
Line:     1.5 body, 1.3 heading
```

### 4.2. Màu

| Token | Light | Dark | Dùng |
|---|---|---|---|
| `bg` | `#FFFFFF` | `#121417` | Nền chính |
| `surface` | `#F7F8FA` | `#1A1D21` | Card/sidebar |
| `border` | `#E3E6EA` | `#2A2F36` | Viền |
| `text` | `#1B1F24` | `#E6E8EB` | Chữ chính |
| `text-muted` | `#5B6470` | `#9AA4B2` | Chữ phụ |
| `primary` | `#2F6FEB` | `#5B8DEF` | Action chính |
| `success` | `#1F7A4D` | `#3DBB7A` | Thành công |
| `warning` | `#9A6700` | `#E0B341` | Cảnh báo |
| `danger` | `#B42318` | `#F97066` | Lỗi/xóa |
| `highlight` | `#FFF2A8` | `#5C4B00` | Search/annotation |

- Không hard-code màu trong component; dùng token.
- Contrast tối thiểu 4.5:1 cho text thường, 3:1 cho text lớn/viền quan trọng.
- High contrast mode dùng token riêng.

### 4.3. Typography tiếng Việt

- Font phải hỗ trợ đầy đủ dấu: `ă â ê ô ơ ư đ` và tổ hợp.
- Không dùng font chỉ hỗ trợ Latin cơ bản.
- Line-height ≥ 1.5 cho body để dấu không chạm dòng.
- Không cắt title bằng `…` quá sớm; cho phép 2 dòng + tooltip.
- Số trang/dữ liệu dùng tabular numbers nếu font hỗ trợ.

### 4.4. Component inventory

| Component | Trạng thái | Ghi chú |
|---|---|---|
| Button (primary/secondary/ghost/danger) | Phase 1 | loading, disabled, icon |
| Input/Textarea/Search | Phase 1 | clear, error, helper |
| Select/Combobox | Phase 1 | keyboard, virtualized nếu dài |
| Checkbox/Radio/Switch | Phase 1 | label, description |
| Table | Phase 1 | sort, resize, sticky header, virtual |
| Grid/Card | Phase 2 | cover, title, metadata |
| Modal/Drawer | Phase 1 | focus trap, Escape |
| Toast/Notification | Phase 1 | aria-live, action |
| Progress/Spinner/Skeleton | Phase 1 | determinate/indeterminate |
| Empty/Error state | Phase 1 | action, chi tiết |
| Tabs/Segmented | Phase 2 | keyboard |
| Tooltip/Popover | Phase 1 | delay, accessible |
| Command palette | Phase 1 | search, recent, shortcuts |
| PDF toolbar | Phase 3 | page, zoom, search |
| Annotation overlay | Phase 6 | highlight/note |
| Citation chip | Phase 7 | mở đúng trang |
| Job item | Phase 1 | progress, cancel, retry |

---

## 5. TRẠNG THÁI UI

Mọi màn hình có dữ liệu phải xử lý:

1. **Loading** — skeleton hoặc spinner; không nhảy layout.
2. **Empty** — giải thích + action (Import, tạo Work, xóa filter).
3. **Error** — message tiếng Việt, mã lỗi, action (retry, mở log, doctor).
4. **Partial** — một số job lỗi; hiển thị banner, không chặn toàn bộ.
5. **Offline** — không có banner nếu offline là bình thường; chỉ báo khi AI/provider cần mạng.
6. **Disabled** — giải thích lý do qua tooltip/helper.
7. **Success** — toast ngắn; không modal chặn nếu không cần.

---

## 6. ACCESSIBILITY

- Tất cả action có thể dùng keyboard; tab order hợp lý.
- Focus ring rõ, không bị `outline: none` vô tội vạ.
- Modal focus trap; Escape đóng; trả focus về trigger.
- Icon-only button có `aria-label`.
- Progress/error có `aria-live="polite"`.
- Form có label, error id, `aria-describedby`.
- Không dùng màu làm tín hiệu duy nhất (kèm icon/text).
- Hỗ trợ zoom 200% không vỡ layout.
- Tôn trọng `prefers-reduced-motion`.
- Screen reader: heading hierarchy, landmark, table header.
- Mục tiêu: WCAG 2.2 AA cho các thành phần webview; ghi rõ phần chưa đạt.

---

## 7. PHÍM TẮT

| Phím | Hành động |
|---|---|
| `Ctrl+K` | Command palette / search |
| `Ctrl+O` | Mở thư viện |
| `Ctrl+I` | Import |
| `Ctrl+,` | Settings |
| `Ctrl+F` | Tìm trong tài liệu |
| `Ctrl+Shift+F` | Tìm toàn thư viện |
| `←` / `→` | Trang trước/sau (reader) |
| `PageUp/PageDown` | Cuộn trang |
| `+` / `-` | Zoom |
| `0` | Fit width |
| `1` | 100% |
| `B` | Bookmark |
| `H` | Highlight (khi có selection) |
| `N` | Note |
| `Esc` | Đóng modal/clear search |
| `F1` | Trợ giúp phím tắt |

- Không chiếm phím khi focus trong input.
- Phím tắt cấu hình được (Phase 6).

---

## 8. MICROCOPY

### 8.1. Giọng điệu

- Ngắn gọn, rõ, không đổ lỗi người dùng.
- Dùng “bạn” hoặc câu trung tính; tránh “quý khách”.
- Lỗi nói **cái gì** + **làm gì tiếp**.

### 8.2. Mẫu

| Tình huống | Copy |
|---|---|
| Empty library | “Thư viện chưa có tài liệu. Kéo PDF vào đây hoặc chọn Import.” |
| Duplicate | “File này đã có trong thư viện. Mở tài liệu hiện có hay vẫn thêm bản mới?” |
| PDF locked | “PDF được bảo vệ bằng mật khẩu. Hãy mở bằng phần mềm khác để bỏ mật khẩu rồi import lại.” |
| OCR low quality | “Trang này có độ tin cậy thấp. Kiểm tra lại trước khi dùng cho tìm kiếm.” |
| AI no key | “Chưa cấu hình nhà cung cấp AI. Bạn vẫn có thể dùng thư viện, tìm kiếm và OCR.” |
| Budget exceeded | “Đã đạt giới hạn chi phí tháng này. Tăng ngân sách trong Settings hoặc đổi sang mô hình local.” |
| Import failed | “Không import được 3 file. Xem chi tiết để biết lý do.” |
| Backup success | “Đã sao lưu 1.240 tài liệu vào <path>.” |

- Không hiển thị stack trace cho người dùng; có nút “Sao chép chi tiết”.
- Không dùng “Oops!”, “Something went wrong” đơn điệu.

---

## 9. HIỆU NĂNG UI

| Chỉ số | Mục tiêu |
|---|---|
| Route transition | < 100 ms |
| Search input phản hồi | < 50 ms (debounce 150–250 ms) |
| Grid 10k item | cuộn 60 fps, DOM hữu hạn |
| PDF page switch | < 150 ms P95 |
| Modal mở | < 100 ms |
| Progress update | 5–10 Hz, không gây re-render toàn app |
| Ảnh thumbnail | lazy, placeholder, không layout shift |

- Dùng virtualization cho table/grid/thumbnail.
- Không render toàn bộ kết quả search; phân trang/virtual.
- Không base64 ảnh lớn.
- Prefetch trang ±2; hủy khi chuyển nhanh.
- Cache view model ngắn nếu cần.

---

## 10. RESPONSIVE VÀ WINDOW

- Kích thước tối thiểu: 1024×720.
- Sidebar tự thu gọn < 1200 px.
- Panel ghi chú có thể đóng; reader ưu tiên nội dung.
- Hỗ trợ multi-monitor, DPI 100–200%.
- Không yêu cầu fullscreen.
- Trạng thái cửa sổ/kích thước cột lưu lại.

---

## 11. DARK MODE VÀ THEME

- Light/dark/system; mặc định system.
- Chuyển theme không reload app.
- Ảnh PDF không bị đảo màu; chỉ UI đổi.
- Annotation highlight giữ màu đọc được trên cả hai theme.
- High contrast riêng, không chỉ đảo màu.

---

## 12. CHECKLIST THIẾT KẾ MÀN HÌNH MỚI

1. Mục tiêu người dùng và entry point.
2. Trạng thái loading/empty/error/partial.
3. Keyboard flow và focus.
4. Copy tiếng Việt + i18n key.
5. Component tái sử dụng, không tạo mới nếu không cần.
6. Token màu/spacing/typography.
7. Hành động nguy hiểm có xác nhận/undo.
8. Hiệu năng với dữ liệu lớn.
9. Ảnh hưởng screen reader.
10. Test trên 100%/150% DPI và dark mode.

---

## 13. TÀI LIỆU LIÊN QUAN

- [`PRODUCT_REQUIREMENTS.md`](./PRODUCT_REQUIREMENTS.md)
- [`ARCHITECTURE.md`](./ARCHITECTURE.md)
- [`MODULES.md`](./MODULES.md) §15
- [`TEST_PLAN.md`](./TEST_PLAN.md) §7
