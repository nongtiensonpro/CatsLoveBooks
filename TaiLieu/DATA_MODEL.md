# DATA MODEL — LIBRARUST

**Phiên bản:** 0.1  
**Trạng thái:** Draft — Phase 0  
**Cập nhật:** 2026-12-13  
**Database:** SQLite 3.4x/3.5x (WAL), truy cập qua SQLx 0.9  
**Tài liệu liên quan:** [`ARCHITECTURE.md`](./ARCHITECTURE.md), [`MODULES.md`](./MODULES.md), ADR-0002, ADR-0009

---

## 1. NGUYÊN TẮC DỮ LIỆU

1. **SQLite là nguồn sự thật** cho metadata, quan hệ, trạng thái job và audit.
2. **File gốc là nguồn sự thật** cho nội dung tài liệu; không lưu PDF trong BLOB.
3. **Search index và derived asset không phải nguồn sự thật**; luôn rebuild được.
4. **Work → Edition → Digital Asset** là phân cấp bắt buộc.
5. **Blob bất biến**, định danh bằng SHA-256; Digital Asset trỏ tới Blob.
6. **Không sửa file gốc**; mọi thay đổi là derived hoặc metadata.
7. **Xóa mềm trước, purge sau**; không xóa vật lý ngay.
8. **Audit append-only**; không UPDATE/DELETE audit event (trừ retention job).
9. **Không lưu secret** (API key, mật khẩu) trong database.
10. **Mọi thay đổi schema qua migration**; không sửa tay database người dùng.

---

## 2. QUY ƯỚC CHUNG

| Quy ước | Giá trị |
|---|---|
| ID | TEXT, UUIDv7 36 ký tự, sinh ở application |
| Thời gian | TEXT ISO-8601 UTC, `YYYY-MM-DDTHH:MM:SS.sssZ` |
| Boolean | INTEGER 0/1, có `CHECK (x IN (0,1))` |
| Enum | TEXT + `CHECK (x IN (...))` |
| JSON | TEXT + `CHECK (json_valid(x))` nếu cột bắt buộc JSON |
| Tiền | INTEGER micro-USD |
| Trang | `page_index` INTEGER 0-based |
| Khóa ngoại | Bật `PRAGMA foreign_keys = ON` trên mọi connection |
| Collation | Mặc định BINARY; tên tag dùng cột `name_norm` do app chuẩn hóa |

### 2.1. PRAGMA khuyến nghị

```sql
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
PRAGMA foreign_keys = ON;
PRAGMA busy_timeout = 5000;
PRAGMA temp_store = MEMORY;
PRAGMA wal_autocheckpoint = 1000;
```

- `synchronous=NORMAL` chấp nhận mất tối đa giao dịch cuối khi mất điện, đổi lấy tốc độ; backup/migration dùng `FULL`.
- Không dùng `PRAGMA mmap_size` quá lớn trên máy ít RAM.
- `foreign_keys` phải bật trên từng connection, không chỉ một lần.

---

## 3. ERD TỔNG QUAN

```mermaid
erDiagram
    WORK ||--o{ EDITION : "có"
    WORK }o--o{ AGENT : "work_agents"
    AGENT ||--o{ EDITION : "publisher"
    EDITION ||--o{ DIGITAL_ASSET : "có"
    BLOB ||--o{ DIGITAL_ASSET : "nội dung"
    DIGITAL_ASSET ||--o{ PAGE : "chứa"
    PAGE ||--o| PAGE_TEXT : "text"
    PAGE ||--o{ PAGE_BLOCK : "block"
    DIGITAL_ASSET ||--o{ ANNOTATION : "có"
    DIGITAL_ASSET ||--o| READING_PROGRESS : "tiến độ"
    COLLECTION ||--o{ COLLECTION_ITEM : "chứa"
    WORK ||--o{ COLLECTION_ITEM : "được chứa"
    WORK ||--o{ WORK_TAG : "gắn"
    TAG ||--o{ WORK_TAG : "gắn"
    WORK ||--o{ NOTE_LINK : "liên kết"
    NOTE ||--o{ NOTE_LINK : "liên kết"
    IMPORT_BATCH ||--o{ IMPORT_ITEM : "chứa"
    PROCESSING_JOB }o--|| DIGITAL_ASSET : "xử lý"
    AI_CONVERSATION ||--o{ AI_MESSAGE : "có"
```

---

## 4. DDL LÕI

> DDL dưới đây là mô tả chuẩn cho migration `0001_init.sql`. Khi triển khai, có thể chia thành nhiều migration nhỏ; không sửa migration đã phát hành.

### 4.1. Cấu hình và metadata thư viện

```sql
CREATE TABLE app_settings (
    key         TEXT PRIMARY KEY,
    value_json  TEXT NOT NULL CHECK (json_valid(value_json)),
    updated_at  TEXT NOT NULL
);

CREATE TABLE library_meta (
    key         TEXT PRIMARY KEY,
    value       TEXT NOT NULL
);
-- Ví dụ: ('library_id', '<uuid>'), ('schema_version', '1'),
--        ('created_at', '...'), ('app_version', '0.1.0')
```

### 4.2. Agent (tác giả, dịch giả, nhà xuất bản)

```sql
CREATE TABLE agents (
    id              TEXT PRIMARY KEY,
    kind            TEXT NOT NULL CHECK (kind IN ('person','organization')),
    display_name    TEXT NOT NULL,
    sort_name       TEXT,
    given_name      TEXT,
    family_name     TEXT,
    identifiers_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(identifiers_json)),
    notes           TEXT,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);

CREATE INDEX idx_agents_sort_name ON agents(sort_name);
CREATE INDEX idx_agents_display_name ON agents(display_name);
```

