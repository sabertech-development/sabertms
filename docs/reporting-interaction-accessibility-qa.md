# Reporting Interaction Accessibility QA

Scope: browser route `/reporting`.

Required interaction coverage:

- Keyboard report selection: catalog search, category filter, favorite, and Select to run are reachable by tab order with visible focus inherited from existing controls.
- Date shortcuts and required dates: Today, This Week, This Month, Last 30 Days, Quarter, and Year To Date are native buttons; Date from and Date to expose required state, accessible descriptions, and inline validation.
- Filter controls: Customer, Carrier, Load Status, Mode, Office / Team, Archived, and support-only Advanced JSON filters use labels or explicit accessible names.
- Run and export actions: Run Report, Export Selected, per-run Export, Review, and Rerun are native buttons with disabled states that fail closed.
- Saved presets: Save Preset, Apply preset, and Delete preset have accessible names; Delete remains disabled for presets not owned by the current user.
- Async announcements: run readiness and feedback messages use polite live regions.
- Empty and incomplete states: catalog, presets, run history, export unavailable, denied, incomplete dates, failed, expired, retained, and export-ready states expose readable text without relying on color alone.
- Reduced motion and zoom: Reporting uses no route-specific animation and responsive rules collapse metadata below the work area on narrow widths.

Manual QA status: static readiness evidence added; browser/device smoke remains part of final production acceptance.
