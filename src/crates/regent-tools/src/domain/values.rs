//! What a control is set to, as a person says it: "on", "7", "2027-02-20".

use chrono::{Datelike, NaiveDate, NaiveTime, Timelike};

/// Ticked or not.
pub(crate) fn on_off(text: &str) -> Option<bool> {
    match text.trim().to_lowercase().as_str() {
        "on" | "yes" | "true" | "ticked" | "checked" | "selected" | "1" => Some(true),
        "off" | "no" | "false" | "unticked" | "unchecked" | "0" => Some(false),
        _ => None,
    }
}

/// The number for a slider that goes from `least` to `most`. A percentage is
/// one of the way, unless it counts in percent itself.
pub(crate) fn number(text: &str, least: f64, most: f64) -> Option<f64> {
    let text = text.trim().replace(',', "");
    match text.strip_suffix('%').map(str::trim) {
        Some(part) if (least, most) != (0.0, 100.0) => {
            let part: f64 = part.parse().ok()?;
            Some(least + (most - least) * part / 100.0)
        }
        Some(part) => part.parse().ok(),
        // "3 pixels", "20px": the number is what counts.
        None => {
            let unit = |c: char| c.is_alphabetic() || c.is_whitespace() || c == '\u{b0}';
            text.trim_end_matches(unit).parse().ok()
        }
    }
}

/// A date the way a date field keeps it, or written out.
pub(crate) fn date(text: &str) -> Option<NaiveDate> {
    let text = text.trim();
    ["%Y-%m-%d", "%d %B %Y", "%B %d, %Y", "%B %d %Y"]
        .iter()
        .find_map(|form| NaiveDate::parse_from_str(text, form).ok())
}

/// A time of day: "15:30", "3:30 pm".
pub(crate) fn time(text: &str) -> Option<NaiveTime> {
    let text = text.trim().to_uppercase();
    ["%H:%M", "%H:%M:%S", "%I:%M %p", "%I:%M%p"]
        .iter()
        .find_map(|form| NaiveTime::parse_from_str(&text, form).ok())
}

/// What goes into the field of a date or a time that counts up to `most`.
pub(crate) fn part_of(most: f64, day: Option<NaiveDate>, time: Option<NaiveTime>) -> Option<u32> {
    let whole = most as u32;
    match (day, time) {
        (Some(day), _) => match whole {
            12 => Some(day.month()),
            28..=31 => Some(day.day()),
            1000.. => u32::try_from(day.year()).ok(),
            _ => None,
        },
        (_, Some(time)) => match whole {
            1 | 2 => Some(whole - 1 + u32::from(time.hour() >= 12)),
            11 | 12 => Some(time.hour12().1),
            23 | 24 => Some(time.hour()),
            59 => Some(time.minute()),
            _ => None,
        },
        _ => None,
    }
}

/// The same for one in numbers, "20/02/2027": when either could be the month,
/// it is read in the order of `form`.
pub(crate) fn date_here(text: &str, form: &str) -> Option<NaiveDate> {
    if let Some(day) = date(text) {
        return Some(day);
    }
    let numbers: Vec<u32> = text
        .trim()
        .split(['/', '.', '-', ' '])
        .map(|n| n.parse().ok())
        .collect::<Option<_>>()?;
    let [a, b, year] = numbers[..] else {
        return None;
    };
    let form = form.to_ascii_lowercase();
    let month_first = form.find('m') < form.find('d');
    let (month, day) = match (a > 12, b > 12) {
        (true, _) => (b, a),
        (_, true) => (a, b),
        _ if month_first => (a, b),
        _ => (b, a),
    };
    let year = i32::try_from(year).ok().filter(|year| *year > 999)?;
    NaiveDate::from_ymd_opt(year, month, day)
}

/// The parts of `day` in the order `form` has them ("M/d/yyyy"): what is typed
/// into a date field one after the other.
pub(crate) fn parts(day: NaiveDate, form: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut last = ' ';
    for c in form.chars().map(|c| c.to_ascii_lowercase()) {
        if c != last {
            match c {
                'd' => parts.push(day.format("%d").to_string()),
                'm' => parts.push(day.format("%m").to_string()),
                'y' => parts.push(day.format("%Y").to_string()),
                _ => {}
            }
        }
        last = c;
    }
    parts
}

