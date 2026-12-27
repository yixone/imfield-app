mod schema;

mod driver;
mod error;

mod utils;

pub use driver::DatabaseConnection;
pub use error::DatabaseError;
use sea_query::{Expr, Query, SelectExprTrait};

fn t() {
    /*
    Query::select()
        .columns(AssetTable::all_prefixed("a"))
        .from_as("assets", "a");
    */
}
