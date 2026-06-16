create table if not exists task_shift_handoff_notes (
    id uuid primary key,
    company_name text not null,
    task_id uuid not null references tasks(id) on delete cascade,
    note text not null,
    visibility text not null default 'team',
    next_safe_action text,
    created_by_user_id uuid not null references users(id),
    created_at timestamptz not null default now(),
    constraint task_shift_handoff_notes_visibility_check
        check (visibility in ('team', 'supervisor', 'restricted')),
    constraint task_shift_handoff_notes_note_not_blank
        check (length(trim(note)) > 0 and length(note) <= 2000),
    constraint task_shift_handoff_notes_next_safe_action_length
        check (next_safe_action is null or length(next_safe_action) <= 500)
);

create index if not exists task_shift_handoff_notes_company_task_created_idx
    on task_shift_handoff_notes(company_name, task_id, created_at desc);

create index if not exists task_shift_handoff_notes_company_created_idx
    on task_shift_handoff_notes(company_name, created_at desc);
