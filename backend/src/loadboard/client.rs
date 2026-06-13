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
    fn get<'a>(
        &'a self,
        url: &'a str,
        timeout: Duration,
        correlation_id: Option<&'a str>,
    ) -> LoadboardTransportFuture<'a>;
}

#[derive(Clone)]
pub struct LoadboardClient {
    base_url: String,
    timeout: Duration,
    retry_delay: Duration,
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
            retry_delay: Duration::from_millis(75),
            transport,
        }
    }

    #[cfg(test)]
    pub fn with_transport_and_retry(
        base_url: impl Into<String>,
        timeout: Option<Duration>,
        retry_delay: Duration,
        transport: Arc<dyn LoadboardTransport>,
    ) -> Self {
        Self {
            base_url: normalize_base_url(base_url.into()),
            timeout: timeout.unwrap_or(DEFAULT_TIMEOUT),
            retry_delay,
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

    pub async fn search_with_correlation(
        &self,
        query: &str,
        limit: usize,
        correlation_id: Option<&str>,
    ) -> Result<LoadboardSearchOutcome, LoadboardClientError> {
        let url = self.search_url(query, limit);
        let body = match self.transport.get(&url, self.timeout, correlation_id).await {
            Ok(body) => body,
            Err(LoadboardClientError::Unavailable) => {
                if !self.retry_delay.is_zero() {
                    tokio::time::sleep(self.retry_delay).await;
                }
                let body = self
                    .transport
                    .get(&url, self.timeout, correlation_id)
                    .await?;
                let mut outcome = parse_search_results(&body)?;
                outcome.retries = 1;
                return Ok(outcome);
            }
            Err(error) => return Err(error),
        };

        parse_search_results(&body)
    }
}

#[derive(Clone, Debug)]
pub struct LoadboardSearchOutcome {
    pub results: Vec<SearchResult>,
    pub skipped_results: usize,
    pub retries: usize,
}

#[derive(Default)]
struct ReqwestLoadboardTransport {
    client: reqwest::Client,
}

impl LoadboardTransport for ReqwestLoadboardTransport {
    fn get<'a>(
        &'a self,
        url: &'a str,
        timeout: Duration,
        correlation_id: Option<&'a str>,
    ) -> LoadboardTransportFuture<'a> {
        Box::pin(async move {
            let mut request = self.client.get(url).timeout(timeout);
            if let Some(correlation_id) = correlation_id
                .map(str::trim)
                .filter(|correlation_id| !correlation_id.is_empty())
            {
                request = request.header("x-correlation-id", correlation_id);
            }

            let response = request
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
    results: Vec<serde_json::Value>,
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

fn parse_search_results(body: &str) -> Result<LoadboardSearchOutcome, LoadboardClientError> {
    let response = serde_json::from_str::<RemoteSearchResponse>(body)
        .map_err(|_| LoadboardClientError::InvalidResponse)?;
    let mut skipped_results = 0;
    let mut results = Vec::new();

    for value in response.results {
        match serde_json::from_value::<RemoteLoadboardResult>(value) {
            Ok(result) => results.push(remote_result(result)),
            Err(_) => skipped_results += 1,
        }
    }

    if results.is_empty() && skipped_results > 0 {
        return Err(LoadboardClientError::InvalidResponse);
    }

    Ok(LoadboardSearchOutcome {
        results,
        skipped_results,
        retries: 0,
    })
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
        freshness: crate::api::search_types::SearchFreshness::unknown(),
        confidence: crate::api::search_types::SearchConfidence::related(),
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

        let outcome = client
            .search_with_correlation("STL", 10, None)
            .await
            .unwrap();

        assert_eq!(
            transport.last_url(),
            "https://stloads.example/api/search?q=STL&limit=10"
        );
        let results = outcome.results;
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

    #[tokio::test]
    async fn search_maps_empty_stloads_payload_without_local_fixtures() {
        let transport = Arc::new(MockTransport::new(r#"{"results":[]}"#));
        let client =
            LoadboardClient::with_transport("https://stloads.example", None, transport.clone());

        let outcome = client
            .search_with_correlation("empty lane", 10, None)
            .await
            .unwrap();

        assert_eq!(
            transport.last_url(),
            "https://stloads.example/api/search?q=empty%20lane&limit=10"
        );
        assert!(
            outcome.results.is_empty(),
            "STLoads provider should return empty results for an empty remote payload"
        );
    }

    #[tokio::test]
    async fn search_returns_partial_results_and_counts_bad_remote_rows() {
        let transport = Arc::new(MockTransport::new(
            r#"{"results":[{"id":"remote-1","title":"STL-1","status":"posted","reference":"STL-1","updated":"2026-05-23T01:00:00Z","summary":"Dallas to Miami","href":"/loads/remote-1"},{"id":"bad-row"}]}"#,
        ));
        let client = LoadboardClient::with_transport("https://stloads.example", None, transport);

        let outcome = client
            .search_with_correlation("STL", 10, None)
            .await
            .unwrap();

        assert_eq!(outcome.results.len(), 1);
        assert_eq!(outcome.skipped_results, 1);
    }

    #[tokio::test]
    async fn search_retries_once_after_unavailable_transport() {
        let transport = Arc::new(MockTransport::sequence(vec![
            Err(LoadboardClientError::Unavailable),
            Ok(r#"{"results":[]}"#),
        ]));
        let client = LoadboardClient::with_transport_and_retry(
            "https://stloads.example",
            None,
            std::time::Duration::ZERO,
            transport.clone(),
        );

        let outcome = client
            .search_with_correlation("STL", 10, None)
            .await
            .unwrap();

        assert!(outcome.results.is_empty());
        assert_eq!(outcome.retries, 1);
        assert_eq!(transport.call_count(), 2);
    }

    #[tokio::test]
    async fn search_forwards_correlation_id_to_transport() {
        let transport = Arc::new(MockTransport::new(r#"{"results":[]}"#));
        let client =
            LoadboardClient::with_transport("https://stloads.example", None, transport.clone());

        let outcome = client
            .search_with_correlation("STL", 10, Some("search-123"))
            .await
            .unwrap();

        assert!(outcome.results.is_empty());
        assert_eq!(
            transport.last_correlation_id().as_deref(),
            Some("search-123")
        );
    }

    #[tokio::test]
    async fn malformed_remote_response_remains_unavailable_to_search_route() {
        let transport = Arc::new(MockTransport::new(r#"{"not_results":[]}"#));
        let client =
            LoadboardClient::with_transport("https://stloads.example", None, transport.clone());

        let error = client
            .search_with_correlation("STL", 10, None)
            .await
            .unwrap_err();

        assert_eq!(error, LoadboardClientError::InvalidResponse);
    }

    struct MockTransport {
        responses: Mutex<Vec<Result<String, LoadboardClientError>>>,
        last_url: Mutex<String>,
        last_correlation_id: Mutex<Option<String>>,
        call_count: Mutex<usize>,
    }

    impl MockTransport {
        fn new(body: &str) -> Self {
            Self::sequence(vec![Ok(body)])
        }

        fn sequence(responses: Vec<Result<&str, LoadboardClientError>>) -> Self {
            Self {
                responses: Mutex::new(
                    responses
                        .into_iter()
                        .map(|response| response.map(str::to_string))
                        .collect(),
                ),
                last_url: Mutex::new(String::new()),
                last_correlation_id: Mutex::new(None),
                call_count: Mutex::new(0),
            }
        }

        fn last_url(&self) -> String {
            self.last_url.lock().unwrap().clone()
        }

        fn call_count(&self) -> usize {
            *self.call_count.lock().unwrap()
        }

        fn last_correlation_id(&self) -> Option<String> {
            self.last_correlation_id.lock().unwrap().clone()
        }
    }

    impl LoadboardTransport for MockTransport {
        fn get<'a>(
            &'a self,
            url: &'a str,
            _timeout: std::time::Duration,
            correlation_id: Option<&'a str>,
        ) -> LoadboardTransportFuture<'a> {
            Box::pin(async move {
                *self.last_url.lock().unwrap() = url.to_string();
                *self.last_correlation_id.lock().unwrap() = correlation_id.map(str::to_string);
                *self.call_count.lock().unwrap() += 1;
                self.responses.lock().unwrap().remove(0)
            })
        }
    }
}
