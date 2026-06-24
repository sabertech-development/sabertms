use leptos::*;

const HELP_OVERVIEW_API_ROUTE: &str = "/api/help/overview";

#[derive(Clone, Copy)]
struct HelpMetric {
    label: &'static str,
    value: &'static str,
    detail: &'static str,
}

#[derive(Clone, Copy)]
struct HelpSurface {
    label: &'static str,
    title: &'static str,
    body: &'static str,
    action: &'static str,
}

#[derive(Clone, Copy)]
struct HelpCategory {
    label: &'static str,
    module: &'static str,
}

#[derive(Clone, Copy)]
struct HelpArticle {
    title: &'static str,
    category: &'static str,
    role: &'static str,
    status: &'static str,
    updated: &'static str,
    estimated_reading_time: &'static str,
}

#[derive(Clone, Copy)]
struct HelpSearchPreview {
    group: &'static str,
    title: &'static str,
    status: &'static str,
    route_target: &'static str,
}

const HELP_METRICS: &[HelpMetric] = &[
    HelpMetric {
        label: "Open requests",
        value: "0",
        detail: "Route-backed once request storage is configured.",
    },
    HelpMetric {
        label: "Awaiting customer",
        value: "0",
        detail: "Customer follow-ups will appear here.",
    },
    HelpMetric {
        label: "Known issues",
        value: "0",
        detail: "No customer-safe notices are active.",
    },
    HelpMetric {
        label: "Degraded services",
        value: "0",
        detail: "Status data is waiting on the Help overview route.",
    },
    HelpMetric {
        label: "Last updated",
        value: "-",
        detail: "Help overview unavailable until storage is configured.",
    },
];

const HELP_SURFACES: &[HelpSurface] = &[
    HelpSurface {
        label: "Learn",
        title: "Knowledge base",
        body: "Guides for Loads, Tracking, Documents, Load Boards, LTL, EDI, and workspace administration.",
        action: "Browse articles",
    },
    HelpSurface {
        label: "Support Requests",
        title: "Request desk",
        body: "Create and track customer-safe requests with status, next action, owner, and timeline context.",
        action: "New request",
    },
    HelpSurface {
        label: "Known Issues",
        title: "Problem watch",
        body: "Active issues, workarounds, degraded services, expected updates, and resolved notices live here.",
        action: "View issues",
    },
    HelpSurface {
        label: "Status",
        title: "Service health",
        body: "Module health, provider health, sync state, and maintenance windows are shown without raw diagnostics.",
        action: "Check status",
    },
];

const HELP_CATEGORIES: &[HelpCategory] = &[
    HelpCategory { label: "Loads", module: "Loads" },
    HelpCategory { label: "Tracking", module: "Tracking" },
    HelpCategory { label: "Documents", module: "Documents" },
    HelpCategory { label: "Load Boards", module: "Load Boards" },
    HelpCategory { label: "LTL", module: "LTL" },
    HelpCategory { label: "EDI", module: "EDI" },
    HelpCategory { label: "Billing", module: "Billing" },
    HelpCategory { label: "Admin", module: "Admin" },
    HelpCategory { label: "Getting Started", module: "Getting Started" },
];

const HELP_ROLES: &[&str] = &["dispatcher", "admin", "finance", "carrier ops", "customer ops"];

const HELP_ARTICLES: &[HelpArticle] = &[
    HelpArticle {
        title: "Start your dispatcher workspace",
        category: "Getting Started",
        role: "dispatcher",
        status: "Published",
        updated: "2026-06-24",
        estimated_reading_time: "4 min",
    },
    HelpArticle {
        title: "Understand tracking statuses",
        category: "Tracking",
        role: "customer ops",
        status: "Published",
        updated: "2026-06-24",
        estimated_reading_time: "3 min",
    },
    HelpArticle {
        title: "Review document upload states",
        category: "Documents",
        role: "admin",
        status: "Published",
        updated: "2026-06-24",
        estimated_reading_time: "5 min",
    },
];

const HELP_SEARCH_PREVIEW: &[HelpSearchPreview] = &[
    HelpSearchPreview {
        group: "Articles",
        title: "Start your dispatcher workspace",
        status: "Published",
        route_target: "/help/articles/getting-started-dispatcher",
    },
    HelpSearchPreview {
        group: "Requests",
        title: "Visible support requests",
        status: "Unavailable",
        route_target: "/help/requests",
    },
    HelpSearchPreview {
        group: "Known Issues",
        title: "No active known issues",
        status: "Clear",
        route_target: "/help/problems",
    },
    HelpSearchPreview {
        group: "Status",
        title: "Service status overview",
        status: "Unconfigured",
        route_target: "/help/status",
    },
    HelpSearchPreview {
        group: "Related Workflows",
        title: "New Load support path",
        status: "Available",
        route_target: "/loads/new",
    },
];

