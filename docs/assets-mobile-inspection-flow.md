# Asset Mobile Inspection Flow

Asset mobile inspection flow is documented in `docs/assets-mobile-inspection-flow.md`, checked by `scripts/assets-mobile-inspection-flow-check.ps1`, stored in `asset_mobile_inspection_drafts`, and exposed on `GET /api/assets/:id/mobile-inspection-drafts`, `POST /api/assets/:id/mobile-inspection-drafts`, `PATCH /api/assets/:id/mobile-inspection-drafts/:draft_id`, and `POST /api/assets/:id/mobile-inspection-drafts/:draft_id/submit`.

The flow supports mobile-friendly inspection forms for drivers and yard users through the Asset inspector `Mobile Inspection` section and the mobile draft API. Drafts carry inspection type, driver, device id, client draft id, offline creation timestamp, last synced timestamp, checklist items, required photo keys, uploaded photo document ids, signature state, validation errors, and submission state so mobile clients can sync real field work without placeholder rows.

Offline-safe draft behavior uses `device_id` plus `client_draft_id` as the idempotent mobile key for each company and asset. `POST /api/assets/:id/mobile-inspection-drafts` creates or refreshes a local draft, `PATCH /api/assets/:id/mobile-inspection-drafts/:draft_id` updates a synced draft, and `GET /api/assets/:id/mobile-inspection-drafts` returns pending or submitted mobile drafts for reconciliation.

Required photos and required signatures are validated before submit. Missing required photo keys and absent signatures remain visible in `validation_errors`; `POST /api/assets/:id/mobile-inspection-drafts/:draft_id/submit` is rejected until required photos and signatures are present. Submitted drafts record `asset_mobile_inspection_draft_submitted`; saved drafts record `asset_mobile_inspection_draft_saved`; audit write failures surface `asset_mobile_inspection_draft_audit_failed`.

Mobile viewport coverage is required for the browser inspector rows that expose mobile-friendly inspection forms, offline-safe draft state, required photos, required signatures, submit route, and audit evidence. Production release evidence includes the mobile viewport test assertion, the route documentation gate, and the acceptance criteria gate.

This mobile inspection flow adds no IBM deployment route, adds no STLoads mutation route, adds no build step, adds no commit, and adds no git push.
