-- Asset compliance update workflow backing PUT /api/assets/:id/compliance.

alter table asset_compliance_summaries
    add column if not exists registration_document_id uuid references documents(id) on delete set null,
    add column if not exists annual_inspection_document_id uuid references documents(id) on delete set null,
    add column if not exists insurance_document_id uuid references documents(id) on delete set null,
    add column if not exists lease_agreement_document_id uuid references documents(id) on delete set null,
    add column if not exists ifta_document_id uuid references documents(id) on delete set null,
    add column if not exists permits_document_id uuid references documents(id) on delete set null,
    add column if not exists hazmat_cert_document_id uuid references documents(id) on delete set null,
    add column if not exists reefer_calibration_document_id uuid references documents(id) on delete set null,
    add column if not exists temperature_validation_document_id uuid references documents(id) on delete set null,
    add column if not exists tire_brake_inspection_document_id uuid references documents(id) on delete set null;

create index if not exists asset_compliance_summary_company_registration_document_idx
    on asset_compliance_summaries (company_name, registration_document_id)
    where registration_document_id is not null;

create index if not exists asset_compliance_summary_company_inspection_document_idx
    on asset_compliance_summaries (company_name, annual_inspection_document_id)
    where annual_inspection_document_id is not null;

create index if not exists asset_compliance_summary_company_insurance_document_idx
    on asset_compliance_summaries (company_name, insurance_document_id)
    where insurance_document_id is not null;

create index if not exists asset_compliance_summary_company_hazmat_document_idx
    on asset_compliance_summaries (company_name, hazmat_cert_document_id)
    where hazmat_cert_document_id is not null;