#[component]
pub fn HelpPage() -> impl IntoView {
    view! {
        <section
            class="help-command-desk enterprise-route-shell"
            aria-label="Help command desk"
            data-api-route=HELP_OVERVIEW_API_ROUTE
        >
            <header class="help-command-header">
                <div>
                    <p class="route-eyebrow">"Support"</p>
                    <h1>"Help"</h1>
                    <p class="help-command-subtitle">
                        "Search guidance, track support requests, review known issues, and check customer-safe service status."
                    </p>
                </div>
                <button class="route-primary-action" type="button">"New Request"</button>
            </header>

            <div class="help-trust-strip" aria-label="Help readiness indicators">
                <span>"Saber TMS"</span>
                <span>"Route backed"</span>
                <span>"Keyboard ready"</span>
                <span>"No raw copy"</span>
            </div>

            <div class="help-primary-search" role="search" aria-label="Search Help">
                <label for="help-search-input">"Search"</label>
                <div class="help-search-control">
                    <input
                        id="help-search-input"
                        type="search"
                        placeholder="Search articles, requests, known issues, or status"
                        aria-label="Search articles, requests, known issues, or status"
                    />
                    <button type="button">"Search"</button>
                </div>
                <div class="help-saved-searches" aria-label="Saved and recent Help searches">
                    <button type="button">"Recent"</button>
                    <button type="button">"Requests"</button>
                    <button type="button">"Known Issues"</button>
                    <button type="button">"Status"</button>
                </div>
                <section
                    class="help-search-results"
                    aria-label="Search results summary"
                    aria-live="polite"
                    data-search-route="/api/help/search"
                >
                    <div class="help-search-results-empty">
                        <span>"No matching Help results"</span>
                        <p>"Grouped results will update from /api/help/search as Help data comes online."</p>
                    </div>
                    {["Articles", "Requests", "Known Issues", "Status", "Related Workflows"].iter().map(|group| {
                        let results = HELP_SEARCH_PREVIEW
                            .iter()
                            .filter(|result| result.group == *group)
                            .collect::<Vec<_>>();
                        view! {
                            <article class="help-search-result-group">
                                <h3>{*group}</h3>
                                {results.into_iter().map(|result| view! {
                                    <button type="button" aria-label=format!("Open {} result {}", result.group, result.title)>
                                        <span>{result.title}</span>
                                        <strong>{result.status}</strong>
                                        <small>{result.route_target}</small>
                                    </button>
                                }).collect_view()}
                            </article>
                        }
                    }).collect_view()}
                </section>
            </div>

            <section class="help-summary-strip" aria-label="Help overview metrics">
                {HELP_METRICS.iter().map(|metric| view! {
                    <article class="help-metric-card">
                        <span>{metric.label}</span>
                        <strong>{metric.value}</strong>
                        <p>{metric.detail}</p>
                    </article>
                }).collect_view()}
            </section>

            <section class="help-surface-grid" aria-label="Help workspaces">
                {HELP_SURFACES.iter().map(|surface| view! {
                    <article class="help-surface-card">
                        <span>{surface.label}</span>
                        <h2>{surface.title}</h2>
                        <p>{surface.body}</p>
                        <button type="button">{surface.action}</button>
                    </article>
                }).collect_view()}
            </section>

            <section
                class="help-learn-surface"
                aria-label="Knowledge base"
                data-list-route="/api/help/articles"
                data-detail-route="/api/help/articles/:article_id"
            >
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Learn"</p>
                        <h2>"Knowledge base"</h2>
                    </div>
                    <span>"Tenant-safe articles"</span>
                </div>

                <div class="help-category-grid" aria-label="Workflow categories">
                    {HELP_CATEGORIES.iter().map(|category| view! {
                        <button type="button" aria-label=format!("Browse {} help", category.label)>
                            <strong>{category.label}</strong>
                            <span>{category.module}</span>
                        </button>
                    }).collect_view()}
                </div>

                <div class="help-role-filters" aria-label="Role filters">
                    {HELP_ROLES.iter().map(|role| view! {
                        <button type="button">{*role}</button>
                    }).collect_view()}
                </div>

                <div class="help-article-list" role="table" aria-label="Help articles">
                    <div class="help-article-row help-article-row--header" role="row">
                        <span role="columnheader">"Article"</span>
                        <span role="columnheader">"Category"</span>
                        <span role="columnheader">"Role"</span>
                        <span role="columnheader">"Status"</span>
                        <span role="columnheader">"Updated"</span>
                        <span role="columnheader">"Estimated reading time"</span>
                    </div>
                    {HELP_ARTICLES.iter().map(|article| view! {
                        <button class="help-article-row" type="button" role="row" aria-label=format!("Open article {}", article.title)>
                            <span role="cell">{article.title}</span>
                            <span role="cell">{article.category}</span>
                            <span role="cell">{article.role}</span>
                            <span role="cell">{article.status}</span>
                            <span role="cell">{article.updated}</span>
                            <span role="cell">{article.estimated_reading_time}</span>
                        </button>
                    }).collect_view()}
                </div>

                <aside class="help-recommended-articles" aria-label="Recommended articles">
                    <p class="route-eyebrow">"Recommended"</p>
                    <h3>"Recommended for this workspace"</h3>
                    <p>"Articles will personalize from enabled modules as the Help overview and article routes mature."</p>
                </aside>
            </section>

            <section class="help-workspace-layout" aria-label="Help workspace">
                <div class="help-workspace-main">
                    <div class="help-workspace-toolbar">
                        <div>
                            <p class="route-eyebrow">"Requests"</p>
                            <h2>"Help overview unavailable"</h2>
                        </div>
                        <div class="help-toolbar-actions">
                            <button type="button">"Columns"</button>
                            <button type="button">"Export"</button>
                        </div>
                    </div>

                    <div class="help-empty-state">
                        <span>"Waiting on route data"</span>
                        <h3>"No Help records yet"</h3>
                        <p>
                            "The Help command desk is wired to /api/help/overview. Request, article, known issue, and status records will appear here as each Help route is implemented."
                        </p>
                    </div>
                </div>

                <aside class="help-inspector" aria-label="Help inspector Article inspector">
                    <p class="route-eyebrow">"Inspector"</p>
                    <h2>"No selection"</h2>
                    <dl>
                        <div>
                            <dt>"Item"</dt>
                            <dd>"-"</dd>
                        </div>
                        <div>
                            <dt>"Type"</dt>
                            <dd>"-"</dd>
                        </div>
                        <div>
                            <dt>"Status"</dt>
                            <dd>"-"</dd>
                        </div>
                        <div>
                            <dt>"Notes"</dt>
                            <dd>"Select an article, request, known issue, or status notice."</dd>
                        </div>
                    </dl>
                </aside>
            </section>

            <section class="help-request-queue" aria-label="Support request tracking" data-list-route="/api/help/requests">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Support Requests"</p>
                        <h2>"Request desk"</h2>
                    </div>
                    <span>"Route-backed queue"</span>
                </div>

                <div class="help-request-filters" aria-label="Request filters">
                    {["Status", "Severity", "Affected module", "Owner/team", "Submitter", "Date", "Text"].iter().map(|filter| view! {
                        <button type="button">{*filter}</button>
                    }).collect_view()}
                </div>

                <div class="help-request-table" role="table" aria-label="Support requests">
                    <div class="help-request-row help-request-row--header" role="row">
                        <span role="columnheader">"Request"</span>
                        <span role="columnheader">"Title"</span>
                        <span role="columnheader">"Type"</span>
                        <span role="columnheader">"Severity"</span>
                        <span role="columnheader">"Status"</span>
                        <span role="columnheader">"Affected module"</span>
                        <span role="columnheader">"Submitter"</span>
                        <span role="columnheader">"Owner/team"</span>
                        <span role="columnheader">"Last update"</span>
                        <span role="columnheader">"SLA / next action"</span>
                        <span role="columnheader">"Related record"</span>
                    </div>
                    <div class="help-request-empty" role="row">
                        <span>"No support requests yet"</span>
                        <p>"Submitted requests will appear here with status, owner, last update, next action, and related record context."</p>
                    </div>
                </div>
            </section>

            <section class="help-new-request-drawer" aria-label="New Request guided intake" data-create-route="/api/help/requests">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"New Request"</p>
                        <h2>"Guided intake"</h2>
                    </div>
                    <span>"Draft preserved locally"</span>
                </div>

                <ol class="help-intake-steps" aria-label="Request intake steps">
                    {[
                        "Issue type",
                        "Affected module",
                        "Urgency / customer impact",
                        "Related record",
                        "Details and files",
                        "Review and submit",
                    ].iter().enumerate().map(|(index, step)| view! {
                        <li>
                            <strong>{format!("{:02}", index + 1)}</strong>
                            <span>{*step}</span>
                        </li>
                    }).collect_view()}
                </ol>

                <div class="help-intake-dynamic-fields" aria-label="Dynamic request fields">
                    {[
                        "load/order ID",
                        "user/email",
                        "provider",
                        "event time",
                        "document ID",
                        "billing reference",
                        "EDI reference",
                    ].iter().map(|field| view! {
                        <span>{*field}</span>
                    }).collect_view()}
                </div>

                <div class="help-intake-review" aria-label="Final review">
                    <h3>"Final review"</h3>
                    <p>"Submit disabled until required fields are complete, CSRF and idempotency checks are present, and workspace inspection consent has been answered."</p>
                    <button type="button" disabled>"Submit disabled until required fields are complete"</button>
                </div>
            </section>

            <section
                class="help-request-detail-inspector"
                aria-label="Request detail inspector"
                data-detail-route="/api/help/requests/:request_id"
                data-comments-route="/api/help/requests/:request_id/comments"
            >
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Request Detail"</p>
                        <h2>"Transparent request workspace"</h2>
                    </div>
                    <span>"Customer-safe comments"</span>
                </div>

                <div class="help-detail-grid" aria-label="Request detail sections">
                    {[
                        "Summary",
                        "Submitter",
                        "Severity",
                        "Status",
                        "Owner/team",
                        "Related records",
                        "Last update",
                        "Next action",
                        "Attachments",
                    ].iter().map(|label| view! {
                        <article>
                            <span>{*label}</span>
                            <strong>"Pending storage"</strong>
                        </article>
                    }).collect_view()}
                </div>

                <div class="help-request-timeline" aria-label="Timeline">
                    <h3>"Customer-safe timeline"</h3>
                    {[
                        "request_created",
                        "comment_added",
                        "status_changed",
                        "attachment_added",
                        "escalation_added",
                        "resolution_added",
                        "request_closed",
                        "request_reopened",
                    ].iter().map(|event| view! {
                        <div>
                            <span>{*event}</span>
                            <p>"Customer-safe timeline event with internal audit details hidden"</p>
                        </div>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-audit-custody-panel" aria-label="Audit timeline and chain of custody">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Audit"</p>
                        <h2>"Customer-safe timeline evidence"</h2>
                    </div>
                    <span>"Internal audit details hidden"</span>
                </div>

                <div class="help-audit-grid" aria-label="Audit event coverage">
                    {[
                        ("Request create", "request_created"),
                        ("Request update", "request_updated"),
                        ("Comment", "comment_added"),
                        ("Attachment", "attachment_added"),
                        ("Status", "status_changed"),
                        ("Escalation", "escalation_added"),
                        ("Close/Reopen", "request_closed / request_reopened"),
                        ("Consent", "consent_changed"),
                        ("Attachment access", "attachment_accessed"),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <strong>{*value}</strong>
                            <p>"actor, tenant, request, route, action, timestamp, and redacted metadata"</p>
                        </article>
                    }).collect_view()}
                </div>

                <div class="help-custody-strip" aria-label="Attachment custody states">
                    {[
                        ("Chain of custody", "upload -> scan -> available -> accessed -> removed"),
                        ("Attachment custody", "Request-scoped support storage"),
                        ("Scan label", "Pending, clean, blocked, failed, removed"),
                        ("before/after values redacted", "Customer responses hide internal diffs"),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <p>{*value}</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-notification-panel" aria-label="Notifications and customer updates">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Updates"</p>
                        <h2>"Customer-safe request updates"</h2>
                    </div>
                    <span>"Notification preference"</span>
                </div>

                <div class="help-notification-summary">
                    {[
                        ("Notification preference", "Email and in-app, important updates only"),
                        ("Last customer update", "Customer-safe update banner: request submitted"),
                        ("Next expected update", "After support review or customer reply"),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <strong>{*value}</strong>
                        </article>
                    }).collect_view()}
                </div>

                <div class="help-update-banners" aria-label="Customer-safe update banners">
                    {[
                        ("Request submitted", "We received the request and created a support timeline."),
                        ("Awaiting customer", "Support needs a customer-safe reply before the next action."),
                        ("Escalated", "The request has been moved to the right support lane."),
                        ("Resolved", "A customer-safe resolution is available for review."),
                        ("Closed / Reopened", "Closure and reopen updates are visible without internal notes."),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <p>{*value}</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section
                class="help-attachment-uploader"
                aria-label="Attachment upload safety"
                data-attachment-route="/api/help/requests/:request_id/attachments"
            >
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Attachments"</p>
                        <h2>"File safety"</h2>
                    </div>
                    <span>"Unsupported files are blocked before upload"</span>
                </div>

                <div class="help-attachment-grid" aria-label="Attachment metadata">
                    {[
                        ("File name", "No file selected"),
                        ("Size", "25 MB max"),
                        ("Type", "PDF, PNG, JPG, TXT"),
                        ("Upload progress", "Waiting"),
                        ("Scan state", "scan pending"),
                        ("Availability", "Unavailable until clean scan"),
                        ("Removal state", "active"),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <strong>{*value}</strong>
                        </article>
                    }).collect_view()}
                </div>

                <div class="help-attachment-states" aria-label="Attachment scan states">
                    {["scan pending", "clean", "blocked", "failed", "removed"].iter().map(|state| view! {
                        <span>{*state}</span>
                    }).collect_view()}
                </div>
            </section>

            <section
                class="help-problems-surface"
                aria-label="Known Issues and Problems"
                data-list-route="/api/help/problems"
                data-detail-route="/api/help/problems/:problem_id"
            >
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Known Issues"</p>
                        <h2>"Problem watch"</h2>
                    </div>
                    <span>"Customer-safe summaries"</span>
                </div>

                <div class="help-problem-tabs" aria-label="Problem queues">
                    {[
                        "Active issues",
                        "Degraded services",
                        "Provider outages",
                        "Delayed syncs",
                        "EDI/webhook problems",
                        "Resolved archive",
                    ].iter().map(|tab| view! {
                        <button type="button">{*tab}</button>
                    }).collect_view()}
                </div>

                <div class="help-problem-card" aria-label="Problem detail">
                    {[
                        ("Affected modules", "All modules"),
                        ("Severity", "Info"),
                        ("Started time", "-"),
                        ("Last update", "2026-06-24"),
                        ("Expected next update", "As needed"),
                        ("Workaround", "No workaround is required."),
                        ("Status", "Clear"),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <strong>{*value}</strong>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section
                class="help-status-surface"
                aria-label="Status and degraded service notices"
                data-status-route="/api/help/status"
            >
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Status"</p>
                        <h2>"Service health"</h2>
                    </div>
                    <span>"Status service unavailable"</span>
                </div>

                <div class="help-status-grid" aria-label="Customer-safe service status">
                    {[
                        ("Module health", "Unknown"),
                        ("Provider health", "Unknown"),
                        ("Sync state", "Delayed"),
                        ("Degraded service notices", "Unavailable"),
                        ("Maintenance windows", "Maintenance"),
                        ("Last refreshed", "not configured"),
                    ].iter().map(|(label, state)| view! {
                        <article>
                            <span>{*label}</span>
                            <strong>{*state}</strong>
                        </article>
                    }).collect_view()}
                </div>

                <div class="help-status-actions" aria-label="Status next actions">
                    <button type="button">"Open known issue"</button>
                    <button type="button">"New request"</button>
                    {["Healthy", "Degraded", "Unavailable", "Maintenance", "Delayed", "Unknown"].iter().map(|state| view! {
                        <span>{*state}</span>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-consent-panel" aria-label="Workspace inspection consent">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Privacy"</p>
                        <h2>"Workspace inspection consent"</h2>
                    </div>
                    <span>"No misleading access claims"</span>
                </div>

                <div class="help-consent-grid">
                    {[
                        ("What support can inspect", "Request-scoped records, safe timeline, and customer-approved context."),
                        ("What remains private", "Credentials, private diagnostics, restricted fields, and unrelated tenant data."),
                        ("Consent expires", "When the request closes or policy revokes access."),
                        ("Consent state", "Grant / Denied / Expired / Revoked"),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <p>{*value}</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-permission-panel" aria-label="Help permissions and visibility">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Permissions"</p>
                        <h2>"Visibility matrix"</h2>
                    </div>
                    <span>"Restricted fields redacted"</span>
                </div>

                <div class="help-permission-grid">
                    {[
                        ("Denied actions", "Disabled with safe explanation."),
                        ("Safe explanation", "Permission required before this action can run."),
                        ("Redacted field", "Internal notes and diagnostics remain hidden."),
                        ("Support/admin only", "Admin fields require support visibility."),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <p>{*value}</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-support-boundary-panel" aria-label="Customer Help and internal Support boundary">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Boundary"</p>
                        <h2>"Customer Help boundary"</h2>
                    </div>
                    <span>"Support/admin-only affordances require permission"</span>
                </div>

                <div class="help-boundary-grid">
                    {[
                        ("Customer Help", "Articles, requests, known issues, status, and safe request detail"),
                        ("Internal command center hidden", "Operations-only support queues stay outside customer Help."),
                        ("Diagnostics hidden", "Technical traces, private diagnostics, and provider details are redacted."),
                        ("Provider payloads hidden", "Provider payloads, credentials, and credential state are never exposed."),
                        ("Private notes hidden", "Private notes and internal owner queues stay support/admin-only."),
                        ("No hidden existence leaks", "Denied or missing support records resolve safely without revealing tenant data."),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <p>{*value}</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-accessibility-panel" aria-label="Accessibility and responsive visual QA">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"QA"</p>
                        <h2>"Premium accessibility and layout"</h2>
                    </div>
                    <span>"Screen-reader labels"</span>
                </div>

                <div class="help-accessibility-grid">
                    {[
                        ("Keyboard navigation", "Tabs, search, tables, inspector, comments, uploads, filters, and drawers keep visible focus."),
                        ("Color-independent status labels", "Ready, pending, denied, blocked, unavailable, and degraded are text labels."),
                        ("Reduced motion", "Motion is disabled when reduced-motion preference is active."),
                        ("No horizontal body blowout", "Content uses max-width and contained overflow."),
                        ("Inspector scroll bounded", "Inspector panels scroll inside their own region."),
                        ("Table overflow contained", "Wide tables scroll inside their workspace."),
                        ("Safe accessible reasons", "Denied and disabled actions include safe reasons."),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <p>{*value}</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-state-panel" aria-label="Stable Help states">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"States"</p>
                        <h2>"Stable empty and degraded states"</h2>
                    </div>
                    <span>"safe next action"</span>
                </div>

                <div class="help-state-grid">
                    {[
                        ("loading", "Loading Help data. Safe next action: wait or refresh."),
                        ("empty", "No Help records yet. Safe next action: create a request."),
                        ("no permission", "Permission required. Safe next action: request access."),
                        ("unavailable", "Help data unavailable. Safe next action: retry later."),
                        ("degraded", "Some Help data is delayed. Safe next action: review status."),
                        ("failed request", "The request failed safely. Safe next action: retry."),
                        ("stale data", "This view may be old. Safe next action: refresh."),
                        ("upload scan pending", "Attachment scan pending. Safe next action: wait."),
                        ("upload blocked", "Attachment blocked. Safe next action: upload a supported file."),
                        ("conflict", "Record changed. Safe next action: refresh and review."),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <p>{*value}</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-metrics-panel" aria-label="Help reporting and operational metrics">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Metrics"</p>
                        <h2>"Operational visibility"</h2>
                    </div>
                    <span>"Metrics unavailable until request history exists"</span>
                </div>

                <div class="help-metrics-grid">
                    {[
                        ("Open requests", "0"),
                        ("Awaiting customer", "0"),
                        ("Resolved", "0"),
                        ("Average first response", "Unavailable"),
                        ("Average resolution", "Unavailable"),
                        ("Known issue count", "0"),
                        ("Support/admin-only metrics", "Redacted unless permissioned"),
                        ("Metrics unavailable", "Shown safely when timing data is not ready"),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <strong>{*value}</strong>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-authoring-panel" aria-label="Article authoring and approval workflow">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Content Admin"</p>
                        <h2>"Article authoring workflow"</h2>
                    </div>
                    <span>"published tenant-safe content"</span>
                </div>

                <div class="help-authoring-actions">
                    {["Draft", "Preview", "Publish", "Archive", "Restore", "Rollback"].iter().map(|label| view! {
                        <button type="button">{*label}</button>
                    }).collect_view()}
                </div>

                <div class="help-authoring-grid">
                    {[
                        ("Approval state", "draft / in review / approved / published / archived / rejected"),
                        ("Version history", "author, reviewer, published timestamp, change summary, visibility, rollback target"),
                        ("Denied state", "Requires help-content-admin or support-admin."),
                        ("Customer rendering", "Learn pages show published tenant-safe content only."),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <p>{*value}</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-feedback-panel" aria-label="Article feedback and quality loop">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Feedback"</p>
                        <h2>"Was this helpful?"</h2>
                    </div>
                    <span>"Thank-you state"</span>
                </div>

                <div class="help-feedback-actions">
                    <button type="button">"Helpful"</button>
                    <button type="button">"Not helpful"</button>
                    <button type="button">"Outdated article report"</button>
                </div>

                <div class="help-feedback-grid">
                    {[
                        ("Optional reason", "Free text is redacted before broad summaries."),
                        ("Missing information", "Capture missing information without exposing private notes."),
                        ("Related workflow", "Connect feedback to the workflow the user was trying to complete."),
                        ("support/admin-only quality", "Helpful score, outdated status, and quality signals require permission."),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <p>{*value}</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-sla-panel" aria-label="SLA policy and breach behavior">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"SLA"</p>
                        <h2>"Customer-safe SLA expectations"</h2>
                    </div>
                    <span>"color-independent status labels"</span>
                </div>

                <div class="help-sla-grid">
                    {[
                        ("SLA state", "On track / At-risk / Breached / Paused"),
                        ("First-response target", "Severity-based first response target"),
                        ("Resolution target", "Severity-based resolution target"),
                        ("Business-hours calendar", "Tenant timezone, holidays, and business hours"),
                        ("Next expected update", "Deadline shown before breach"),
                        ("At-risk", "At-risk label appears before breach"),
                        ("Breached", "Breached label includes safe next action"),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <p>{*value}</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-escalation-panel" aria-label="Escalation policy and support handoffs">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Escalation"</p>
                        <h2>"Controlled support handoffs"</h2>
                    </div>
                    <span>"customer-safe escalation status"</span>
                </div>

                <div class="help-escalation-grid">
                    {[
                        ("Escalation state", "Normal / escalated / handoff / watchers updated"),
                        ("Owner", "Support/admin-only owner control"),
                        ("Team", "Support/admin-only team handoff"),
                        ("Watcher", "Watcher visibility controlled"),
                        ("Priority", "Priority updates require permission"),
                        ("Escalation reason", "Reason capture required"),
                        ("Customer-visible update", "Safe update shown without internal routing details"),
                        ("disabled states", "Support/admin permission required"),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <p>{*value}</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-taxonomy-panel" aria-label="Request taxonomy and duplicate handling">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Taxonomy"</p>
                        <h2>"Consistent triage and duplicate control"</h2>
                    </div>
                    <span>"Possible duplicate requests"</span>
                </div>

                <div class="help-taxonomy-grid">
                    {[
                        ("Issue type", "Normalized support issue type"),
                        ("Module", "Affected Saber TMS module"),
                        ("Severity", "Customer-safe severity"),
                        ("Impact", "Workflow or customer impact"),
                        ("Root-cause category", "Support/admin classification"),
                        ("Source channel", "Web, email, phone, API, or import"),
                        ("Related workflow", "Connected operational workflow"),
                        ("Merge preview", "Preserves comments, attachments, timeline, audit, requester visibility, and related records"),
                        ("Keep separate", "Suppress duplicate when requests are intentionally separate"),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <p>{*value}</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-template-panel" aria-label="Customer communication templates">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Templates"</p>
                        <h2>"Approved customer updates"</h2>
                    </div>
                    <span>"Template preview"</span>
                </div>

                <div class="help-template-grid">
                    {[
                        ("Acknowledgement", "We received your request."),
                        ("Clarification needed", "We need one customer-safe detail."),
                        ("Workaround", "A safe workaround is available."),
                        ("Escalation", "Your request is in the right support lane."),
                        ("Resolution", "A customer-safe resolution is ready."),
                        ("Closure", "This request is ready to close."),
                        ("Reopening", "This request has been reopened."),
                        ("customer-safe copy", "Variables: customer, request number, module, next update, safe workaround, related record label."),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <p>{*value}</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-csat-panel" aria-label="Customer satisfaction and quality review">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Quality"</p>
                        <h2>"CSAT prompt and reopen flow"</h2>
                    </div>
                    <span>"stable empty states"</span>
                </div>

                <div class="help-csat-grid">
                    {[
                        ("Rating", "Simple 1-5 post-resolution rating"),
                        ("Optional comment", "Customer comment is respectful and redacted in broad reports"),
                        ("Reopen option", "Customer can safely reopen with a reason"),
                        ("Quality review", "Support/admin-only review fields"),
                        ("Coaching notes", "Private QA notes remain permissioned"),
                        ("QA outcome", "Outcome captured for support quality"),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <p>{*value}</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-retention-panel" aria-label="Retention, legal hold, purge, and export policy">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Lifecycle"</p>
                        <h2>"Retention and legal controls"</h2>
                    </div>
                    <span>"customer-safe data retention"</span>
                </div>

                <div class="help-retention-grid">
                    {[
                        ("Retention state", "Tenant policy controls request lifecycle."),
                        ("Legal hold", "Legal hold blocks purge and preserves audit evidence."),
                        ("Purge preview", "Preview impact before any purge action."),
                        ("Purge disabled", "Disabled when legal hold, audit, approval, or tenant scope blocks purge."),
                        ("Export state", "Exports are redacted by permission and tenant scope."),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <p>{*value}</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-localization-panel" aria-label="Localization, time zones, and formatting">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Locale"</p>
                        <h2>"Customer formatting"</h2>
                    </div>
                    <span>"Fallback language"</span>
                </div>

                <div class="help-localization-grid">
                    {[
                        ("Localized dates", "Request dates render from the user/company locale."),
                        ("SLA targets", "Targets display in the user's time zone."),
                        ("Problem updates", "Known issue updates use localized display metadata."),
                        ("Status timestamps", "Status timestamps are customer formatted."),
                        ("Fallback language", "Customer-safe copy falls back without broken labels."),
                        ("customer-safe copy", "Audit timestamps remain canonical while UI display is localized."),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <p>{*value}</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-ingestion-panel" aria-label="Email and webhook ingestion">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Channels"</p>
                        <h2>"External channel updates"</h2>
                    </div>
                    <span>"customer-safe inbound"</span>
                </div>

                <div class="help-ingestion-grid">
                    {[
                        ("Source channel", "Inbound email or signed webhook"),
                        ("Inbound email", "Trusted sender verification required"),
                        ("Webhook state", "Signed webhook verification required"),
                        ("Duplicate linking", "Dedupe key links inbound updates safely"),
                        ("customer-safe inbound", "Raw email/webhook payloads are redacted"),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <p>{*value}</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-delivery-panel" aria-label="Outbound delivery controls">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Delivery"</p>
                        <h2>"Notification delivery state"</h2>
                    </div>
                    <span>"Email/SMS/webhook"</span>
                </div>

                <div class="help-delivery-grid">
                    {["Bounced", "Suppressed", "Retrying", "Delivered", "Failed", "Skipped"].iter().map(|state| view! {
                        <article>
                            <span>{*state}</span>
                            <p>"Delivery state is visible without provider payloads, headers, phone numbers, or vendor internals."</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-analytics-panel" aria-label="Service analytics and backlog aging">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Analytics"</p>
                        <h2>"Service-level performance"</h2>
                    </div>
                    <span>"Customer-safe metrics"</span>
                </div>

                <div class="help-analytics-grid">
                    {[
                        ("First response", "Unavailable until history exists"),
                        ("Resolution time", "Unavailable until closed requests exist"),
                        ("Reopen rate", "0%"),
                        ("Backlog aging", "No open backlog"),
                        ("SLA breach rate", "0%"),
                        ("Request volume", "0"),
                        ("Issue type", "All issue types"),
                        ("Module", "All modules"),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <p>{*value}</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section class="help-runbook-panel" aria-label="Runbooks and entitlement-aware guidance">
                <div class="help-learn-header">
                    <div>
                        <p class="route-eyebrow">"Guidance"</p>
                        <h2>"Safe next actions"</h2>
                    </div>
                    <span>"no upgrade-pressure"</span>
                </div>

                <div class="help-runbook-grid">
                    {[
                        ("Runbook links", "Articles, known issues, and blockers link to safe runbooks."),
                        ("Workaround steps", "Customer-safe steps are shown without sensitive remediation."),
                        ("Entitlement-aware", "Guidance reflects enabled, disabled, trialed, or unavailable features."),
                        ("enabled", "Show normal next actions."),
                        ("disabled", "Show available customer-safe alternatives."),
                        ("trialed", "Show trial-safe guidance without pressure."),
                        ("unavailable", "Show stable unavailable behavior."),
                    ].iter().map(|(label, value)| view! {
                        <article>
                            <span>{*label}</span>
                            <p>{*value}</p>
                        </article>
                    }).collect_view()}
                </div>
            </section>
        </section>
    }
}
