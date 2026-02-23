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

/// Convert a 24-hour time string "HH:MM" to 12-hour format with AM/PM.
/// e.g., "21:00" -> "9:00 PM", "00:30" -> "12:30 AM"
/// Returns "N/A" for invalid input.
pub fn format_time_with_period(time_str: &str) -> String {
  let parts: Vec<&str> = time_str.split(':').collect();
  if parts.len() != 2 {
    return "N/A".to_string();
  }

  let Ok(hours) = parts[0].parse::<u32>() else {
    return "N/A".to_string();
  };

  let Ok(minutes) = parts[1].parse::<u32>() else {
    return "N/A".to_string();
  };

  let period = if hours >= 12 { "PM" } else { "AM" };
  let hours12 = if hours % 12 == 0 { 12 } else { hours % 12 };

  format!("{hours12}:{minutes:02} {period}")
}

/// Convert a time string "HH:MM" to minutes since midnight. Returns -1 if invalid.
pub fn convert_time_to_minutes(time_str: &str) -> i32 {
  let parts: Vec<&str> = time_str.split(':').collect();
  if parts.len() != 2 {
    return -1;
  }

  let Ok(hours) = parts[0].parse::<i32>() else {
    return -1;
  };

  let Ok(minutes) = parts[1].parse::<i32>() else {
    return -1;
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
  fn test_format_time_with_period() {
    assert_eq!(format_time_with_period("21:00"), "9:00 PM");
    assert_eq!(format_time_with_period("09:30"), "9:30 AM");
    assert_eq!(format_time_with_period("00:00"), "12:00 AM");
    assert_eq!(format_time_with_period("00:15"), "12:15 AM");
    assert_eq!(format_time_with_period("12:00"), "12:00 PM");
    assert_eq!(format_time_with_period("13:45"), "1:45 PM");
    assert_eq!(format_time_with_period("invalid"), "N/A");
    assert_eq!(format_time_with_period(""), "N/A");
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
