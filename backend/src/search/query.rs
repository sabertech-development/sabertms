use chrono::{DateTime, NaiveDate, Utc};

const DEFAULT_LIMIT: usize = 50;
const MAX_LIMIT: usize = 100;
const MIN_QUERY_LEN: usize = 2;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SearchQuerySpec {
    pub term: String,
    pub pattern: String,
    pub status: Option<String>,
    pub status_pattern: Option<String>,
    pub date_from: Option<DateTime<Utc>>,
    pub date_to: Option<DateTime<Utc>>,
    pub limit: usize,
    pub cursor: usize,
    pub sort: SearchSort,
}

impl SearchQuerySpec {
    pub fn from_input(input: SearchQueryInput<'_>) -> Result<Option<Self>, SearchQueryError> {
        let term = normalize_query(input.q);
        let status = input
            .status
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);
        let date_from = parse_date_filter(input.date_from, "invalid_date_from")?;
        let date_to = parse_date_filter(input.date_to, "invalid_date_to")?;
        let limit = parse_limit(input.limit)?;
        let cursor = parse_cursor(input.cursor)?;
        let sort = SearchSort::from_raw(input.sort)?;
        let has_filter = status.is_some() || date_from.is_some() || date_to.is_some();

        if term.is_none() && !has_filter {
            return Ok(None);
        }

        let term = term.unwrap_or_default();
        let pattern = format!("%{}%", escape_like_pattern(&term));
        let status_pattern = status
            .as_ref()
            .map(|value| format!("%{}%", escape_like_pattern(value)));

        Ok(Some(Self {
            term,
            pattern,
            status,
            status_pattern,
            date_from,
            date_to,
            limit,
            cursor,
            sort,
        }))
    }

    #[allow(dead_code)]
    pub fn from_raw(raw: Option<&str>) -> Option<Self> {
        Self::from_input(SearchQueryInput {
            q: raw,
            ..SearchQueryInput::default()
        })
        .ok()
        .flatten()
    }

    pub fn provider_limit(&self) -> i64 {
        self.cursor.saturating_add(self.limit).saturating_add(1) as i64
    }

    pub fn highlight_terms(&self) -> Vec<&str> {
        [&self.term, self.status.as_deref().unwrap_or_default()]
            .into_iter()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .collect()
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SearchQueryInput<'a> {
    pub q: Option<&'a str>,
    pub status: Option<&'a str>,
    pub date_from: Option<&'a str>,
    pub date_to: Option<&'a str>,
    pub limit: Option<&'a str>,
    pub cursor: Option<&'a str>,
    pub sort: Option<&'a str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SearchSort {
    UpdatedDesc,
    UpdatedAsc,
    Relevance,
    Status,
}

impl SearchSort {
    fn from_raw(raw: Option<&str>) -> Result<Self, SearchQueryError> {
        match raw.unwrap_or("updated_desc").trim() {
            "" | "updated_desc" => Ok(Self::UpdatedDesc),
            "updated_asc" => Ok(Self::UpdatedAsc),
            "relevance" => Ok(Self::Relevance),
            "status" => Ok(Self::Status),
            _ => Err(SearchQueryError::new("invalid_sort")),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SearchQueryError {
    pub code: &'static str,
}

impl SearchQueryError {
    fn new(code: &'static str) -> Self {
        Self { code }
    }
}

fn normalize_query(raw: Option<&str>) -> Option<String> {
    let value = raw?.trim();
    (value.chars().count() >= MIN_QUERY_LEN).then(|| value.to_string())
}

fn escape_like_pattern(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

fn parse_limit(raw: Option<&str>) -> Result<usize, SearchQueryError> {
    match raw.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => value
            .parse::<usize>()
            .map(|limit| limit.clamp(1, MAX_LIMIT))
            .map_err(|_| SearchQueryError::new("invalid_limit")),
        None => Ok(DEFAULT_LIMIT),
    }
}

fn parse_cursor(raw: Option<&str>) -> Result<usize, SearchQueryError> {
    match raw.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => value
            .parse::<usize>()
            .map_err(|_| SearchQueryError::new("invalid_cursor")),
        None => Ok(0),
    }
}

fn parse_date_filter(
    raw: Option<&str>,
    error_code: &'static str,
) -> Result<Option<DateTime<Utc>>, SearchQueryError> {
    let Some(value) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    if let Ok(value) = DateTime::parse_from_rfc3339(value) {
        return Ok(Some(value.with_timezone(&Utc)));
    }

    let date = NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| SearchQueryError::new(error_code))?;
    let datetime = date
        .and_hms_opt(0, 0, 0)
        .ok_or_else(|| SearchQueryError::new(error_code))?;
    Ok(Some(DateTime::from_naive_utc_and_offset(datetime, Utc)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_or_blank_queries_do_not_hit_database() {
        assert_eq!(SearchQuerySpec::from_raw(Some("  ")), None);
        assert_eq!(SearchQuerySpec::from_raw(Some("a")), None);
        assert_eq!(
            SearchQuerySpec::from_raw(Some("ab")).map(|query| query.term),
            Some("ab".to_string())
        );
    }

    #[test]
    fn like_patterns_escape_wildcards() {
        assert_eq!(
            SearchQuerySpec::from_raw(Some("SBR_%"))
                .map(|query| query.pattern)
                .as_deref(),
            Some("%SBR\\_\\%%")
        );
    }

    #[test]
    fn filters_allow_empty_query() {
        let query = SearchQuerySpec::from_input(SearchQueryInput {
            status: Some("entered"),
            ..SearchQueryInput::default()
        })
        .unwrap()
        .unwrap();

        assert_eq!(query.term, "");
        assert_eq!(query.pattern, "%%");
        assert_eq!(query.status.as_deref(), Some("entered"));
    }

    #[test]
    fn limit_is_capped_and_cursor_is_parsed() {
        let query = SearchQuerySpec::from_input(SearchQueryInput {
            q: Some("SBR"),
            limit: Some("500"),
            cursor: Some("25"),
            ..SearchQueryInput::default()
        })
        .unwrap()
        .unwrap();

        assert_eq!(query.limit, 100);
        assert_eq!(query.cursor, 25);
        assert_eq!(query.provider_limit(), 126);
    }

    #[test]
    fn highlight_terms_include_query_and_status_filter() {
        let query = SearchQuerySpec::from_input(SearchQueryInput {
            q: Some("SBR"),
            status: Some("entered"),
            ..SearchQueryInput::default()
        })
        .unwrap()
        .unwrap();

        assert_eq!(query.highlight_terms(), vec!["SBR", "entered"]);
    }

    #[test]
    fn date_filters_parse_dates_and_rfc3339() {
        let query = SearchQuerySpec::from_input(SearchQueryInput {
            q: Some("SBR"),
            date_from: Some("2026-05-01"),
            date_to: Some("2026-05-23T12:00:00Z"),
            ..SearchQueryInput::default()
        })
        .unwrap()
        .unwrap();

        assert!(query.date_from.is_some());
        assert!(query.date_to.is_some());
    }

    #[test]
    fn invalid_query_parameters_return_machine_codes() {
        assert_eq!(
            SearchQuerySpec::from_input(SearchQueryInput {
                q: Some("SBR"),
                limit: Some("a lot"),
                ..SearchQueryInput::default()
            })
            .unwrap_err()
            .code,
            "invalid_limit"
        );
        assert_eq!(
            SearchQuerySpec::from_input(SearchQueryInput {
                q: Some("SBR"),
                sort: Some("surprise"),
                ..SearchQueryInput::default()
            })
            .unwrap_err()
            .code,
            "invalid_sort"
        );
    }
}
