use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

/// A day. An earlier day is less than a later one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    year: u32,
    month: u32,
    day: u32,
}

impl Date {
    /// Reads a day written as 2026-11-06. Gives nothing for a day that isn't in the calendar.
    pub fn parse(text: &str) -> Option<Date> {
        let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
        let parts: Vec<&str> = text.split('-').collect();
        let [y, m, d] = parts[..] else {
            return None;
        };
        if (y.len(), m.len(), d.len()) != (4, 2, 2) || !parts.iter().all(|p| digits(p)) {
            return None;
        }
        let date = Date {
            year: y.parse().ok()?,
            month: m.parse().ok()?,
            day: d.parse().ok()?,
        };
        let in_calendar = (1..=12).contains(&date.month)
            && (1..=days_in(date.year, date.month)).contains(&date.day);
        in_calendar.then_some(date)
    }

    /// The day in UTC. A time before 1970 gives the first day of 1970.
    pub fn from_time(time: SystemTime) -> Date {
        let seconds = time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let mut days = seconds / 86_400;
        let (mut year, mut month) = (1970, 1);
        while days >= u64::from(days_in(year, month)) {
            days -= u64::from(days_in(year, month));
            month += 1;
            if month > 12 {
                (year, month) = (year + 1, 1);
            }
        }
        Date {
            year,
            month,
            day: days as u32 + 1,
        }
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

fn days_in(year: u32, month: u32) -> u32 {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 31,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_time_gives_its_day() {
        for (seconds, day) in [
            (0, "1970-01-01"),
            (951_782_400, "2000-02-29"),
            (1_798_761_599, "2026-12-31"),
            (1_798_761_600, "2027-01-01"),
        ] {
            let time = UNIX_EPOCH + Duration::from_secs(seconds);
            assert_eq!(Date::from_time(time).to_string(), day);
        }
    }

    #[test]
    fn only_a_day_in_the_calendar_is_read() {
        assert_eq!(Date::parse("2028-02-29").unwrap().to_string(), "2028-02-29");
        for text in [
            "2026-02-29",
            "2026-13-01",
            "2026-11-00",
            "2026-1-06",
            "+026-11-06",
            "Friday",
        ] {
            assert_eq!(Date::parse(text), None, "{text}");
        }
    }
}
