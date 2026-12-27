use sea_query::{Expr, Iden, SelectExpr, SelectExprTrait};
use sqlx::sqlite::SqliteRow;

// NOTE: This traits is currently being implemented manually for each model.
// A Derive macro will be added later!!!

pub trait IdenExt: Iden + Sized {
    /// Name of the table in the database
    const TABLE_NAME: &'static str;

    /// Returns all fields of the table
    fn all() -> Vec<Self>;

    /// Returns all table fields as a vec of [`SelectExpr`] with an alias (`<prefix>_<column>`)
    fn all_prefixed_expr(p: &str) -> Vec<SelectExpr> {
        Self::all()
            .into_iter()
            .map(|i| Expr::col((p.to_string(), i.to_string())).alias(prefix_col(i, p)))
            .collect()
    }
}

pub trait FromRowPrefixed: Sized {
    fn from_row_prefixed(row: &SqliteRow, p: &str) -> sqlx::Result<Self>;

    fn is_present(row: &SqliteRow, p: &str) -> sqlx::Result<bool>;
}

impl<T: FromRowPrefixed> FromRowPrefixed for Option<T> {
    fn from_row_prefixed(row: &SqliteRow, p: &str) -> sqlx::Result<Self> {
        if !T::is_present(row, p)? {
            return Ok(None);
        }

        T::from_row_prefixed(row, p).map(|r| Some(r))
    }

    #[inline]
    fn is_present(row: &SqliteRow, p: &str) -> sqlx::Result<bool> {
        T::is_present(row, p)
    }
}

pub fn prefix_col<I: Iden>(col: I, p: &str) -> String {
    format!("{p}_{}", col.to_string())
}
