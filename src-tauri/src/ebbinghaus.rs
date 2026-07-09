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
}