- `identifiers_json`: ORCID, VIAF, Wikidata, mã nội bộ… dạng `{"orcid":"..."}`.
- Không unique `display_name` vì có thể trùng tên; hợp nhất thủ công ở Phase 6.

### 4.3. Work

```sql
CREATE TABLE works (
    id                    TEXT PRIMARY KEY,
    title                 TEXT NOT NULL,
    subtitle              TEXT,
    sort_title            TEXT,
    original_title        TEXT,
    language_code         TEXT,                 -- BCP-47 hoặc ISO 639-1/2
    description           TEXT,
    first_publication_year INTEGER CHECK (first_publication_year BETWEEN 0 AND 9999),
    metadata_json         TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(metadata_json)),
    created_at            TEXT NOT NULL,
    updated_at            TEXT NOT NULL,
    deleted_at            TEXT
);

CREATE INDEX idx_works_title ON works(title);
CREATE INDEX idx_works_sort_title ON works(sort_title);
CREATE INDEX idx_works_deleted_at ON works(deleted_at);

CREATE TABLE work_agents (
    work_id   TEXT NOT NULL REFERENCES works(id) ON DELETE CASCADE,
    agent_id  TEXT NOT NULL REFERENCES agents(id) ON DELETE RESTRICT,
    role      TEXT NOT NULL CHECK (role IN
              ('author','editor','translator','illustrator','compiler','contributor','other')),
    position  INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (work_id, agent_id, role)
);

CREATE INDEX idx_work_agents_agent ON work_agents(agent_id);

CREATE TABLE work_relations (
    from_work_id TEXT NOT NULL REFERENCES works(id) ON DELETE CASCADE,
    to_work_id   TEXT NOT NULL REFERENCES works(id) ON DELETE CASCADE,
    kind         TEXT NOT NULL CHECK (kind IN
                 ('related','sequel','prequel','adaptation','translation','reprint')),
    note         TEXT,
    PRIMARY KEY (from_work_id, to_work_id, kind),
    CHECK (from_work_id <> to_work_id)
);
```

### 4.4. Edition

```sql
CREATE TABLE editions (
    id                  TEXT PRIMARY KEY,
    work_id             TEXT NOT NULL REFERENCES works(id) ON DELETE CASCADE,
    title               TEXT NOT NULL,
    subtitle            TEXT,
    publisher_id        TEXT REFERENCES agents(id) ON DELETE SET NULL,
    publication_year    INTEGER CHECK (publication_year BETWEEN 0 AND 9999),
    publication_date    TEXT,
    edition_statement   TEXT,
    isbn13              TEXT,
    isbn10              TEXT,
    doi                TEXT,
    language_code       TEXT,
    page_count          INTEGER CHECK (page_count IS NULL OR page_count >= 0),
    format_note         TEXT,
    metadata_json       TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(metadata_json)),
    created_at          TEXT NOT NULL,
    updated_at          TEXT NOT NULL,
    deleted_at          TEXT
);

CREATE INDEX idx_editions_work ON editions(work_id);
CREATE INDEX idx_editions_publisher ON editions(publisher_id);
CREATE INDEX idx_editions_year ON editions(publication_year);
CREATE UNIQUE INDEX uq_editions_isbn13
    ON editions(isbn13) WHERE isbn13 IS NOT NULL AND deleted_at IS NULL;
CREATE UNIQUE INDEX uq_editions_isbn10
    ON editions(isbn10) WHERE isbn10 IS NOT NULL AND deleted_at IS NULL;
CREATE INDEX idx_editions_doi ON editions(doi) WHERE doi IS NOT NULL;
```

- ISBN lưu dạng chuẩn hóa (bỏ gạch nối/khoảng trắng), chỉ chữ số (ISBN-10 có thể có `X`).
- DOI lưu lowercase, không kèm `https://doi.org/`.
- Một Edition có thể có nhiều Digital Asset.

### 4.5. Blob và Digital Asset

```sql
CREATE TABLE blobs (
    sha256      TEXT PRIMARY KEY,               -- 64 hex lowercase
    byte_size   INTEGER NOT NULL CHECK (byte_size >= 0),
    mime_type   TEXT NOT NULL,
    rel_path    TEXT NOT NULL UNIQUE,           -- originals/<aa>/<bb>/<sha256>.<ext>
    created_at  TEXT NOT NULL,
    verified_at TEXT,
    CHECK (length(sha256) = 64)
);

CREATE TABLE digital_assets (
    id                TEXT PRIMARY KEY,
    edition_id        TEXT NOT NULL REFERENCES editions(id) ON DELETE RESTRICT,
    blob_sha256       TEXT NOT NULL REFERENCES blobs(sha256) ON DELETE RESTRICT,
    kind              TEXT NOT NULL CHECK (kind IN
                      ('pdf','epub','tiff','image','other')),
    original_filename TEXT NOT NULL,
    mime_type         TEXT NOT NULL,
    byte_size         INTEGER NOT NULL CHECK (byte_size >= 0),
    page_count        INTEGER CHECK (page_count IS NULL OR page_count >= 0),
    status            TEXT NOT NULL DEFAULT 'available' CHECK (status IN
                      ('available','missing','corrupt','locked','quarantined','trashed')),
    source            TEXT,                     -- scan, download, import, unknown
    metadata_json     TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(metadata_json)),
    imported_at       TEXT NOT NULL,
    verified_at       TEXT,
    deleted_at        TEXT,
    CHECK (byte_size >= 0)
);

CREATE INDEX idx_assets_edition ON digital_assets(edition_id);
CREATE INDEX idx_assets_blob ON digital_assets(blob_sha256);
CREATE INDEX idx_assets_status ON digital_assets(status);
CREATE INDEX idx_assets_deleted ON digital_assets(deleted_at);

CREATE TABLE asset_derivatives (
    id          TEXT PRIMARY KEY,
    asset_id    TEXT NOT NULL REFERENCES digital_assets(id) ON DELETE CASCADE,
    kind        TEXT NOT NULL CHECK (kind IN
                ('text_jsonl','ocr_json','ocr_pdf','cover','thumbnail','other')),
    rel_path    TEXT NOT NULL,
    sha256      TEXT,
    byte_size   INTEGER NOT NULL DEFAULT 0 CHECK (byte_size >= 0),
    params_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(params_json)),
    created_at  TEXT NOT NULL,
    UNIQUE (asset_id, kind, rel_path)
);

CREATE INDEX idx_derivatives_asset ON asset_derivatives(asset_id, kind);
```

