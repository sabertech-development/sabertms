# Asset Record Locking

Asset record locking is documented for production in this file and checked by `scripts/assets-record-locking-check.ps1`.

Implemented routes:

- `GET /api/assets/:id/record-lock`
- `PUT /api/assets/:id/record-lock`
- `GET /api/assets/:id`

The workflow stores tenant-scoped lock state in `asset_record_locks`, surfaces `Record Lock` in the Asset inspector, and covers asset profile, assignments, maintenance, compliance, documents, telematics profile, and holds. Updates detect concurrent edits with `lock_version`, warn operators before overwriting newer data through `warning_message`, preserve both versions with `preserved_version`, and audit `asset_record_lock_updated`.

Stable errors include `asset_record_lock_section_required`, `asset_record_lock_section_invalid`, `asset_record_lock_version_required`, `asset_record_lock_version_invalid`, `asset_record_lock_locked_by_required`, `asset_record_lock_lock_reason_required`, `asset_record_lock_preserve_required`, `asset_record_lock_preserved_version_required`, `asset_record_lock_reason_required`, `asset_record_lock_query_failed`, `asset_record_lock_update_failed`, and `asset_record_lock_audit_failed`.

This record locking work adds no IBM deployment route, adds no STLoads mutation route, adds no build step, adds no commit, and adds no git push.
