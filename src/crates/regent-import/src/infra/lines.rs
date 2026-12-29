//! A file line by line, however large: a line that is too long is passed over
//! without ever being held in memory.

use std::io::{self, BufRead, Read};

#[derive(Debug, PartialEq, Eq)]
pub enum Next {
    Line,
    TooLong,
    End,
}

pub struct Lines<R> {
    reader: R,
    longest: usize,
    /// How much of the file has gone by.
    pub passed: u64,
}

impl<R: BufRead> Lines<R> {
    pub fn new(reader: R, longest: usize) -> Self {
        Self {
            reader,
            longest,
            passed: 0,
        }
    }

    /// The next line, into `line`.
    pub fn next(&mut self, line: &mut Vec<u8>) -> io::Result<Next> {
        line.clear();
        let limit = self.longest as u64;
        let read = (&mut self.reader).take(limit).read_until(b'\n', line)?;
        self.passed += read as u64;
        if read == 0 {
            return Ok(Next::End);
        }
        if read < self.longest || line.last() == Some(&b'\n') {
            return Ok(Next::Line);
        }
        line.clear();
        self.passed += self.reader.skip_until(b'\n')? as u64;
        Ok(Next::TooLong)
    }
}

#[cfg(test)]
mod tests {
    use super::{Lines, Next};

    #[test]
    fn a_line_that_is_too_long_is_passed_over_and_the_next_one_read() {
        let file = format!("one\n{}\ntwo\nhalf", "x".repeat(50));
        let mut lines = Lines::new(file.as_bytes(), 10);
        let mut line = Vec::new();
        let mut seen = Vec::new();
        loop {
            match lines.next(&mut line).unwrap() {
                Next::End => break,
                Next::TooLong => seen.push("(long)".to_owned()),
                Next::Line => seen.push(String::from_utf8_lossy(&line).trim().to_owned()),
            }
        }
        assert_eq!(seen, ["one", "(long)", "two", "half"]);
        assert_eq!(lines.passed as usize, file.len());
    }
}