**Quy tắc:**
- `blobs.rel_path` do BlobStore sinh; không phụ thuộc tên gốc.
- `blobs` không UPDATE nội dung; chỉ cập nhật `verified_at`.
- `digital_assets.byte_size` phải khớp `blobs.byte_size` (CHECK ở application hoặc trigger).
- File trùng hash: tạo Digital Asset mới trỏ cùng Blob nếu người dùng xác nhận; mặc định báo duplicate.
- Khi xóa Asset: chuyển file vào `trash/`, set `status='trashed'`, `deleted_at`; purge job mới xóa vật lý.
- Blob GC chỉ xóa khi không còn Digital Asset tham chiếu và quá grace period.

### 4.6. Page và text

```sql
CREATE TABLE pages (
    asset_id            TEXT NOT NULL REFERENCES digital_assets(id) ON DELETE CASCADE,
    page_index          INTEGER NOT NULL CHECK (page_index >= 0),
    page_label          TEXT,
    printed_page_number TEXT,
    width_pt            REAL,
    height_pt           REAL,
    rotation            INTEGER NOT NULL DEFAULT 0 CHECK (rotation IN (0,90,180,270)),
    has_text_layer      INTEGER NOT NULL DEFAULT 0 CHECK (has_text_layer IN (0,1)),
    is_blank           INTEGER NOT NULL DEFAULT 0 CHECK (is_blank IN (0,1)),
    text_source         TEXT NOT NULL DEFAULT 'none' CHECK (text_source IN
                        ('none','pdf','ocr','manual','hybrid')),
    text_sha256         TEXT,
    ocr_mean_confidence REAL CHECK (ocr_mean_confidence IS NULL OR
                        (ocr_mean_confidence >= 0 AND ocr_mean_confidence <= 100)),
    perceptual_hash     TEXT,
    quality_flags_json  TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(quality_flags_json)),
    updated_at          TEXT NOT NULL,
    PRIMARY KEY (asset_id, page_index)
);

CREATE INDEX idx_pages_text_source ON pages(asset_id, text_source);
CREATE INDEX idx_pages_quality ON pages(asset_id, is_blank);

CREATE TABLE page_text (
    asset_id    TEXT NOT NULL,
    page_index  INTEGER NOT NULL,
    content     TEXT NOT NULL,
    language    TEXT,
    source      TEXT NOT NULL CHECK (source IN ('pdf','ocr','manual','hybrid')),
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    PRIMARY KEY (asset_id, page_index),
    FOREIGN KEY (asset_id, page_index)
        REFERENCES pages(asset_id, page_index) ON DELETE CASCADE
);

CREATE TABLE page_blocks (
    id          TEXT PRIMARY KEY,
    asset_id    TEXT NOT NULL,
    page_index  INTEGER NOT NULL,
    block_index INTEGER NOT NULL CHECK (block_index >= 0),
    kind        TEXT NOT NULL CHECK (kind IN ('text','image','table','other')),
    bbox_x0     REAL NOT NULL,
    bbox_y0     REAL NOT NULL,
    bbox_x1     REAL NOT NULL,
    bbox_y1     REAL NOT NULL,
    text        TEXT,
    confidence  REAL CHECK (confidence IS NULL OR (confidence >= 0 AND confidence <= 100)),
    source      TEXT NOT NULL CHECK (source IN ('pdf','ocr','manual')),
    FOREIGN KEY (asset_id, page_index)
        REFERENCES pages(asset_id, page_index) ON DELETE CASCADE,
    UNIQUE (asset_id, page_index, block_index)
);

CREATE INDEX idx_blocks_page ON page_blocks(asset_id, page_index);
```

**Quy tắc trang:**
- `page_index` 0-based, liên tục từ 0 đến `page_count - 1`; thiếu trang là lỗi integrity.
- `page_label` là chuỗi; không parse thành số nếu không chắc.
- `printed_page_number` là chuỗi người dùng/OCR xác định; có thể NULL.
- `text_source='hybrid'` khi kết hợp text layer và OCR.
- `page_text` có thể lớn; cân nhắc nén ở Phase 4 nếu DB phình. Không lưu text trong Tantivy.
- `quality_flags_json` là mảng chuỗi, ví dụ `["low_confidence","skewed"]`.

### 4.7. Collection, Tag, Subject

