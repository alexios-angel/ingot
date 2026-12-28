//! TableGen records, as `llvm-tblgen --dump-json` writes them.
//!
//! From `forklift-declare/src/records.rs` of Forklift, commit d80b335, without what only MLIR needs.

use serde_json::{Map, Value};

type Fields = Map<String, Value>;

/// All records of a run.
pub struct Records(Fields);

/// One record.
#[derive(Clone, Copy)]
pub struct Record<'a> {
    all: &'a Records,
    fields: &'a Fields,
}

impl Records {
    /// Reads the JSON text.
    pub fn read(text: &str) -> Result<Self, String> {
        match serde_json::from_str(text) {
            Ok(Value::Object(fields)) => Ok(Self(fields)),
            Ok(_) => Err("the file holds no records".to_owned()),
            Err(error) => Err(error.to_string()),
        }
    }
    /// Finds a record by its name.
    pub fn find(&self, name: &str) -> Option<Record<'_>> {
        let fields = self.0.get(name)?.as_object()?;
        Some(Record { all: self, fields })
    }
    /// All records that come from a class.
    pub fn of_class<'a>(&'a self, class: &str) -> impl Iterator<Item = Record<'a>> {
        let names = self.0.get("!instanceof").and_then(|all| all.get(class));
        let names = names.and_then(Value::as_array).into_iter().flatten();
        names.filter_map(|name| self.find(name.as_str()?))
    }
}

impl<'a> Record<'a> {
    pub fn name(self) -> &'a str {
        self.text("!name").unwrap_or_default()
    }
    /// A text that isn't empty.
    pub fn text(self, field: &str) -> Option<&'a str> {
        self.fields.get(field)?.as_str().filter(|text| !text.trim().is_empty())
    }
    /// A list of numbers.
    pub fn numbers(self, field: &str) -> Vec<i64> {
        self.items(field).iter().filter_map(Value::as_i64).collect()
    }
    pub fn number(self, field: &str) -> Option<i64> {
        self.fields.get(field)?.as_i64()
    }
    pub fn flag(self, field: &str) -> bool {
        match self.fields.get(field) {
            Some(Value::Bool(value)) => *value,
            Some(value) => value.as_i64().is_some_and(|value| value != 0),
            None => false,
        }
    }
    /// The record that a field names.
    pub fn def(self, field: &str) -> Option<Self> {
        self.named(self.fields.get(field)?)
    }
    fn named(self, value: &Value) -> Option<Self> {
        self.all.find(value.get("def")?.as_str()?)
    }
    fn items(self, field: &str) -> &'a [Value] {
        self.fields.get(field).and_then(Value::as_array).map_or(&[], Vec::as_slice)
    }
    /// The records in a list.
    pub fn defs(self, field: &str) -> Vec<Self> {
        self.items(field).iter().filter_map(|value| self.named(value)).collect()
    }
    /// Whether it comes from a class.
    pub fn is_a(self, class: &str) -> bool {
        self.items("!superclasses").iter().any(|name| name.as_str() == Some(class))
    }
}
