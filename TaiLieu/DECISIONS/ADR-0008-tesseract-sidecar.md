# ADR-0008 — TESSERACT 5 SIDECAR CHO OCR

- **Trạng thái:** Proposed
- **Ngày:** 2026-12-13
- **Liên quan:** `ARCHITECTURE.md` §11, `MODULES.md` M6, `TEST_PLAN.md` §9.1

## Bối cảnh

Cần OCR tiếng Việt + Anh cho PDF scan. Các lựa chọn:

- Tesseract 5, gọi qua CLI sidecar.
- Tesseract 5, nhúng qua `tesseract-rs`/FFI.
- OCRmyPDF (bao gồm Tesseract).
- PaddleOCR/ONNX (Python/ONNX runtime).
- Cloud OCR (Google Vision, Azure) — trái privacy/offline.
- EasyOCR (Python).

Ràng buộc: offline, Windows, đóng gói được, license phù hợp, chất lượng tiếng Việt chấp nhận, không kéo Python runtime.

## Quyết định

1. Dùng **Tesseract 5.5.x** làm engine OCR chính.
2. MVP gọi **Tesseract CLI như sidecar process**, không nhúng FFI:
   - Render trang 300 DPI → PNG.
   - `tesseract.exe --tessdata-dir <dir> -l vie+eng --oem 1 --psm 3`.
   - Xuất TSV + hOCR; parse word/block/bbox/confidence.
3. Đóng gói `tesseract.exe`, DLL phụ thuộc, `tessdata_fast` cho `vie` + `eng`.
4. Cho phép cấu hình đường dẫn Tesseract ngoài; auto-detect bundled/system.
5. Giới hạn 1–2 process đồng thời; timeout mỗi trang 120 s; kill process tree khi cancel/timeout.
6. `tesseract-rs`/FFI được đánh giá lại sau MVP nếu sidecar có overhead quá lớn.

## Hệ quả

### Tích cực

- Cô lập crash/leak của Tesseract khỏi app chính.
- Dễ kill khi cancel/timeout (process tree).
- Không cần build native phức tạp; DLL/EXE đóng gói theo license.
- Dễ thay phiên bản/tessdata mà không rebuild app.
- Debug dễ: chạy CLI thủ công với cùng input.
- Tesseract Apache-2.0; tessdata có license riêng cần kèm.

### Tiêu cực / rủi ro

- Overhead spawn process mỗi trang (thường nhỏ so với thời gian OCR).
- Quản lý temp file, encoding, đường dẫn có dấu cách/Unicode.
- Cần đóng gói đúng DLL runtime (VC++ runtime, leptonica, v.v.).
- Chất lượng tiếng Việt phụ thuộc tessdata; `fast` nhanh nhưng kém hơn `best`.
- Không xử lý tốt chữ viết tay/bảng phức tạp.
- Bảo mật: không shell-interpolate; dùng `Command::arg`.

### Trung tính

- Cần đo CER/WER trước khi chốt `fast` vs `best`.
- Cần bộ fixture OCR có ground truth.

## Các lựa chọn thay thế

| Lựa chọn | Ưu | Nhược | Kết luận |
|---|---|---|---|
| Tesseract FFI | Nhanh, ít overhead | Crash/leak ảnh hưởng app; build native | Đánh giá sau |
| OCRmyPDF | Pipeline sẵn | Kéo Python/qpdf, nặng | Không chọn MVP |
| PaddleOCR | Chất lượng tốt | Python/ONNX runtime, size lớn | Không chọn MVP |
| Cloud OCR | Chất lượng cao | Privacy, chi phí, online | Không chọn |
| EasyOCR | Đa ngôn ngữ | Python, chậm CPU | Không chọn |

## Quy tắc kèm theo

- `--oem 1` (LSTM), `--psm 3` mặc định; retry PSM 6/4 nếu kết quả rỗng.
- Tiền xử lý: grayscale, deskew, threshold; lưu tham số vào `params_json`.
- Lưu `engine_version`, `tessdata` variant, DPI, PSM vào kết quả để tái lập.
- Không tự xóa/sửa trang; QC flag + người dùng xác nhận.
- Không dùng OCRmyPDF trong MVP.
- tessdata `best` tải riêng tùy chọn, không bắt buộc trong installer.

## Điều kiện xem xét lại

- Spike S4 cho thấy CER vượt ngưỡng chấp nhận.
- Overhead spawn process > 20% tổng thời gian OCR.
- Cần OCR bảng/biểu mẫu/chữ viết tay.
- Có engine Rust-native đủ tốt (ví dụ tích hợp ONNX) và license phù hợp.

## Tham khảo

- https://tesseract-ocr.github.io/
- https://github.com/tesseract-ocr/tessdata
- https://github.com/tesseract-ocr/tessdata_fast
- https://crates.io/crates/tesseract-rs
- https://ocr-d.de/en/gt-guidelines/trans/ceguidelines.html
