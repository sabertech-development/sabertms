# Asset Inspection Checklist Templates

Asset inspection checklist templates are documented in `docs/assets-inspection-checklist-templates.md` as the production contract for reusable Asset inspection checklist setup. This document adds no IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Scope

- Create inspection templates by asset type scope, terminal scope, jurisdiction scope, or customer requirement scope.
- Store required checklist items with pass/fail fields, photo required rules, and notes required rules.
- Version every template through `template version` and `supersedes_template_id` evidence.
- Audit template changes with before and after snapshots.

## Routes

| Route | Purpose | Permission |
| --- | --- | --- |
| `GET /api/assets/inspection-templates` | Lists active checklist templates filtered by asset type, terminal, jurisdiction, or customer requirement. | `assets.read` |
| `POST /api/assets/inspection-templates` | Creates a scoped inspection checklist template with required checklist items. | `assets.maintenance` |
| `PATCH /api/assets/inspection-templates/:template_id` | Revises a template, increments the template version, and preserves supersession evidence. | `assets.maintenance` |

## Data Contract

Templates are stored in `asset_inspection_checklist_templates` and represented by `AssetInspectionChecklistTemplateRecord`, `AssetInspectionChecklistTemplateView`, and `AssetInspectionChecklistTemplateMutationRequest`. Validation uses `validate_asset_inspection_checklist_template_request`.

Each template must include at least one scope: asset type scope, terminal scope, jurisdiction scope, or customer requirement scope. Each required checklist item must have a label, `required = true`, `response_type = pass_fail`, a photo required boolean, and a notes required boolean.

## Audit

Audit uses `asset_inspection_checklist_template_audit_event`, operation `asset_inspection_checklist_template_updated`, route `PATCH /api/assets/inspection-templates/:template_id`, before and after template snapshots, required checklist items, scope evidence, reason, and correlation id. Audit failures return stable code `asset_inspection_checklist_template_audit_failed`.

## Verification

Run `scripts/assets-inspection-checklist-templates-check.ps1` before marking inspection checklist templates production ready. Passing output is `Assets inspection checklist templates contract passed.`
