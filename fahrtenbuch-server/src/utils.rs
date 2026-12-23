use std::iter;

use chrono::{DateTime, Utc};
use sqlx::{Encode, QueryBuilder};

pub fn divide_equally(amount: u64, n: u64) -> impl Iterator<Item = u64> {
    let part = amount / n;
    let remainder = amount % n;

    iter::once(part + remainder).chain(iter::repeat_n(part, n as usize - 1))
}

/// Divides the `numerator` into `N` parts, sized proportionally to the
/// `proportion` values in place. Returns the remainder.
///
/// The smaller the proportion, the smaller the amount that has to be paid.
pub fn divide_proportionally(numerator: u64, proportion: &mut [u64]) -> u64 {
    let total: u64 = proportion.iter().sum();

    if total == 0 {
        return 0;
    }

    for value in proportion.iter_mut() {
        *value = numerator * *value / total;
    }

    numerator - proportion.iter().sum::<u64>()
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

/// Creates an empty in-memory database and executes the queries on it.
#[cfg(test)]
pub async fn test_db(queries: &[&'static str]) -> sqlx::SqlitePool {
    // every connection to `:memory:` opens its own database
    let db = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    sqlx::migrate!().run(&db).await.unwrap();

    for query in queries {
        sqlx::query(*query).execute(&db).await.unwrap();
    }

    db
}
