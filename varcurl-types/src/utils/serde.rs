pub(crate) mod timestamp_millis {
  use ::serde::{Deserialize, Deserializer, Serializer, de::Error};
  use jiff::Timestamp;

  pub fn serialize<S>(value: &Timestamp, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    serializer.serialize_i64(value.as_millisecond())
  }

  pub fn deserialize<'de, D>(deserializer: D) -> Result<Timestamp, D::Error>
  where
    D: Deserializer<'de>,
  {
    let millis = i64::deserialize(deserializer)?;
    Timestamp::from_millisecond(millis).map_err(Error::custom)
  }
}

pub(crate) mod optional_timestamp_millis {
  use ::serde::{Deserialize, Deserializer, Serializer, de::Error};
  use jiff::Timestamp;

  pub fn serialize<S>(value: &Option<Timestamp>, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    match value {
      Some(ts) => serializer.serialize_i64(ts.as_millisecond()),
      None => serializer.serialize_none(),
    }
  }

  pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<Timestamp>, D::Error>
  where
    D: Deserializer<'de>,
  {
    match Option::<i64>::deserialize(deserializer)? {
      Some(millis) => Timestamp::from_millisecond(millis)
        .map(Some)
        .map_err(Error::custom),
      None => Ok(None),
    }
  }
}

pub(crate) mod timestamp_seconds {
  use ::serde::{Deserialize, Deserializer, Serializer, de::Error};
  use jiff::Timestamp;

  pub fn serialize<S>(value: &Timestamp, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    serializer.serialize_i64(value.as_second())
  }

  pub fn deserialize<'de, D>(deserializer: D) -> Result<Timestamp, D::Error>
  where
    D: Deserializer<'de>,
  {
    let secs = i64::deserialize(deserializer)?;
    Timestamp::from_second(secs).map_err(Error::custom)
  }
}

pub(crate) mod optional_timestamp_seconds {
  use ::serde::{Deserialize, Deserializer, Serializer, de::Error};
  use jiff::Timestamp;

  pub fn serialize<S>(value: &Option<Timestamp>, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    match value {
      Some(ts) => serializer.serialize_i64(ts.as_second()),
      None => serializer.serialize_none(),
    }
  }

  pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<Timestamp>, D::Error>
  where
    D: Deserializer<'de>,
  {
    match Option::<i64>::deserialize(deserializer)? {
      Some(secs) => Timestamp::from_second(secs)
        .map(Some)
        .map_err(Error::custom),
      None => Ok(None),
    }
  }
}
