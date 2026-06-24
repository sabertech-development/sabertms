use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

const DEFAULT_SEARCH_BURST: u32 = 120;
const DEFAULT_SEARCH_WINDOW: Duration = Duration::from_secs(60);
const DEFAULT_EXPORT_BURST: u32 = 12;
const DEFAULT_ALERT_TEST_BURST: u32 = 20;
const DEFAULT_SAVED_VIEW_MUTATION_BURST: u32 = 30;
const DEFAULT_REMOTE_STLOADS_BURST: u32 = 40;
const DEFAULT_DASHBOARD_REFRESH_BURST: u32 = 90;
const DEFAULT_DASHBOARD_SEARCH_BURST: u32 = 150;
const DEFAULT_DASHBOARD_BULK_BURST: u32 = 20;
const DEFAULT_DASHBOARD_ACTION_BURST: u32 = 60;
const DEFAULT_DASHBOARD_STREAM_BURST: u32 = 240;
const DEFAULT_DASHBOARD_EXPORT_BURST: u32 = 12;
const DEFAULT_LOADS_READ_BURST: u32 = 180;
const DEFAULT_LOADS_WRITE_BURST: u32 = 60;
const DEFAULT_LOADS_BULK_BURST: u32 = 20;
const DEFAULT_LOADS_EXPORT_BURST: u32 = 12;
const DEFAULT_LOADS_STLOADS_BURST: u32 = 40;
const DEFAULT_LOADS_TENDER_READ_BURST: u32 = 180;
const DEFAULT_LOADS_TENDER_WRITE_BURST: u32 = 60;
const DEFAULT_LOADS_TENDER_PAYLOAD_BURST: u32 = 60;
const DEFAULT_LOADS_TENDER_EXPORT_BURST: u32 = 12;
const DEFAULT_LOADS_TENDER_RETRY_BURST: u32 = 20;
const DEFAULT_LOADS_TENDER_RULES_BURST: u32 = 30;
const DEFAULT_LOADS_TENDER_REPLAY_BURST: u32 = 20;
const DEFAULT_TRACKING_READ_BURST: u32 = 180;
const DEFAULT_TRACKING_WRITE_BURST: u32 = 60;
const DEFAULT_TRACKING_GPS_BURST: u32 = 30;
const DEFAULT_TRACKING_CUSTOMER_UPDATE_BURST: u32 = 40;
const DEFAULT_TRACKING_CARRIER_REQUEST_BURST: u32 = 40;
const DEFAULT_TRACKING_EXPORT_BURST: u32 = 12;
const DEFAULT_TRACKING_INTEGRATION_RETRY_BURST: u32 = 20;
const DEFAULT_TASKS_READ_BURST: u32 = 180;
const DEFAULT_TASKS_WRITE_BURST: u32 = 60;
const DEFAULT_TASKS_COMMENT_BURST: u32 = 80;
const DEFAULT_TASKS_EXPORT_BURST: u32 = 12;
const DEFAULT_TASKS_BULK_BURST: u32 = 20;
const DEFAULT_TASKS_ESCALATION_BURST: u32 = 20;
const DEFAULT_IFTA_EVIDENCE_BURST: u32 = 90;
const DEFAULT_IFTA_ACTION_BURST: u32 = 30;
const DEFAULT_IFTA_EXPORT_BURST: u32 = 12;
const DEFAULT_IFTA_SUPPORT_BURST: u32 = 30;
const DEFAULT_REPORTING_RUN_BURST: u32 = 30;
const DEFAULT_REPORTING_EXPORT_BURST: u32 = 12;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RateLimitTier {
    Search,
    Export,
    AlertTest,
    SavedViewMutation,
    RemoteStloads,
    DashboardRefresh,
    DashboardSearch,
    DashboardBulk,
    DashboardAction,
    DashboardStream,
    DashboardExport,
    LoadsRead,
    LoadsWrite,
    LoadsBulk,
    LoadsExport,
    LoadsStloads,
    LoadsTenderRead,
    LoadsTenderWrite,
    LoadsTenderPayload,
    LoadsTenderExport,
    LoadsTenderRetry,
    LoadsTenderRules,
    LoadsTenderReplay,
    TrackingRead,
    TrackingWrite,
    TrackingGps,
    TrackingCustomerUpdate,
    TrackingCarrierRequest,
    TrackingExport,
    TrackingIntegrationRetry,
    TasksRead,
    TasksWrite,
    TasksComment,
    TasksExport,
    TasksBulk,
    TasksEscalation,
    IftaEvidence,
    IftaAction,
    IftaExport,
    IftaSupport,
    ReportingRun,
    ReportingExport,
}

