// Minimal JSON parser/serializer (stdlib only, no external crates).
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Value>),
    Obj(Vec<(String, Value)>),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self { Value::Str(s) => Some(s), _ => None }
    }
    pub fn as_arr(&self) -> Option<&Vec<Value>> {
        match self { Value::Arr(a) => Some(a), _ => None }
    }
    pub fn as_bool(&self) -> Option<bool> {
        match self { Value::Bool(b) => Some(*b), _ => None }
    }
    pub fn as_num(&self) -> Option<f64> {
        match self { Value::Num(n) => Some(*n), _ => None }
    }
    pub fn to_json(&self) -> String {
        match self {
            Value::Null => "null".into(),
            Value::Bool(b) => b.to_string(),
            Value::Num(n) => {
                if n.fract() == 0.0 && n.abs() < 1e15 { format!("{}", *n as i64) }
                else { format!("{n}") }
            }
            Value::Str(s) => format!("\"{}\"", escape(s)),
            Value::Arr(a) => format!("[{}]", a.iter().map(|v| v.to_json()).collect::<Vec<_>>().join(",")),
            Value::Obj(p) => format!("{{{}}}", p.iter()
                .map(|(k, v)| format!("\"{}\":{}", escape(k), v.to_json()))
                .collect::<Vec<_>>().join(",")),
        }
    }
}

pub fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

struct Parser<'a> { chars: Vec<char>, pos: usize, _src: &'a str }

pub fn parse(src: &str) -> Result<Value, String> {
    let mut p = Parser { chars: src.chars().collect(), pos: 0, _src: src };
    p.ws();
    let v = p.value()?;
    p.ws();
    if p.pos != p.chars.len() { return Err("trailing characters after JSON value".into()); }
    Ok(v)
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() { self.pos += 1; }
    }
    fn peek(&self) -> Result<char, String> {
        self.chars.get(self.pos).copied().ok_or_else(|| "unexpected end of JSON".to_string())
    }
    fn value(&mut self) -> Result<Value, String> {
        self.ws();
        match self.peek()? {
            '{' => {
                self.pos += 1;
                let mut pairs = Vec::new();
                self.ws();
                if self.peek()? == '}' { self.pos += 1; return Ok(Value::Obj(pairs)); }
                loop {
                    self.ws();
                    let key = match self.value()? {
                        Value::Str(s) => s,
                        _ => return Err("object key must be a string".into()),
                    };
                    self.ws();
                    if self.peek()? != ':' { return Err("expected ':' in object".into()); }
                    self.pos += 1;
                    let val = self.value()?;
                    pairs.push((key, val));
                    self.ws();
                    match self.peek()? {
                        ',' => { self.pos += 1; }
                        '}' => { self.pos += 1; break; }
                        c => return Err(format!("expected ',' or '}}', got '{c}'")),
                    }
                }
                Ok(Value::Obj(pairs))
            }
            '[' => {
                self.pos += 1;
                let mut items = Vec::new();
                self.ws();
                if self.peek()? == ']' { self.pos += 1; return Ok(Value::Arr(items)); }
                loop {
                    items.push(self.value()?);
                    self.ws();
                    match self.peek()? {
                        ',' => { self.pos += 1; }
                        ']' => { self.pos += 1; break; }
                        c => return Err(format!("expected ',' or ']', got '{c}'")),
                    }
                }
                Ok(Value::Arr(items))
            }
            '"' => Ok(Value::Str(self.string()?)),
            't' => self.literal("true", Value::Bool(true)),
            'f' => self.literal("false", Value::Bool(false)),
            'n' => self.literal("null", Value::Null),
            _ => self.number(),
        }
    }
    fn literal(&mut self, word: &str, v: Value) -> Result<Value, String> {
        for c in word.chars() {
            if self.peek()? != c { return Err(format!("invalid literal, expected {word}")); }
            self.pos += 1;
        }
        Ok(v)
    }
    fn string(&mut self) -> Result<String, String> {
        self.pos += 1; // opening quote
        let mut out = String::new();
        loop {
            let c = self.peek()?;
            self.pos += 1;
            match c {
                '"' => break,
                '\\' => {
                    let e = self.peek()?;
                    self.pos += 1;
                    match e {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'b' => out.push('\u{0008}'),
                        'f' => out.push('\u{000c}'),
                        'u' => {
                            let hex: String = (0..4).map(|_| {
                                let h = self.chars.get(self.pos).copied().unwrap_or('0');
                                self.pos += 1;
                                h
                            }).collect();
                            let code = u32::from_str_radix(&hex, 16).unwrap_or(0xfffd);
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("invalid string escape".into()),
                    }
                }
                c => out.push(c),
            }
        }
        Ok(out)
    }
    fn number(&mut self) -> Result<Value, String> {
        let start = self.pos;
        while self.pos < self.chars.len()
            && matches!(self.chars[self.pos], '-' | '+' | '.' | 'e' | 'E' | '0'..='9') {
            self.pos += 1;
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        text.parse::<f64>().map(Value::Num).map_err(|_| format!("invalid number '{text}'"))
    }
}
