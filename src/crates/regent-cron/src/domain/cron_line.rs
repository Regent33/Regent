//! A cron line, `30 7 * * 1-5`: minute, hour, day of the month, month, weekday,
//! by this computer's own clock. What a fixed period or one time a day can't
//! say: weekdays, chosen days, twice a day, the first of the month.

use chrono::{Datelike, Duration, Local, NaiveDate, TimeZone};

/// The longest wait there is: a 29 February over a year like 2100.
const HORIZON_DAYS: i64 = 8 * 366;
const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];
const WEEKDAYS: [&str; 7] = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];

/// Each field as the numbers it allows, one bit for each.
pub(super) struct CronLine {
    minutes: u64,
    hours: u64,
    days: u64,
    months: u64,
    weekdays: u64,
    /// A day of the month AND a weekday are given: either will do, as cron has it.
    either_day: bool,
}

impl CronLine {
    pub(super) fn parse(line: &str) -> Option<Self> {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let [minute, hour, day, month, weekday] = fields[..] else {
            return None;
        };
        let weekdays = allowed(weekday, 0, 7, &WEEKDAYS)?;
        Some(Self {
            minutes: allowed(minute, 0, 59, &[])?,
            hours: allowed(hour, 0, 23, &[])?,
            days: allowed(day, 1, 31, &[])?,
            months: allowed(month, 1, 12, &MONTHS)?,
            // Sunday is 0 and 7.
            weekdays: weekdays | (weekdays >> 7 & 1),
            either_day: !day.starts_with('*') && !weekday.starts_with('*'),
        })
    }

    /// The first time after `now`. `None`: it never comes (31 February).
    pub(super) fn next_after(&self, now: f64) -> Option<f64> {
        let today = Local.timestamp_opt(now as i64, 0).single()?.date_naive();
        (0..=HORIZON_DAYS)
            .map(|days| today + Duration::days(days))
            .filter(|day| self.falls_on(*day))
            .find_map(|day| self.first_on(day, now))
    }

    fn falls_on(&self, day: NaiveDate) -> bool {
        let of_month = has(self.days, day.day());
        let of_week = has(self.weekdays, day.weekday().num_days_from_sunday());
        has(self.months, day.month())
            && match self.either_day {
                true => of_month || of_week,
                false => of_month && of_week,
            }
    }

    fn first_on(&self, day: NaiveDate, now: f64) -> Option<f64> {
        (0..24 * 60)
            .map(|minute| (minute / 60, minute % 60))
            .filter(|(hour, minute)| has(self.hours, *hour) && has(self.minutes, *minute))
            .find_map(|(hour, minute)| {
                // `earliest` is None in the hour daylight saving skips: that
                // day has no such time.
                let at = (day.and_hms_opt(hour, minute, 0)?)
                    .and_local_timezone(Local)
                    .earliest()?
                    .timestamp() as f64;
                (at > now).then_some(at)
            })
    }
}

fn has(bits: u64, number: u32) -> bool {
    bits >> number & 1 == 1
}

/// `*`, `5`, `1-5`, `*/15`, `9,17` and names, within `low..=high`.
fn allowed(field: &str, low: u32, high: u32, names: &[&str]) -> Option<u64> {
    let number = |text: &str| {
        let named = names.iter().position(|n| text.eq_ignore_ascii_case(n));
        // Months are counted from 1, weekdays from 0, like their fields.
        named.map_or_else(|| text.parse().ok(), |at| Some(at as u32 + low))
    };
    let mut bits = 0;
    for part in field.split(',') {
        let (range, step) = match part.split_once('/') {
            Some((range, step)) => (range, Some(step.parse::<usize>().ok().filter(|n| *n > 0)?)),
            None => (part, None),
        };
        let (from, to) = match range.split_once('-') {
            _ if range == "*" => (low, high),
            Some((from, to)) => (number(from)?, number(to)?),
            None => (number(range)?, step.map_or(number(range)?, |_| high)),
        };
        if from < low || to > high || from > to {
            return None;
        }
        for n in (from..=to).step_by(step.unwrap_or(1)) {
            bits |= 1 << n;
        }
    }
    Some(bits)
}

#[cfg(test)]
#[path = "tests/cron_line.rs"]
mod tests;
