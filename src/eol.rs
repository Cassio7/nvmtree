//! End-of-life dates of Node release lines, built in so they show up offline.
//! Lines missing from the table get no claim at all, so it only needs a new
//! row when a new line is scheduled.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// `(line, end date)` from
/// <https://github.com/nodejs/Release/blob/main/schedule.json>. Dates are
/// `YYYY-MM-DD`, so they compare as text.
const SCHEDULE: &[((u64, u64), &str)] = &[
    ((0, 8), "2014-07-31"),
    ((0, 10), "2016-10-31"),
    ((0, 12), "2016-12-31"),
    ((4, 0), "2018-04-30"),
    ((5, 0), "2016-06-30"),
    ((6, 0), "2019-04-30"),
    ((7, 0), "2017-06-30"),
    ((8, 0), "2019-12-31"),
    ((9, 0), "2018-06-30"),
    ((10, 0), "2021-04-30"),
    ((11, 0), "2019-06-01"),
    ((12, 0), "2022-04-30"),
    ((13, 0), "2020-06-01"),
    ((14, 0), "2023-04-30"),
    ((15, 0), "2021-06-01"),
    ((16, 0), "2023-09-11"),
    ((17, 0), "2022-06-01"),
    ((18, 0), "2025-04-30"),
    ((19, 0), "2023-06-01"),
    ((20, 0), "2026-04-30"),
    ((21, 0), "2024-06-01"),
    ((22, 0), "2027-04-30"),
    ((23, 0), "2025-06-01"),
    ((24, 0), "2028-04-30"),
    ((25, 0), "2026-06-01"),
    ((26, 0), "2029-04-30"),
    ((27, 0), "2030-04-30"),
];

/// How long before its end of life a line counts as ending soon (~6 months).
const SOON: Duration = Duration::from_secs(182 * 86_400);

/// When a version's release line stops getting fixes, security ones included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Eol {
    /// `YYYY-MM-DD`.
    pub date: &'static str,
    /// Whether that day has come.
    pub reached: bool,
    /// Whether it comes within [`SOON`] (also true once reached).
    pub soon: bool,
}

/// End of life of the line `version` belongs to, as of `now`; `None` when
/// its date isn't known.
pub fn of(version: (u64, u64, u64), now: SystemTime) -> Option<Eol> {
    let line = crate::node::line(version);
    let (_, date) = SCHEDULE.iter().find(|(l, _)| *l == line)?;
    Some(Eol {
        date,
        reached: iso_date(now).as_str() >= *date,
        soon: iso_date(now + SOON).as_str() >= *date,
    })
}

/// The UTC date of `time` as `YYYY-MM-DD` (Howard Hinnant's
/// `civil_from_days`, for dates from 1970 on).
fn iso_date(time: SystemTime) -> String {
    let since_epoch = time.duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO);
    // Days since 0000-03-01: years starting in March end with the leap day.
    let days = since_epoch.as_secs() / 86_400 + 719_468;
    let era = days / 146_097;
    let day_of_era = days % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = (shifted_month + 2) % 12 + 1;
    let year = era * 400 + year_of_era + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(secs: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(secs)
    }

    #[test]
    fn formats_dates() {
        assert_eq!(iso_date(at(0)), "1970-01-01");
        assert_eq!(iso_date(at(951_782_400)), "2000-02-29");
        assert_eq!(iso_date(at(951_868_800)), "2000-03-01");
        assert_eq!(iso_date(at(1_735_689_599)), "2024-12-31");
        assert_eq!(iso_date(at(1_735_689_600)), "2025-01-01");
        // A clock before 1970 doesn't panic.
        assert_eq!(iso_date(UNIX_EPOCH - Duration::from_secs(1)), "1970-01-01");
    }

    #[test]
    fn reached_from_the_end_date_on() {
        // 2022-04-30T00:00:00Z
        let end = 1_651_276_800;
        let eol = |secs| of((12, 22, 12), at(secs)).unwrap();
        assert_eq!(eol(end).date, "2022-04-30");
        assert!(!eol(end - 1).reached);
        assert!(eol(end).reached);

        let soon = end - SOON.as_secs();
        assert!(!eol(soon - 1).soon);
        assert!(eol(soon).soon && !eol(soon).reached);
        assert!(eol(end).soon);
    }

    #[test]
    fn matches_release_lines() {
        let date = |v| of(v, at(0)).map(|e| e.date);
        // Before 1.0 every minor is its own line.
        assert_eq!(date((0, 10, 48)), Some("2016-10-31"));
        assert_eq!(date((0, 12, 18)), Some("2016-12-31"));
        assert_eq!(date((24, 22, 1)), Some("2028-04-30"));
        // Not in the schedule: no claim.
        assert_eq!(date((0, 11, 16)), None);
        assert_eq!(date((99, 0, 0)), None);
    }

    #[test]
    fn schedule_is_well_formed() {
        assert!(SCHEDULE.is_sorted_by(|a, b| a.0 < b.0));
        for (line, date) in SCHEDULE {
            let shape: String = date
                .chars()
                .map(|c| if c.is_ascii_digit() { '0' } else { c })
                .collect();
            assert_eq!(shape, "0000-00-00", "{line:?}");
        }
    }
}
