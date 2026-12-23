use std::error::Error;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, de};
use serde::{Serialize, ser};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Username(String);

impl FromStr for Username {
    type Err = anyhow::Error;

    fn from_str(username: &str) -> Result<Self, Self::Err> {
        Ok(Self(username.trim().to_lowercase()))
    }
}

impl fmt::Display for Username {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // the first character might be longer than one byte
        let mut chars = self.0.chars();

        if let Some(first) = chars.next() {
            write!(f, "{}{}", first.to_uppercase(), chars.as_str())?;
        }

        Ok(())
    }
}

impl<'de> Deserialize<'de> for Username {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: de::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Self::from_str(&s).map_err(de::Error::custom)
    }
}

impl Serialize for Username {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: ser::Serializer,
    {
        self.to_string().serialize(serializer)
    }
}

impl<'q, DB: sqlx::Database> sqlx::Encode<'q, DB> for Username
where
    String: sqlx::Encode<'q, DB>,
{
    fn encode_by_ref(
        &self,
        buf: &mut <DB as sqlx::Database>::ArgumentBuffer,
    ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError> {
        self.0.encode_by_ref(buf)
    }
}

impl<'r, DB: sqlx::Database> sqlx::Decode<'r, DB> for Username
where
    String: sqlx::Decode<'r, DB>,
{
    fn decode(
        value: <DB as sqlx::Database>::ValueRef<'r>,
    ) -> Result<Self, Box<dyn Error + Sync + Send>> {
        let string = String::decode(value)?;
        Ok(Self(string))
    }
}

impl<DB: sqlx::Database> sqlx::Type<DB> for Username
where
    String: sqlx::Type<DB>,
{
    // Required method
    fn type_info() -> <DB as sqlx::Database>::TypeInfo {
        String::type_info()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_display_capitalizes_first_letter() {
        for (username, expected) in [
            ("", ""),
            ("a", "A"),
            ("anna", "Anna"),
            (" ANNA ", "Anna"),
            ("ä", "Ä"),
            ("änne", "Änne"),
            ("jörg", "Jörg"),
        ] {
            let username: Username = username.parse().unwrap();
            assert_eq!(expected, username.to_string());
        }
    }

    #[test]
    fn test_deserialize_escaped() {
        let username: Username = serde_json::from_str(r#""\u00e4nne""#).unwrap();
        assert_eq!("Änne", username.to_string());
    }
}
