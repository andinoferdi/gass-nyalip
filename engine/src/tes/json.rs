//! Reads the recorded rides in tests/fixtures.
use std::collections::HashMap;

#[derive(Debug)]
pub enum Json {
    Num(f64),
    Bool(bool),
    Text,
    List(Vec<Json>),
    Map(HashMap<String, Json>),
}
impl Json {
    pub fn baca(name: &str) -> Json {
        let f = format!("{}/../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        let t = std::fs::read_to_string(&f).unwrap_or_else(|e| panic!("{f}: {e}"));
        one(t.as_bytes(), &mut 0)
    }
    pub fn get(&self, k: &str) -> &Json {
        let Json::Map(m) = self else { panic!("no fields to look {k} up in") };
        &m[k]
    }
    pub fn num(&self) -> f64 {
        match self {
            Json::Num(x) => *x,
            q => panic!("{q:?} is not a number"),
        }
    }
    pub fn yes(&self) -> bool {
        matches!(self, Json::Bool(true))
    }
    pub fn list(&self) -> &[Json] {
        match self {
            Json::List(l) => l,
            q => panic!("{q:?} is not a list"),
        }
    }
    pub fn nums<const N: usize>(&self) -> [f64; N] {
        std::array::from_fn(|i| self.list()[i].num())
    }
}
fn space(b: &[u8], i: &mut usize) {
    while b.get(*i).is_some_and(|c| c.is_ascii_whitespace() || matches!(c, b',' | b':')) {
        *i += 1;
    }
}
fn text(b: &[u8], i: &mut usize) -> String {
    let from = *i + 1;
    *i = from;
    while b[*i] != b'"' {
        *i += if b[*i] == b'\\' { 2 } else { 1 };
    }
    *i += 1;
    String::from_utf8_lossy(&b[from..*i - 1]).into()
}
fn one(b: &[u8], i: &mut usize) -> Json {
    space(b, i);
    match b[*i] {
        b'"' => {
            text(b, i);
            Json::Text
        }
        b'[' => {
            *i += 1;
            let mut l = vec![];
            loop {
                space(b, i);
                if b[*i] == b']' {
                    *i += 1;
                    return Json::List(l);
                }
                l.push(one(b, i));
            }
        }
        b'{' => {
            *i += 1;
            let mut m = HashMap::new();
            loop {
                space(b, i);
                if b[*i] == b'}' {
                    *i += 1;
                    return Json::Map(m);
                }
                let k = text(b, i);
                m.insert(k, one(b, i));
            }
        }
        _ => {
            let from = *i;
            while b.get(*i).is_some_and(|c| !c.is_ascii_whitespace() && !matches!(c, b',' | b']' | b'}')) {
                *i += 1;
            }
            match std::str::from_utf8(&b[from..*i]).unwrap() {
                "true" => Json::Bool(true),
                "false" => Json::Bool(false),
                t => Json::Num(t.parse().unwrap_or_else(|_| panic!("{t:?} is not a number"))),
            }
        }
    }
}
