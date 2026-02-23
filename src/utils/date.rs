use chrono::Utc;
use chrono_tz::Tz;

/// Get today's date in YYYY-MM-DD format, optionally in a specific timezone.
pub fn today_date(timezone: Option<&str>) -> String {
    let now = Utc::now();

    if let Some(tz_str) = timezone
        && let Ok(tz) = tz_str.parse::<Tz>()
    {
        return now.with_timezone(&tz).format("%Y-%m-%d").to_string();
    }

    now.format("%Y-%m-%d").to_string()
}

/// Convert a time string "HH:MM" to minutes since midnight. Returns -1 if invalid.
pub fn convert_time_to_minutes(time_str: &str) -> i32 {
    let parts: Vec<&str> = time_str.split(':').collect();
    if parts.len() != 2 {
        return -1;
    }

    let hours = match parts[0].parse::<i32>() {
        Ok(h) => h,
        Err(_) => return -1,
    };

    let minutes = match parts[1].parse::<i32>() {
        Ok(m) => m,
        Err(_) => return -1,
    };

    hours * 60 + minutes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_convert_time_to_minutes() {
        assert_eq!(convert_time_to_minutes("00:00"), 0);
        assert_eq!(convert_time_to_minutes("18:00"), 1080);
        assert_eq!(convert_time_to_minutes("21:30"), 1290);
        assert_eq!(convert_time_to_minutes("invalid"), -1);
        assert_eq!(convert_time_to_minutes(""), -1);
    }

    #[test]
    fn test_today_date_no_timezone() {
        let date = today_date(None);
        // Should be in YYYY-MM-DD format
        assert_eq!(date.len(), 10);
        assert!(date.contains('-'));
    }

    #[test]
    fn test_today_date_with_timezone() {
        let date = today_date(Some("America/Los_Angeles"));
        assert_eq!(date.len(), 10);
    }
}
