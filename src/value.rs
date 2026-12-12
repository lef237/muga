//! The values of a running program.
//!
//! A value is cheap to copy: the parts that can be large are reference
//! counted. An update copies such a part only when something else still
//! holds it (D-31).

use std::collections::HashMap;
use std::rc::Rc;

use crate::fake;
use crate::host::Scope;
use crate::ir;
use crate::types::Cap;

#[derive(Clone)]
pub enum Value {
    Unit,
    Int(i64),
    Bool(bool),
    Str(Rc<String>),
    List(Rc<Vec<Value>>),
    Map(Rc<MapValue>),
    Record(Rc<RecordValue>),
    /// What `for entry in map` yields: a key and its value.
    Entry(Rc<(Value, Value)>),
    None,
    Some(Rc<Value>),
    Ok(Rc<Value>),
    Err(Rc<ErrorValue>),
    Error(Rc<ErrorValue>),
    /// A variant of an enum that the program declares, by its position in
    /// the declaration. The type checker keeps the enums apart.
    Variant(usize),
    Closure(Rc<Closure>),
    /// A capability. Only the runtime creates one: for a parameter of
    /// `main`, for `only` from a capability that the program holds, and for
    /// a fake that a test makes.
    Cap(Rc<Capability>),
    /// What `json.parse` gives. A program looks into it only through its
    /// operations (D-56).
    Json(Json),
}

/// A JSON value. Its lists and objects hold `Value::Json` values, so an
/// operation hands them out without a copy.
#[derive(Clone)]
pub enum Json {
    Null,
    Bool(bool),
    /// A whole number that fits an `Int`.
    Int(i64),
    /// Any other number. No operation reads it yet.
    Number,
    Str(Rc<String>),
    List(Rc<Vec<Value>>),
    /// The keys are strings, in the order of the text.
    Object(Rc<MapValue>),
}

/// What a capability value holds.
pub struct Capability {
    pub cap: Cap,
    pub reach: Reach,
}

/// Where a capability leads.
pub enum Reach {
    /// To what the grants of the run allow, which the host holds. The
    /// limits are those that `only` added, the first one first. An access
    /// must pass every one of them.
    Run(Vec<Scope>),
    /// To a fake of the test that is running, and never to the host.
    Fake(fake::Handle),
}

impl Value {
    pub fn string(text: impl Into<String>) -> Value {
        Value::Str(Rc::new(text.into()))
    }

    pub fn list(items: Vec<Value>) -> Value {
        Value::List(Rc::new(items))
    }

    pub fn some(value: Value) -> Value {
        Value::Some(Rc::new(value))
    }

    pub fn ok(value: Value) -> Value {
        Value::Ok(Rc::new(value))
    }
}

/// What an `Error` holds (`redesign/SPEC.md`, section 9.1).
#[derive(Clone)]
pub struct ErrorValue {
    pub message: String,
    pub kind: ErrorKind,
    /// The entries that `.context(...)` added, the first one first.
    pub context: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    NotFound,
    PermissionDenied,
    InvalidData,
    Other,
}

impl ErrorKind {
    pub fn name(self) -> &'static str {
        match self {
            ErrorKind::NotFound => "NotFound",
            ErrorKind::PermissionDenied => "PermissionDenied",
            ErrorKind::InvalidData => "InvalidData",
            ErrorKind::Other => "Other",
        }
    }
}

impl ErrorValue {
    /// An error that the program made with `error(message)`.
    pub fn new(message: impl Into<String>) -> ErrorValue {
        ErrorValue::of(ErrorKind::Other, message)
    }

    pub fn of(kind: ErrorKind, message: impl Into<String>) -> ErrorValue {
        ErrorValue {
            message: message.into(),
            kind,
            context: Vec::new(),
        }
    }

    /// What `.message()` gives: the context that was added last, then what
    /// it was added to, down to the first message.
    pub fn full_message(&self) -> String {
        let parts: Vec<&str> = self
            .context
            .iter()
            .rev()
            .chain([&self.message])
            .map(String::as_str)
            .collect();
        parts.join(": ")
    }
}

