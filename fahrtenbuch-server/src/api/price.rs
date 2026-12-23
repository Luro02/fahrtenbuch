use std::collections::BTreeMap;

use chrono::{DateTime, Datelike, Utc};
use sqlx::SqlitePool;

/// Used when there is no data from which the price could be derived.
const FALLBACK_CENTS_PER_KM: f64 = 13.9;

/// How many months before the month of a trip are used to derive its price.
///
/// Fuel is not bought every month, so this should span more than one of them.
const MONTHS_CONSIDERED: i64 = 6;

/// The number of months since year 0, so that months can be subtracted.
fn month_index(date: DateTime<Utc>) -> i64 {
    i64::from(date.year()) * 12 + i64::from(date.month0())
}

#[derive(Debug, Clone, Copy, Default)]
struct MonthTotal {
    distance: i64,
    /// The sum of all expenses in cents.
    expenses: i64,
}

/// Derives the price of a trip from what has been spent in the months before it.
#[derive(Debug, Clone, Default)]
pub struct PriceHistory {
    months: BTreeMap<i64, MonthTotal>,
}

impl PriceHistory {
    pub async fn load(db: &SqlitePool) -> sqlx::Result<Self> {
        let trips: Vec<(DateTime<Utc>, i64)> =
            sqlx::query_as("select created_at, end - start from trips")
                .fetch_all(db)
                .await?;

        let expenses: Vec<(DateTime<Utc>, i64)> =
            sqlx::query_as("select created_at, amount from expenses")
                .fetch_all(db)
                .await?;

        let mut months: BTreeMap<i64, MonthTotal> = BTreeMap::new();

        for (created_at, distance) in trips {
            months.entry(month_index(created_at)).or_default().distance += distance;
        }

        for (created_at, amount) in expenses {
            months.entry(month_index(created_at)).or_default().expenses += amount;
        }

        Ok(Self { months })
    }

    fn cents_per_km(&self, date: DateTime<Utc>) -> f64 {
        let month = month_index(date);

        // The month itself is excluded, otherwise the prices would change with
        // each trip or expense that is added to it.
        let (distance, expenses) = self.months.range(month - MONTHS_CONSIDERED..month).fold(
            (0, 0),
            |(distance, expenses), (_, total)| {
                (distance + total.distance, expenses + total.expenses)
            },
        );

        if distance > 0 && expenses > 0 {
            expenses as f64 / distance as f64
        } else {
            FALLBACK_CENTS_PER_KM
        }
    }

    /// Returns the price in cents for driving the distance (in km) at the given date.
    pub fn price(&self, distance: u64, date: DateTime<Utc>) -> u64 {
        (distance as f64 * self.cents_per_km(date)).round() as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;
    use sqlx::sqlite::SqlitePoolOptions;

    /// Returns the price for driving 100km at the given date.
    async fn price(inserts: &[&'static str], date: &str) -> u64 {
        // every connection to `:memory:` opens its own database
        let db = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::migrate!().run(&db).await.unwrap();
        for insert in inserts {
            sqlx::query(*insert).execute(&db).await.unwrap();
        }

        PriceHistory::load(&db)
            .await
            .unwrap()
            .price(100, date.parse().unwrap())
    }

    const DECEMBER_TRIP: &str =
        "insert into trips values (1, '2023-12-31T23:59:59+00:00', 0, 300, null)";
    const JANUARY_TRIP: &str =
        "insert into trips values (2, '2024-01-01T00:00:00+00:00', 300, 1000, null)";
    const DECEMBER_EXPENSE: &str =
        "insert into expenses values (1, '2023-12-05T10:00:00+00:00', 3000, null)";
    const JANUARY_EXPENSE: &str =
        "insert into expenses values (2, '2024-01-05T10:00:00.123456789+00:00', 14000, null)";

    const TRIPS: &[&str] = &[DECEMBER_TRIP, JANUARY_TRIP];
    const TRIPS_AND_EXPENSES: &[&str] = &[
        DECEMBER_TRIP,
        JANUARY_TRIP,
        DECEMBER_EXPENSE,
        JANUARY_EXPENSE,
    ];

    #[tokio::test]
    async fn test_price_fallback() {
        assert_eq!(1390, price(&[], "2024-02-01T00:00:00Z").await);
        // driven, but nothing was paid
        assert_eq!(1390, price(TRIPS, "2024-02-01T00:00:00Z").await);
        // there is only data for the same month
        assert_eq!(
            1390,
            price(TRIPS_AND_EXPENSES, "2023-12-31T23:59:59Z").await
        );
        // the data is too old
        assert_eq!(
            1390,
            price(TRIPS_AND_EXPENSES, "2024-08-01T00:00:00Z").await
        );
    }

    #[tokio::test]
    async fn test_price_derived_from_past_months() {
        for (date, expected) in [
            // only december: 30€ for 300km
            ("2024-01-31T23:59:59Z", 1000),
            // december and january: 170€ for 1000km
            ("2024-02-01T00:00:00Z", 1700),
            ("2024-06-30T00:00:00Z", 1700),
            // only january: 140€ for 700km
            ("2024-07-31T00:00:00Z", 2000),
        ] {
            assert_eq!(expected, price(TRIPS_AND_EXPENSES, date).await, "{date}");
        }
    }
}
