use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use axum_extra::extract::Query;

use chrono::{DateTime, Utc};
use serde::Deserialize;
use sqlx::prelude::FromRow;
use sqlx::{QueryBuilder, SqliteExecutor, SqlitePool};

use crate::api::price::PriceHistory;
use crate::api::trip::Trip;
use crate::auth::{AuthBackendError, AuthSession, UserId};
use crate::response::ApiResult;
use crate::utils::SqlBuilderExt;

#[derive(Debug, Clone, Deserialize)]
pub struct ListTripsOptions {
    #[serde(default)]
    pub start: Option<DateTime<Utc>>,
    #[serde(default)]
    pub end: Option<DateTime<Utc>>,
    /// Only list trips for specific user(s).
    #[serde(default)]
    pub users: Vec<UserId>,
}

#[derive(Debug, Clone, FromRow)]
pub struct TripEntry {
    pub id: i64,
    pub created_at: DateTime<Utc>,
    pub start: i64,
    pub end: i64,
    pub description: Option<String>,
}

pub async fn list_trip_users(
    db: impl SqliteExecutor<'_>,
    trip_ids: impl Iterator<Item = i64>,
) -> Result<Vec<(i64, UserId)>, AuthBackendError> {
    let mut users_builder = QueryBuilder::new("select trip_id, user_id from trip_users where ");

    users_builder.push_in("trip_id", trip_ids);

    Ok(users_builder
        .build_query_as::<'_, (i64, i64)>()
        .fetch_all(db)
        .await?)
}

async fn query_options(
    db: &SqlitePool,
    options: ListTripsOptions,
) -> Result<Vec<Trip>, AuthBackendError> {
    let mut builder = QueryBuilder::new("select * from trips where true");

    if let Some(start) = options.start {
        builder
            .push(" and datetime(created_at, 'utc') >= ")
            .push_utc_bind(start);
    }

    if let Some(end) = options.end {
        builder
            .push(" and datetime(created_at, 'utc') <= ")
            .push_utc_bind(end);
    }

    if !options.users.is_empty() {
        builder
            .push(" and id in (select trip_id from trip_users where ")
            .push_in("user_id", options.users)
            .push(")");
    }

    let trip_entries: Vec<TripEntry> = builder.build_query_as().fetch_all(db).await?;

    // trip_id, users
    let mut trip_mapping: HashMap<i64, HashSet<i64>> =
        list_trip_users(db, trip_entries.iter().map(|entry| entry.id))
            .await?
            .into_iter()
            .fold(HashMap::new(), |mut map, (trip_id, user_id)| {
                map.entry(trip_id).or_default().insert(user_id);
                map
            });

    let prices = PriceHistory::load(db).await?;

    let mut result = Vec::new();
    for entry in trip_entries {
        let users = trip_mapping.remove(&entry.id).unwrap_or_default();
        result.push(Trip {
            id: entry.id,
            created_at: entry.created_at,
            start: entry.start as u64,
            end: entry.end as u64,
            description: entry.description,
            users,
            price: prices.price((entry.end - entry.start) as u64, entry.created_at),
        });
    }

    result.sort_by_cached_key(|element| Reverse(element.end));

    Ok(result)
}

pub async fn list_trips(
    auth_session: AuthSession,
    Query(options): Query<ListTripsOptions>,
) -> ApiResult<Vec<Trip>> {
    match query_options(auth_session.backend().db(), options).await {
        Ok(data) => ApiResult::ok(data),
        Err(e) => ApiResult::error(format!("Failed to list_trips: {:?}", e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils;

    use pretty_assertions::assert_eq;
    use sqlx::sqlite::SqlitePoolOptions;

    /// Lists the ids and users of everything matching the query string.
    async fn list(query: &str) -> Vec<(i64, Vec<UserId>)> {
        // every connection to `:memory:` opens its own database
        let db = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::migrate!().run(&db).await.unwrap();
        sqlx::raw_sql(
            "insert into users values (1, 'a', ''), (2, 'b', ''), (3, 'c', '');
             insert into trips values (1, '2024-03-01T10:00:00+00:00', 0, 10, null),
                 (2, '2024-03-03T10:00:00+00:00', 10, 20, null),
                 (3, '2024-03-05T10:00:00+00:00', 20, 30, null);
             insert into trip_users values (1, 1), (1, 2), (2, 2), (3, 3);",
        )
        .execute(&db)
        .await
        .unwrap();

        let uri = format!("/?{query}").parse().unwrap();
        let Query(options) = Query::try_from_uri(&uri).unwrap();

        let mut result: Vec<_> = query_options(&db, options)
            .await
            .unwrap()
            .into_iter()
            .map(|entry| (entry.id, utils::sorted_vec(entry.users)))
            .collect();
        result.sort();
        result
    }

    #[tokio::test]
    async fn test_filters() {
        let first = (1, vec![1, 2]);
        let second = (2, vec![2]);
        let third = (3, vec![3]);

        for (query, expected) in [
            ("", vec![&first, &second, &third]),
            ("start=2024-03-02T00:00:00Z", vec![&second, &third]),
            ("end=2024-03-04T00:00:00Z", vec![&first, &second]),
            (
                "start=2024-03-02T00:00:00Z&end=2024-03-04T00:00:00Z",
                vec![&second],
            ),
            // the other users of a matching entry must still be listed
            ("users=1", vec![&first]),
            ("users=1&users=3", vec![&first, &third]),
            ("end=2024-03-02T00:00:00Z&users=2", vec![&first]),
            ("users=4", vec![]),
        ] {
            let expected: Vec<_> = expected.into_iter().cloned().collect();
            assert_eq!(expected, list(query).await, "query: {query:?}");
        }
    }
}
