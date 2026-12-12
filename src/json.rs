//! The standard module `json`: it writes a value as JSON text, and it reads
//! a JSON text into a `Json` (`redesign/SPEC.md`, sections 14.5 and 14.6).

use std::iter::Peekable;
use std::rc::Rc;
use std::str::Chars;

use crate::value::{Json, Key, MapValue, Value};

/// How deep the lists and objects of a text may nest. A deeper text is a
/// failure, so that freeing a value cannot use up the stack.
pub const MAX_DEPTH: usize = 100;

/// The JSON text for a value. `records` holds the field names of each
/// record of the program.
///
/// The text has no spaces or line breaks. The keys of a map keep the order
/// in which they were set, and the fields of a record the order of its
/// declaration. `None` is `null`, and `Some(x)` is `x`.
///
/// Returns `None` for a value that has no JSON form. The type checker
/// rejects those, so the evaluator treats `None` as a defect.
pub fn encode(value: &Value, records: &[Vec<String>]) -> Option<String> {
    let mut text = String::new();
    write_value(value, records, &mut text)?;
    Some(text)
}

fn write_value(value: &Value, records: &[Vec<String>], text: &mut String) -> Option<()> {
    match value {
        Value::Str(string) => write_string(string, text),
        Value::Int(number) => text.push_str(&number.to_string()),
        Value::Bool(truth) => text.push_str(if *truth { "true" } else { "false" }),
        Value::None => text.push_str("null"),
        Value::Some(inner) => write_value(inner, records, text)?,
        Value::List(items) => {
            text.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    text.push(',');
                }
                write_value(item, records, text)?;
            }
            text.push(']');
        }
        Value::Map(map) => {
            text.push('{');
            for position in 0..map.len() {
                let (key, entry) = map.entry(position)?;
                let Key::Str(key) = key else {
                    return None;
                };
                if position > 0 {
                    text.push(',');
                }
                write_string(key, text);
                text.push(':');
                write_value(entry, records, text)?;
            }
            text.push('}');
        }
        Value::Record(record) => {
            let names = records.get(record.record)?;
            if names.len() != record.fields.len() {
                return None;
            }
            text.push('{');
            for (index, (name, field)) in names.iter().zip(&record.fields).enumerate() {
                if index > 0 {
                    text.push(',');
                }
                write_string(name, text);
                text.push(':');
                write_value(field, records, text)?;
            }
            text.push('}');
        }
        _ => return None,
    }
    Some(())
}

fn write_string(string: &str, text: &mut String) {
    text.push('"');
    for ch in string.chars() {
        match ch {
            '"' => text.push_str("\\\""),
            '\\' => text.push_str("\\\\"),
            '\n' => text.push_str("\\n"),
            '\r' => text.push_str("\\r"),
            '\t' => text.push_str("\\t"),
            control if u32::from(control) < 0x20 => {
                text.push_str(&format!("\\u{:04x}", u32::from(control)));
            }
            other => text.push(other),
        }
    }
    text.push('"');
}

