use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub const SEARCH_CONTRACT_VERSION: &str = "search.v1";

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchScope {
    All,
    Loads,
    Events,
    Customers,
    Carriers,
    Locations,
    Contacts,
    Documents,
    Messages,
    Invoices,
    Tasks,
    Loadboard,
    Network,
    Tracking,
    Tenders,
    DocumentTemplates,
    Shippers,
    Assets,
    LtlOrders,
}

impl SearchScope {
    pub fn from_raw(raw: Option<&str>) -> Self {
        match raw.unwrap_or_default().trim().to_ascii_lowercase().as_str() {
            "loads" => Self::Loads,
            "events" | "audit" => Self::Events,
            "customers" => Self::Customers,
            "carriers" => Self::Carriers,
            "locations" => Self::Locations,
            "contacts" | "contact-log" => Self::Contacts,
            "documents" => Self::Documents,
            "messages" => Self::Messages,
            "invoices" => Self::Invoices,
            "tasks" => Self::Tasks,
            "loadboard" | "load-boards" => Self::Loadboard,
            "network" => Self::Network,
            "tracking" => Self::Tracking,
            "tenders" | "edi" | "edi-tenders" | "edi_tenders" => Self::Tenders,
            "document_templates" | "document-templates" | "templates" => Self::DocumentTemplates,
            "shippers" => Self::Shippers,
            "assets" => Self::Assets,
            "ltl_orders" | "ltl-orders" | "ltl" => Self::LtlOrders,
            _ => Self::All,
        }
    }

    pub fn includes_loads(self) -> bool {
        matches!(self, Self::All | Self::Loads)
    }

    pub fn includes_events(self) -> bool {
        matches!(self, Self::All | Self::Events)
    }

    pub fn includes_customers(self) -> bool {
        matches!(self, Self::All | Self::Network | Self::Customers)
    }

    pub fn includes_carriers(self) -> bool {
        matches!(self, Self::All | Self::Network | Self::Carriers)
    }

    pub fn includes_locations(self) -> bool {
        matches!(self, Self::All | Self::Network | Self::Locations)
    }

    pub fn includes_contacts(self) -> bool {
        matches!(self, Self::All | Self::Network | Self::Contacts)
    }

    pub fn includes_tracking(self) -> bool {
        matches!(self, Self::All | Self::Loads | Self::Tracking)
    }

    pub fn includes_tenders(self) -> bool {
        matches!(self, Self::All | Self::Loads | Self::Tenders)
    }

    pub fn includes_document_templates(self) -> bool {
        matches!(self, Self::All | Self::Documents | Self::DocumentTemplates)
    }

    pub fn includes_shippers(self) -> bool {
        matches!(self, Self::All | Self::Network | Self::Shippers)
    }

    pub fn includes_assets(self) -> bool {
        matches!(self, Self::All | Self::Network | Self::Assets)
    }

