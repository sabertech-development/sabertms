use std::{future::Future, pin::Pin, sync::Arc, time::Duration};

use chrono::{DateTime, Utc};
use serde::Deserialize;

use crate::api::search_types::{
    SearchAction, SearchActivity, SearchActivityCount, SearchResult, SearchResultSource,
    SearchResultType,
};

const DEFAULT_TIMEOUT: Duration = Duration::from_millis(1_500);

pub type LoadboardTransportFuture<'a> =
    Pin<Box<dyn Future<Output = Result<String, LoadboardClientError>> + Send + 'a>>;

pub trait LoadboardTransport: Send + Sync {
    fn get<'a>(&'a self, url: &'a str, timeout: Duration) -> LoadboardTransportFuture<'a>;
}

#[derive(Clone)]
pub struct LoadboardClient {
    base_url: String,
    timeout: Duration,
    transport: Arc<dyn LoadboardTransport>,
}

impl LoadboardClient {
    pub fn new(base_url: impl Into<String>, timeout: Option<Duration>) -> Self {
        Self::with_transport(
            base_url,
            timeout,
            Arc::new(ReqwestLoadboardTransport::default()),
        )
    }

    pub fn with_transport(
        base_url: impl Into<String>,
        timeout: Option<Duration>,
        transport: Arc<dyn LoadboardTransport>,
    ) -> Self {
        Self {
            base_url: normalize_base_url(base_url.into()),
            timeout: timeout.unwrap_or(DEFAULT_TIMEOUT),
            transport,
        }
    }

    pub fn search_url(&self, query: &str, limit: usize) -> String {
        format!(
            "{}/api/search?q={}&limit={}",
            self.base_url,
            urlencoding::encode(query.trim()),
            limit
        )
    }

    pub async fn search(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<SearchResult>, LoadboardClientError> {
        let body = self
            .transport
            .get(&self.search_url(query, limit), self.timeout)
            .await?;
        parse_search_results(&body)
    }
}

#[derive(Default)]
struct ReqwestLoadboardTransport {
    client: reqwest::Client,
}

impl LoadboardTransport for ReqwestLoadboardTransport {
    fn get<'a>(&'a self, url: &'a str, timeout: Duration) -> LoadboardTransportFuture<'a> {
        Box::pin(async move {
            let response = self
                .client
                .get(url)
                .timeout(timeout)
                .send()
                .await
                .map_err(|_| LoadboardClientError::Unavailable)?;

            if !response.status().is_success() {
                return Err(LoadboardClientError::Unavailable);
            }

            response
                .text()
                .await
                .map_err(|_| LoadboardClientError::Unavailable)
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoadboardClientError {
    Unavailable,
    InvalidResponse,
}

#[derive(Debug, Deserialize)]
struct RemoteSearchResponse {
    results: Vec<RemoteLoadboardResult>,
}

#[derive(Debug, Deserialize)]
struct RemoteLoadboardResult {
    id: String,
    title: String,
    status: String,
    reference: String,
    updated: DateTime<Utc>,
    summary: String,
    href: String,
}

fn parse_search_results(body: &str) -> Result<Vec<SearchResult>, LoadboardClientError> {
    serde_json::from_str::<RemoteSearchResponse>(body)
        .map(|response| {
            response
                .results
                .into_iter()
                .map(remote_result)
                .collect::<Vec<_>>()
        })
        .map_err(|_| LoadboardClientError::InvalidResponse)
}

fn remote_result(result: RemoteLoadboardResult) -> SearchResult {
    let matched_fields = Some(vec![
        crate::api::search_types::MatchedField {
            label: "Load Number".to_string(),
            value: result.reference.clone(),
        },
        crate::api::search_types::MatchedField {
            label: "Loadboard".to_string(),
            value: result.summary.clone(),
        },
    ]);
    let match_reason = matched_fields
        .as_ref()
        .and_then(|fields| fields.first())
        .map(|field| format!("Matched {}: {}", field.label, field.value))
        .unwrap_or_else(|| format!("Matched Loadboard: {}", result.reference));

    SearchResult {
        id: result.id.clone(),
        title: result.title,
        result_type: SearchResultType::LoadboardPost,
        status: result.status,
        reference: result.reference,
        updated: result.updated,
        summary: result.summary,
        match_reason,
        href: format!("/load-boards/{}", result.id),
        source: SearchResultSource::Stloads,
        activity: SearchActivity {
            last_touched_at: result.updated,
            last_update_source: SearchResultSource::Stloads,
            counts: vec![SearchActivityCount {
                label: "loadboard".to_string(),
                value: 1,
            }],
        },
        score: None,
        matched_fields,
        actions: Some(vec![SearchAction {
            label: "Open".to_string(),
            href: if result.href.starts_with("http") {
                result.href
            } else {
                format!("/load-boards/{}", result.id)
            },
            method: "GET".to_string(),
            permission: None,
            kind: "primary".to_string(),
        }]),
    }
}

fn normalize_base_url(value: String) -> String {
    value.trim().trim_end_matches('/').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::search_types::SearchResultType;
    use std::sync::{Arc, Mutex};

    #[test]
    fn search_url_targets_stloads_required_search_contract() {
        let client = LoadboardClient::new("https://stloads.example/api/stloads", None);

        assert_eq!(
            client.search_url("SBR 100", 25),
            "https://stloads.example/api/stloads/api/search?q=SBR%20100&limit=25"
        );
    }

    #[tokio::test]
    async fn search_uses_mock_transport_and_maps_loadboard_results() {
        let transport = Arc::new(MockTransport::new(
            r#"{"results":[{"id":"remote-1","title":"STL-1","status":"posted","reference":"STL-1","updated":"2026-05-23T01:00:00Z","summary":"Dallas to Miami","href":"/loads/remote-1"}]}"#,
        ));
        let client =
            LoadboardClient::with_transport("https://stloads.example", None, transport.clone());

        let results = client.search("STL", 10).await.unwrap();

        assert_eq!(
            transport.last_url(),
            "https://stloads.example/api/search?q=STL&limit=10"
        );
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].result_type, SearchResultType::LoadboardPost);
        assert_eq!(results[0].href, "/load-boards/remote-1");
        assert!(results[0]
            .matched_fields
            .as_ref()
            .unwrap()
            .iter()
            .any(|field| field.label == "Loadboard"));
    }

    struct MockTransport {
        body: String,
        last_url: Mutex<String>,
    }

    impl MockTransport {
        fn new(body: &str) -> Self {
            Self {
                body: body.to_string(),
                last_url: Mutex::new(String::new()),
            }
        }

        fn last_url(&self) -> String {
            self.last_url.lock().unwrap().clone()
        }
    }

    impl LoadboardTransport for MockTransport {
        fn get<'a>(
            &'a self,
            url: &'a str,
            _timeout: std::time::Duration,
        ) -> LoadboardTransportFuture<'a> {
            Box::pin(async move {
                *self.last_url.lock().unwrap() = url.to_string();
                Ok(self.body.clone())
            })
        }
    }
}