/// The value that a JSON text writes, or what is wrong with the text and
/// where.
///
/// The text is JSON as RFC 8259 defines it, and nothing more: no comments,
/// no `,` before a closing bracket, and no other spelling of a string or a
/// number. An object with the same key twice is a failure as well.
pub fn parse(text: &str) -> Result<Value, String> {
    let mut reader = Reader {
        chars: text.chars().peekable(),
        line: 1,
        column: 1,
    };
    // The lists and objects around the value that is read next, the
    // outermost first. They are kept here and not in calls of this
    // function, so reading a deep text uses memory and no stack.
    let mut open: Vec<Open> = Vec::new();
    loop {
        reader.skip_space();
        // One value, or the start of a list or an object with elements.
        let mut value = match reader.chars.peek().copied() {
            Some('[') => {
                reader.enter(open.len())?;
                reader.skip_space();
                if reader.next_if(']') {
                    Json::List(Rc::new(Vec::new()))
                } else {
                    open.push(Open::List(Vec::new()));
                    continue;
                }
            }
            Some('{') => {
                reader.enter(open.len())?;
                reader.skip_space();
                let entries = MapValue::default();
                if reader.next_if('}') {
                    Json::Object(Rc::new(entries))
                } else {
                    let key = reader.key(&entries)?;
                    open.push(Open::Object(entries, key));
                    continue;
                }
            }
            Some('"') => Json::Str(Rc::new(reader.string()?)),
            Some('-' | '0'..='9') => reader.number()?,
            Some('a'..='z' | 'A'..='Z') => reader.word()?,
            _ => return Err(reader.wrong("a value")),
        };
        // The value goes into the list or the object around it. When that
        // one ends here, it is a value in turn.
        loop {
            reader.skip_space();
            match open.pop() {
                None => {
                    return match reader.chars.peek() {
                        None => Ok(Value::Json(value)),
                        Some(_) => Err(reader.wrong("the end of the text")),
                    };
                }
                Some(Open::List(mut items)) => {
                    items.push(Value::Json(value));
                    if reader.next_if(']') {
                        value = Json::List(Rc::new(items));
                        continue;
                    }
                    if !reader.next_if(',') {
                        return Err(reader.wrong("`,` or `]` after an element of a list"));
                    }
                    reader.skip_space();
                    if reader.chars.peek() == Some(&']') {
                        return Err(
                            reader.fail("a `,` is followed by another element, and not by `]`")
                        );
                    }
                    open.push(Open::List(items));
                    break;
                }
                Some(Open::Object(mut entries, key)) => {
                    entries.set(key, Value::Json(value));
                    if reader.next_if('}') {
                        value = Json::Object(Rc::new(entries));
                        continue;
                    }
                    if !reader.next_if(',') {
                        return Err(reader.wrong("`,` or `}` after a value of an object"));
                    }
                    let key = reader.key(&entries)?;
                    open.push(Open::Object(entries, key));
                    break;
                }
            }
        }
    }
}

/// A list or an object that the text has opened and not closed yet.
enum Open {
    List(Vec<Value>),
    /// The entries so far, and the key whose value is read next.
    Object(MapValue, Key),
}

struct Reader<'a> {
    chars: Peekable<Chars<'a>>,
    /// Where the next character is, counted from 1.
    line: usize,
    column: usize,
}

