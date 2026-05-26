use chrono::{DateTime, Utc};
#[cfg(target_arch = "wasm32")]
use chrono::TimeZone;

pub fn browser_utc_now() -> DateTime<Utc> {
    #[cfg(target_arch = "wasm32")]
    {
        let millis = js_sys::Date::now() as i64;
        Utc.timestamp_millis_opt(millis)
            .single()
            .unwrap_or_else(unix_epoch)
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        Utc::now()
    }
}

pub fn browser_utc_now_rfc3339() -> String {
    browser_utc_now().to_rfc3339()
}

#[cfg(target_arch = "wasm32")]
fn unix_epoch() -> DateTime<Utc> {
    Utc.timestamp_millis_opt(0)
        .single()
        .expect("unix epoch timestamp is valid")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_utc_now_returns_a_valid_utc_timestamp() {
        let timestamp = browser_utc_now();
        assert!(timestamp.timestamp_millis() > 0);
    }

    #[test]
    fn browser_utc_now_rfc3339_is_parseable() {
        let timestamp = browser_utc_now_rfc3339();
        let parsed = DateTime::parse_from_rfc3339(&timestamp).expect("parse timestamp");
        assert_eq!(parsed.offset(), &chrono::FixedOffset::east_opt(0).unwrap());
    }
}