#[derive(Clone)]
pub struct RecordValue {
    /// The record, by its index in the program.
    pub record: usize,
    /// The fields in the order of the declaration.
    pub fields: Vec<Value>,
}

/// An anonymous function together with the values it copied when it was
/// created.
pub struct Closure {
    pub lambda: Rc<ir::Lambda>,
    /// One value for each capture of the lambda, in the same order.
    pub captured: Vec<Value>,
}

/// A key of a map: a `String` or an `Int` (D-30).
#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Key {
    Int(i64),
    Str(Rc<String>),
}

impl Key {
    pub fn of(value: &Value) -> Option<Key> {
        match value {
            Value::Int(number) => Some(Key::Int(*number)),
            Value::Str(text) => Some(Key::Str(Rc::clone(text))),
            _ => None,
        }
    }

    pub fn value(&self) -> Value {
        match self {
            Key::Int(number) => Value::Int(*number),
            Key::Str(text) => Value::Str(Rc::clone(text)),
        }
    }
}

/// A map that keeps its entries in the order they were first set (D-20).
#[derive(Clone, Default)]
pub struct MapValue {
    entries: Vec<(Key, Value)>,
    /// Where each key is in `entries`.
    positions: HashMap<Key, usize>,
}

impl MapValue {
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn get(&self, key: &Key) -> Option<&Value> {
        let position = *self.positions.get(key)?;
        self.entries.get(position).map(|(_, value)| value)
    }

    /// Sets a key. A key that is already in the map keeps its place.
    pub fn set(&mut self, key: Key, value: Value) {
        if let Some(position) = self.positions.get(&key).copied()
            && let Some(entry) = self.entries.get_mut(position)
        {
            entry.1 = value;
            return;
        }
        self.positions.insert(key.clone(), self.entries.len());
        self.entries.push((key, value));
    }

    /// The entry at a position in insertion order.
    pub fn entry(&self, position: usize) -> Option<(&Key, &Value)> {
        self.entries.get(position).map(|(key, value)| (key, value))
    }
}

/// Takes a value out of its reference count for an update. This copies the
/// value only when something else still holds it.
pub fn owned<T: Clone>(shared: Rc<T>) -> T {
    Rc::try_unwrap(shared).unwrap_or_else(|shared| (*shared).clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(text: &str) -> Key {
        Key::Str(Rc::new(text.to_string()))
    }

    fn int(value: Option<&Value>) -> Option<i64> {
        match value {
            Some(Value::Int(number)) => Some(*number),
            _ => None,
        }
    }

    #[test]
    fn a_map_keeps_the_order_in_which_keys_were_first_set() {
        let mut map = MapValue::default();
        map.set(key("b"), Value::Int(1));
        map.set(key("a"), Value::Int(2));
        map.set(key("b"), Value::Int(3));
        assert_eq!(map.len(), 2);
        assert_eq!(int(map.get(&key("b"))), Some(3));
        assert_eq!(int(map.get(&key("c"))), None);
        let first = map.entry(0).map(|(key, _)| key.clone());
        assert!(first == Some(key("b")));
    }

    /// A value is two words, so passing one around stays cheap. The kinds
    /// of a `Json` fit into the same two words.
    #[test]
    fn a_value_is_two_words() {
        assert_eq!(size_of::<Value>(), 2 * size_of::<usize>());
        assert_eq!(size_of::<Json>(), 2 * size_of::<usize>());
    }

    #[test]
    fn a_value_that_nothing_else_holds_is_not_copied() {
        let list = Rc::new(vec![Value::Int(1)]);
        let before = Rc::as_ptr(&list);
        let mut items = Rc::clone(&list);
        drop(list);
        Rc::make_mut(&mut items).push(Value::Int(2));
        assert_eq!(Rc::as_ptr(&items), before);
        assert_eq!(owned(items).len(), 2);
    }
}
