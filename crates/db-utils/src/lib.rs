use std::collections::HashMap;
use std::hash::Hash;

use sea_query::{Expr, Iden, SelectExpr, SelectExprTrait};

pub trait IdenExt: Iden + Sized {
    /// Name of the table in the database
    const TABLE: &'static str;

    /// Returns all fields of the table
    fn all() -> Vec<Self>;

    /// Returns all table fields as a vec of [`SelectExpr`] with an alias (`<prefix>__<column>`)
    fn all_prefix<S: AsRef<str>>(p: S) -> Vec<SelectExpr> {
        Self::all().into_iter().map(|i| i.with_prefix(&p)).collect()
    }

    /// Returns current table field with an alias (`<prefix>__<column>`)
    fn with_prefix<S: AsRef<str>>(self, p: S) -> SelectExpr {
        Expr::col((p.as_ref().to_string(), self.to_string()))
            .alias(prefix_col_str(self.to_string().as_str(), p.as_ref()))
    }
}

pub fn prefix_col_str<S: AsRef<str>>(col: S, p: S) -> String {
    format!("{}__{}", p.as_ref(), col.as_ref())
}

pub fn unit_rows<R, L, K, RF, LF>(r: Vec<R>, l: Vec<L>, rf: RF, lf: LF) -> Vec<(R, L)>
where
    L: Clone,
    RF: Fn(&R) -> &K,
    LF: Fn(&L) -> K,
    K: Eq + Hash,
{
    let index = build_idx(l, lf);

    let mut result = Vec::with_capacity(r.len());
    for r_i in r {
        let k = (rf)(&r_i);
        let Some(l) = index.get(k).cloned() else {
            continue;
        };

        result.push((r_i, l));
    }

    result
}

pub fn unit_rows_option<R, L, K, RF, LF>(
    r: Vec<R>,
    l: Vec<L>,
    rf: RF,
    lf: LF,
) -> Vec<(R, Option<L>)>
where
    L: Clone,
    RF: Fn(&R) -> &K,
    LF: Fn(&L) -> K,
    K: Eq + Hash,
{
    let index = build_idx(l, lf);

    let mut result = Vec::with_capacity(r.len());
    for r_i in r {
        let k = (rf)(&r_i);
        let l = index.get(k).cloned();

        result.push((r_i, l));
    }

    result
}

#[inline]
fn build_idx<K, L, LF>(l: Vec<L>, lf: LF) -> HashMap<K, L>
where
    L: Clone,
    LF: Fn(&L) -> K,
    K: Eq + Hash,
{
    let mut index = HashMap::with_capacity(l.len());

    for l_i in l {
        let k = (lf)(&l_i);
        index.insert(k, l_i);
    }

    index
}
