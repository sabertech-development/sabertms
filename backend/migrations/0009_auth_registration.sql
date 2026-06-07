alter table users
add column if not exists company_name text,
add column if not exists phone text,
add column if not exists trial_expires_at timestamptz;

insert into users (id, email, display_name, password_hash, disabled, company_name)
values (
    '00000000-0000-0000-0000-000000000001',
    'admin',
    'Saber Tech Admin',
    '$argon2id$v=19$m=19456,t=2,p=1$disableddeveloperadmin$invaliddeveloperadminhash',
    true,
    'Saber Tech Internal'
)
on conflict (email) do update
set display_name = excluded.display_name,
    company_name = excluded.company_name,
    disabled = true,
    updated_at = now();
