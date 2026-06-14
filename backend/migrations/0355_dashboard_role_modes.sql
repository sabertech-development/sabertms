alter table dashboard_preferences
    add column if not exists selected_mode text;

create index if not exists dashboard_preferences_selected_mode_idx
    on dashboard_preferences(selected_mode);
