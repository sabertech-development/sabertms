use chrono::{DateTime, NaiveDate, Utc};

const DEFAULT_LIMIT: usize = 50;
const MAX_LIMIT: usize = 100;
const MAX_CURSOR: usize = 5_000;
const MIN_QUERY_LEN: usize = 2;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SearchQuerySpec {
    pub term: String,
    pub pattern: String,
    pub compact_term: String,
    pub compact_pattern: String,
    pub digits_term: String,
    pub digits_pattern: String,
    pub city_state: Option<CityStateQuery>,
    pub status: Option<String>,
    pub status_pattern: Option<String>,
    pub date_from: Option<DateTime<Utc>>,
    pub date_to: Option<DateTime<Utc>>,
    pub limit: usize,
    pub cursor: usize,
    pub sort: SearchSort,
    pub include_history: bool,
    pub company_name: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CityStateQuery {
    pub city_pattern: String,
    pub state_abbrev_pattern: String,
    pub state_name_pattern: String,
}

impl SearchQuerySpec {
    pub fn from_input(input: SearchQueryInput<'_>) -> Result<Option<Self>, SearchQueryError> {
        let term = normalize_query(input.q)?;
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
        let include_history = parse_include_history(input.include_history);
        let has_filter = status.is_some() || date_from.is_some() || date_to.is_some();

        if term.is_none() && !has_filter {
            return Ok(None);
        }

        let term = term.unwrap_or_default();
        let pattern = format!("%{}%", escape_like_pattern(&term));
        let compact_term = compact_alphanumeric(&term);
        let compact_pattern = format!("%{}%", escape_like_pattern(&compact_term));
        let digits_term = digits_only(&term);
        let digits_pattern = format!("%{}%", escape_like_pattern(&digits_term));
        let city_state = parse_city_state_query(&term);
        let status_pattern = status
            .as_ref()
            .map(|value| format!("%{}%", escape_like_pattern(value)));

        Ok(Some(Self {
            term,
            pattern,
            compact_term,
            compact_pattern,
            digits_term,
            digits_pattern,
            city_state,
            status,
            status_pattern,
            date_from,
            date_to,
            limit,
            cursor,
            sort,
            include_history,
            company_name: None,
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

    #[allow(dead_code)]
    pub fn highlight_terms(&self) -> Vec<&str> {
        [&self.term, self.status.as_deref().unwrap_or_default()]
            .into_iter()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .collect()
    }

    pub fn for_company(mut self, company_name: Option<&str>) -> Self {
        self.company_name = company_name
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);
        self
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
    pub include_history: Option<&'a str>,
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

fn normalize_query(raw: Option<&str>) -> Result<Option<String>, SearchQueryError> {
    let Some(value) = raw.map(str::trim) else {
        return Ok(None);
    };
    if is_wildcard_only_query(value) {
        return Err(SearchQueryError::new("invalid_query"));
    }
    let normalized = normalize_common_logistics_terms(value);
    Ok((normalized.chars().count() >= MIN_QUERY_LEN).then_some(normalized))
}

fn is_wildcard_only_query(value: &str) -> bool {
    let has_wildcard = value.chars().any(|ch| matches!(ch, '%' | '_' | '*' | '?'));
    has_wildcard
        && value
            .chars()
            .filter(|ch| !ch.is_whitespace() && !matches!(ch, '%' | '_' | '*' | '?'))
            .count()
            < MIN_QUERY_LEN
}

fn normalize_common_logistics_terms(value: &str) -> String {
    value
        .split_whitespace()
        .map(|part| match part.to_ascii_lowercase().as_str() {
            "reefer" | "rf" => "refrigerated".to_string(),
            "van" | "v" => "dry van".to_string(),
            "flatbed" | "fb" => "flatbed".to_string(),
            "tl" | "truckload" => "truckload".to_string(),
            "ltl" => "ltl".to_string(),
            _ => part.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn compact_alphanumeric(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase()
}

fn digits_only(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_digit()).collect()
}

fn parse_city_state_query(value: &str) -> Option<CityStateQuery> {
    let value = value.trim();
    let (city, state) = value.rsplit_once(',').or_else(|| value.rsplit_once(' '))?;
    let city = city.trim();
    let state = state.trim().trim_end_matches('.');
    if city.chars().count() < 2 || state.is_empty() {
        return None;
    }

    let (state_abbrev, state_name) = normalize_state(state)?;
    Some(CityStateQuery {
        city_pattern: format!("%{}%", escape_like_pattern(city)),
        state_abbrev_pattern: format!("%{}%", escape_like_pattern(state_abbrev)),
        state_name_pattern: format!("%{}%", escape_like_pattern(state_name)),
    })
}

fn normalize_state(value: &str) -> Option<(&'static str, &'static str)> {
    let value = value.trim().to_ascii_lowercase();
    STATE_ALIASES
        .iter()
        .find(|(abbrev, name)| value == *abbrev || value == *name)
        .copied()
}

const STATE_ALIASES: &[(&str, &str)] = &[
    ("al", "alabama"),
    ("ak", "alaska"),
    ("az", "arizona"),
    ("ar", "arkansas"),
    ("ca", "california"),
    ("co", "colorado"),
    ("ct", "connecticut"),
    ("de", "delaware"),
    ("fl", "florida"),
    ("ga", "georgia"),
    ("ia", "iowa"),
    ("id", "idaho"),
    ("il", "illinois"),
    ("in", "indiana"),
    ("ks", "kansas"),
    ("ky", "kentucky"),
    ("la", "louisiana"),
    ("ma", "massachusetts"),
    ("md", "maryland"),
    ("me", "maine"),
    ("mi", "michigan"),
    ("mn", "minnesota"),
    ("mo", "missouri"),
    ("ms", "mississippi"),
    ("mt", "montana"),
    ("nc", "north carolina"),
    ("nd", "north dakota"),
    ("ne", "nebraska"),
    ("nh", "new hampshire"),
    ("nj", "new jersey"),
    ("nm", "new mexico"),
    ("nv", "nevada"),
    ("ny", "new york"),
    ("oh", "ohio"),
    ("ok", "oklahoma"),
    ("or", "oregon"),
    ("pa", "pennsylvania"),
    ("ri", "rhode island"),
    ("sc", "south carolina"),
    ("sd", "south dakota"),
    ("tn", "tennessee"),
    ("tx", "texas"),
    ("ut", "utah"),
    ("va", "virginia"),
    ("vt", "vermont"),
    ("wa", "washington"),
    ("wi", "wisconsin"),
    ("wv", "west virginia"),
    ("wy", "wyoming"),
];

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
            .map(|cursor| cursor.min(MAX_CURSOR))
            .map_err(|_| SearchQueryError::new("invalid_cursor")),
        None => Ok(0),
    }
}

fn parse_include_history(raw: Option<&str>) -> bool {
    matches!(
        raw.unwrap_or_default().trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "yes" | "include" | "include_history" | "history" | "all"
    )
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
    fn logistics_identifiers_are_normalized_for_provider_lookup() {
        let query = SearchQuerySpec::from_raw(Some(" MC-123 456 ")).unwrap();

        assert_eq!(query.term, "MC-123 456");
        assert_eq!(query.compact_term, "mc123456");
        assert_eq!(query.digits_term, "123456");
        assert_eq!(query.compact_pattern, "%mc123456%");
        assert_eq!(query.digits_pattern, "%123456%");
    }

    #[test]
    fn broad_identifier_labels_are_normalized_without_weakening_term_value() {
        let query = SearchQuerySpec::from_raw(Some("PRO # 123-456")).unwrap();

        assert_eq!(query.term, "PRO # 123-456");
        assert_eq!(query.compact_term, "pro123456");
        assert_eq!(query.digits_term, "123456");

        let vin = SearchQuerySpec::from_raw(Some("vin 1HG-CM82633A004352")).unwrap();
        assert_eq!(vin.compact_term, "vin1hgcm82633a004352");

        let email = SearchQuerySpec::from_raw(Some("Dispatch+West@Carrier.Example")).unwrap();
        assert_eq!(email.compact_term, "dispatchwestcarrierexample");
    }

    #[test]
    fn phone_numbers_are_normalized_to_digits() {
        let query = SearchQuerySpec::from_raw(Some("(214) 555-0199")).unwrap();

        assert_eq!(query.digits_term, "2145550199");
        assert_eq!(query.digits_pattern, "%2145550199%");
    }

    #[test]
    fn city_state_pairs_accept_abbrev_and_full_state_names() {
        let dallas_tx = SearchQuerySpec::from_raw(Some("Dallas TX"))
            .unwrap()
            .city_state
            .unwrap();
        assert_eq!(dallas_tx.city_pattern, "%Dallas%");
        assert_eq!(dallas_tx.state_abbrev_pattern, "%tx%");
        assert_eq!(dallas_tx.state_name_pattern, "%texas%");

        let miami_florida = SearchQuerySpec::from_raw(Some("Miami, Florida"))
            .unwrap()
            .city_state
            .unwrap();
        assert_eq!(miami_florida.state_abbrev_pattern, "%fl%");
    }

    #[test]
    fn common_equipment_abbreviations_are_normalized() {
        assert_eq!(
            SearchQuerySpec::from_raw(Some("reefer")).map(|query| query.term),
            Some("refrigerated".to_string())
        );
        assert_eq!(
            SearchQuerySpec::from_raw(Some("fb")).map(|query| query.term),
            Some("flatbed".to_string())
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
    fn include_history_is_explicit_opt_in() {
        let default_query = SearchQuerySpec::from_input(SearchQueryInput {
            q: Some("SBR"),
            ..SearchQueryInput::default()
        })
        .unwrap()
        .unwrap();
        let historical_query = SearchQuerySpec::from_input(SearchQueryInput {
            q: Some("SBR"),
            include_history: Some("all"),
            ..SearchQueryInput::default()
        })
        .unwrap()
        .unwrap();

        assert!(!default_query.include_history);
        assert!(historical_query.include_history);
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
    fn cursor_is_capped_to_bounded_window() {
        let query = SearchQuerySpec::from_input(SearchQueryInput {
            q: Some("SBR"),
            limit: Some("100"),
            cursor: Some("500000"),
            ..SearchQueryInput::default()
        })
        .unwrap()
        .unwrap();

        assert_eq!(query.cursor, 5_000);
        assert_eq!(query.provider_limit(), 5_101);
    }

    #[test]
    fn wildcard_only_queries_are_rejected_before_provider_execution() {
        let error = SearchQuerySpec::from_input(SearchQueryInput {
            q: Some("% _ *"),
            ..SearchQueryInput::default()
        })
        .unwrap_err();

        assert_eq!(error.code, "invalid_query");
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
