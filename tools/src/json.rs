//! A small JSON reader and writer that keeps the order of the keys.
use std::fmt::Write;

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(i64),
    Text(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}

static NULL: Json = Json::Null;

impl Json {
    pub fn parse(text: &str) -> Result<Json, String> {
        let mut r = Reader { s: text.as_bytes(), i: 0 };
        let v = r.value()?;
        r.space();
        if r.i == r.s.len() { Ok(v) } else { Err(format!("extra text at byte {}", r.i)) }
    }
    /// The value of a key, or Null.
    pub fn get(&self, key: &str) -> &Json {
        self.map().iter().find(|(k, _)| k == key).map_or(&NULL, |(_, v)| v)
    }
    pub fn map(&self) -> &[(String, Json)] {
        if let Json::Map(m) = self { m } else { &[] }
    }
    pub fn list(&self) -> &[Json] {
        if let Json::List(l) = self { l } else { &[] }
    }
    pub fn text(&self) -> &str {
        if let Json::Text(t) = self { t } else { "" }
    }
    pub fn num(&self) -> i64 {
        if let Json::Num(n) = self { *n } else { 0 }
    }
    pub fn is_true(&self) -> bool {
        *self == Json::Bool(true)
    }
    /// Two spaces of indentation, one item per line.
    pub fn pretty(&self) -> String {
        let mut o = String::new();
        self.write(&mut o, 0);
        o
    }
    fn write(&self, o: &mut String, depth: usize) {
        let line = |o: &mut String, d: usize| { o.push('\n'); o.push_str(&"  ".repeat(d)); };
        match self {
            Json::Null => o.push_str("null"),
            Json::Bool(b) => write!(o, "{b}").unwrap(),
            Json::Num(n) => write!(o, "{n}").unwrap(),
            Json::Text(t) => quote(o, t),
            Json::List(l) if l.is_empty() => o.push_str("[]"),
            Json::Map(m) if m.is_empty() => o.push_str("{}"),
            Json::List(l) => {
                o.push('[');
                for (i, v) in l.iter().enumerate() {
                    if i > 0 { o.push(',') }
                    line(o, depth + 1);
                    v.write(o, depth + 1);
                }
                line(o, depth);
                o.push(']');
            }
            Json::Map(m) => {
                o.push('{');
                for (i, (k, v)) in m.iter().enumerate() {
                    if i > 0 { o.push(',') }
                    line(o, depth + 1);
                    quote(o, k);
                    o.push_str(": ");
                    v.write(o, depth + 1);
                }
                line(o, depth);
                o.push('}');
            }
        }
    }
}

fn quote(o: &mut String, t: &str) {
    o.push('"');
    for c in t.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => write!(o, "\\u{:04x}", c as u32).unwrap(),
            c => o.push(c),
        }
    }
    o.push('"');
}

struct Reader<'a> { s: &'a [u8], i: usize }

impl Reader<'_> {
    fn space(&mut self) {
        while self.s.get(self.i).is_some_and(|c| b" \t\r\n".contains(c)) { self.i += 1 }
    }
    fn fail<T>(&self, what: &str) -> Result<T, String> { Err(format!("{what} at byte {}", self.i)) }
    fn take(&mut self, c: u8) -> bool {
        self.space();
        let ok = self.s.get(self.i) == Some(&c);
        if ok { self.i += 1 }
        ok
    }
    fn word(&mut self, w: &str, v: Json) -> Result<Json, String> {
        if self.s[self.i..].starts_with(w.as_bytes()) { self.i += w.len(); Ok(v) } else { self.fail("unknown word") }
    }
    fn value(&mut self) -> Result<Json, String> {
        self.space();
        match self.s.get(self.i) {
            Some(b'{') => {
                self.i += 1;
                let mut m: Vec<(String, Json)> = vec![];
                if self.take(b'}') { return Ok(Json::Map(m)) }
                loop {
                    self.space();
                    let k = self.string()?;
                    if !self.take(b':') { return self.fail("missing ':'") }
                    let v = self.value()?;
                    if m.iter().any(|(x, _)| *x == k) { return self.fail("repeated key") }
                    m.push((k, v));
                    if self.take(b'}') { return Ok(Json::Map(m)) }
                    if !self.take(b',') { return self.fail("missing ','") }
                }
            }
            Some(b'[') => {
                self.i += 1;
                let mut l = vec![];
                if self.take(b']') { return Ok(Json::List(l)) }
                loop {
                    l.push(self.value()?);
                    if self.take(b']') { return Ok(Json::List(l)) }
                    if !self.take(b',') { return self.fail("missing ','") }
                }
            }
            Some(b'"') => Ok(Json::Text(self.string()?)),
            Some(b't') => self.word("true", Json::Bool(true)),
            Some(b'f') => self.word("false", Json::Bool(false)),
            Some(b'n') => self.word("null", Json::Null),
            _ => {
                let from = self.i;
                while self.s.get(self.i).is_some_and(|c| b"-0123456789".contains(c)) { self.i += 1 }
                match std::str::from_utf8(&self.s[from..self.i]).unwrap().parse() {
                    Ok(n) => Ok(Json::Num(n)),
                    Err(_) => self.fail("not a value (whole numbers only)"),
                }
            }
        }
    }
    fn hex(&mut self) -> Result<u32, String> {
        let h = self.s.get(self.i..self.i + 4).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u32::from_str_radix(h, 16).ok());
        self.i += 4;
        h.ok_or_else(|| format!("bad \\u at byte {}", self.i))
    }
    fn string(&mut self) -> Result<String, String> {
        if self.s.get(self.i) != Some(&b'"') { return self.fail("missing text") }
        self.i += 1;
        let mut o: Vec<u8> = vec![];
        loop {
            let Some(&c) = self.s.get(self.i) else { return self.fail("text without end") };
            self.i += 1;
            match c {
                b'"' => return String::from_utf8(o).map_err(|e| e.to_string()),
                b'\\' => {
                    let Some(&e) = self.s.get(self.i) else { return self.fail("text without end") };
                    self.i += 1;
                    let ch = match e {
                        b'n' => '\n', b't' => '\t', b'r' => '\r', b'b' => '\u{8}', b'f' => '\u{c}',
                        b'"' | b'\\' | b'/' => e as char,
                        b'u' => {
                            let mut u = self.hex()?;
                            if (0xD800..0xDC00).contains(&u) && self.s[self.i..].starts_with(b"\\u") {
                                self.i += 2;
                                u = 0x10000 + ((u - 0xD800) << 10) + self.hex()?.wrapping_sub(0xDC00);
                            }
                            char::from_u32(u).ok_or("bad \\u")?
                        }
                        _ => return self.fail("bad escape"),
                    };
                    o.extend(ch.encode_utf8(&mut [0; 4]).as_bytes());
                }
                c => o.push(c),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_and_writes() {
        let t = "{\n  \"a\": [\n    1,\n    -2\n  ],\n  \"b\": {},\n  \"ñ\": \"x\\\"\\n\",\n  \"c\": null,\n  \"d\": true\n}";
        let j = Json::parse(t).unwrap();
        assert_eq!(j.pretty(), t);
        assert_eq!(j.get("a").list()[1].num(), -2);
        assert_eq!(Json::parse(r#""\u00f1\ud83d\ude00""#).unwrap().text(), "ñ😀");
        for bad in ["{", "[1,]", "{\"a\":1,\"a\":2}", "1 2", "\"a", "tru"] { assert!(Json::parse(bad).is_err(), "{bad}") }
    }
}
