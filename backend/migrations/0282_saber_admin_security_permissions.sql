insert into roles (id, name)
values ('00000000-0000-0000-0000-000000000104', 'sabertech_admin')
on conflict (name) do nothing;

insert into role_permissions (role_id, permission)
select roles.id, permissions.permission
from roles
join (
    values
        ('sabertech.admin.access'),
        ('sabertech.leads.read'),
        ('sabertech.leads.update'),
        ('sabertech.leads.export'),
        ('sabertech.impersonation'),
        ('sabertech.suppression'),
        ('sabertech.system_health')
) as permissions(permission) on true
where roles.name = 'sabertech_admin'
on conflict do nothing;

insert into user_roles (user_id, role_id)
select users.id, roles.id
from users
join roles on roles.name = 'sabertech_admin'
where users.email = 'admin'
on conflict do nothing;
