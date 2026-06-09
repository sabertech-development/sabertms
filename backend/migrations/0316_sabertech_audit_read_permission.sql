insert into role_permissions (role_id, permission)
select roles.id, permissions.permission
from roles
join (
    values
        ('sabertech.audit.read')
) as permissions(permission) on true
where roles.name in ('sabertech_admin', 'search_admin')
on conflict do nothing;