/// Whether a field that `reads` like this has `wanted` in it: "₱1,200.00" for
/// "1200", "10/01/2027" for that day.
pub(crate) fn holds(reads: &str, wanted: &str) -> bool {
    let plain = |text: &str| -> String {
        let letters = text.chars().filter(|c| c.is_alphanumeric());
        letters.flat_map(char::to_lowercase).collect()
    };
    if let Some(day) = date(wanted) {
        let mut numbers: Vec<u32> = reads
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|n| n.parse().ok())
            .collect();
        numbers.sort_unstable();
        let mut parts: Vec<u32> = parts(day, "d/m/y").iter().flat_map(|p| p.parse()).collect();
        parts.sort_unstable();
        return numbers == parts;
    }
    if let Some(wanted) = time(wanted) {
        return time(reads) == Some(wanted);
    }
    let amount = |text: &str| -> Option<f64> {
        let digits = text
            .chars()
            .filter(|c| c.is_ascii_digit() || "-.".contains(*c));
        digits.collect::<String>().parse().ok()
    };
    if let Ok(wanted) = wanted.trim().parse::<f64>() {
        return amount(reads) == Some(wanted);
    }
    plain(reads) == plain(wanted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_read_the_way_it_is_said() {
        assert_eq!(
            (on_off("On"), on_off("unticked")),
            (Some(true), Some(false))
        );
        assert_eq!(on_off("Cebu"), None);
        assert_eq!(number("7", 0.0, 10.0), Some(7.0));
        assert_eq!(number("70%", 0.0, 10.0), Some(7.0));
        assert_eq!(number("70 %", 0.0, 100.0), Some(70.0));
        assert_eq!(number("1,200", 0.0, 5000.0), Some(1200.0));
        assert_eq!(number("loud", 0.0, 10.0), None);
        let day = NaiveDate::from_ymd_opt(2027, 2, 20);
        for text in ["2027-02-20", "20 February 2027", "February 20, 2027"] {
            assert_eq!(date(text), day, "{text}");
        }
        // Which of the two is the month can't be told from the numbers alone.
        assert_eq!(date("02/03/2027"), None);
        for (text, form) in [
            ("20/02/2027", "M/d/yyyy"),
            ("02/20/2027", "dd/MM/yyyy"),
            ("20.2.2027", "dd.MM.yyyy"),
        ] {
            assert_eq!(date_here(text, form), day, "{text}");
        }
        let third = NaiveDate::from_ymd_opt(2027, 3, 2);
        assert_eq!(date_here("02/03/2027", "dd/MM/yyyy"), third);
        assert_eq!(date_here("7", "dd/MM/yyyy"), None);
    }

    #[test]
    fn a_field_of_a_date_or_a_time_is_known_by_how_far_it_goes() {
        let day = date("2027-02-20");
        let of_day = [12.0, 31.0, 275760.0].map(|most| part_of(most, day, None));
        assert_eq!(of_day, [Some(2), Some(20), Some(2027)]);
        for (text, hour, minute, half) in [
            ("15:30", 3, 30, 1),
            ("3:30 pm", 3, 30, 1),
            ("00:05", 12, 5, 0),
        ] {
            let time = time(text);
            let parts = [12.0, 59.0, 1.0].map(|most| part_of(most, None, time).unwrap());
            assert_eq!(parts, [hour, minute, half], "{text}");
        }
        assert_eq!(part_of(23.0, None, time("15:30")), Some(15));
    }

    #[test]
    fn a_date_is_typed_in_the_order_of_this_computer() {
        let day = date("2027-02-05").unwrap();
        assert_eq!(parts(day, "M/d/yyyy"), ["02", "05", "2027"]);
        assert_eq!(parts(day, "dd.MM.yyyy"), ["05", "02", "2027"]);
        assert_eq!(parts(day, "yyyy-MM-dd"), ["2027", "02", "05"]);
    }

    #[test]
    fn what_a_field_reads_is_compared_by_what_it_means() {
        for (reads, wanted, same) in [
            ("20/02/2027", "2027-02-20", true),
            ("2/20/2027", "20 February 2027", true),
            ("20/03/2027", "2027-02-20", false),
            ("$1,200.00", "1200", true),
            ("70", "7", false),
            ("15:30", "3:30 pm", true),
            ("Cebu", "cebu", true),
            ("Cebu", "Davao", false),
            ("", "Davao", false),
        ] {
            assert_eq!(holds(reads, wanted), same, "{reads} for {wanted}");
        }
    }
}
