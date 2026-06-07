alter table users
add column if not exists company_name text,
add column if not exists phone text,
add column if not exists trial_expires_at timestamptz;

insert into users (id, email, display_name, password_hash, disabled, company_name)
values (
    '00000000-0000-0000-0000-000000000001',
    'admin',
    'Developer Admin',
    '$argon2id$v=19$m=19456,t=2,p=1$disableddeveloperadmin$invaliddeveloperadminhash',
    true,
    'Saber TMS Development'
)
on conflict (email) do update
set display_name = excluded.display_name,
    company_name = excluded.company_name,
    updated_at = now();

insert into user_roles (user_id, role_id)
select users.id, roles.id
from users
join roles on roles.name = 'search_admin'
where users.email = 'admin'
on conflict (user_id, role_id) do nothing;