impl RateLimitTier {
    fn key(self) -> &'static str {
        match self {
            Self::Search => "search",
            Self::Export => "export",
            Self::AlertTest => "alert_test",
            Self::SavedViewMutation => "saved_view_mutation",
            Self::RemoteStloads => "remote_stloads",
            Self::DashboardRefresh => "dashboard_refresh",
            Self::DashboardSearch => "dashboard_search",
            Self::DashboardBulk => "dashboard_bulk",
            Self::DashboardAction => "dashboard_action",
            Self::DashboardStream => "dashboard_stream",
            Self::DashboardExport => "dashboard_export",
            Self::LoadsRead => "loads_read",
            Self::LoadsWrite => "loads_write",
            Self::LoadsBulk => "loads_bulk",
            Self::LoadsExport => "loads_export",
            Self::LoadsStloads => "loads_stloads",
            Self::LoadsTenderRead => "loads_tender_read",
            Self::LoadsTenderWrite => "loads_tender_write",
            Self::LoadsTenderPayload => "loads_tender_payload",
            Self::LoadsTenderExport => "loads_tender_export",
            Self::LoadsTenderRetry => "loads_tender_retry",
            Self::LoadsTenderRules => "loads_tender_rules",
            Self::LoadsTenderReplay => "loads_tender_replay",
            Self::TrackingRead => "tracking_read",
            Self::TrackingWrite => "tracking_write",
            Self::TrackingGps => "tracking_gps",
            Self::TrackingCustomerUpdate => "tracking_customer_update",
            Self::TrackingCarrierRequest => "tracking_carrier_request",
            Self::TrackingExport => "tracking_export",
            Self::TrackingIntegrationRetry => "tracking_integration_retry",
            Self::TasksRead => "tasks_read",
            Self::TasksWrite => "tasks_write",
            Self::TasksComment => "tasks_comment",
            Self::TasksExport => "tasks_export",
            Self::TasksBulk => "tasks_bulk",
            Self::TasksEscalation => "tasks_escalation",
            Self::IftaEvidence => "ifta_evidence",
            Self::IftaAction => "ifta_action",
            Self::IftaExport => "ifta_export",
            Self::IftaSupport => "ifta_support",
            Self::ReportingRun => "reporting_run",
            Self::ReportingExport => "reporting_export",
        }
    }
}

#[derive(Clone, Debug)]
pub struct RateLimiter {
    inner: Arc<Mutex<RateLimiterState>>,
    max_requests: u32,
    window: Duration,
}

#[derive(Debug, Default)]
struct RateLimiterState {
    buckets: HashMap<String, Bucket>,
}

#[derive(Clone, Copy, Debug)]
struct Bucket {
    count: u32,
    window_started: Instant,
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new(DEFAULT_SEARCH_BURST, DEFAULT_SEARCH_WINDOW)
    }
}

impl RateLimiter {
    pub fn new(max_requests: u32, window: Duration) -> Self {
        Self {
            inner: Arc::new(Mutex::new(RateLimiterState::default())),
            max_requests,
            window,
        }
    }

    #[cfg(test)]
    pub fn check_user(&self, user_id: &str) -> bool {
        self.check_user_tier(RateLimitTier::Search, user_id)
    }

    pub fn check_ip(&self, ip: &str) -> bool {
        self.check_tier(RateLimitTier::Search, &format!("ip:{ip}"))
    }

    pub fn check_user_tier(&self, tier: RateLimitTier, user_id: &str) -> bool {
        self.check_tier(tier, &format!("user:{user_id}"))
    }

    pub fn check_company_tier(&self, tier: RateLimitTier, company_name: Option<&str>) -> bool {
        let company_name = company_name
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("unknown");
        self.check_tier(tier, &format!("company:{company_name}"))
    }

    fn check_tier(&self, tier: RateLimitTier, actor_key: &str) -> bool {
        self.check(
            &format!("{}:{actor_key}", tier.key()),
            self.max_requests_for(tier),
        )
    }

