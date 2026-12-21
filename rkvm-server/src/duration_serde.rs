use serde::{Deserialize, Deserializer};
use std::str::FromStr;
use tokio::time::Duration;

pub fn deserialize<'de, D>(deserializer: D) -> Result<Duration, D::Error>
where
    D: Deserializer<'de>,
    {
    let value = String::deserialize(deserializer)?;
    if let Some(v) = value.strip_suffix("ms") {
        let number = u64::from_str(v).map_err(|_| serde::de::Error::custom("invalid duration value"))?;
        Ok(Duration::from_millis(number))
    } else if let Some(v) = value.strip_suffix("µs") {
        let number = u64::from_str(v).map_err(|_| serde::de::Error::custom("invalid duration value"))?;
        Ok(Duration::from_micros(number))
    } else if let Some(v) = value.strip_suffix("ns") {
        let number = u64::from_str(v).map_err(|_| serde::de::Error::custom("invalid duration value"))?;
        Ok(Duration::from_nanos(number))
    } else if let Some(v) = value.strip_suffix('s') {
        let number = u64::from_str(v).map_err(|_| serde::de::Error::custom("invalid duration value"))?;
        Ok(Duration::from_secs(number))
    } else {
        Err(serde::de::Error::custom("invalid duration unit, expected s, ms, µs or ns"))
    }
}