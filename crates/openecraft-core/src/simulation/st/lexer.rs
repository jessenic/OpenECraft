//! The words of a Structured Text program: names and keywords (in capitals, the
//! language does not tell them apart by case), numbers, times, direct addresses and
//! signs, each with the line it stands on.

use super::Error;
use openecraft_i18n::tr_fmt;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Tok {
    /// A name or a keyword, in capitals.
    Word(String),
    Int(i64),
    Real(f64),
    /// Seconds.
    Time(f64),
    /// A direct address without its percent sign, in capitals: `IX0.0`, `QW64`.
    Address(String),
    Sign(&'static str),
}

/// A word, its line and, of a name, how it is written.
pub(super) type Placed = (Tok, usize, String);

/// The signs, the longer ones first.
const SIGNS: [&str; 20] = [":=", "=>", "<=", ">=", "<>", "..", "<", ">", "=", "+", "-", "*", "/", "(", ")", ";", ":", ",", ".", "&"];

fn error(line: usize, message: String) -> Error {
    Error { line, message }
}

struct Lexer<'a> {
    text: &'a [u8],
    at: usize,
    line: usize,
    out: Vec<Placed>,
}

impl Lexer<'_> {
    fn peek(&self, ahead: usize) -> u8 {
        self.text.get(self.at + ahead).copied().unwrap_or(0)
    }

    /// The text from `at` on while `keep` holds.
    fn take(&mut self, keep: impl Fn(u8) -> bool) -> String {
        let start = self.at;
        while self.at < self.text.len() && keep(self.text[self.at]) {
            self.at += 1;
        }
        String::from_utf8_lossy(&self.text[start..self.at]).into_owned()
    }

    /// Blanks and comments. An error for a comment that does not end.
    fn skip(&mut self) -> Result<(), Error> {
        loop {
            match (self.peek(0), self.peek(1)) {
                (b'\n', _) => {
                    self.line += 1;
                    self.at += 1;
                }
                (c, _) if c != 0 && c.is_ascii_whitespace() => self.at += 1,
                (b'/', b'/') => {
                    self.take(|c| c != b'\n');
                }
                (b'(', b'*') | (b'/', b'*') => {
                    let (start, end) = (self.line, if self.peek(0) == b'(' { b')' } else { b'/' });
                    self.at += 2;
                    while !(self.peek(0) == b'*' && self.peek(1) == end) {
                        if self.at >= self.text.len() {
                            return Err(error(start, tr_fmt!("The comment does not end")));
                        }
                        if self.peek(0) == b'\n' {
                            self.line += 1;
                        }
                        self.at += 1;
                    }
                    self.at += 2;
                }
                _ => return Ok(()),
            }
        }
    }

    fn push(&mut self, tok: Tok) {
        self.out.push((tok, self.line, String::new()));
    }

    /// A number: whole, with a base (`16#FF`), with a fraction or an exponent.
    fn number(&mut self) -> Result<(), Error> {
        let digits = self.take(|c| c.is_ascii_digit() || c == b'_').replace('_', "");
        if self.peek(0) == b'#' {
            self.at += 1;
            let value = self.take(|c| c.is_ascii_alphanumeric() || c == b'_').replace('_', "");
            let parsed = digits.parse::<u32>().ok().filter(|b| (2..=16).contains(b)).and_then(|base| i64::from_str_radix(&value, base).ok());
            let Some(v) = parsed else { return Err(error(self.line, tr_fmt!("{} is not a number", format!("{digits}#{value}")))) };
            self.push(Tok::Int(v));
            return Ok(());
        }
        let mut text = digits;
        let mut real = false;
        if self.peek(0) == b'.' && self.peek(1).is_ascii_digit() {
            self.at += 1;
            text.push('.');
            text.push_str(&self.take(|c| c.is_ascii_digit() || c == b'_').replace('_', ""));
            real = true;
        }
        if matches!(self.peek(0), b'e' | b'E') && (self.peek(1).is_ascii_digit() || (matches!(self.peek(1), b'+' | b'-') && self.peek(2).is_ascii_digit())) {
            text.push('e');
            self.at += 1;
            if matches!(self.peek(0), b'+' | b'-') {
                text.push(char::from(self.peek(0)));
                self.at += 1;
            }
            text.push_str(&self.take(|c| c.is_ascii_digit()));
            real = true;
        }
        let tok = if real { text.parse().ok().map(Tok::Real) } else { text.parse().ok().map(Tok::Int) };
        match tok {
            Some(tok) => {
                self.push(tok);
                Ok(())
            }
            None => Err(error(self.line, tr_fmt!("{} is not a number", text))),
        }
    }

    /// A name, a keyword, a time (`T#1s500ms`) or a number with its type (`INT#5`).
    fn word(&mut self) -> Result<(), Error> {
        let written = self.take(|c| c.is_ascii_alphanumeric() || c == b'_');
        let word = written.to_uppercase();
        if self.peek(0) != b'#' {
            self.out.push((Tok::Word(word), self.line, written));
            return Ok(());
        }
        self.at += 1;
        if matches!(word.as_str(), "T" | "TIME" | "LT" | "LTIME") {
            let text = self.take(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.' | b'-'));
            let Some(seconds) = time(&text) else { return Err(error(self.line, tr_fmt!("{} is not a time", format!("T#{text}")))) };
            self.push(Tok::Time(seconds));
            return Ok(());
        }
        // The type of a number says nothing more than the number.
        match self.peek(0) {
            c if c.is_ascii_digit() => self.number(),
            _ => {
                let value = self.take(|c| c.is_ascii_alphanumeric() || c == b'_').to_uppercase();
                self.push(Tok::Word(value));
                Ok(())
            }
        }
    }
}

