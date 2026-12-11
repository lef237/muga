//! The standard module `json` (`redesign/SPEC.md`, section 14.5).

use crate::value::{Key, Value};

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::{MapValue, RecordValue};
    use std::rc::Rc;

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
}
