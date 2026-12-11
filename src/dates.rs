//! Dates with day accuracy, `YYYY-MM-DD`, and today in the local time zone. The Rust standard
//! library has no local time zone, so today comes from `date +%F`, or from `TODOER_TODAY`.
//! `Clock` gives the local time of day, `HH:MM`, for `goal exec`. It reads `date +%H:%M`, or
//! `TODOER_NOW`, once, and adds the time that passes.

use std::fmt;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    days: i64,
}

impl Date {
    pub fn from_ymd(year: i64, month: u32, day: u32) -> Option<Date> {
        if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return None;
        }
        Some(Date {
            days: days_from_civil(year, month, day),
        })
    }

    pub fn parse(text: &str) -> Option<Date> {
        let bytes = text.as_bytes();
        let digits = |range: std::ops::Range<usize>| {
            bytes[range.clone()]
                .iter()
                .all(u8::is_ascii_digit)
                .then(|| text[range].parse::<i64>().ok())
                .flatten()
        };
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return None;
        }
        let year = digits(0..4)?;
        let month = u32::try_from(digits(5..7)?).ok()?;
        let day = u32::try_from(digits(8..10)?).ok()?;
        Date::from_ymd(year, month, day)
    }

    pub fn add_days(self, days: i64) -> Date {
        Date {
            days: self.days + days,
        }
    }

    pub fn days_from(self, earlier: Date) -> i64 {
        self.days - earlier.days
    }
}

impl fmt::Display for Date {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        let (year, month, day) = civil_from_days(self.days);
        write!(out, "{year:04}-{month:02}-{day:02}")
    }
}

pub fn parse(text: &str) -> Result<Date, String> {
    Date::parse(text.trim()).ok_or_else(|| format!("bad date '{text}' - use YYYY-MM-DD"))
}

pub fn today() -> Result<Date, String> {
    if let Some(text) = std::env::var("TODOER_TODAY")
        .ok()
        .filter(|text| !text.is_empty())
    {
        return parse(&text);
    }
    let output = std::process::Command::new("date")
        .arg("+%F")
        .output()
        .map_err(|error| format!("cannot run date to read today: {error}"))?;
    let text = String::from_utf8_lossy(&output.stdout);
    Date::parse(text.trim()).ok_or_else(|| {
        format!(
            "date +%F printed '{}', not a date - check the date command",
            text.trim()
        )
    })
}

pub struct Clock {
    start: Instant,
    minutes: u64,
}

impl Clock {
    pub fn start() -> Result<Clock, String> {
        let text = match std::env::var("TODOER_NOW")
            .ok()
            .filter(|text| !text.is_empty())
        {
            Some(text) => text,
            None => {
                let output = std::process::Command::new("date")
                    .arg("+%H:%M")
                    .output()
                    .map_err(|error| format!("cannot run date to read the time: {error}"))?;
                String::from_utf8_lossy(&output.stdout).trim().to_string()
            }
        };
        let minutes = parse_time(&text)
            .ok_or_else(|| format!("bad time '{text}' - the time must be HH:MM"))?;
        Ok(Clock {
            start: Instant::now(),
            minutes,
        })
    }

    pub fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }

    pub fn at(&self, later: Duration) -> String {
        let minutes = self.minutes + (self.elapsed() + later).as_secs() / 60;
        format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60)
    }

    pub fn now(&self) -> String {
        self.at(Duration::ZERO)
    }
}

fn parse_time(text: &str) -> Option<u64> {
    let (hours, minutes) = text.trim().split_once(':')?;
    let digits = |part: &str| {
        (part.len() == 2 && part.bytes().all(|byte| byte.is_ascii_digit()))
            .then(|| part.parse::<u64>().ok())
            .flatten()
    };
    let (hours, minutes) = (digits(hours)?, digits(minutes)?);
    (hours < 24 && minutes < 60).then_some(hours * 60 + minutes)
}

pub fn span(duration: Duration) -> String {
    let minutes = duration.as_secs() / 60;
    if minutes < 60 {
        format!("{minutes}m")
    } else {
        format!("{}h{:02}m", minutes / 60, minutes % 60)
    }
}

fn is_leap(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i64, month: u32) -> u32 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month = i64::from(month);
    let shifted = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * shifted + 2) / 5 + i64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month as u32, day as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(text: &str) -> Date {
        Date::parse(text).unwrap()
    }

    #[test]
    fn parses_and_prints_dates() {
        for text in [
            "1970-01-01",
            "2026-12-18",
            "2024-02-29",
            "2000-02-29",
            "0001-01-01",
        ] {
            assert_eq!(date(text).to_string(), text);
        }
        assert_eq!(date("1970-01-01").days, 0);
        assert_eq!(date("2026-12-18").days_from(date("2026-12-11")), 7);
    }

    #[test]
    fn refuses_bad_dates() {
        let bad = [
            "2026-13-01",
            "2026-00-10",
            "2026-02-29",
            "1900-02-29",
            "2026-04-31",
            "2026-12-00",
            "2026-1-01",
            "26-12-18",
            "2026/12/18",
            "2026-12-18x",
            "+026-12-18",
            "",
        ];
        for text in bad {
            assert_eq!(Date::parse(text), None, "{text}");
        }
        assert_eq!(
            parse("2026-13-01").unwrap_err(),
            "bad date '2026-13-01' - use YYYY-MM-DD"
        );
    }

    #[test]
    fn adds_days() {
        let cases = [
            ("2026-12-11", 0, "2026-12-11"),
            ("2026-01-31", 1, "2026-02-01"),
            ("2026-04-30", 1, "2026-05-01"),
            ("2026-12-31", 1, "2027-01-01"),
            ("2026-12-25", 10, "2027-01-04"),
            ("2028-02-28", 1, "2028-02-29"),
            ("2028-02-29", 1, "2028-03-01"),
            ("2027-02-28", 1, "2027-03-01"),
            ("2100-02-28", 1, "2100-03-01"),
            ("2000-02-28", 1, "2000-02-29"),
            ("2026-12-11", 365, "2027-12-11"),
            ("2028-01-01", 366, "2029-01-01"),
        ];
        for (start, days, end) in cases {
            assert_eq!(
                date(start).add_days(days).to_string(),
                end,
                "{start} + {days}"
            );
        }
        assert!(date("2026-12-31") < date("2027-01-01"));
    }

    #[test]
    fn reads_times_and_spans() {
        assert_eq!(parse_time("14:02"), Some(842));
        assert_eq!(parse_time("00:00"), Some(0));
        for bad in ["24:00", "12:60", "1:00", "12-00", ""] {
            assert_eq!(parse_time(bad), None, "{bad}");
        }
        let clock = Clock {
            start: Instant::now(),
            minutes: 23 * 60 + 50,
        };
        assert_eq!(clock.at(Duration::from_secs(15 * 60)), "00:05");
        assert_eq!(span(Duration::from_secs(29 * 60 + 59)), "29m");
        assert_eq!(span(Duration::from_secs(2 * 3600 + 8 * 60)), "2h08m");
    }
}