```sql
CREATE TABLE collections (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    description TEXT,
    parent_id   TEXT REFERENCES collections(id) ON DELETE RESTRICT,
    sort_order  INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    deleted_at  TEXT,
    CHECK (parent_id IS NULL OR parent_id <> id)
);

CREATE INDEX idx_collections_parent ON collections(parent_id);
CREATE INDEX idx_collections_name ON collections(name);

CREATE TABLE collection_items (
    collection_id TEXT NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
    work_id       TEXT NOT NULL REFERENCES works(id) ON DELETE CASCADE,
    position      INTEGER NOT NULL DEFAULT 0,
    added_at      TEXT NOT NULL,
    PRIMARY KEY (collection_id, work_id)
);

CREATE INDEX idx_collection_items_work ON collection_items(work_id);

CREATE TABLE tags (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL,
    name_norm  TEXT NOT NULL UNIQUE,            -- app: NFC + lowercase + trim
    color      TEXT,
    created_at TEXT NOT NULL
);

CREATE TABLE work_tags (
    work_id TEXT NOT NULL REFERENCES works(id) ON DELETE CASCADE,
    tag_id  TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (work_id, tag_id)
);

CREATE INDEX idx_work_tags_tag ON work_tags(tag_id);

CREATE TABLE subjects (
    id        TEXT PRIMARY KEY,
    name      TEXT NOT NULL,
    parent_id TEXT REFERENCES subjects(id) ON DELETE RESTRICT,
    code      TEXT,
    source    TEXT,
    UNIQUE (parent_id, name)
);

CREATE TABLE work_subjects (
    work_id    TEXT NOT NULL REFERENCES works(id) ON DELETE CASCADE,
    subject_id TEXT NOT NULL REFERENCES subjects(id) ON DELETE CASCADE,
    PRIMARY KEY (work_id, subject_id)
);
```

- Chu trình Collection/Subject phải được kiểm tra ở application trước khi ghi.
- `name_norm` dùng cho so trùng; không hiển thị.
- Xóa Collection còn item: `RESTRICT` để tránh mất phân loại ngoài ý muốn; UI yêu cầu chuyển item hoặc xác nhận.

### 4.8. Annotation, bookmark, reading progress

```sql
CREATE TABLE annotations (
    id            TEXT PRIMARY KEY,
    asset_id      TEXT NOT NULL REFERENCES digital_assets(id) ON DELETE CASCADE,
    page_index    INTEGER NOT NULL,
    kind          TEXT NOT NULL CHECK (kind IN
                  ('highlight','note','bookmark','drawing')),
    color         TEXT,
    rects_json    TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(rects_json)),
    selected_text TEXT,
    body_md       TEXT,
    created_at    TEXT NOT NULL,
    updated_at    TEXT NOT NULL,
    deleted_at    TEXT,
    FOREIGN KEY (asset_id, page_index)
        REFERENCES pages(asset_id, page_index) ON DELETE CASCADE
);

CREATE INDEX idx_annotations_asset_page ON annotations(asset_id, page_index);
CREATE INDEX idx_annotations_kind ON annotations(kind);
CREATE INDEX idx_annotations_deleted ON annotations(deleted_at);

CREATE TABLE reading_progress (
    asset_id        TEXT PRIMARY KEY REFERENCES digital_assets(id) ON DELETE CASCADE,
    last_page_index INTEGER NOT NULL DEFAULT 0 CHECK (last_page_index >= 0),
    scroll_y        REAL NOT NULL DEFAULT 0,
    zoom_mode       TEXT NOT NULL DEFAULT 'fit_width' CHECK (zoom_mode IN
                    ('fit_width','fit_page','custom')),
    zoom_value      REAL NOT NULL DEFAULT 1.0,
    updated_at      TEXT NOT NULL
);
```

- `rects_json`: mảng `{x0,y0,x1,y1}` theo hệ tọa độ PDF point.
- Bookmark là annotation `kind='bookmark'`, `selected_text` có thể là nhãn.
- Highlight và note có thể cùng tồn tại; note độc lập có `rects_json=[]`.

### 4.9. Note và liên kết hai chiều

```sql
CREATE TABLE notes (
    id         TEXT PRIMARY KEY,
    title      TEXT NOT NULL,
    body_md    TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE INDEX idx_notes_title ON notes(title);

CREATE TABLE note_links (
    note_id     TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    target_type TEXT NOT NULL CHECK (target_type IN
                ('work','edition','asset','page','annotation')),
    target_id   TEXT NOT NULL,
    page_index  INTEGER CHECK (page_index IS NULL OR page_index >= 0)
);

CREATE UNIQUE INDEX uq_note_links
    ON note_links(note_id, target_type, target_id, IFNULL(page_index, -1));
CREATE INDEX idx_note_links_target ON note_links(target_type, target_id);
```

- `page_index` chỉ dùng khi `target_type IN ('asset','page')`.
- Không dùng FK đa hình cho `target_id`; kiểm tra tồn tại ở application hoặc integrity job.
- SQLite không cho phép biểu thức trong `PRIMARY KEY`, nên tính duy nhất của liên kết (kể cả `NULL`) được bảo vệ bằng unique index trên `IFNULL(page_index, -1)`.

### 4.10. Import

```sql
CREATE TABLE import_batches (
    id            TEXT PRIMARY KEY,
    source_label  TEXT NOT NULL,
    status        TEXT NOT NULL CHECK (status IN
                  ('running','completed','completed_with_errors','cancelled','failed')),
    total_files   INTEGER NOT NULL DEFAULT 0,
    imported      INTEGER NOT NULL DEFAULT 0,
    duplicates    INTEGER NOT NULL DEFAULT 0,
    failed        INTEGER NOT NULL DEFAULT 0,
    skipped       INTEGER NOT NULL DEFAULT 0,
    options_json  TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(options_json)),
    error_summary TEXT,
    started_at    TEXT NOT NULL,
    finished_at   TEXT
);

CREATE TABLE import_items (
    id          TEXT PRIMARY KEY,
    batch_id    TEXT NOT NULL REFERENCES import_batches(id) ON DELETE CASCADE,
    source_path TEXT NOT NULL,
    sha256      TEXT,
    asset_id    TEXT REFERENCES digital_assets(id) ON DELETE SET NULL,
    outcome     TEXT NOT NULL CHECK (outcome IN
                ('imported','duplicate','failed','skipped','cancelled')),
    error_code  TEXT,
    error_message TEXT,
    created_at  TEXT NOT NULL
);

CREATE INDEX idx_import_items_batch ON import_items(batch_id);
CREATE INDEX idx_import_items_sha ON import_items(sha256);
```

