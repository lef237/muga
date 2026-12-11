//! A small JSON reader, so that task 02 can compare its output with the
//! expected file as JSON values: whitespace and the order of keys inside an
//! object do not matter.

use std::collections::BTreeMap;
use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    /// The number as it is written.
    Number(String),
    String(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

/// Reads one JSON value that fills the whole text. `None` when the text is
/// not JSON.
pub fn parse(text: &str) -> Option<Json> {
    let mut chars = text.chars().peekable();
    let value = value(&mut chars)?;
    skip_space(&mut chars);
    chars.next().is_none().then_some(value)
}

type Input<'a> = Peekable<Chars<'a>>;

fn skip_space(chars: &mut Input) {
    while chars
        .next_if(|ch| matches!(ch, ' ' | '\n' | '\r' | '\t'))
        .is_some()
    {}
}

fn word(chars: &mut Input, rest: &str, value: Json) -> Option<Json> {
    rest.chars()
        .all(|expected| chars.next() == Some(expected))
        .then_some(value)
}

fn value(chars: &mut Input) -> Option<Json> {
    skip_space(chars);
    match chars.next()? {
        'n' => word(chars, "ull", Json::Null),
        't' => word(chars, "rue", Json::Bool(true)),
        'f' => word(chars, "alse", Json::Bool(false)),
        '"' => string(chars).map(Json::String),
        '[' => {
            let mut items = Vec::new();
            skip_space(chars);
            if chars.next_if_eq(&']').is_some() {
                return Some(Json::Array(items));
            }
            loop {
                items.push(value(chars)?);
                skip_space(chars);
                match chars.next()? {
                    ',' => {}
                    ']' => return Some(Json::Array(items)),
                    _ => return None,
                }
            }
        }
        '{' => {
            let mut fields = BTreeMap::new();
            skip_space(chars);
            if chars.next_if_eq(&'}').is_some() {
                return Some(Json::Object(fields));
            }
            loop {
                skip_space(chars);
                if chars.next()? != '"' {
                    return None;
                }
                let key = string(chars)?;
                skip_space(chars);
                if chars.next()? != ':' {
                    return None;
                }
                fields.insert(key, value(chars)?);
                skip_space(chars);
                match chars.next()? {
                    ',' => {}
                    '}' => return Some(Json::Object(fields)),
                    _ => return None,
                }
            }
        }
        first if first == '-' || first.is_ascii_digit() => {
            let mut number = String::from(first);
            while let Some(ch) =
                chars.next_if(|ch| ch.is_ascii_digit() || matches!(ch, '.' | 'e' | 'E' | '+' | '-'))
            {
                number.push(ch);
            }
            Some(Json::Number(number))
        }
        _ => None,
    }
}

/// Reads a string after its opening quote.
fn string(chars: &mut Input) -> Option<String> {
    let mut text = String::new();
    loop {
        match chars.next()? {
            '"' => return Some(text),
            '\\' => match chars.next()? {
                '"' => text.push('"'),
                '\\' => text.push('\\'),
                '/' => text.push('/'),
                'n' => text.push('\n'),
                'r' => text.push('\r'),
                't' => text.push('\t'),
                'b' => text.push('\u{8}'),
                'f' => text.push('\u{c}'),
                'u' => {
                    let digits: String = chars.by_ref().take(4).collect();
                    let code = u32::from_str_radix(&digits, 16).ok()?;
                    text.push(char::from_u32(code)?);
                }
                _ => return None,
            },
            ch => text.push(ch),
        }
    }
}

#[test]
fn the_reader_ignores_whitespace_and_key_order() {
    let spaced = parse("[ {\"a\": 1, \"b\": [true, null, \"x\\\"y\"]} ]");
    let compact = parse("[{\"b\":[true,null,\"x\\\"y\"],\"a\":1}]");
    assert!(spaced.is_some());
    assert_eq!(spaced, compact);
    assert_ne!(parse("[1, 2]"), parse("[2, 1]"));
    assert_eq!(parse("[1, 2"), None);
    assert_eq!(parse("{\"a\": 1} x"), None);
}
