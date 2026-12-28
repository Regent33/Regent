//! Numbers as they are said: "forty", "2.5", "two", and how long.

const ONES: &[&str] = &[
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];
const TENS: &[&str] = &[
    "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];

/// 0 to 100 (more in digits), from one, two or three words.
pub(super) fn number(said: &str) -> Option<i64> {
    let said = said.replace('-', " ");
    let words: Vec<&str> = said.split_whitespace().collect();
    let one = |word: &str| ONES.iter().position(|w| *w == word).map(|n| n as i64);
    let ten = |word: &str| TENS.iter().position(|w| *w == word);
    match words[..] {
        ["hundred"] | ["a" | "one", "hundred"] => Some(100),
        [word] => {
            let digits = word.trim_end_matches('%').parse().ok();
            digits
                .or_else(|| one(word))
                .or_else(|| ten(word).map(|n| 20 + 10 * n as i64))
        }
        [tens, ones] => {
            let ones = one(ones).filter(|n| (1..10).contains(n))?;
            Some(20 + 10 * ten(tens)? as i64 + ones)
        }
        _ => None,
    }
}

/// "two seconds", "half a second", "1.5 seconds", "300 milliseconds", in
/// milliseconds.
pub(super) fn duration(said: &str) -> Option<i64> {
    if ["half a second", "half second"].contains(&said) {
        return Some(500);
    }
    let (amount, unit) = said.rsplit_once(' ')?;
    let unit = match unit {
        "second" | "seconds" => 1000,
        "millisecond" | "milliseconds" | "ms" => 1,
        _ => return None,
    };
    if ["a", "an"].contains(&amount) {
        return Some(unit);
    }
    if let Some(n) = number(amount) {
        return Some(n * unit);
    }
    let n: f64 = amount.parse().ok()?;
    (0.0..1e6).contains(&n).then_some((n * unit as f64) as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_times_are_understood_as_they_are_said() {
        for (said, n) in [
            ("40", Some(40)),
            ("40%", Some(40)),
            ("forty", Some(40)),
            ("forty five", Some(45)),
            ("sixty-two", Some(62)),
            ("one hundred", Some(100)),
            ("seven", Some(7)),
            ("forty twelve", None),
            ("lots", None),
        ] {
            assert_eq!(number(said), n, "{said}");
        }
        for (said, ms) in [
            ("two seconds", Some(2000)),
            ("a second", Some(1000)),
            ("half a second", Some(500)),
            ("1.5 seconds", Some(1500)),
            ("300 milliseconds", Some(300)),
            ("two minutes", None),
            ("seconds", None),
        ] {
            assert_eq!(duration(said), ms, "{said}");
        }
    }
}
