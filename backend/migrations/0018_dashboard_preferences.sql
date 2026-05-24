create table if not exists dashboard_preferences (
    user_id uuid not null unique references users(id) on delete cascade,
    company_name text,
    layout jsonb not null default '[]'::jsonb,
    density text,
    columns jsonb not null default '[]'::jsonb,
    open_sections jsonb not null default '[]'::jsonb,
    inspector_width_px integer,
    inspector_pinned boolean,
    inspector_collapsed boolean,
    active_layout_id text,
    saved_layouts jsonb not null default '[]'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists dashboard_preferences_company_name_idx
    on dashboard_preferences(company_name);
