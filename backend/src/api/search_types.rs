use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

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
    pub results: Vec<SearchResult>,
    pub next_cursor: Option<String>,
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
