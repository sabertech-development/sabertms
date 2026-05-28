alter table carrier_compliance add column if not exists authority_document_id uuid;
alter table carrier_compliance add column if not exists insurance_certificate_document_id uuid;
alter table carrier_compliance add column if not exists w9_document_id uuid;
alter table carrier_compliance add column if not exists carrier_agreement_document_id uuid;
alter table carrier_compliance add column if not exists hazmat_certification_document_id uuid;