    pub fn includes_ltl_orders(self) -> bool {
        matches!(self, Self::All | Self::Loads | Self::LtlOrders)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchResultType {
    Load,
    Event,
    Customer,
    Carrier,
    Location,
    Contact,
    Document,
    Message,
    Invoice,
    Task,
    LoadboardPost,
    Tracking,
    Tender,
    DocumentTemplate,
    Shipper,
    Asset,
    LtlOrder,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchResultSource {
    SaberTms,
    Stloads,
    Merged,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SearchResult {
    pub id: String,
    pub title: String,
    pub result_type: SearchResultType,
    pub status: String,
    pub reference: String,
    pub updated: DateTime<Utc>,
    #[serde(default = "SearchFreshness::unknown")]
    pub freshness: SearchFreshness,
    #[serde(default = "SearchConfidence::related")]
    pub confidence: SearchConfidence,
    pub summary: String,
    pub match_reason: String,
    pub href: String,
    pub source: SearchResultSource,
    pub activity: SearchActivity,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matched_fields: Option<Vec<MatchedField>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<Vec<SearchAction>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SearchConfidence {
    pub label: String,
    pub detail: String,
}

impl SearchConfidence {
    pub fn exact() -> Self {
        Self {
            label: "Exact match".to_string(),
            detail: "Matched a primary identifier.".to_string(),
        }
    }

    pub fn strong() -> Self {
        Self {
            label: "Strong match".to_string(),
            detail: "Matched important record fields.".to_string(),
        }
    }

    pub fn related() -> Self {
        Self {
            label: "Related match".to_string(),
            detail: "Matched related record context.".to_string(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SearchFreshness {
    pub state: String,
    pub label: String,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_updated_at: Option<DateTime<Utc>>,
}

impl SearchFreshness {
    pub fn unknown() -> Self {
        Self {
            state: "unknown".to_string(),
            label: "Freshness unknown".to_string(),
            detail: "Freshness has not been evaluated.".to_string(),
            last_updated_at: None,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SearchActivity {
    pub last_touched_at: DateTime<Utc>,
    pub last_update_source: SearchResultSource,
    pub counts: Vec<SearchActivityCount>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SearchActivityCount {
    pub label: String,
    pub value: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SearchResponse {
    pub contract_version: String,
    pub meta: SearchResponseMeta,
    pub results: Vec<SearchResult>,
    pub next_cursor: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<SearchWarning>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SearchResponseMeta {
    pub result_types: Vec<String>,
    pub sources: Vec<String>,
    pub action_methods: Vec<String>,
    pub action_kinds: Vec<String>,
    pub error_codes: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SearchWarning {
    pub code: String,
    pub source: String,
    pub message: String,
}

impl SearchResponse {
    pub fn new(results: Vec<SearchResult>, next_cursor: Option<String>) -> Self {
        Self {
            contract_version: SEARCH_CONTRACT_VERSION.to_string(),
            meta: SearchResponseMeta::stable(),
            results,
            next_cursor,
            warnings: Vec::new(),
        }
    }

    pub fn empty() -> Self {
        Self::new(Vec::new(), None)
    }

    pub fn with_warnings(mut self, warnings: Vec<SearchWarning>) -> Self {
        self.warnings = warnings;
        self
    }
}

impl SearchResponseMeta {
    pub fn stable() -> Self {
        Self {
            result_types: strings(&[
                "load",
                "event",
                "customer",
                "carrier",
                "location",
                "contact",
                "document",
                "message",
                "invoice",
                "task",
                "loadboard_post",
                "tracking",
                "tender",
                "document_template",
                "shipper",
                "asset",
                "ltl_order",
            ]),
            sources: strings(&["saber_tms", "stloads", "merged"]),
            action_methods: strings(&["GET", "POST"]),
            action_kinds: strings(&["primary", "secondary"]),
            error_codes: strings(&[
                "authentication_required",
                "forbidden",
                "rate_limited",
                "invalid_query",
                "invalid_limit",
                "invalid_cursor",
                "invalid_date",
                "broad_query_requires_scope",
                "database_unconfigured",
                "search_provider_failed",
                "search_provider_timeout",
                "loadboard_search_unavailable",
            ]),
        }
    }
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_string()).collect()
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct MatchedField {
    pub label: String,
    pub value: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SearchAction {
    pub label: String,
    pub href: String,
    pub method: String,
    pub permission: Option<String>,
    pub kind: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn search_response_contract_envelope_is_versioned() {
        let response = SearchResponse::new(Vec::new(), Some("50".to_string()));
        let value = serde_json::to_value(response).unwrap();

        assert_eq!(value["contract_version"], "search.v1");
        assert_eq!(value["next_cursor"], "50");
        assert_eq!(
            value["meta"]["result_types"],
            json!([
                "load",
                "event",
                "customer",
                "carrier",
                "location",
                "contact",
                "document",
                "message",
                "invoice",
                "task",
                "loadboard_post",
                "tracking",
                "tender",
                "document_template",
                "shipper",
                "asset",
                "ltl_order"
            ])
        );
        assert_eq!(
            value["meta"]["sources"],
            json!(["saber_tms", "stloads", "merged"])
        );
        assert_eq!(value["meta"]["action_methods"], json!(["GET", "POST"]));
        assert_eq!(
            value["meta"]["action_kinds"],
            json!(["primary", "secondary"])
        );
        assert!(value["meta"]["error_codes"]
            .as_array()
            .unwrap()
            .contains(&json!("search_provider_failed")));
    }

    #[test]
    fn search_response_can_surface_non_blocking_warnings() {
        let response = SearchResponse::new(Vec::new(), None).with_warnings(vec![SearchWarning {
            code: "stloads_unavailable".to_string(),
            source: "stloads".to_string(),
            message: "STLoads is unavailable; showing Saber TMS results only.".to_string(),
        }]);
        let value = serde_json::to_value(response).unwrap();

        assert_eq!(value["warnings"][0]["code"], "stloads_unavailable");
        assert_eq!(value["warnings"][0]["source"], "stloads");
    }
}
