insert into role_permissions (role_id, permission)
select roles.id, permissions.permission
from roles
join (
    values
        ('search_operator', 'documents.view'),
        ('search_operator', 'documents.upload'),
        ('search_operator', 'documents.preview'),
        ('search_operator', 'documents.download'),
        ('search_operator', 'documents.approve'),
        ('search_operator', 'documents.reject'),
        ('search_operator', 'documents.ocr'),
        ('search_operator', 'documents.link'),
        ('search_accounting', 'documents.view'),
        ('search_accounting', 'documents.export'),
        ('search_admin', 'documents.view'),
        ('search_admin', 'documents.upload'),
        ('search_admin', 'documents.preview'),
        ('search_admin', 'documents.download'),
        ('search_admin', 'documents.approve'),
        ('search_admin', 'documents.reject'),
        ('search_admin', 'documents.delete'),
        ('search_admin', 'documents.archive'),
        ('search_admin', 'documents.restore'),
        ('search_admin', 'documents.purge'),
        ('search_admin', 'documents.ocr'),
        ('search_admin', 'documents.link'),
        ('search_admin', 'documents.export'),
        ('search_admin', 'documents.admin')
) as permissions(role_name, permission) on permissions.role_name = roles.name
on conflict (role_id, permission) do nothing;
