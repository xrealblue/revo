use chrono::{DateTime, Utc};
use cron::Schedule;
use std::str::FromStr;

/// The `cron` crate (0.12) requires 6–7 fields: `sec min hour dom month dow [year]`.
/// Standard 5-field cron expressions (min hour dom month dow) are very common, so we
/// transparently prepend a `0` seconds field when exactly 5 fields are present.
fn normalize_cron(expr: &str) -> String {
    let trimmed = expr.trim();
    let field_count = trimmed.split_whitespace().count();
    if field_count == 5 {
        format!("0 {trimmed}")
    } else {
        trimmed.to_string()
    }
}

pub fn validate_cron_expression(expr: &str) -> Result<(), String> {
    if let Some(rest) = expr.strip_prefix("interval:") {
        let secs: u64 = rest
            .trim()
            .parse()
            .map_err(|_| "interval must be a number of seconds".to_string())?;
        if secs == 0 {
            return Err("interval must be at least 1 second".into());
        }
        return Ok(());
    }

    let normalized = normalize_cron(expr);
    Schedule::from_str(&normalized).map_err(|e| format!("invalid cron expression: {e}"))?;
    Ok(())
}

pub fn calculate_next_run(expr: &str, _from: DateTime<Utc>) -> Result<DateTime<Utc>, String> {
    if let Some(rest) = expr.strip_prefix("interval:") {
        let secs: u64 = rest
            .trim()
            .parse()
            .map_err(|_| "interval must be a number of seconds".to_string())?;
        if secs == 0 {
            return Err("interval must be at least 1 second".into());
        }
        return Ok(Utc::now() + chrono::Duration::seconds(secs as i64));
    }

    let normalized = normalize_cron(expr);
    let schedule = Schedule::from_str(&normalized).map_err(|e| format!("invalid cron expression: {e}"))?;
    schedule
        .upcoming(Utc)
        .next()
        .ok_or_else(|| "no upcoming runs for cron expression".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_field_cron_validates() {
        assert!(validate_cron_expression("*/1 * * * *").is_ok());
        assert!(validate_cron_expression("*/5 * * * *").is_ok());
        assert!(validate_cron_expression("0 * * * *").is_ok());
        assert!(validate_cron_expression("0 */6 * * *").is_ok());
        assert!(validate_cron_expression("0 0 * * *").is_ok());
        assert!(validate_cron_expression("0 9 * * 1-5").is_ok());
    }

    #[test]
    fn five_field_cron_calculates_next_run() {
        let next = calculate_next_run("*/5 * * * *", Utc::now());
        assert!(next.is_ok());
    }

    #[test]
    fn six_field_cron_still_works() {
        assert!(validate_cron_expression("0 */5 * * * *").is_ok());
    }

    #[test]
    fn invalid_cron_still_fails() {
        assert!(validate_cron_expression("not a cron").is_err());
        assert!(validate_cron_expression("* * * *").is_err());
    }

    #[test]
    fn interval_still_works() {
        assert!(validate_cron_expression("interval:30").is_ok());
        assert!(calculate_next_run("interval:30", Utc::now()).is_ok());
    }
}