- `source_path` có thể chứa đường dẫn người dùng; không đưa vào log công khai.
- `outcome='duplicate'` vẫn có thể có `asset_id` nếu người dùng chọn liên kết.

### 4.11. Processing job

```sql
CREATE TABLE processing_jobs (
    id            TEXT PRIMARY KEY,
    kind          TEXT NOT NULL CHECK (kind IN
                  ('import','pdf_text','ocr','thumbnail','index','embedding',
                   'export','backup','restore','integrity','gc')),
    target_type   TEXT,
    target_id     TEXT,
    state         TEXT NOT NULL DEFAULT 'queued' CHECK (state IN
                  ('queued','running','succeeded','failed','cancelled','interrupted')),
    priority      INTEGER NOT NULL DEFAULT 100,
    attempts      INTEGER NOT NULL DEFAULT 0,
    max_attempts  INTEGER NOT NULL DEFAULT 3 CHECK (max_attempts >= 1),
    progress      REAL NOT NULL DEFAULT 0 CHECK (progress >= 0 AND progress <= 100),
    payload_json  TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(payload_json)),
    result_json   TEXT CHECK (result_json IS NULL OR json_valid(result_json)),
    last_error    TEXT,
    lease_owner   TEXT,
    lease_until   TEXT,
    available_at  TEXT NOT NULL,
    created_at    TEXT NOT NULL,
    started_at    TEXT,
    finished_at   TEXT
);

CREATE INDEX idx_jobs_claim ON processing_jobs(state, available_at, priority, created_at);
CREATE INDEX idx_jobs_target ON processing_jobs(target_type, target_id);
CREATE INDEX idx_jobs_kind_state ON processing_jobs(kind, state);
```

**Claim job (SQLite ≥ 3.35, dùng `RETURNING`):**

```sql
UPDATE processing_jobs
SET state = 'running',
    attempts = attempts + 1,
    lease_owner = ?1,
    lease_until = ?2,
    started_at = COALESCE(started_at, ?3)
WHERE id = (
    SELECT id FROM processing_jobs
    WHERE state = 'queued' AND available_at <= ?3
    ORDER BY priority ASC, created_at ASC
    LIMIT 1
)
RETURNING *;
```

- Worker phải dùng transaction + kiểm tra lease.
- `priority` nhỏ hơn = quan trọng hơn (0 = interactive).
- `progress` cập nhật throttled, không ghi mỗi 1%.
- Khi app khởi động: `running` có `lease_until < now` → `interrupted`; sau đó đưa về `queued` nếu còn attempts.

### 4.12. Audit và integrity

```sql
CREATE TABLE audit_events (
    id          TEXT PRIMARY KEY,
    event_type  TEXT NOT NULL,
    entity_type TEXT,
    entity_id   TEXT,
    actor       TEXT NOT NULL DEFAULT 'local-user',
    summary     TEXT NOT NULL,
    details_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(details_json)),
    created_at  TEXT NOT NULL
);

CREATE INDEX idx_audit_created ON audit_events(created_at);
CREATE INDEX idx_audit_entity ON audit_events(entity_type, entity_id);
CREATE INDEX idx_audit_type ON audit_events(event_type);

CREATE TABLE integrity_reports (
    id           TEXT PRIMARY KEY,
    scope        TEXT NOT NULL,
    status       TEXT NOT NULL CHECK (status IN ('ok','issues','failed')),
    issues_found INTEGER NOT NULL DEFAULT 0,
    report_json  TEXT NOT NULL CHECK (json_valid(report_json)),
    started_at   TEXT NOT NULL,
    finished_at  TEXT
);

CREATE TABLE backup_runs (
    id          TEXT PRIMARY KEY,
    path        TEXT NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN ('full','metadata_only')),
    status      TEXT NOT NULL CHECK (status IN ('running','completed','failed')),
    byte_size   INTEGER,
    sha256      TEXT,
    manifest_json TEXT CHECK (manifest_json IS NULL OR json_valid(manifest_json)),
    created_at  TEXT NOT NULL,
    finished_at TEXT
);
```

**Audit event tối thiểu:**

| Event | entity | details |
|---|---|---|
| `document_imported` | asset | batch_id, sha256, source |
| `document_deleted` | asset | soft/hard, reason |
| `metadata_updated` | work/edition | changed fields |
| `ocr_completed` | asset | pages, mean_confidence, flags |
| `search_performed` | — | query_hash, result_count (không lưu query nếu nhạy cảm) |
| `ai_query_sent` | conversation | provider, model, tokens, cost (không nội dung) |
| `backup_created` | backup_run | kind, size, path_hash |
| `restore_completed` | library | documents_restored |
| `integrity_check` | report | issues_found |
| `migration_applied` | library | from_version, to_version |

- Audit không lưu nội dung tài liệu, API key, query thô nếu người dùng chọn privacy.
- Retention mặc định 90 ngày, cấu hình được; job rotate theo tháng.

### 4.13. AI

