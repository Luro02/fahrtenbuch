use std::collections::HashSet;

use axum::Json;

use chrono::{DateTime, Utc};
use serde::Deserialize;
use sqlx::{SqliteConnection, SqlitePool};

use crate::api::trip::Trip;
use crate::auth::{AuthSession, UserId};
use crate::response::ApiResult;

#[derive(Debug, Clone, Deserialize)]
pub struct TripData {
    #[serde(default)]
    created_at: Option<DateTime<Utc>>,
    start: i64,
    end: i64,
    #[serde(default)]
    description: Option<String>,
    users: HashSet<UserId>,
    #[serde(default)]
    disable_start_check: bool,
}

#[derive(Debug, Clone, Default)]
pub struct TripValidationConfig {
    pub disable_start_check: bool,
    pub ignore_id: Option<i64>,
    pub ignore_gaps: bool,
}

/// Ensures that the provided trip will be valid in the database.
pub async fn validate_trip(
    db: &mut SqliteConnection,
    trip: Trip,
    config: TripValidationConfig,
) -> anyhow::Result<()> {
    if trip.users.is_empty() {
        return Err(anyhow::anyhow!(
            "A trip must have at least one user associated with it"
        ));
    }

    if trip.start >= trip.end {
        return Err(anyhow::anyhow!(
            "The start {} must be before the end {}",
            trip.start,
            trip.end
        ));
    }

    // check that for a start value, there is a trip with that end value
    //
    // this prevents gaps like:
    //
    // 0 - 3
    // 4 - 6
    //
    // (here the trip 3 - 4 is missing)
    if trip.start > 0 && !config.disable_start_check && !config.ignore_gaps {
        let value: Option<(i64,)> =
            sqlx::query_as("select id from trips where end = ? and id != ?")
                .bind(trip.start as i64)
                .bind(config.ignore_id.unwrap_or(-1))
                .fetch_optional(&mut *db)
                .await?;

        if value.is_none() {
            return Err(anyhow::anyhow!(
                "The start value {} is not connected to any end value",
                trip.start
            ));
        }
    }

    // What is not ok:
    //   0 - 150
    //
    // 150 - 200
    // 150 - 250
    //
    // 100 - 200 <- how would that be possible?

    // check that the trip is not conflicting with another trip in the database:
    if !config.ignore_gaps {
        let value: Option<(i64,)> =
            sqlx::query_as("select id from trips where (end > ? or start = ?) and id != ?")
                .bind(trip.start as i64)
                .bind(trip.start as i64)
                .bind(config.ignore_id.unwrap_or(-1))
                .fetch_optional(&mut *db)
                .await?;

        if value.is_some() {
            return Err(anyhow::anyhow!(
                "The start value {} is conflicting with another trip",
                trip.start
            ));
        }
    }

    Ok(())
}

async fn query_add_trip(db: &SqlitePool, data: TripData) -> anyhow::Result<()> {
    // take the write lock immediately, so nothing can change between the checks and the writes
    let mut tx = db.begin_with("begin immediate").await?;

    validate_trip(
        &mut tx,
        Trip {
            id: 0,
            created_at: data.created_at.unwrap_or_else(Utc::now),
            start: data.start as u64,
            end: data.end as u64,
            description: data.description.clone(),
            users: data.users.clone(),
            price: 0,
        },
        TripValidationConfig {
            disable_start_check: data.disable_start_check,
            ..Default::default()
        },
    )
    .await?;

    let trip_id =
        sqlx::query("insert into trips (created_at, start, end, description) values (?, ?, ?, ?)")
            .bind(data.created_at.unwrap_or_else(Utc::now))
            .bind(data.start)
            .bind(data.end)
            .bind(data.description)
            .execute(&mut *tx)
            .await?
            .last_insert_rowid();

    for user_id in data.users {
        sqlx::query("insert into trip_users (trip_id, user_id) values (?, ?)")
            .bind(trip_id)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;

    Ok(())
}

pub async fn add_trip(
    auth_session: AuthSession,
    Json(data): Json<TripData>,
) -> ApiResult<Option<()>> {
    match query_add_trip(auth_session.backend().db(), data).await {
        Ok(_) => ApiResult::empty(),
        Err(e) => ApiResult::error(format!("Failed to add_trip: {:?}", e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::test_db;

    use pretty_assertions::assert_eq;

    // there is no user with the id 99
    #[tokio::test]
    async fn test_failed_add_changes_nothing() {
        let db = test_db(&["insert into users values (1, 'a', '')"]).await;
        let data = serde_json::json!({ "start": 0, "end": 10, "users": [1, 99] });

        let result = query_add_trip(&db, serde_json::from_value(data).unwrap()).await;
        assert!(result.is_err());

        let trips: Vec<(i64,)> = sqlx::query_as("select id from trips")
            .fetch_all(&db)
            .await
            .unwrap();
        assert_eq!(Vec::<(i64,)>::new(), trips);
    }
}