/// A time as IEC 61131-3 writes it, in seconds: `1h2m3s4ms`, `1.5s`, `250ms`.
pub(super) fn time(text: &str) -> Option<f64> {
    let text = text.replace('_', "").to_lowercase();
    let (negative, mut rest) = match text.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, text.as_str()),
    };
    let (mut total, mut any) = (0.0, false);
    while !rest.is_empty() {
        let digits = rest.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(rest.len());
        let value: f64 = rest[..digits].parse().ok()?;
        rest = &rest[digits..];
        let letters = rest.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(rest.len());
        let unit = match &rest[..letters] {
            "d" => 86_400.0,
            "h" => 3600.0,
            "m" => 60.0,
            "s" => 1.0,
            "ms" => 1e-3,
            "us" => 1e-6,
            "ns" => 1e-9,
            _ => return None,
        };
        rest = &rest[letters..];
        total += value * unit;
        any = true;
    }
    any.then_some(if negative { -total } else { total })
}

/// The words of a program.
pub(super) fn words(source: &str) -> Result<Vec<Placed>, Error> {
    let mut lx = Lexer { text: source.as_bytes(), at: 0, line: 1, out: Vec::new() };
    loop {
        lx.skip()?;
        let c = lx.peek(0);
        if lx.at >= lx.text.len() {
            return Ok(lx.out);
        }
        if c.is_ascii_digit() {
            lx.number()?;
        } else if c.is_ascii_alphabetic() || c == b'_' {
            lx.word()?;
        } else if c == b'%' {
            lx.at += 1;
            let address = lx.take(|c| c.is_ascii_alphanumeric() || c == b'.').to_uppercase();
            lx.push(Tok::Address(address));
        } else if let Some(sign) = SIGNS.iter().find(|s| lx.text[lx.at..].starts_with(s.as_bytes())) {
            lx.at += sign.len();
            lx.push(Tok::Sign(sign));
        } else {
            let found = source[lx.at..].chars().next().unwrap_or(' ');
            return Err(error(lx.line, tr_fmt!("Unexpected {}", found)));
        }
    }
}
