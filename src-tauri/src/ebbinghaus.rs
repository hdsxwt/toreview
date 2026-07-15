use chrono::{NaiveDate, Duration};
use serde::Serialize;

const INTERVALS: [i64; 6] = [1, 2, 4, 7, 15, 30];

#[derive(Debug, Clone, Serialize)]
pub struct ReviewDate {
    pub day_number: i64,
    pub date: String,
}

pub fn generate_review_dates(start_date: &str) -> Vec<ReviewDate> {
    let start = NaiveDate::parse_from_str(start_date, "%Y-%m-%d")
        .expect("Invalid start date format");
    INTERVALS
        .iter()
        .map(|&interval| {
            let d = start + Duration::days(interval);
            ReviewDate {
                day_number: interval,
                date: d.format("%Y-%m-%d").to_string(),
            }
        })
        .collect()
}

pub fn inherit_priority(parent_priority: i32) -> i32 {
    std::cmp::min(parent_priority + 1, 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_review_dates() {
        let dates = generate_review_dates("2026-01-01");
        assert_eq!(dates.len(), 6);
        assert_eq!(dates[0].date, "2026-01-02");
        assert_eq!(dates[1].date, "2026-01-03");
        assert_eq!(dates[2].date, "2026-01-05");
        assert_eq!(dates[3].date, "2026-01-08");
        assert_eq!(dates[4].date, "2026-01-16");
        assert_eq!(dates[5].date, "2026-01-31");
    }

    #[test]
    fn test_inherit_priority() {
        assert_eq!(inherit_priority(1), 2);
        assert_eq!(inherit_priority(2), 3);
        assert_eq!(inherit_priority(3), 4);
        assert_eq!(inherit_priority(4), 4);
    }

    #[test]
    fn test_inherit_priority_clamps_at_4() {
        // Any value should clamp: min(parent+1, 4)
        assert_eq!(inherit_priority(5), 4);
        assert_eq!(inherit_priority(10), 4);
    }

    #[test]
    fn test_review_dates_all_increasing() {
        let dates = generate_review_dates("2026-06-01");
        for w in dates.windows(2) {
            assert!(w[1].date > w[0].date, "dates must be strictly increasing");
        }
    }

    #[test]
    fn test_review_dates_day_numbers() {
        let dates = generate_review_dates("2026-06-01");
        assert_eq!(dates.iter().map(|d| d.day_number).collect::<Vec<_>>(), vec![1, 2, 4, 7, 15, 30]);
    }

    #[test]
    #[should_panic(expected = "Invalid start date format")]
    fn test_invalid_date_format_panics() {
        generate_review_dates("not-a-date");
    }

    #[test]
    fn test_leap_year_boundary() {
        // 2024-02-28 + day 1 = 2024-02-29 (leap day)
        let dates = generate_review_dates("2024-02-28");
        assert_eq!(dates[0].date, "2024-02-29");
    }

    #[test]
    fn test_non_leap_year_february() {
        let dates = generate_review_dates("2025-02-28");
        assert_eq!(dates[0].date, "2025-03-01");
    }

    #[test]
    fn test_year_boundary() {
        let dates = generate_review_dates("2025-12-31");
        assert_eq!(dates[0].date, "2026-01-01");
    }

    #[test]
    fn test_month_boundary() {
        let dates = generate_review_dates("2026-01-31");
        assert_eq!(dates[0].date, "2026-02-01");
    }

    #[test]
    fn test_review_date_struct_serialization() {
        let rd = ReviewDate {
            day_number: 7,
            date: "2026-01-08".into(),
        };
        let json = serde_json::to_string(&rd).unwrap();
        assert!(json.contains("\"day_number\":7"));
        assert!(json.contains("\"date\":\"2026-01-08\""));
    }

    #[test]
    fn test_max_interval_spans_months() {
        let dates = generate_review_dates("2026-01-01");
        // Day 30 = Jan 1 + 30 = Jan 31
        assert_eq!(dates[5].date, "2026-01-31");
    }

    #[test]
    fn test_total_duration_from_start() {
        let dates = generate_review_dates("2026-01-01");
        // Total span: 30 days from start
        assert_eq!(dates[5].date, "2026-01-31");
        assert_eq!(dates[0].date, "2026-01-02");
    }

    #[test]
    fn test_inherit_priority_zero() {
        // Zero is below valid range but clamps
        assert_eq!(inherit_priority(0), 1);
    }

    #[test]
    fn test_inherit_priority_negative() {
        // Negative values: min(-1+1, 4) = min(0, 4) = 0... but actually in Rust, min(0, 4) = 0
        assert_eq!(inherit_priority(-1), 0);
        assert_eq!(inherit_priority(-5), std::cmp::min(-4, 4));
    }
}
