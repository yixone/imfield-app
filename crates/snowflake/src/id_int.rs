/// 64-bit unique number identifier
///
/// This is a modified version of the classic SnowflakeId,
/// with the `node_id` component removed and the sequence expanded
#[derive(
    Clone,
    Copy,
    Hash,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Deserialize,
    serde::Serialize,
    sqlx::Type,
)]
#[sqlx(transparent)]
pub struct FlakeId(pub(crate) i64);

impl AsRef<FlakeId> for FlakeId {
    fn as_ref(&self) -> &FlakeId {
        self
    }
}

impl AsRef<i64> for FlakeId {
    fn as_ref(&self) -> &i64 {
        &self.0
    }
}

impl From<i64> for FlakeId {
    fn from(i: i64) -> Self {
        FlakeId(i)
    }
}

impl std::fmt::Display for FlakeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::fmt::Debug for FlakeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
