-- LTL role permission provisioning for production order workflows.
-- Rollback: capture role_permissions rows for ltl.orders.* and user_roles assignments
-- before removing only the seeded permissions/roles introduced here.
-- Risk: additive role/permission grants; no tenant order, load board, Operations, or STLoads data is rewritten.

insert into roles (id, name)
values
    ('00000000-0000-0000-0000-000000000401', 'ltl_readonly'),
    ('00000000-0000-0000-0000-000000000402', 'ltl_operator'),
    ('00000000-0000-0000-0000-000000000403', 'ltl_dispatcher'),
    ('00000000-0000-0000-0000-000000000404', 'ltl_accounting'),
    ('00000000-0000-0000-0000-000000000405', 'ltl_claims'),
    ('00000000-0000-0000-0000-000000000406', 'ltl_integration'),
    ('00000000-0000-0000-0000-000000000407', 'ltl_admin')
on conflict (name) do nothing;

insert into role_permissions (role_id, permission)
select roles.id, permissions.permission
from roles
join (
    values
        ('ltl_readonly', 'ltl.orders.view'),
        ('ltl_readonly', 'ltl.orders.customer_visibility'),
        ('ltl_readonly', 'ltl.orders.audit'),

        ('ltl_operator', 'ltl.orders.view'),
        ('ltl_operator', 'ltl.orders.create'),
        ('ltl_operator', 'ltl.orders.edit'),
        ('ltl_operator', 'ltl.orders.rate'),
        ('ltl_operator', 'ltl.orders.select_carrier'),
        ('ltl_operator', 'ltl.orders.appointments'),
        ('ltl_operator', 'ltl.orders.documents'),
        ('ltl_operator', 'ltl.orders.tracking'),
        ('ltl_operator', 'ltl.orders.customer_visibility'),
        ('ltl_operator', 'ltl.orders.notifications'),
        ('ltl_operator', 'ltl.orders.export'),

        ('ltl_dispatcher', 'ltl.orders.view'),
        ('ltl_dispatcher', 'ltl.orders.edit'),
        ('ltl_dispatcher', 'ltl.orders.replay'),
        ('ltl_dispatcher', 'ltl.orders.rate'),
        ('ltl_dispatcher', 'ltl.orders.select_carrier'),
        ('ltl_dispatcher', 'ltl.orders.tender'),
        ('ltl_dispatcher', 'ltl.orders.appointments'),
        ('ltl_dispatcher', 'ltl.orders.documents'),
        ('ltl_dispatcher', 'ltl.orders.tracking'),
        ('ltl_dispatcher', 'ltl.orders.cancel'),
        ('ltl_dispatcher', 'ltl.orders.provider_operations'),
        ('ltl_dispatcher', 'ltl.orders.customer_visibility'),
        ('ltl_dispatcher', 'ltl.orders.notifications'),
        ('ltl_dispatcher', 'ltl.orders.import'),
        ('ltl_dispatcher', 'ltl.orders.export'),
        ('ltl_dispatcher', 'ltl.orders.audit'),

        ('ltl_accounting', 'ltl.orders.view'),
        ('ltl_accounting', 'ltl.orders.documents'),
        ('ltl_accounting', 'ltl.orders.billing'),
        ('ltl_accounting', 'ltl.orders.claims'),
        ('ltl_accounting', 'ltl.orders.export'),
        ('ltl_accounting', 'ltl.orders.audit'),
        ('ltl_accounting', 'ltl.orders.accounting_audit'),
        ('ltl_accounting', 'ltl.orders.dispute_management'),
        ('ltl_accounting', 'ltl.orders.closeout'),

        ('ltl_claims', 'ltl.orders.view'),
        ('ltl_claims', 'ltl.orders.documents'),
        ('ltl_claims', 'ltl.orders.tracking'),
        ('ltl_claims', 'ltl.orders.claims'),
        ('ltl_claims', 'ltl.orders.exceptions'),
        ('ltl_claims', 'ltl.orders.customer_visibility'),
        ('ltl_claims', 'ltl.orders.notifications'),
        ('ltl_claims', 'ltl.orders.export'),
        ('ltl_claims', 'ltl.orders.audit'),

        ('ltl_integration', 'ltl.orders.view'),
        ('ltl_integration', 'ltl.orders.rate'),
        ('ltl_integration', 'ltl.orders.tender'),
        ('ltl_integration', 'ltl.orders.documents'),
        ('ltl_integration', 'ltl.orders.tracking'),
        ('ltl_integration', 'ltl.orders.notifications'),
        ('ltl_integration', 'ltl.orders.import'),
        ('ltl_integration', 'ltl.orders.provider_operations'),
        ('ltl_integration', 'ltl.orders.audit'),

        ('ltl_admin', 'ltl.orders.view'),
        ('ltl_admin', 'ltl.orders.create'),
        ('ltl_admin', 'ltl.orders.edit'),
        ('ltl_admin', 'ltl.orders.replay'),
        ('ltl_admin', 'ltl.orders.rate'),
        ('ltl_admin', 'ltl.orders.select_carrier'),
        ('ltl_admin', 'ltl.orders.tender'),
        ('ltl_admin', 'ltl.orders.appointments'),
        ('ltl_admin', 'ltl.orders.documents'),
        ('ltl_admin', 'ltl.orders.tracking'),
        ('ltl_admin', 'ltl.orders.billing'),
        ('ltl_admin', 'ltl.orders.claims'),
        ('ltl_admin', 'ltl.orders.exceptions'),
        ('ltl_admin', 'ltl.orders.customer_visibility'),
        ('ltl_admin', 'ltl.orders.notifications'),
        ('ltl_admin', 'ltl.orders.import'),
        ('ltl_admin', 'ltl.orders.export'),
        ('ltl_admin', 'ltl.orders.audit'),
        ('ltl_admin', 'ltl.orders.cancel'),
        ('ltl_admin', 'ltl.orders.provider_operations'),
        ('ltl_admin', 'ltl.orders.accounting_audit'),
        ('ltl_admin', 'ltl.orders.dispute_management'),
        ('ltl_admin', 'ltl.orders.closeout'),
        ('ltl_admin', 'ltl.orders.admin')
) as permissions(role_name, permission) on permissions.role_name = roles.name
on conflict (role_id, permission) do nothing;

create index if not exists role_permissions_ltl_permission_idx
    on role_permissions(permission)
    where permission like 'ltl.orders.%';