```sql
CREATE TABLE ai_providers (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN
                ('openai','anthropic','gemini','openai_compatible','ollama','llamacpp')),
    base_url    TEXT,
    model       TEXT,
    key_ref     TEXT,                           -- target trong Credential Manager
    enabled     INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0,1)),
    is_default  INTEGER NOT NULL DEFAULT 0 CHECK (is_default IN (0,1)),
    config_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(config_json)),
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);

CREATE TABLE ai_usage (
    id               TEXT PRIMARY KEY,
    provider_id      TEXT REFERENCES ai_providers(id) ON DELETE SET NULL,
    operation        TEXT NOT NULL,             -- chat, summary, embedding, compare
    model            TEXT,
    prompt_tokens    INTEGER NOT NULL DEFAULT 0,
    completion_tokens INTEGER NOT NULL DEFAULT 0,
    cached_tokens    INTEGER NOT NULL DEFAULT 0,
    cost_micros      INTEGER NOT NULL DEFAULT 0,
    currency         TEXT NOT NULL DEFAULT 'USD',
    created_at       TEXT NOT NULL
);

CREATE INDEX idx_ai_usage_created ON ai_usage(created_at);
CREATE INDEX idx_ai_usage_provider ON ai_usage(provider_id);

CREATE TABLE ai_budget (
    period       TEXT NOT NULL,                 -- YYYY-MM
    provider_id  TEXT REFERENCES ai_providers(id) ON DELETE CASCADE,
    limit_micros INTEGER NOT NULL DEFAULT 0,
    spent_micros INTEGER NOT NULL DEFAULT 0,
    updated_at   TEXT NOT NULL,
    PRIMARY KEY (period, provider_id)
);

CREATE TABLE ai_conversations (
    id          TEXT PRIMARY KEY,
    title       TEXT NOT NULL,
    provider_id TEXT REFERENCES ai_providers(id) ON DELETE SET NULL,
    scope_json  TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(scope_json)),
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    archived_at TEXT
);

CREATE TABLE ai_messages (
    id              TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES ai_conversations(id) ON DELETE CASCADE,
    role            TEXT NOT NULL CHECK (role IN ('system','user','assistant','tool')),
    content_md      TEXT NOT NULL,
    citations_json  TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(citations_json)),
    usage_json      TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(usage_json)),
    created_at      TEXT NOT NULL
);

CREATE INDEX idx_ai_messages_conversation ON ai_messages(conversation_id, created_at);

CREATE TABLE chunks (
    id            TEXT PRIMARY KEY,
    asset_id      TEXT NOT NULL REFERENCES digital_assets(id) ON DELETE CASCADE,
    page_index    INTEGER NOT NULL,
    chunk_index   INTEGER NOT NULL,
    content       TEXT NOT NULL,
    content_hash  TEXT NOT NULL,
    token_count   INTEGER,
    model         TEXT,
    created_at    TEXT NOT NULL,
    UNIQUE (asset_id, page_index, chunk_index, content_hash)
);

CREATE INDEX idx_chunks_asset ON chunks(asset_id);
CREATE INDEX idx_chunks_hash ON chunks(content_hash);
```

- Vector không nằm trong DB chính. `sqlite-vec` dùng file `ai/embeddings-<model>.db` với bảng `vec0` kích thước cố định; đổi model → rebuild.
- `ai_usage` không lưu prompt/response; chỉ token/cost.
- `ai_messages` lưu nội dung hội thoại local; có thể xóa/export.
- `key_ref` không phải key; key nằm Credential Manager.

### 4.14. Plugin

```sql
CREATE TABLE plugins (
    id             TEXT PRIMARY KEY,
    name           TEXT NOT NULL,
    version        TEXT NOT NULL,
    api_version    TEXT NOT NULL,
    rel_path       TEXT NOT NULL,
    sha256         TEXT NOT NULL,
    permissions_json TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(permissions_json)),
    enabled        INTEGER NOT NULL DEFAULT 0 CHECK (enabled IN (0,1)),
    installed_at   TEXT NOT NULL,
    last_error     TEXT
);

CREATE TABLE plugin_settings (
    plugin_id  TEXT NOT NULL REFERENCES plugins(id) ON DELETE CASCADE,
    key        TEXT NOT NULL,
    value_json TEXT NOT NULL CHECK (json_valid(value_json)),
    PRIMARY KEY (plugin_id, key)
);
```

### 4.15. Saved search (tùy chọn)

```sql
CREATE TABLE saved_searches (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL,
    query      TEXT NOT NULL,
    filters_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(filters_json)),
    created_at TEXT NOT NULL
);
```

---

## 5. INDEX VÀ HIỆU NĂNG

### 5.1. Index bắt buộc

| Bảng | Index | Mục đích |
|---|---|---|
| works | `(deleted_at)` | lọc archive |
| editions | `(work_id)` | danh sách edition |
| digital_assets | `(edition_id)`, `(blob_sha256)`, `(status)` | library, dedupe, QC |
| pages | PK `(asset_id,page_index)` | đọc trang |
| page_text | PK `(asset_id,page_index)` | snippet |
| annotations | `(asset_id,page_index)` | render annotation |
| collection_items | `(work_id)` | collection của work |
| work_tags | `(tag_id)` | lọc tag |
| import_items | `(batch_id)`, `(sha256)` | báo cáo, dedupe |
| processing_jobs | `(state,available_at,priority,created_at)` | claim job |
| audit_events | `(created_at)`, `(entity_type,entity_id)` | xem log |
| ai_usage | `(created_at)` | thống kê chi phí |

### 5.2. Query mẫu

**Đếm blob không còn tham chiếu:**

