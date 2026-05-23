create table if not exists roles (
    id uuid primary key,
    name text not null unique,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table if not exists user_roles (
    user_id uuid not null references users(id) on delete cascade,
    role_id uuid not null references roles(id) on delete cascade,
    created_at timestamptz not null default now(),
    primary key (user_id, role_id)
);

create table if not exists role_permissions (
    role_id uuid not null references roles(id) on delete cascade,
    permission text not null,
    created_at timestamptz not null default now(),
    primary key (role_id, permission)
);

insert into roles (id, name)
values
    ('00000000-0000-0000-0000-000000000101', 'search_operator'),
    ('00000000-0000-0000-0000-000000000102', 'search_accounting'),
    ('00000000-0000-0000-0000-000000000103', 'search_admin')
on conflict (name) do nothing;

insert into role_permissions (role_id, permission)
select roles.id, permissions.permission
from roles
join (
    values
        ('search_operator', 'search.read'),
        ('search_operator', 'search.loads'),
        ('search_operator', 'search.network'),
        ('search_operator', 'search.documents'),
        ('search_accounting', 'search.read'),
        ('search_accounting', 'search.accounting'),
        ('search_admin', 'search.read'),
        ('search_admin', 'search.loads'),
        ('search_admin', 'search.network'),
        ('search_admin', 'search.documents'),
        ('search_admin', 'search.accounting'),
        ('search_admin', 'search.admin')
) as permissions(role_name, permission) on permissions.role_name = roles.name
on conflict (role_id, permission) do nothing;

insert into user_roles (user_id, role_id)
select users.id, roles.id
from users
join roles on roles.name = 'search_admin'
where not exists (
    select 1
    from user_roles
    where user_roles.user_id = users.id
)
on conflict (user_id, role_id) do nothing;

create index if not exists user_roles_role_id_idx on user_roles(role_id);
create index if not exists role_permissions_permission_idx on role_permissions(permission);
