insert into role_permissions (role_id, permission)
select roles.id, permissions.permission
from roles
join (
    values
        ('search_operator', 'locations.read'),
        ('search_admin', 'locations.read'),
        ('search_admin', 'locations.create'),
        ('search_admin', 'locations.update'),
        ('search_admin', 'locations.contact'),
        ('search_admin', 'locations.contacts.sensitive'),
        ('search_admin', 'locations.hours'),
        ('search_admin', 'locations.appointment'),
        ('search_admin', 'locations.appointment.credentials'),
        ('search_admin', 'locations.access'),
        ('search_admin', 'locations.geofence'),
        ('search_admin', 'locations.coordinates'),
        ('search_admin', 'locations.restricted_instructions'),
        ('search_admin', 'locations.instructions'),
        ('search_admin', 'locations.export'),
        ('search_admin', 'locations.export.sensitive'),
        ('search_admin', 'locations.merge'),
        ('search_admin', 'locations.archive'),
        ('search_admin', 'locations.admin')
) as permissions(role_name, permission) on permissions.role_name = roles.name
on conflict (role_id, permission) do nothing;