impl Reader<'_> {
    fn next(&mut self) -> Option<char> {
        let ch = self.chars.next()?;
        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(ch)
    }

    fn next_if(&mut self, wanted: char) -> bool {
        if self.chars.peek() == Some(&wanted) {
            self.next();
            true
        } else {
            false
        }
    }

    fn skip_space(&mut self) {
        while let Some(' ' | '\n' | '\r' | '\t') = self.chars.peek() {
            self.next();
        }
    }

    /// A failure at the next character.
    fn fail(&self, what: impl AsRef<str>) -> String {
        format!(
            "line {}, column {}: {}",
            self.line,
            self.column,
            what.as_ref()
        )
    }

    /// The failure for a next character that cannot stand here.
    fn wrong(&mut self, expected: &str) -> String {
        match self.chars.peek().copied() {
            None => self.fail(format!("expected {expected}, and the text ends here")),
            Some('\'') => self.fail("a string is written between `\"`, and not between `'`"),
            Some('/' | '#') => self.fail("JSON has no comments"),
            Some('\u{feff}') => {
                self.fail("the text has a byte order mark, which is not a part of JSON")
            }
            Some(found) if found.is_ascii_graphic() || found.is_alphanumeric() => {
                self.fail(format!("expected {expected}, found `{found}`"))
            }
            // A character that does not show is named by its number.
            Some(found) => self.fail(format!(
                "expected {expected}, found the character U+{:04X}",
                u32::from(found)
            )),
        }
    }

    /// `true`, `false`, or `null`.
    fn word(&mut self) -> Result<Json, String> {
        let at = self.fail("");
        let mut word = String::new();
        while let Some(letter @ ('a'..='z' | 'A'..='Z' | '0'..='9' | '_')) =
            self.chars.peek().copied()
        {
            word.push(letter);
            self.next();
        }
        match word.as_str() {
            "true" => Ok(Json::Bool(true)),
            "false" => Ok(Json::Bool(false)),
            "null" => Ok(Json::Null),
            _ => Err(format!(
                "{at}expected a value, found `{word}`; the words of JSON are `true`, `false`, and `null`"
            )),
        }
    }

    /// Reads the bracket that opens a list or an object, inside `depth`
    /// others. Freeing a value still nests as the value does, so a text
    /// that nests too deep is a failure.
    fn enter(&mut self, depth: usize) -> Result<(), String> {
        if depth >= MAX_DEPTH {
            return Err(self.fail(format!(
                "the text nests deeper than {MAX_DEPTH} lists and objects"
            )));
        }
        self.next();
        Ok(())
    }

    /// The next key of an object, and the `:` after it. A key that the
    /// object has already is a failure.
    fn key(&mut self, entries: &MapValue) -> Result<Key, String> {
        self.skip_space();
        match self.chars.peek() {
            Some('"') => {}
            Some('}') => {
                return Err(self.fail("a `,` is followed by another key, and not by `}`"));
            }
            _ => return Err(self.wrong("a key, which is a string")),
        }
        let at = self.fail("");
        let name = Rc::new(self.string()?);
        let key = Key::Str(Rc::clone(&name));
        if entries.get(&key).is_some() {
            return Err(format!("{at}the key `{name}` is in the object twice"));
        }
        self.skip_space();
        if !self.next_if(':') {
            return Err(self.wrong("`:` after a key"));
        }
        Ok(key)
    }

    /// A string. The next character is its opening `"`.
    fn string(&mut self) -> Result<String, String> {
        self.next();
        let mut string = String::new();
        loop {
            let at = self.fail("");
            match self.next() {
                None => return Err(format!("{at}the text ends inside a string")),
                Some('"') => return Ok(string),
                Some('\\') => string.push(self.escape(&at)?),
                Some(control) if u32::from(control) < 0x20 => {
                    return Err(format!(
                        "{at}a string holds a line break or another control character, which is written with `\\`, as in `\\n`"
                    ));
                }
                Some(other) => string.push(other),
            }
        }
    }

    /// The character that an escape stands for. The `\` is read already,
    /// and `at` is where it was.
    fn escape(&mut self, at: &str) -> Result<char, String> {
        let ch = match self.next() {
            Some('"') => '"',
            Some('\\') => '\\',
            Some('/') => '/',
            Some('b') => '\u{8}',
            Some('f') => '\u{c}',
            Some('n') => '\n',
            Some('r') => '\r',
            Some('t') => '\t',
            Some('u') => {
                let first = self.hex4(at)?;
                let code = match first {
                    // The first half of a pair. The second half follows as
                    // an escape of its own.
                    0xD800..=0xDBFF => {
                        if !(self.next_if('\\') && self.next_if('u')) {
                            return Err(format!(
                                "{at}`\\u{first:04x}` is half of a character, and the other half does not follow"
                            ));
                        }
                        let second = self.hex4(at)?;
                        if !(0xDC00..=0xDFFF).contains(&second) {
                            return Err(format!(
                                "{at}`\\u{first:04x}` is half of a character, and the other half does not follow"
                            ));
                        }
                        0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)
                    }
                    other => other,
                };
                match char::from_u32(code) {
                    Some(ch) => ch,
                    None => {
                        return Err(format!(
                            "{at}`\\u{first:04x}` is half of a character, and the other half does not come before it"
                        ));
                    }
                }
            }
            Some(other) => {
                return Err(format!("{at}`\\{other}` is not an escape of JSON"));
            }
            None => return Err(format!("{at}the text ends inside a string")),
        };
        Ok(ch)
    }

    fn hex4(&mut self, at: &str) -> Result<u32, String> {
        let mut code = 0;
        for _ in 0..4 {
            let digit = self.next().and_then(|ch| ch.to_digit(16));
            let Some(digit) = digit else {
                return Err(format!("{at}`\\u` is followed by four hexadecimal digits"));
            };
            code = code * 16 + digit;
        }
        Ok(code)
    }

    /// A number. A whole number that fits an `Int` is kept as one, and
    /// nothing reads any other number yet.
    fn number(&mut self) -> Result<Json, String> {
        let at = self.fail("");
        let mut digits = String::new();
        if self.next_if('-') {
            digits.push('-');
        }
        let whole = self.digits(&mut digits);
        if whole == 0 {
            return Err(self.wrong("a digit"));
        }
        let unsigned = digits.trim_start_matches('-');
        if whole > 1 && unsigned.starts_with('0') {
            return Err(format!(
                "{at}a number does not start with `0`, unless it is `0` or `0.`"
            ));
        }
        let mut is_whole = true;
        if self.next_if('.') {
            is_whole = false;
            if self.digits(&mut String::new()) == 0 {
                return Err(self.wrong("a digit after `.`"));
            }
        }
        if let Some('e' | 'E') = self.chars.peek() {
            is_whole = false;
            self.next();
            if !self.next_if('+') {
                self.next_if('-');
            }
            if self.digits(&mut String::new()) == 0 {
                return Err(self.wrong("a digit in the exponent"));
            }
        }
        if let Some(letter @ ('a'..='z' | 'A'..='Z' | '_')) = self.chars.peek().copied() {
            return Err(self.fail(format!("a number does not go on with `{letter}`")));
        }
        Ok(match digits.parse::<i64>() {
            Ok(number) if is_whole => Json::Int(number),
            _ => Json::Number,
        })
    }

    /// Reads digits into `into`, and returns how many there were.
    fn digits(&mut self, into: &mut String) -> usize {
        let mut count = 0;
        while let Some(digit @ '0'..='9') = self.chars.peek().copied() {
            into.push(digit);
            self.next();
            count += 1;
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::RecordValue;

    fn key(text: &str) -> Key {
        Key::Str(Rc::new(text.to_string()))
    }

    #[test]
    fn simple_values_have_their_json_spelling() {
        let encoded = |value: Value| encode(&value, &[]);
        assert_eq!(encoded(Value::Int(-12)).as_deref(), Some("-12"));
        assert_eq!(encoded(Value::Bool(true)).as_deref(), Some("true"));
        assert_eq!(encoded(Value::None).as_deref(), Some("null"));
        assert_eq!(encoded(Value::some(Value::Int(1))).as_deref(), Some("1"));
        assert_eq!(encoded(Value::string("é")).as_deref(), Some("\"é\""));
    }

    #[test]
    fn a_string_escapes_quotes_backslashes_and_control_characters() {
        let value = Value::string("a\"b\\c\nd\te\u{1}");
        assert_eq!(
            encode(&value, &[]).as_deref(),
            Some(r#""a\"b\\c\nd\te\u0001""#)
        );
    }

    #[test]
    fn lists_maps_and_records_nest() {
        let mut map = MapValue::default();
        map.set(key("b"), Value::Int(1));
        map.set(key("a"), Value::list(vec![Value::Bool(false), Value::None]));
        let record = Value::Record(Rc::new(RecordValue {
            record: 0,
            fields: vec![Value::string("Ann"), Value::Map(Rc::new(map))],
        }));
        let records = vec![vec!["name".to_string(), "data".to_string()]];
        assert_eq!(
            encode(&Value::list(vec![record]), &records).as_deref(),
            Some(r#"[{"name":"Ann","data":{"b":1,"a":[false,null]}}]"#)
        );
        assert_eq!(encode(&Value::list(Vec::new()), &[]).as_deref(), Some("[]"));
    }

    #[test]
    fn a_value_without_a_json_form_is_refused() {
        assert_eq!(encode(&Value::Unit, &[]), None);
        let mut map = MapValue::default();
        map.set(Key::Int(1), Value::Int(1));
        assert_eq!(encode(&Value::Map(Rc::new(map)), &[]), None);
    }

    /// The value of a text as the test reads it: the kind, and what the
    /// operations of a `Json` would give.
    fn shown(value: &Value) -> String {
        let Value::Json(json) = value else {
            return "not a Json".to_string();
        };
        match json {
            Json::Null => "null".to_string(),
            Json::Bool(truth) => format!("bool {truth}"),
            Json::Int(number) => format!("int {number}"),
            Json::Number => "number".to_string(),
            Json::Str(text) => format!("string {text:?}"),
            Json::List(items) => {
                let items: Vec<String> = items.iter().map(shown).collect();
                format!("[{}]", items.join(", "))
            }
            Json::Object(entries) => {
                let mut parts = Vec::new();
                for position in 0..entries.len() {
                    if let Some((Key::Str(key), value)) = entries.entry(position) {
                        parts.push(format!("{key}: {}", shown(value)));
                    }
                }
                format!("{{{}}}", parts.join(", "))
            }
        }
    }

    fn parsed(text: &str) -> String {
        match parse(text) {
            Ok(value) => shown(&value),
            Err(message) => format!("Err {message}"),
        }
    }

    /// The failure of a text that is not JSON.
    fn failure(text: &str) -> String {
        match parse(text) {
            Ok(value) => panic!("`{text}` is read as {}", shown(&value)),
            Err(message) => message,
        }
    }

    #[test]
    fn a_text_gives_the_value_that_it_writes() {
        assert_eq!(parsed("null"), "null");
        assert_eq!(parsed(" true\n"), "bool true");
        assert_eq!(parsed("false"), "bool false");
        assert_eq!(parsed("\"\""), "string \"\"");
        assert_eq!(parsed("[]"), "[]");
        assert_eq!(parsed("{}"), "{}");
        assert_eq!(
            parsed("\t[ 1 , \"a\" , [ ] ]\r\n"),
            "[int 1, string \"a\", []]"
        );
        // An object keeps its entries in the order of the text.
        assert_eq!(
            parsed(r#"{"b": 1, "a": {"z": null, "y": [true]}, "": 2}"#),
            "{b: int 1, a: {z: null, y: [bool true]}, : int 2}"
        );
    }

    #[test]
    fn a_whole_number_that_fits_an_int_is_an_int() {
        assert_eq!(parsed("0"), "int 0");
        assert_eq!(parsed("-0"), "int 0");
        assert_eq!(parsed("65535"), "int 65535");
        assert_eq!(parsed("9223372036854775807"), "int 9223372036854775807");
        assert_eq!(parsed("-9223372036854775808"), "int -9223372036854775808");
        // Every other number is a number that no operation reads: it is
        // not rounded, and it does not wrap around.
        for other in [
            "9223372036854775808",
            "-9223372036854775809",
            "123456789012345678901234567890",
            "1.0",
            "80.0",
            "1.5",
            "-0.0",
            "1e3",
            "1E3",
            "1e+3",
            "1e-3",
            "0.5e10",
            "0e0",
        ] {
            assert_eq!(parsed(other), "number", "{other}");
        }
    }

    #[test]
    fn a_number_is_written_the_json_way() {
        for (text, what) in [
            ("+1", "expected a value, found `+`"),
            ("01", "a number does not start with `0`"),
            ("-01", "a number does not start with `0`"),
            ("00", "a number does not start with `0`"),
            (".5", "expected a value, found `.`"),
            ("1.", "expected a digit after `.`, and the text ends here"),
            ("1.e3", "expected a digit after `.`, found `e`"),
            ("1e", "expected a digit in the exponent"),
            ("1e+", "expected a digit in the exponent"),
            ("-", "expected a digit, and the text ends here"),
            ("-a", "expected a digit, found `a`"),
            ("0x10", "a number does not go on with `x`"),
            ("1_000", "a number does not go on with `_`"),
            ("NaN", "expected a value, found `NaN`"),
            ("Infinity", "expected a value, found `Infinity`"),
            ("-Infinity", "expected a digit, found `I`"),
        ] {
            let message = failure(text);
            assert!(message.contains(what), "{text}: {message}");
        }
    }

    #[test]
    fn a_string_takes_the_escapes_of_json() {
        assert_eq!(
            parsed(r#""a\"b\\c\/d\b\f\n\r\téé""#),
            "string \"a\\\"b\\\\c/d\\u{8}\\u{c}\\n\\r\\té\u{e9}\""
        );
        // A character outside the first plane is written as a pair.
        assert_eq!(parsed(r#""😀""#), "string \"😀\"");
        assert_eq!(parsed("\"日本 😀\""), "string \"日本 😀\"");
        for (text, what) in [
            (r#""\x41""#, "`\\x` is not an escape of JSON"),
            (r#""\'""#, "`\\'` is not an escape of JSON"),
            (r#""\u12""#, "`\\u` is followed by four hexadecimal digits"),
            (
                r#""\u12g4""#,
                "`\\u` is followed by four hexadecimal digits",
            ),
            (r#""\ud83d""#, "the other half does not follow"),
            (r#""\ud83dx""#, "the other half does not follow"),
            (r#""\ud83dA""#, "the other half does not follow"),
            (r#""\ude00""#, "the other half does not come before it"),
            ("\"a", "the text ends inside a string"),
            ("\"a\\", "the text ends inside a string"),
            ("\"a\nb\"", "a line break or another control character"),
            ("\"a\tb\"", "a line break or another control character"),
            ("\"a\u{0}b\"", "a line break or another control character"),
        ] {
            let message = failure(text);
            assert!(message.contains(what), "{text}: {message}");
        }
    }

    /// The text is JSON and nothing more: what other notations add is a
    /// failure, and the failure says what is wrong.
    #[test]
    fn what_json_does_not_have_is_a_failure() {
        for (text, what) in [
            ("", "expected a value, and the text ends here"),
            ("  \n", "expected a value, and the text ends here"),
            (
                "[1, 2,]",
                "a `,` is followed by another element, and not by `]`",
            ),
            (
                r#"{"a": 1,}"#,
                "a `,` is followed by another key, and not by `}`",
            ),
            (
                "[1 2]",
                "expected `,` or `]` after an element of a list, found `2`",
            ),
            (
                "[1",
                "expected `,` or `]` after an element of a list, and the text ends here",
            ),
            ("[", "expected a value, and the text ends here"),
            ("[,1]", "expected a value, found `,`"),
            (r#"{"a" 1}"#, "expected `:` after a key, found `1`"),
            (
                r#"{"a": 1 "b": 2}"#,
                "expected `,` or `}` after a value of an object, found `\"`",
            ),
            ("{a: 1}", "expected a key, which is a string, found `a`"),
            ("{1: 1}", "expected a key, which is a string, found `1`"),
            (
                "{'a': 1}",
                "a string is written between `\"`, and not between `'`",
            ),
            (
                "'a'",
                "a string is written between `\"`, and not between `'`",
            ),
            ("// note\n1", "JSON has no comments"),
            ("[1, /* two */ 2]", "JSON has no comments"),
            ("# note\n1", "JSON has no comments"),
            ("True", "the words of JSON are `true`, `false`, and `null`"),
            ("None", "the words of JSON are `true`, `false`, and `null`"),
            ("nil", "the words of JSON are `true`, `false`, and `null`"),
            (
                "undefined",
                "the words of JSON are `true`, `false`, and `null`",
            ),
            ("truex", "expected a value, found `truex`"),
            ("1 2", "expected the end of the text, found `2`"),
            ("{} {}", "expected the end of the text, found `{`"),
            ("[]]", "expected the end of the text, found `]`"),
            ("\u{feff}1", "the text has a byte order mark"),
            ("\u{a0}1", "expected a value, found the character U+00A0"),
            ("\u{c}1", "expected a value, found the character U+000C"),
            ("[1\u{2028}]", "found the character U+2028"),
            ("[日]", "expected a value, found `日`"),
        ] {
            let message = failure(text);
            assert!(message.contains(what), "{text}: {message}");
        }
    }

    #[test]
    fn a_failure_names_the_line_and_the_column() {
        assert_eq!(
            failure("{\n  \"a\": 1,\n  \"b\": oops\n}"),
            "line 3, column 8: expected a value, found `oops`; the words of JSON are `true`, `false`, and `null`"
        );
        assert_eq!(
            failure("[1,\n 2,\n]"),
            "line 3, column 1: a `,` is followed by another element, and not by `]`"
        );
        assert_eq!(
            failure("{\"name\": \"a\nb\"}"),
            "line 1, column 12: a string holds a line break or another control character, which is written with `\\`, as in `\\n`"
        );
        // A column counts characters, and not bytes.
        assert_eq!(
            failure("[\"日本\", x]"),
            "line 1, column 8: expected a value, found `x`; the words of JSON are `true`, `false`, and `null`"
        );
    }

    /// An object with the same key twice is a failure, and not a value
    /// that silently dropped one of the two.
    #[test]
    fn a_key_that_is_in_an_object_twice_is_a_failure() {
        assert_eq!(
            failure("{\"port\": 80,\n \"port\": 8080}"),
            "line 2, column 2: the key `port` is in the object twice"
        );
        // The escapes are read first, so two spellings of one key count.
        assert!(failure(r#"{"a": 1, "a": 2}"#).contains("the key `a` is in the object twice"));
        // The same key in two objects is not twice in one.
        assert_eq!(
            parsed(r#"[{"a": 1}, {"a": 2}, {"b": {"a": 3}}]"#),
            "[{a: int 1}, {a: int 2}, {b: {a: int 3}}]"
        );
    }

    /// `depth` lists inside each other, around a `1`.
    fn nested_lists(depth: usize) -> String {
        format!("{}1{}", "[".repeat(depth), "]".repeat(depth))
    }

    #[test]
    fn a_text_nests_up_to_the_limit() {
        assert!(parse(&nested_lists(MAX_DEPTH)).is_ok());
        let objects = format!("{}1{}", "{\"a\":".repeat(MAX_DEPTH), "}".repeat(MAX_DEPTH));
        assert!(parse(&objects).is_ok());

        assert_eq!(
            failure(&nested_lists(MAX_DEPTH + 1)),
            "line 1, column 101: the text nests deeper than 100 lists and objects"
        );
        let mixed = "[{\"a\":".repeat(MAX_DEPTH);
        assert!(failure(&mixed).contains("nests deeper than 100"));
    }

    /// A text that only opens lists fails at the limit, however long it
    /// is. Reading the deepest value that there is, and freeing it, stays
    /// inside a small stack: far less than the part of its stack that the
    /// evaluator keeps free for one operation of the standard library.
    #[test]
    fn deep_nesting_is_a_failure_and_never_a_crash() {
        const SMALL_STACK_BYTES: usize = 256 * 1024;
        let outcome = std::thread::Builder::new()
            .stack_size(SMALL_STACK_BYTES)
            .spawn(|| {
                let endless = "[".repeat(1_000_000);
                assert!(failure(&endless).contains("nests deeper than 100"));
                let objects = "{\"a\":[".repeat(500_000);
                assert!(failure(&objects).contains("nests deeper than 100"));
                // The deepest value that there is, read and freed again.
                let deepest = "[{\"a\":".repeat(MAX_DEPTH / 2);
                let closing = "}]".repeat(MAX_DEPTH / 2);
                let value = parse(&format!("{deepest}null{closing}"));
                assert!(value.is_ok());
                drop(value);
            })
            .expect("the thread starts")
            .join();
        assert!(outcome.is_ok());
    }
}
