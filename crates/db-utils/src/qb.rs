use sqlx::{Database, QueryBuilder};

/// Extension methods for [`sqlx::QueryBuilder`]
pub trait QueryBuilderExt<'a, DB: Database> {
    /// Appends a comma-separated tuple of bound parameters
    ///
    /// The values are bound individually, preserving SQLx's parameterized
    /// query semantic
    ///
    /// An empty iterator produces an empty tuple: `()`
    fn push_bind_tuple<T, I>(&mut self, tuple: I) -> &mut Self
    where
        I: IntoIterator<Item = T>,
        T: sqlx::Type<DB> + sqlx::Encode<'a, DB> + 'a;
}

impl<'a, DB: Database> QueryBuilderExt<'a, DB> for QueryBuilder<'a, DB> {
    fn push_bind_tuple<T, I>(&mut self, tuple: I) -> &mut Self
    where
        I: IntoIterator<Item = T>,
        T: sqlx::Type<DB> + sqlx::Encode<'a, DB> + 'a,
    {
        let iter = tuple.into_iter();

        self.push("(");
        let mut sep = self.separated(", ");
        for i in iter {
            sep.push_bind(i);
        }
        self.push(")");

        self
    }
}