```sql
SELECT b.sha256, b.byte_size
FROM blobs b
LEFT JOIN digital_assets a ON a.blob_sha256 = b.sha256
WHERE a.id IS NULL
  AND b.created_at < ?1; -- grace period
```

**Cây collection:**

```sql
WITH RECURSIVE tree(id, name, parent_id, depth) AS (
    SELECT id, name, parent_id, 0
    FROM collections
    WHERE parent_id IS NULL AND deleted_at IS NULL
    UNION ALL
    SELECT c.id, c.name, c.parent_id, t.depth + 1
    FROM collections c
    JOIN tree t ON c.parent_id = t.id
    WHERE c.deleted_at IS NULL
)
SELECT * FROM tree ORDER BY depth, name;
```

**Trang thiếu:**

```sql
WITH RECURSIVE seq(n) AS (
    SELECT 0
    UNION ALL
    SELECT n + 1 FROM seq
    WHERE n + 1 < (SELECT page_count FROM digital_assets WHERE id = ?1)
)
SELECT n
FROM seq
LEFT JOIN pages p ON p.asset_id = ?1 AND p.page_index = n
WHERE p.page_index IS NULL;
```

> Với `page_count` hàng trăm nghìn, không dùng recursive CTE trong UI; kiểm tra theo batch hoặc dùng application loop.

**Job đang chạy quá lease:**

```sql
SELECT id, kind, lease_owner, lease_until
FROM processing_jobs
WHERE state = 'running' AND lease_until < ?1;
```

---

## 6. LƯU TRỮ FILE VÀ MAPPING

### 6.1. Blob path

```text
originals/<sha256[0..2]>/<sha256[2..4]>/<sha256>.<ext>
```

- `<ext>` lấy từ MIME/loại file, không lấy nguyên tên gốc.
- Cùng SHA-256 nhưng khác extension: dùng extension của lần import đầu; metadata lưu MIME thực.
- `blobs.rel_path` là đường dẫn tương đối từ library root; không lưu absolute path.

### 6.2. Derived path

```text
derived/text/<asset_id>.jsonl.zst
derived/ocr/<asset_id>/page-000001.json
derived/ocr_pdf/<asset_id>.pdf
derived/thumbnails/<asset_id>/cover.webp
```

- `asset_derivatives.rel_path` trỏ tới các file này.
- Render cache không nằm trong `derived`; nằm `cache/renders/` và có thể xóa.
- Text JSONL: mỗi dòng `{page_index, text, source}`; nén zstd; dùng để rebuild page_text/index nếu cần.

### 6.3. Quyền file

- Blob gốc: read-only sau khi ghi (Windows ACL hoặc thuộc tính readonly).
- Thư mục library: user hiện tại có toàn quyền; không yêu cầu admin.
- Cache/temp: xóa được bất cứ lúc nào.

---

## 7. SOFT DELETE, TRASH VÀ PURGE

### 7.1. Vòng đời

```text
Active
  → (user delete) Trashed: deleted_at set, file chuyển trash/
  → (restore) Active
  → (purge sau 30 ngày hoặc user purge) Deleted vĩnh viễn

Blob:
  → ref_count > 0: giữ
  → ref_count = 0: chờ 7 ngày
  → GC: xóa file + row
```

### 7.2. Quy tắc

- Xóa Work: soft delete Work; Edition/Asset không tự xóa ngay; UI cảnh báo.
- Xóa Edition: chỉ khi không còn Asset active hoặc người dùng xác nhận chuyển Asset.
- Xóa Asset: soft delete, chuyển blob? Không chuyển blob nếu còn Asset khác dùng; chỉ đánh dấu.
- Purge là job riêng, có audit event.
- Không purge khi backup gần nhất thất bại? Cảnh báo, không chặn tuyệt đối.

### 7.3. Retention mặc định

| Dữ liệu | Thời gian |
|---|---|
| Trash | 30 ngày |
| Blob unreferenced | 7 ngày |
| Job succeeded | 30 ngày |
| Job failed/cancelled | 90 ngày |
| Audit events | 90 ngày (cấu hình 30–365) |
| AI usage | 24 tháng |
| Log kỹ thuật | 14 ngày hoặc 10 MB × 5 |
| Cache render | LRU 512 MB |
| Integrity report | 20 báo cáo gần nhất |

---

## 8. MIGRATION

### 8.1. Quy tắc

- SQLx migrations, thư mục `migrations/`, tên `YYYYMMDDHHMM_description.sql`.
- **Forward-only**; không viết down migration. Rollback = restore snapshot.
- Mỗi migration phải chạy được trên DB trống và DB có dữ liệu mẫu.
- Trước migration: `VACUUM INTO backups/pre-migration-<version>.db`; verify file.
- Migration chạy trong transaction nếu SQLite cho phép; thao tác rebuild bảng cần quy trình riêng.
- Sau migration: `PRAGMA integrity_check`, `ANALYZE`, cập nhật `library_meta.schema_version`.
- Không sửa migration đã phát hành; tạo migration mới.

### 8.2. Quy trình

```text
1. Kiểm tra phiên bản app và schema hiện tại.
2. Nếu app cũ hơn schema → yêu cầu cập nhật app.
3. Backup snapshot + manifest.
4. Chạy migration trong transaction (nếu có thể).
5. Verify integrity + foreign keys.
6. Rebuild index nếu schema index đổi.
7. Ghi audit `migration_applied`.
8. Nếu lỗi: giữ DB cũ, khôi phục snapshot, báo lỗi kèm đường dẫn backup.
```

### 8.3. Tương thích

- App phải đọc được schema cùng major.
- Không hỗ trợ downgrade tự động; nếu người dùng cài bản cũ hơn, chặn mở thư viện và hướng dẫn backup.
- `library.json` ghi `schema_version` và `app_version`; kiểm tra trước khi mở DB.

