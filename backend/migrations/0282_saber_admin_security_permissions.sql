insert into role_permissions (role_id, permission)
select roles.id, permissions.permission
from roles
join (
    values
        ('sabertech.admin.access'),
        ('sabertech.audit.read'),
        ('sabertech.leads.read'),
        ('sabertech.leads.update'),
        ('sabertech.leads.export'),
        ('sabertech.impersonation'),
        ('sabertech.suppression'),
        ('sabertech.system_health')
) as permissions(permission) on true
where roles.name = 'search_admin'
on conflict do nothing;