    fn max_requests_for(&self, tier: RateLimitTier) -> u32 {
        if self.max_requests != DEFAULT_SEARCH_BURST {
            return self.max_requests;
        }

        match tier {
            RateLimitTier::Search => DEFAULT_SEARCH_BURST,
            RateLimitTier::Export => DEFAULT_EXPORT_BURST,
            RateLimitTier::AlertTest => DEFAULT_ALERT_TEST_BURST,
            RateLimitTier::SavedViewMutation => DEFAULT_SAVED_VIEW_MUTATION_BURST,
            RateLimitTier::RemoteStloads => DEFAULT_REMOTE_STLOADS_BURST,
            RateLimitTier::DashboardRefresh => DEFAULT_DASHBOARD_REFRESH_BURST,
            RateLimitTier::DashboardSearch => DEFAULT_DASHBOARD_SEARCH_BURST,
            RateLimitTier::DashboardBulk => DEFAULT_DASHBOARD_BULK_BURST,
            RateLimitTier::DashboardAction => DEFAULT_DASHBOARD_ACTION_BURST,
            RateLimitTier::DashboardStream => DEFAULT_DASHBOARD_STREAM_BURST,
            RateLimitTier::DashboardExport => DEFAULT_DASHBOARD_EXPORT_BURST,
            RateLimitTier::LoadsRead => DEFAULT_LOADS_READ_BURST,
            RateLimitTier::LoadsWrite => DEFAULT_LOADS_WRITE_BURST,
            RateLimitTier::LoadsBulk => DEFAULT_LOADS_BULK_BURST,
            RateLimitTier::LoadsExport => DEFAULT_LOADS_EXPORT_BURST,
            RateLimitTier::LoadsStloads => DEFAULT_LOADS_STLOADS_BURST,
            RateLimitTier::LoadsTenderRead => DEFAULT_LOADS_TENDER_READ_BURST,
            RateLimitTier::LoadsTenderWrite => DEFAULT_LOADS_TENDER_WRITE_BURST,
            RateLimitTier::LoadsTenderPayload => DEFAULT_LOADS_TENDER_PAYLOAD_BURST,
            RateLimitTier::LoadsTenderExport => DEFAULT_LOADS_TENDER_EXPORT_BURST,
            RateLimitTier::LoadsTenderRetry => DEFAULT_LOADS_TENDER_RETRY_BURST,
            RateLimitTier::LoadsTenderRules => DEFAULT_LOADS_TENDER_RULES_BURST,
            RateLimitTier::LoadsTenderReplay => DEFAULT_LOADS_TENDER_REPLAY_BURST,
            RateLimitTier::TrackingRead => DEFAULT_TRACKING_READ_BURST,
            RateLimitTier::TrackingWrite => DEFAULT_TRACKING_WRITE_BURST,
            RateLimitTier::TrackingGps => DEFAULT_TRACKING_GPS_BURST,
            RateLimitTier::TrackingCustomerUpdate => DEFAULT_TRACKING_CUSTOMER_UPDATE_BURST,
            RateLimitTier::TrackingCarrierRequest => DEFAULT_TRACKING_CARRIER_REQUEST_BURST,
            RateLimitTier::TrackingExport => DEFAULT_TRACKING_EXPORT_BURST,
            RateLimitTier::TrackingIntegrationRetry => DEFAULT_TRACKING_INTEGRATION_RETRY_BURST,
            RateLimitTier::TasksRead => DEFAULT_TASKS_READ_BURST,
            RateLimitTier::TasksWrite => DEFAULT_TASKS_WRITE_BURST,
            RateLimitTier::TasksComment => DEFAULT_TASKS_COMMENT_BURST,
            RateLimitTier::TasksExport => DEFAULT_TASKS_EXPORT_BURST,
            RateLimitTier::TasksBulk => DEFAULT_TASKS_BULK_BURST,
            RateLimitTier::TasksEscalation => DEFAULT_TASKS_ESCALATION_BURST,
            RateLimitTier::IftaEvidence => DEFAULT_IFTA_EVIDENCE_BURST,
            RateLimitTier::IftaAction => DEFAULT_IFTA_ACTION_BURST,
            RateLimitTier::IftaExport => DEFAULT_IFTA_EXPORT_BURST,
            RateLimitTier::IftaSupport => DEFAULT_IFTA_SUPPORT_BURST,
            RateLimitTier::ReportingRun => DEFAULT_REPORTING_RUN_BURST,
            RateLimitTier::ReportingExport => DEFAULT_REPORTING_EXPORT_BURST,
        }
    }