---

## 9. BACKUP MANIFEST

```json
{
  "format": "librarust-backup",
  "format_version": 1,
  "app_version": "0.1.0",
  "schema_version": 1,
  "library_id": "019bf3a2-...",
  "created_at": "2026-12-13T08:30:00.000Z",
  "kind": "full",
  "database": {
    "path": "library.db",
    "sha256": "...",
    "byte_size": 1048576
  },
  "counts": {
    "works": 120,
    "editions": 150,
    "assets": 140,
    "pages": 52000,
    "blobs": 138
  },
  "blobs": [
    {
      "sha256": "...",
      "rel_path": "originals/ab/cd/<sha256>.pdf",
      "byte_size": 1234567,
      "mime_type": "application/pdf"
    }
  ],
  "options": {
    "include_originals": true,
    "include_derived": false,
    "encrypted": false
  }
}
```

- Không backup `cache/`, `index/`, `library.db-wal` (dùng snapshot DB).
- Backup full phải chứa mọi blob được tham chiếu; thiếu blob → backup fail.
- Restore kiểm tra:
  1. Manifest hợp lệ và `format_version` hỗ trợ.
  2. SHA-256 DB khớp.
  3. Mỗi blob có mặt và hash khớp (nếu full).
  4. `foreign_key_check` và `integrity_check`.
  5. Rebuild index.
- Restore không ghi đè thư viện đang mở; yêu cầu thư mục trống.

---

## 10. BẤT BIẾN DỮ LIỆU

Các bất biến sau phải được kiểm tra bằng test và/hoặc integrity job:

1. Mỗi Digital Asset thuộc đúng một Edition; Edition thuộc đúng một Work.
2. `digital_assets.blob_sha256` tồn tại trong `blobs`.
3. `blobs` không bị sửa nội dung sau khi tạo; `sha256` khớp file.
4. Mỗi trang `0..page_count-1` tồn tại đúng một lần trong `pages`.
5. `page_text` chỉ tồn tại khi `pages` tương ứng tồn tại.
6. `annotations.page_index` nằm trong phạm vi trang.
7. Không có Collection/Subject cycle.
8. Không có Tag trùng `name_norm`.
9. Mỗi job `running` có lease và `lease_until`; không có job mồ côi.
10. Audit event không bị sửa sau khi ghi.
11. Không có API key/secret trong bất kỳ bảng nào.
12. `page_index` lưu 0-based; không có UI/API nào trả 0-based mà không ghi rõ.

---

## 11. BACKUP, RESTORE VÀ INTEGRITY

### 11.1. Integrity check

| Phạm vi | Kiểm tra |
|---|---|
| Database | `PRAGMA integrity_check`, `foreign_key_check`, schema version |
| Blob | Tồn tại, đọc được, SHA-256 khớp, kích thước khớp |
| Page | Đủ trang, không trùng, `page_label` parse được nếu có |
| Derived | File tồn tại, có thể đọc; thiếu thì đánh dấu rebuild |
| Index | Mở được, schema version khớp; nếu không → rebuild |
| Job | Không job running quá lease, không job kẹt |
| Note link | Target tồn tại |
| AI | Key ref tồn tại trong Credential Manager (không đọc key) |

### 11.2. Kết quả

- `ok`: không vấn đề.
- `issues`: có vấn đề không nghiêm trọng; báo cáo danh sách.
- `failed`: không thể đọc DB/không thể phục hồi; đề xuất restore.
- Không tự sửa dữ liệu trong integrity check; chỉ báo cáo và gợi ý hành động.

---

## 12. TĂNG TRƯỞNG VÀ QUY MÔ

### 12.1. Ước lượng

| Thành phần | 100k trang | 1M trang |
|---|---|---|
| `pages` | ~30 MB | ~300 MB |
| `page_text` | ~300 MB – 1 GB | ~3–10 GB |
| `page_blocks` | ~1–3 GB (nếu lưu mọi word) | ~10–30 GB |
| Tantivy index | ~100–300 MB | ~1–3 GB |
| SQLite tổng | ~1–5 GB | ~15–40 GB |

Các con số chỉ để lập kế hoạch; phải đo với dữ liệu thật.

### 12.2. Biện pháp khi tăng

- Không lưu `page_blocks` cho mọi word nếu không cần; chỉ lưu block/line, word lưu khi bật QC chi tiết.
- Nén `page_text` bằng zstd nếu DB > 5 GB; chuyển sang file JSONL nén.
- Partition theo năm/collection nếu cần (Phase 8).
- `VACUUM` định kỳ sau purge lớn; không chạy thường xuyên.
- `ANALYZE` sau import lớn.
- Search index rebuild theo batch, không giữ toàn bộ trong RAM.

### 12.3. Kiểm thử quy mô

- Fixture generator tạo 100k/1M page metadata + text giả.
- Benchmark search, mở library, job claim, backup.
- Kiểm tra RAM/CPU/disk I/O; ghi kết quả vào `docs/benchmarks/`.

---

## 13. TÀI LIỆU LIÊN QUAN

- [`ARCHITECTURE.md`](./ARCHITECTURE.md) §7–9
- [`MODULES.md`](./MODULES.md)
- [`TEST_PLAN.md`](./TEST_PLAN.md)
- [`DECISIONS/ADR-0002-sqlite-sqlx.md`](./DECISIONS/ADR-0002-sqlite-sqlx.md)
- [`DECISIONS/ADR-0009-uuidv7-content-addressed-storage.md`](./DECISIONS/ADR-0009-uuidv7-content-addressed-storage.md)
