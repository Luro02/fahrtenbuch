use std::iter;

use chrono::{DateTime, Utc};
use num_traits::{AsPrimitive, NumAssign, PrimInt};
use sqlx::{Encode, QueryBuilder};

pub fn divide_equally<N: PrimInt + AsPrimitive<usize>>(amount: N, n: N) -> impl Iterator<Item = N> {
    let part = amount / n;
    let remainder = amount % n;

    iter::once(part + remainder)
        .chain(iter::repeat(part).take((n - N::one()).to_usize().unwrap_or_default()))
}

/// Divides the `numerator` into `N` parts, sized proportionally to the
/// `proportion` values in place. Returns the remainder.
///
/// The smaller the proportion, the smaller the amount that has to be paid.
pub fn divide_proportionally<N: PrimInt + NumAssign>(numerator: N, proportion: &mut [N]) -> N {
    let total = {
        let mut total = N::zero();

        for i in 0..proportion.len() {
            total += proportion[i];
        }

        total
    };

    if total == N::zero() {
        for i in 0..proportion.len() {
            proportion[i] = N::zero();
        }

        return N::zero();
    }

    let mut remainder = numerator;

    for i in 0..proportion.len() {
        proportion[i] = (numerator * proportion[i]) / total;
        remainder -= proportion[i];
    }

    remainder
}

pub fn sorted_vec<T>(into_iter: impl IntoIterator<Item = T>) -> Vec<T>
where
    T: Ord,
{
    let mut vec: Vec<T> = into_iter.into_iter().collect();
    vec.sort();
    vec
}

pub trait SqlBuilderExt<DB: sqlx::Database> {
    /// Push the condition `field in (values...)`.
    ///
    /// If the given values are empty, the condition matches nothing.
    fn push_in<T>(&mut self, field: &str, values: impl IntoIterator<Item = T>) -> &mut Self
    where
        T: for<'q> Encode<'q, DB> + Send + sqlx::Type<DB>;

    fn push_utc_bind(&mut self, field: DateTime<Utc>) -> &mut Self
    where
        DateTime<Utc>: for<'q> Encode<'q, DB> + Send + sqlx::Type<DB>;
}

impl<DB: sqlx::Database> SqlBuilderExt<DB> for QueryBuilder<DB> {
    fn push_in<T>(&mut self, field: &str, values: impl IntoIterator<Item = T>) -> &mut Self
    where
        T: for<'q> Encode<'q, DB> + Send + sqlx::Type<DB>,
    {
        let mut separated = self.push(format!("{} in (", field)).separated(", ");

        for value in values {
            separated.push_bind(value);
        }

        separated.push_unseparated(")");

        self
    }

    fn push_utc_bind(&mut self, field: DateTime<Utc>) -> &mut Self
    where
        DateTime<Utc>: for<'q> Encode<'q, DB> + Send + sqlx::Type<DB>,
    {
        self.push("datetime(").push_bind(field).push(", 'utc')")
    }
}