    fn check(&self, key: &str, max_requests: u32) -> bool {
        let now = Instant::now();
        let mut state = self.inner.lock().expect("rate limiter lock");
        let bucket = state.buckets.entry(key.to_string()).or_insert(Bucket {
            count: 0,
            window_started: now,
        });

        if now.duration_since(bucket.window_started) >= self.window {
            bucket.count = 0;
            bucket.window_started = now;
        }

        if bucket.count >= max_requests {
            return false;
        }

        bucket.count += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn per_user_limits_after_configured_burst() {
        let limiter = RateLimiter::new(2, Duration::from_secs(60));

        assert!(limiter.check_user("user-1"));
        assert!(limiter.check_user("user-1"));
        assert!(!limiter.check_user("user-1"));
        assert!(limiter.check_user("user-2"));
    }

    #[test]
    fn per_ip_fallback_limits_unauthenticated_clients() {
        let limiter = RateLimiter::new(1, Duration::from_secs(60));

        assert!(limiter.check_ip("203.0.113.10"));
        assert!(!limiter.check_ip("203.0.113.10"));
        assert!(limiter.check_ip("203.0.113.11"));
    }

    #[test]
    fn tiers_have_independent_buckets_for_the_same_user() {
        let limiter = RateLimiter::new(1, Duration::from_secs(60));

        assert!(limiter.check_user_tier(RateLimitTier::Search, "user-1"));
        assert!(!limiter.check_user_tier(RateLimitTier::Search, "user-1"));
        assert!(limiter.check_user_tier(RateLimitTier::Export, "user-1"));
        assert!(!limiter.check_user_tier(RateLimitTier::Export, "user-1"));
    }

    #[test]
    fn company_tier_limits_are_independent_from_user_limits() {
        let limiter = RateLimiter::new(1, Duration::from_secs(60));

        assert!(limiter.check_user_tier(RateLimitTier::RemoteStloads, "user-1"));
        assert!(limiter.check_company_tier(RateLimitTier::RemoteStloads, Some("Saber Logistics")));
        assert!(!limiter.check_company_tier(RateLimitTier::RemoteStloads, Some("Saber Logistics")));
        assert!(limiter.check_company_tier(RateLimitTier::RemoteStloads, Some("Other Logistics")));
    }

    #[test]
    fn loads_tiers_have_independent_user_and_company_buckets() {
        let limiter = RateLimiter::new(1, Duration::from_secs(60));
        let tiers = [
            RateLimitTier::LoadsRead,
            RateLimitTier::LoadsWrite,
            RateLimitTier::LoadsBulk,
            RateLimitTier::LoadsExport,
            RateLimitTier::LoadsStloads,
            RateLimitTier::LoadsTenderRead,
            RateLimitTier::LoadsTenderWrite,
            RateLimitTier::LoadsTenderPayload,
            RateLimitTier::LoadsTenderExport,
            RateLimitTier::LoadsTenderRetry,
            RateLimitTier::LoadsTenderRules,
            RateLimitTier::LoadsTenderReplay,
            RateLimitTier::TrackingRead,
            RateLimitTier::TrackingWrite,
            RateLimitTier::TrackingGps,
            RateLimitTier::TrackingCustomerUpdate,
            RateLimitTier::TrackingCarrierRequest,
            RateLimitTier::TrackingExport,
            RateLimitTier::TrackingIntegrationRetry,
        ];

        for tier in tiers {
            assert!(limiter.check_user_tier(tier, "user-1"));
            assert!(!limiter.check_user_tier(tier, "user-1"));
            assert!(limiter.check_company_tier(tier, Some("Saber Logistics")));
            assert!(!limiter.check_company_tier(tier, Some("Saber Logistics")));
        }
    }

    #[test]
    fn task_tiers_have_independent_user_and_company_buckets() {
        let limiter = RateLimiter::new(1, Duration::from_secs(60));
        let tiers = [
            RateLimitTier::TasksRead,
            RateLimitTier::TasksWrite,
            RateLimitTier::TasksComment,
            RateLimitTier::TasksExport,
            RateLimitTier::TasksBulk,
            RateLimitTier::TasksEscalation,
        ];

        for tier in tiers {
            assert!(limiter.check_user_tier(tier, "user-1"));
            assert!(!limiter.check_user_tier(tier, "user-1"));
            assert!(limiter.check_company_tier(tier, Some("Saber Logistics")));
            assert!(!limiter.check_company_tier(tier, Some("Saber Logistics")));
        }
    }

    #[test]
    fn ifta_tiers_have_independent_user_and_company_buckets() {
        let limiter = RateLimiter::new(1, Duration::from_secs(60));
        let tiers = [
            RateLimitTier::IftaEvidence,
            RateLimitTier::IftaAction,
            RateLimitTier::IftaExport,
            RateLimitTier::IftaSupport,
        ];

        for tier in tiers {
            assert!(limiter.check_user_tier(tier, "user-1"));
            assert!(!limiter.check_user_tier(tier, "user-1"));
            assert!(limiter.check_company_tier(tier, Some("Saber Logistics")));
            assert!(!limiter.check_company_tier(tier, Some("Saber Logistics")));
        }
    }

    #[test]
    fn reporting_tiers_have_independent_user_and_company_buckets() {
        let limiter = RateLimiter::new(1, Duration::from_secs(60));
        let tiers = [RateLimitTier::ReportingRun, RateLimitTier::ReportingExport];

        for tier in tiers {
            assert!(limiter.check_user_tier(tier, "user-1"));
            assert!(!limiter.check_user_tier(tier, "user-1"));
            assert!(limiter.check_company_tier(tier, Some("Saber Logistics")));
            assert!(!limiter.check_company_tier(tier, Some("Saber Logistics")));
        }
    }
}
