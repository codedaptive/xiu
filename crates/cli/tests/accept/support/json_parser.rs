//! The recursive-descent reader behind `json::parse`: strings with every escape (surrogate pairs included),
//! numbers with sign, fraction and exponent.

use super::json::Json;

pub struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    pub fn new(text: &str) -> Parser {
        Parser { chars: text.chars().collect(), pos: 0 }
    }

    /// One value and nothing after it but whitespace.
    pub fn document(&mut self) -> Result<Json, String> {
        let value = self.value()?;
        self.ws();
        match self.peek() {
            None => Ok(value),
            Some(c) => Err(format!("unexpected {c:?} after the value at {}", self.pos)),
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn next(&mut self) -> Result<char, String> {
        let c = self.peek().ok_or("unexpected end of input")?;
        self.pos += 1;
        Ok(c)
    }

    fn ws(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t' | '\n' | '\r')) {
            self.pos += 1;
        }
    }

    fn expect(&mut self, word: &str) -> Result<(), String> {
        for want in word.chars() {
            if self.next()? != want {
                return Err(format!("expected {word:?} at {}", self.pos));
            }
        }
        Ok(())
    }

    fn value(&mut self) -> Result<Json, String> {
        self.ws();
        match self.peek().ok_or("unexpected end of input")? {
            'n' => self.expect("null").map(|_| Json::Null),
            't' => self.expect("true").map(|_| Json::Bool(true)),
            'f' => self.expect("false").map(|_| Json::Bool(false)),
            '"' => self.string().map(Json::Str),
            '[' => self.list(']', Parser::value).map(Json::Arr),
            '{' => self.list('}', Parser::field).map(Json::Obj),
            _ => self.number(),
        }
    }

    /// The items of an array or object, from its opening bracket up to `close`.
    fn list<T>(&mut self, close: char, item: fn(&mut Parser) -> Result<T, String>) -> Result<Vec<T>, String> {
        self.pos += 1;
        let mut items = Vec::new();
        self.ws();
        if self.peek() == Some(close) {
            self.pos += 1;
            return Ok(items);
        }
        loop {
            items.push(item(self)?);
            self.ws();
            match self.next()? {
                ',' => continue,
                c if c == close => return Ok(items),
                c => return Err(format!("unexpected {c:?} at {}", self.pos - 1)),
            }
        }
    }

    fn field(&mut self) -> Result<(String, Json), String> {
        self.ws();
        let key = self.string()?;
        self.ws();
        self.expect(":")?;
        Ok((key, self.value()?))
    }

    fn string(&mut self) -> Result<String, String> {
        self.expect("\"")?;
        let mut out = String::new();
        loop {
            match self.next()? {
                '"' => return Ok(out),
                '\\' => out.push(self.escape()?),
                c => out.push(c),
            }
        }
    }

    fn escape(&mut self) -> Result<char, String> {
        Ok(match self.next()? {
            c @ ('"' | '\\' | '/') => c,
            'b' => '\u{8}',
            'f' => '\u{c}',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'u' => return self.unicode(),
            c => return Err(format!("bad escape \\{c} at {}", self.pos)),
        })
    }

    /// `\uXXXX`, joining a surrogate pair written as two escapes.
    fn unicode(&mut self) -> Result<char, String> {
        let first = self.hex4()?;
        let code = if (0xD800..0xDC00).contains(&first) {
            self.expect("\\u")?;
            let low = self.hex4()?;
            if !(0xDC00..0xE000).contains(&low) {
                return Err(format!("bad low surrogate at {}", self.pos));
            }
            0x10000 + ((first - 0xD800) << 10) + (low - 0xDC00)
        } else {
            first
        };
        char::from_u32(code).ok_or_else(|| format!("bad code point at {}", self.pos))
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let mut n = 0;
        for _ in 0..4 {
            let d = self.next()?.to_digit(16).ok_or_else(|| format!("bad hex digit at {}", self.pos))?;
            n = n * 16 + d;
        }
        Ok(n)
    }

    fn number(&mut self) -> Result<Json, String> {
        let start = self.pos;
        while matches!(self.peek(), Some('0'..='9' | '-' | '+' | '.' | 'e' | 'E')) {
            self.pos += 1;
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        text.parse::<f64>().map(Json::Num).map_err(|_| format!("bad value {text:?} at {start}"))
    }
}
