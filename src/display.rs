//! Pure formatting helpers shared by the profile views.

pub fn format_optional_number(number: Option<u32>) -> String {
    number.map_or_else(|| "N/A".to_string(), |number| number.to_string())
}

pub fn format_date_prefix(date: Option<&str>) -> String {
    date.map_or_else(|| "N/A".to_string(), |date| date.chars().take(10).collect())
}

pub fn format_playtime(seconds: u32) -> String {
    format!("{}h", seconds / 3600)
}

pub fn format_pp(pp: f64) -> String {
    format!("{pp:.0}pp")
}

pub fn format_accuracy(accuracy: f64) -> String {
    format!("{accuracy:.2}%")
}

pub fn format_progress(progress: u32) -> String {
    format!("{progress}%")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optional_numbers_show_na_for_missing_values() {
        assert_eq!(format_optional_number(Some(42)), "42");
        assert_eq!(format_optional_number(None), "N/A");
    }

    #[test]
    fn date_prefix_keeps_only_the_date_portion() {
        assert_eq!(
            format_date_prefix(Some("2024-03-15T12:34:56+00:00")),
            "2024-03-15"
        );
        assert_eq!(format_date_prefix(Some("2024-03-15")), "2024-03-15");
        assert_eq!(format_date_prefix(Some("short")), "short");
        assert_eq!(format_date_prefix(None), "N/A");
    }

    #[test]
    fn playtime_is_formatted_in_whole_hours() {
        assert_eq!(format_playtime(0), "0h");
        assert_eq!(format_playtime(3599), "0h");
        assert_eq!(format_playtime(3600), "1h");
        assert_eq!(format_playtime(9000), "2h");
    }

    #[test]
    fn numeric_statistics_use_expected_precision() {
        assert_eq!(format_pp(1234.56), "1235pp");
        assert_eq!(format_accuracy(98.765), "98.77%");
        assert_eq!(format_progress(42), "42%");
    }
}
