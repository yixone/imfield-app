use crate::FlakeId;

/// [`FlakeId`] converted to a string via `base62` encoding
///
/// For more information, see the [`FlakeId`] documentation
#[derive(
    Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Deserialize, serde::Serialize, sqlx::Type,
)]
#[sqlx(transparent)]
pub struct FlakeIdStr(String);

impl From<FlakeId> for FlakeIdStr {
    fn from(i: FlakeId) -> Self {
        FlakeIdStr(imfield_base62::encode(i.0 as u64))
    }
}

impl AsRef<FlakeIdStr> for FlakeIdStr {
    fn as_ref(&self) -> &FlakeIdStr {
        self
    }
}

impl AsRef<str> for FlakeIdStr {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for FlakeIdStr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::fmt::Debug for FlakeIdStr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
