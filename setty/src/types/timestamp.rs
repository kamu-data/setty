#![cfg(feature = "types-jiff")]

/////////////////////////////////////////////////////////////////////////////////////////

/// Wrapper type for [`jiff::Timestamp`] that serializes to/from RFC3339 format like `1996-12-19T16:39:57-08:00` or `1996-12-19T16:39:57Z`
///
/// Unlike [`crate::types::DateTime`] (based on `chrono`) the timestamp does not preserve the original UTC offset,
/// so `1996-12-19T16:39:57-08:00` will be serialized back as `1996-12-20T00:39:57Z`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp(jiff::Timestamp);

/////////////////////////////////////////////////////////////////////////////////////////

impl Timestamp {
    pub fn new(ts: jiff::Timestamp) -> Self {
        Self(ts)
    }

    pub fn as_jiff(&self) -> &jiff::Timestamp {
        &self.0
    }
}

/////////////////////////////////////////////////////////////////////////////////////////

impl std::fmt::Display for Timestamp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::fmt::Debug for Timestamp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/////////////////////////////////////////////////////////////////////////////////////////

impl std::convert::TryFrom<&str> for Timestamp {
    type Error = jiff::Error;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        let ts: jiff::Timestamp = s.parse()?;
        Ok(Self::new(ts))
    }
}

impl std::str::FromStr for Timestamp {
    type Err = jiff::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::try_from(s)
    }
}

/////////////////////////////////////////////////////////////////////////////////////////

impl std::ops::Deref for Timestamp {
    type Target = jiff::Timestamp;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<Timestamp> for jiff::Timestamp {
    fn from(value: Timestamp) -> Self {
        value.0
    }
}

impl From<jiff::Timestamp> for Timestamp {
    fn from(value: jiff::Timestamp) -> Self {
        Self::new(value)
    }
}

impl From<Timestamp> for String {
    fn from(value: Timestamp) -> Self {
        value.to_string()
    }
}

/////////////////////////////////////////////////////////////////////////////////////////
// Serde
/////////////////////////////////////////////////////////////////////////////////////////

impl serde::Serialize for Timestamp {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::ser::Serializer,
    {
        serializer.collect_str(self)
    }
}

impl<'de> serde::de::Deserialize<'de> for Timestamp {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        s.parse()
            .map_err(|e: jiff::Error| serde::de::Error::custom(e.to_string()))
    }
}

/////////////////////////////////////////////////////////////////////////////////////////
// JsonSchema
/////////////////////////////////////////////////////////////////////////////////////////

#[cfg(feature = "derive-jsonschema")]
impl schemars::JsonSchema for Timestamp {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Timestamp".into()
    }

    fn json_schema(_gen: &mut schemars::SchemaGenerator) -> schemars::Schema {
        // Same as `DateTime` to keep schemas stable when migrating from `chrono`
        schemars::json_schema!({
            "type": "string",
            "format": "date-time-rfc3339",
        })
    }
}

/////////////////////////////////////////////////////////////////////////////////////////

impl crate::combine::Combine for Timestamp {}

/////////////////////////////////////////////////////////////////////////////////////////
