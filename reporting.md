# Reporting Enterprise Production Readiness Tasks

> **For agentic workers:** REQUIRED SUB-SKILL: Use `superpowers:subagent-driven-development` or `superpowers:executing-plans` to complete these tasks one at a time. Keep checkboxes updated as work lands.

**Goal:** Bring the `/reporting` finance reporting workspace from route-backed scaffold to enterprise production readiness.

**Architecture:** Reporting must become a first-class finance workspace with an operable frontend, authoritative backend report definitions, durable run lifecycle, real exports, mandatory audit, governance controls, and release evidence. Backend APIs remain the source of truth for authentication, company scope, permissions, CSRF, idempotency, redaction, audit, and stable errors.

**Tech Stack:** Rust backend with Axum, SQLx, PostgreSQL migrations, Rust/Leptos frontend, PowerShell readiness gates, Playwright E2E, Cargo tests.

---

## Current Gaps To Close

- [ ] Reporting UI only renders the shared `FeaturePage` shell and does not let an operator choose a report, enter required filters, run a report, inspect a run, or export a run.
- [ ] Backend report snapshots use placeholder formulas based on row counts instead of finance-grade source data.
- [ ] XLSX and PDF exports are advertised but are not real XLSX/PDF files.
- [ ] Idempotency replay uses unrestricted redaction state.
- [ ] Reporting lacks smoke tests, reconciliation evidence, and production acceptance gates.

---

## Files Expected To Change

- `frontend/src/pages/reporting.rs`: replace the generic page shell with a real reporting workspace.
- `frontend/src/page_frame.rs`: remove reporting-specific expectations from the generic feature page if no longer needed.
- `backend/src/api/finance_reports.rs`: implement authoritative report execution, run lifecycle, export behavior, audit enforcement, stable errors, pagination, and redaction fixes.
- `backend/src/domain/reporting.rs`: define report contracts, stable errors, metric definitions, source lineage, export formats, and redaction policy.
- `backend/src/api/permissions.rs`: confirm least-privilege reporting permission constants and role mapping.
- `backend/migrations/0290_finance_reporting_workspace.sql`: preserve existing table.
- `backend/migrations/04xx_finance_reporting_hardening.sql`: add reporting hardening constraints and lifecycle metadata.
- `docs/finance-reporting-production-readiness.md`: create production readiness runbook and acceptance criteria.
- `docs/finance-reporting-metric-dictionary.md`: create report metric/source dictionary.
- `docs/finance-reporting-role-matrix.md`: create role and permission matrix.
- `docs/finance-reporting-post-deploy-smoke.md`: create deployed smoke procedure.
- `scripts/finance-reporting-production-ready-check.ps1`: create static readiness gate.
- `scripts/finance-reporting-post-deploy-smoke.ps1`: create live smoke gate.
- `e2e/reporting_smoke.spec.ts`: create browser smoke for run and export workflow.
- `apiroutes.md`: update route contract when API, error, export, or evidence behavior changes.
- `docs/migration-rollback-classification.md`: add rollback guidance for the hardening migration.
- `docs/migration-manifest.sha256`: refresh after migration changes.

## Completion Definition

Reporting is enterprise production ready only when all of the following are true:

- [ ] Operators can run and export reports from `/reporting` without using raw API calls.
- [ ] Every report uses authoritative, documented source data.
- [ ] Every advertised export format is a valid file of that format.
- [ ] Every export has mandatory audit evidence.
- [ ] Every restricted field is redacted consistently across UI, API, history, replay, and export.
- [ ] Cross-company access is blocked by tests.
- [ ] Reporting run storage has lifecycle, retention, legal hold, and rollback documentation.
- [ ] Dedicated reporting docs and scripts pass.
- [ ] Browser smoke passes on desktop, tablet, and mobile.
- [ ] Backend and frontend reporting tests pass.
- [ ] Release evidence includes owner signoff and no unresolved reporting blockers.

---

## UI/UX Cleanup Tasks
