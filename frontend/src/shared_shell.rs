#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SharedShellPatternContract {
    pub name: &'static str,
    pub class_name: &'static str,
    pub operator_purpose: &'static str,
    pub accessibility_contract: &'static str,
    pub responsive_contract: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ActionFeedbackState {
    pub token: &'static str,
    pub class_name: &'static str,
    pub operator_copy: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DensityMode {
    Compact,
    Standard,
}

impl DensityMode {
    pub fn class_name(self) -> &'static str {
        match self {
            Self::Compact => "enterprise-density-compact",
            Self::Standard => "enterprise-density-standard",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Standard => "Standard",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EmptyStateContract {
    pub kind: &'static str,
    pub message: &'static str,
    pub layout_contract: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SalesReadyPolishContract {
    pub area: &'static str,
    pub class_name: &'static str,
    pub operator_copy: &'static str,
    pub boundary: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VisualVerificationContract {
    pub check: &'static str,
    pub class_name: &'static str,
    pub evidence: &'static str,
}

pub fn shared_shell_pattern_contracts() -> Vec<SharedShellPatternContract> {
    vec![
        SharedShellPatternContract {
            name: "CommandHeader",
            class_name: "enterprise-command-header",
            operator_purpose: "Route title, status eyebrow, one primary action, and compact secondary actions.",
            accessibility_contract: "Expose the route heading once and keep command buttons keyboard reachable.",
            responsive_contract: "Actions wrap into a compact row without covering the product rail or route content.",
        },
        SharedShellPatternContract {
            name: "StatusStrip",
            class_name: "enterprise-status-strip",
            operator_purpose: "Compact equal-height route health and work counts.",
            accessibility_contract: "Use text labels with readable metric values and no color-only meaning.",
            responsive_contract: "Cells scroll or wrap predictably without changing the table or inspector width.",
        },
        SharedShellPatternContract {
            name: "SavedViewTabs",
            class_name: "enterprise-saved-view-tabs",
            operator_purpose: "Route-owned work-state views such as My Work, Blocked, Late Risk, and Manager Review.",
            accessibility_contract: "Use tab or button semantics with visible selected state and focus.",
            responsive_contract: "Tabs can horizontally scroll inside their own row without full-page overflow.",
        },
        SharedShellPatternContract {
            name: "FilterBar",
            class_name: "enterprise-filter-bar",
            operator_purpose: "Dense search, filters, clear controls, and active filter chips.",
            accessibility_contract: "Each control needs a visible label or accessible name and clear reset behavior.",
            responsive_contract: "Controls wrap in stable tracks and chips do not resize the table unexpectedly.",
        },
        SharedShellPatternContract {
            name: "DensityControl",
            class_name: "enterprise-density-control",
            operator_purpose: "Compact and standard scanning modes for repeated operator work.",
            accessibility_contract: "Expose current density with pressed state and accessible button labels.",
            responsive_contract: "Density changes must not clip text, icons, focus rings, or validation messages.",
        },
        SharedShellPatternContract {
            name: "WorkTable",
            class_name: "enterprise-work-table",
            operator_purpose: "Sticky-header table with constrained columns, row hover, and selected row state.",
            accessibility_contract: "Use table structure, focusable row actions, and non-color selected indicators.",
            responsive_contract: "Horizontal overflow stays inside the table region instead of the whole page.",
        },
        SharedShellPatternContract {
            name: "RightInspector",
            class_name: "enterprise-right-inspector",
            operator_purpose: "Selected-record details, safe actions, related records, activity, audit, and support details.",
            accessibility_contract: "Inspector has a label, stable heading, and reachable actions after table selection.",
            responsive_contract: "Dock on desktop and become a sheet or stacked detail surface on narrow widths.",
        },
        SharedShellPatternContract {
            name: "EmptyState",
            class_name: "enterprise-empty-state",
            operator_purpose: "Compact loading, empty, no-results, degraded, denied, and failed route states.",
            accessibility_contract: "Announce status changes where useful without inventing rows or hiding controls.",
            responsive_contract: "Preserve expected route surface height so panels do not collapse during loading.",
        },
        SharedShellPatternContract {
            name: "SupportDetails",
            class_name: "enterprise-support-details",
            operator_purpose: "Collapsed operator-safe support or governance detail for explicit review.",
            accessibility_contract: "Use summary/detail semantics or labelled toggle controls.",
            responsive_contract: "Can move into the inspector or sheet without covering core actions.",
        },
        SharedShellPatternContract {
            name: "ActionFeedback",
            class_name: "enterprise-action-feedback",
            operator_purpose: "Shared clicked, pending, saved, failed, retry, blocked, and validation feedback.",
            accessibility_contract: "Feedback appears near the action and uses status semantics for important changes.",
            responsive_contract: "Messages wrap within their context and replace related feedback instead of stacking noise.",
        },
        SharedShellPatternContract {
            name: "ModalDialog",
            class_name: "enterprise-modal-dialog",
            operator_purpose: "Focused confirmations, bulk reviews, and short secondary decisions.",
            accessibility_contract: "Dialog needs an accessible label, escape handling where safe, focus trap, and focus restore.",
            responsive_contract: "Width is constrained and never covers the rail restore affordance unnecessarily.",
        },
        SharedShellPatternContract {
            name: "DrawerSheet",
            class_name: "enterprise-drawer-sheet",
            operator_purpose: "Narrow-width inspector, support detail, or contextual record surface.",
            accessibility_contract: "Sheet needs an accessible label, close control, and safe focus order.",
            responsive_contract: "Docked inspectors convert to sheets when horizontal space is constrained.",
        },
        SharedShellPatternContract {
            name: "SubmitBar",
            class_name: "enterprise-submit-bar",
            operator_purpose: "Form readiness, save draft, submit, disabled reason, and remaining requirements.",
            accessibility_contract: "Keep disabled reasons visible or accessible and prevent duplicate submit.",
            responsive_contract: "Sticky placement must not cover focused inputs or validation messages.",
        },
        SharedShellPatternContract {
            name: "RailToggle",
            class_name: "enterprise-rail-toggle",
            operator_purpose: "Shared product rail collapse, expand, hide, and restore affordance.",
            accessibility_contract: "Buttons have accessible names, visible focus, and preserve active-route context.",
            responsive_contract: "Rail movement must not create horizontal page scroll or overlap work surfaces.",
        },
    ]
}

pub fn action_feedback_states() -> Vec<ActionFeedbackState> {
    vec![
        ActionFeedbackState {
            token: "clicked",
            class_name: "enterprise-action-feedback-clicked",
            operator_copy: "Action selected.",
        },
        ActionFeedbackState {
            token: "pending",
            class_name: "enterprise-action-feedback-pending",
            operator_copy: "Working.",
        },
        ActionFeedbackState {
            token: "saved",
            class_name: "enterprise-action-feedback-saved",
            operator_copy: "Saved.",
        },
        ActionFeedbackState {
            token: "failed",
            class_name: "enterprise-action-feedback-failed",
            operator_copy: "Could not complete. Try again.",
        },
        ActionFeedbackState {
            token: "retry",
            class_name: "enterprise-action-feedback-retry",
            operator_copy: "Retry available.",
        },
        ActionFeedbackState {
            token: "blocked",
            class_name: "enterprise-action-feedback-blocked",
            operator_copy: "Blocked until requirements are complete.",
        },
        ActionFeedbackState {
            token: "validation",
            class_name: "enterprise-action-feedback-validation",
            operator_copy: "Review required fields.",
        },
    ]
}

pub fn empty_state_contracts() -> Vec<EmptyStateContract> {
    vec![
        EmptyStateContract {
            kind: "loading",
            message: "Loading current work.",
            layout_contract:
                "Keep the command header, filters, table frame, and inspector frame visible.",
        },
        EmptyStateContract {
            kind: "empty",
            message: "No current work yet.",
            layout_contract:
                "Show the normal surface with a compact next safe action when one exists.",
        },
        EmptyStateContract {
            kind: "no-results",
            message: "No matching results.",
            layout_contract: "Keep filters editable and active chips visible.",
        },
        EmptyStateContract {
            kind: "degraded",
            message: "Some details are temporarily unavailable.",
            layout_contract: "Preserve usable rows and pause only affected actions.",
        },
        EmptyStateContract {
            kind: "denied",
            message: "This workspace is not available for your account.",
            layout_contract:
                "Keep route orientation visible and avoid showing restricted controls.",
        },
        EmptyStateContract {
            kind: "failed",
            message: "This view could not be refreshed.",
            layout_contract:
                "Keep existing context visible and show a retry-safe action when supported.",
        },
    ]
}

pub fn sales_ready_polish_contracts() -> Vec<SalesReadyPolishContract> {
    vec![
        SalesReadyPolishContract {
            area: "first-run states",
            class_name: "phase6-first-run-state",
            operator_copy: "No records yet.",
            boundary: "Never invent customer, carrier, load, document, or shipment rows.",
        },
        SalesReadyPolishContract {
            area: "demo-workspace isolation",
            class_name: "phase6-demo-isolation",
            operator_copy: "Demo data is isolated to approved demo workspaces.",
            boundary: "Normal tenants must never receive fake or sample operating data.",
        },
        SalesReadyPolishContract {
            area: "product naming",
            class_name: "phase6-product-naming",
            operator_copy: "Saber TMS",
            boundary: "Normal operators should not see feature-library, debug, route, or deployment copy.",
        },
        SalesReadyPolishContract {
            area: "freight microcopy",
            class_name: "phase6-freight-copy",
            operator_copy: "Pickup, delivery, lane, customer, carrier, documents, tracking, and billing.",
            boundary: "Use freight language instead of database or provider payload language.",
        },
        SalesReadyPolishContract {
            area: "detail-route orientation",
            class_name: "phase6-detail-orientation",
            operator_copy: "Overview, related records, documents, activity, and audit.",
            boundary: "Detail routes need clear title, section navigation, and return context.",
        },
        SalesReadyPolishContract {
            area: "locked and unavailable treatment",
            class_name: "phase6-locked-state",
            operator_copy: "Not available in this workspace.",
            boundary: "Unavailable controls need operator-safe reasons without raw permission names.",
        },
        SalesReadyPolishContract {
            area: "data trust indicators",
            class_name: "phase6-data-trust",
            operator_copy: "Last refreshed.",
            boundary: "Show freshness, route-backed state, or degraded state without exposing internals.",
        },
        SalesReadyPolishContract {
            area: "paper export styling",
            class_name: "phase6-paper-export",
            operator_copy: "Paper export.",
            boundary: "Printed and exported surfaces use paper styling, not dark app chrome.",
        },
        SalesReadyPolishContract {
            area: "golden buyer workflow",
            class_name: "phase6-golden-buyer-workflow",
            operator_copy: "Create load, select customer, define lane, assign carrier, collect documents, track, and bill.",
            boundary: "Workflow copy must describe existing routes only and must not fabricate backend behavior.",
        },
    ]
}

pub fn visual_verification_contracts() -> Vec<VisualVerificationContract> {
    vec![
        VisualVerificationContract {
            check: "visual viewport",
            class_name: "phase7-visual-check",
            evidence: "1440, 1280, 900, and 640 viewport coverage.",
        },
        VisualVerificationContract {
            check: "accessibility",
            class_name: "phase7-accessibility-check",
            evidence: "Keyboard reachability, visible focus, labels, and route orientation.",
        },
        VisualVerificationContract {
            check: "no-overlap",
            class_name: "phase7-no-overlap-check",
            evidence: "Tables, inspectors, forms, top command, and rail avoid overlapping.",
        },
        VisualVerificationContract {
            check: "raw-copy",
            class_name: "phase7-raw-copy-check",
            evidence: "Normal operators do not see API routes, SQL, provider payloads, debug copy, or deployment copy.",
        },
        VisualVerificationContract {
            check: "form-field",
            class_name: "phase7-form-field-check",
            evidence: "Labels, hints, validation, disabled reasons, and submit readiness are visible.",
        },
        VisualVerificationContract {
            check: "modal-drawer",
            class_name: "phase7-modal-drawer-check",
            evidence: "Modals and sheets have labels, escape/focus behavior, and constrained widths.",
        },
        VisualVerificationContract {
            check: "density",
            class_name: "phase7-density-check",
            evidence: "Compact and standard modes do not clip text, controls, or focus rings.",
        },
        VisualVerificationContract {
            check: "feedback",
            class_name: "phase7-feedback-check",
            evidence: "Clicked, pending, saved, failed, retry, blocked, and validation feedback are placed near actions.",
        },
        VisualVerificationContract {
            check: "performance",
            class_name: "phase7-performance-check",
            evidence: "Large work surfaces constrain overflow and avoid page-wide horizontal scrolling.",
        },
        VisualVerificationContract {
            check: "sales-demo",
            class_name: "phase7-sales-demo-check",
            evidence: "Sparse workspaces, unavailable states, and buyer workflow copy remain sales-ready without fake data.",
        },
        VisualVerificationContract {
            check: "route-safety",
            class_name: "phase7-route-safety-check",
            evidence: "Visual changes preserve route-backed data, tenant boundaries, permissions, and STLoads boundaries.",
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase2_shared_shell_contract_lists_required_patterns() {
        let patterns = shared_shell_pattern_contracts();
        let names: Vec<_> = patterns.iter().map(|pattern| pattern.name).collect();

        for required in [
            "CommandHeader",
            "StatusStrip",
            "SavedViewTabs",
            "FilterBar",
            "DensityControl",
            "WorkTable",
            "RightInspector",
            "EmptyState",
            "SupportDetails",
            "ActionFeedback",
            "ModalDialog",
            "DrawerSheet",
            "SubmitBar",
            "RailToggle",
        ] {
            assert!(
                names.contains(&required),
                "Phase 2 shared shell inventory missing {required}"
            );
        }

        for pattern in patterns {
            assert!(
                pattern.class_name.starts_with("enterprise-"),
                "{} must use the shared enterprise class namespace",
                pattern.name
            );
            assert!(
                !pattern.operator_purpose.contains("/api/")
                    && !pattern.operator_purpose.contains("debug")
                    && !pattern.operator_purpose.contains("feature library"),
                "{} leaked implementation copy",
                pattern.name
            );
            assert!(
                !pattern.accessibility_contract.trim().is_empty(),
                "{} missing accessibility contract",
                pattern.name
            );
            assert!(
                !pattern.responsive_contract.trim().is_empty(),
                "{} missing responsive contract",
                pattern.name
            );
        }
    }

    #[test]
    fn phase2_shared_shell_css_defines_required_surfaces_and_responsive_behavior() {
        let styles = include_str!("../styles.css");

        for required in [
            ".enterprise-route-shell",
            ".enterprise-command-header",
            ".enterprise-status-strip",
            ".enterprise-saved-view-tabs",
            ".enterprise-filter-bar",
            ".enterprise-density-control",
            ".enterprise-work-table-region",
            ".enterprise-work-table",
            ".enterprise-right-inspector",
            ".enterprise-empty-state",
            ".enterprise-support-details",
            ".enterprise-action-feedback",
            ".enterprise-modal-backdrop",
            ".enterprise-modal-dialog",
            ".enterprise-drawer-sheet",
            ".enterprise-submit-bar",
            "@media (max-width: 1100px)",
            "@media (max-width: 760px)",
            "overflow-x: auto",
            "position: sticky",
        ] {
            assert!(
                styles.contains(required),
                "missing shared shell CSS {required}"
            );
        }

        for token in [
            "var(--ops-border-quiet)",
            "var(--ops-border-strong)",
            "var(--ops-panel-bg)",
            "var(--ops-control-bg)",
            "var(--ops-table-header-bg)",
            "var(--ops-table-row-height)",
            "var(--ops-focus-ring-contrast)",
        ] {
            assert!(
                styles.contains(token),
                "shared shell CSS must reuse existing ops token {token}"
            );
        }
    }

    #[test]
    fn phase2_shared_shell_feedback_density_and_empty_states_are_operator_safe() {
        let feedback_states: Vec<_> = action_feedback_states()
            .iter()
            .map(|state| state.token)
            .collect();
        assert_eq!(
            feedback_states,
            vec![
                "clicked",
                "pending",
                "saved",
                "failed",
                "retry",
                "blocked",
                "validation"
            ]
        );

        assert_eq!(
            DensityMode::Compact.class_name(),
            "enterprise-density-compact"
        );
        assert_eq!(
            DensityMode::Standard.class_name(),
            "enterprise-density-standard"
        );

        for state in empty_state_contracts() {
            assert!(
                !state.message.contains("/api/")
                    && !state.message.contains("SQL")
                    && !state.message.contains("stack trace")
                    && !state.message.contains("provider payload"),
                "{} empty-state copy leaked internals",
                state.kind
            );
            assert!(
                !state.layout_contract.trim().is_empty(),
                "{} empty-state contract must preserve layout",
                state.kind
            );
        }
    }

    #[test]
    fn phase5_route_alignment_inventory_covers_primary_route_groups() {
        let route_groups = [
            (
                "loads",
                "phase5-loads-route",
                include_str!("pages/loads.rs"),
            ),
            (
                "tasks",
                "phase5-tasks-route",
                include_str!("pages/tasks.rs"),
            ),
            (
                "tracking",
                "phase5-tracking-route",
                include_str!("pages/tracking.rs"),
            ),
            (
                "documents",
                "phase5-documents-route",
                include_str!("pages/documents.rs"),
            ),
            (
                "document templates",
                "phase5-documents-route",
                include_str!("pages/document_templates.rs"),
            ),
            (
                "network customers",
                "phase5-network-route",
                include_str!("pages/customers.rs"),
            ),
            (
                "network shippers",
                "phase5-network-route",
                include_str!("pages/shippers.rs"),
            ),
            (
                "network carriers",
                "phase5-network-route",
                include_str!("pages/carriers.rs"),
            ),
            (
                "network assets",
                "phase5-network-route",
                include_str!("pages/assets.rs"),
            ),
            (
                "network locations",
                "phase5-network-route",
                include_str!("pages/locations.rs"),
            ),
            (
                "finance accounting",
                "phase5-finance-admin-route",
                include_str!("pages/accounting.rs"),
            ),
            (
                "admin shell",
                "phase5-finance-admin-route",
                include_str!("pages/admin.rs"),
            ),
            (
                "messages",
                "phase5-communications-route",
                include_str!("pages/messages.rs"),
            ),
            (
                "help",
                "phase5-communications-route",
                include_str!("pages/help.rs"),
            ),
            (
                "contact log",
                "phase5-communications-route",
                include_str!("pages/contact_log.rs"),
            ),
        ];

        for (label, marker, source) in route_groups {
            assert!(
                source.contains(marker),
                "Phase 5 {label} must opt into {marker}"
            );
            assert!(
                source.contains("phase5-route-aligned")
                    || source.contains("enterprise-route-shell")
                    || source.contains("FeaturePage"),
                "Phase 5 {label} must participate in the shared enterprise route shell"
            );
        }
    }

    #[test]
    fn phase5_shared_feature_page_and_css_apply_enterprise_surface_contracts() {
        let page_frame = include_str!("page_frame.rs");
        let styles = include_str!("../styles.css");

        for required in [
            "enterprise-route-shell",
            "phase5-route-aligned",
            "enterprise-command-header",
            "enterprise-saved-view-tabs",
            "enterprise-work-table-region",
            "enterprise-work-table",
            "enterprise-right-inspector",
            "enterprise-empty-state",
        ] {
            assert!(
                page_frame.contains(required),
                "shared FeaturePage must render {required}"
            );
        }

        for required in [
            ".phase5-route-aligned",
            ".phase5-route-aligned :is(.feature-header",
            ".phase5-route-aligned :is(.queue-tabs",
            ".phase5-route-aligned :is(.grid-tools",
            ".phase5-route-aligned :is(.table-wrap",
            ".phase5-route-aligned :is(.inspector",
            ".phase5-route-aligned :is(.empty-row",
            ".phase5-communications-route",
            ".phase5-finance-admin-route",
            "@media (max-width: 1100px)",
            "@media (max-width: 760px)",
        ] {
            assert!(
                styles.contains(required),
                "Phase 5 route alignment CSS missing {required}"
            );
        }
    }

    #[test]
    fn phase6_sales_ready_polish_contract_covers_sales_ready_surfaces() {
        let contracts = sales_ready_polish_contracts();
        let areas: Vec<_> = contracts.iter().map(|contract| contract.area).collect();

        for required in [
            "first-run states",
            "demo-workspace isolation",
            "product naming",
            "freight microcopy",
            "detail-route orientation",
            "locked and unavailable treatment",
            "data trust indicators",
            "paper export styling",
            "golden buyer workflow",
        ] {
            assert!(
                areas.contains(&required),
                "Phase 6 sales-ready contract missing {required}"
            );
        }

        for contract in contracts {
            assert!(
                contract.class_name.starts_with("phase6-"),
                "{} must use the phase 6 namespace",
                contract.area
            );
            assert!(
                !contract
                    .operator_copy
                    .to_ascii_lowercase()
                    .contains("debug")
                    && !contract.operator_copy.contains("/api/")
                    && !contract
                        .operator_copy
                        .to_ascii_lowercase()
                        .contains("feature library"),
                "{} leaked non-sales-ready copy",
                contract.area
            );
            assert!(
                !contract.boundary.trim().is_empty(),
                "{} missing business boundary",
                contract.area
            );
        }
    }

    #[test]
    fn phase6_shared_shell_renders_sales_ready_copy_and_styles() {
        let page_frame = include_str!("page_frame.rs");
        let styles = include_str!("../styles.css");

        for required in [
            "phase6-sales-ready",
            "phase6-product-naming",
            "sales-ready-trust-strip",
            "phase6-first-run-state",
            "phase6-locked-state",
            "No records yet",
            "Not available in this workspace",
            "Last refreshed",
            "Route-backed workspace",
        ] {
            assert!(
                page_frame.contains(required),
                "shared FeaturePage missing Phase 6 sales-ready shell {required}"
            );
        }

        for required in [
            ".phase6-sales-ready",
            ".sales-ready-trust-strip",
            ".phase6-first-run-state",
            ".phase6-locked-state",
            ".phase6-data-trust",
            ".phase6-paper-export",
            ".phase6-golden-buyer-workflow",
            ".enterprise-paper-export",
            "@media print",
            "--ops-export-paper-bg",
        ] {
            assert!(
                styles.contains(required),
                "Phase 6 sales-ready CSS missing {required}"
            );
        }
    }

    #[test]
    fn phase7_visual_verification_contract_covers_required_checks() {
        let contracts = visual_verification_contracts();
        let checks: Vec<_> = contracts.iter().map(|contract| contract.check).collect();

        for required in [
            "visual viewport",
            "accessibility",
            "no-overlap",
            "raw-copy",
            "form-field",
            "modal-drawer",
            "density",
            "feedback",
            "performance",
            "sales-demo",
            "route-safety",
        ] {
            assert!(
                checks.contains(&required),
                "Phase 7 verification inventory missing {required}"
            );
        }

        for contract in contracts {
            assert!(
                contract.class_name.starts_with("phase7-"),
                "{} must use the phase 7 verification namespace",
                contract.check
            );
            assert!(
                !contract.evidence.trim().is_empty(),
                "{} must state the verification evidence expected",
                contract.check
            );
        }
    }

    #[test]
    fn phase7_styles_and_sources_expose_verification_hooks() {
        let page_frame = include_str!("page_frame.rs");
        let tms_shell = include_str!("pages/tms_shell.rs");
        let styles = include_str!("../styles.css");

        for required in [
            "phase7-visual-check",
            "phase7-accessibility-check",
            "phase7-no-overlap-check",
            "phase7-raw-copy-check",
            "phase7-performance-check",
            "aria-label=\"Phase 7 verification\"",
        ] {
            assert!(
                page_frame.contains(required),
                "shared FeaturePage missing Phase 7 hook {required}"
            );
        }

        for required in [
            "phase7-form-field-check",
            "phase7-feedback-check",
            "phase7-density-check",
        ] {
            assert!(
                tms_shell.contains(required),
                "New Load shell missing Phase 7 form verification hook {required}"
            );
        }

        for required in [
            ".phase7-visual-check",
            ".phase7-accessibility-check",
            ".phase7-no-overlap-check",
            ".phase7-form-field-check",
            ".phase7-modal-drawer-check",
            ".phase7-density-check",
            ".phase7-feedback-check",
            ".phase7-performance-check",
            ".phase7-sales-demo-check",
            ".phase7-route-safety-check",
            "@media (max-width: 1100px)",
            "@media (max-width: 760px)",
            "@media print",
        ] {
            assert!(
                styles.contains(required),
                "Phase 7 verification CSS missing {required}"
            );
        }
    }
}
