alter table search_audit_log add column if not exists route text not null default '';
alter table search_audit_log add column if not exists operation text not null default 'search';
alter table search_audit_log add column if not exists result_type text;
alter table search_audit_log add column if not exists record_id text;
alter table search_audit_log add column if not exists source text not null default 'saber_tms';
alter table search_audit_log add column if not exists success boolean not null default true;
alter table search_audit_log add column if not exists correlation_id text;

create index if not exists search_audit_log_operation_created_idx on search_audit_log(operation, created_at desc);
create index if not exists search_audit_log_record_idx on search_audit_log(result_type, record_id);
create index if not exists search_audit_log_correlation_id_idx on search_audit_log(correlation_id);
