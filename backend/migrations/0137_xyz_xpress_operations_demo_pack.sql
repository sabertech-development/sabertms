begin;

-- Production no-op.
-- Earlier builds used this migration to seed an account-scoped XYZ XPRESS LTD
-- demo pack. Operations panels are now production-only, so fresh databases must
-- not receive demo loads, customers, carriers, locations, tasks, tenders,
-- documents, invoices, templates, dashboard layouts, or browser-visible rows.
--
-- Existing databases that already ran the original migration are cleaned by
-- 0152_remove_xyz_xpress_operations_demo_pack.sql.

commit;
