use std::collections::HashSet;

use axum::Json;

use serde::Deserialize;
use sqlx::SqlitePool;

use crate::api::add_trip::{TripValidationConfig, validate_trip};
use crate::api::list_trips::{TripEntry, list_trip_users};
use crate::api::trip::Trip;
use crate::auth::{AuthSession, UserId};
use crate::response::ApiResult;

#[derive(Debug, Clone, Deserialize)]
pub struct TripData {
    /// The end of the trip before the update.
    /// This is required to uniquely identify the trip.
    original_end: i64,
    #[serde(default)]
    start: Option<i64>,
    #[serde(default)]
    end: Option<i64>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    users: HashSet<UserId>,
}

async fn query_update_trip(db: &SqlitePool, data: TripData) -> anyhow::Result<()> {
    // take the write lock immediately, so nothing can change between the checks and the writes
    let mut tx = db.begin_with("begin immediate").await?;

    let Some(current_trip_entry): Option<TripEntry> =
        sqlx::query_as("select * from trips where end = ?")
            .bind(data.original_end)
            .fetch_optional(&mut *tx)
            .await?
    else {
        return Err(anyhow::anyhow!(
            "the trip with the end {} does not exist",
            data.original_end
        ));
    };

    let mut current_trip = Trip {
        id: current_trip_entry.id,
        created_at: current_trip_entry.created_at,
        start: current_trip_entry.start as u64,
        end: current_trip_entry.end as u64,
        description: current_trip_entry.description,
        users: HashSet::new(),
        price: 0,
    };

    current_trip.users = list_trip_users(&mut *tx, [current_trip.id].into_iter())
        .await?
        .into_iter()
        .map(|(_, user)| user)
        .collect();

    let mut trip_before: Option<TripEntry> = None;
    if let Some(start) = data.start {
        let original_start = current_trip.start as i64;
        current_trip.start = start as u64;

        trip_before = sqlx::query_as("select * from trips where end = ?")
            .bind(original_start)
            .fetch_optional(&mut *tx)
            .await?;
    }

    trip_before = trip_before.filter(|before| before.end != current_trip.start as i64);
    if let Some(before) = trip_before.as_mut() {
        // we need to update the trip to end at the start of the current trip
        before.end = current_trip.start as i64;

        if before.end <= before.start {
            return Err(anyhow::anyhow!(
                "The trip before the current trip would become invalid: start = {} end = {}",
                before.start,
                before.end
            ));
        }
    }

    let mut trip_after: Option<TripEntry> = None;
    if let Some(end) = data.end {
        let original_end = current_trip.end as i64;
        current_trip.end = end as u64;

        trip_after = sqlx::query_as("select * from trips where start = ?")
            .bind(original_end)
            .fetch_optional(&mut *tx)
            .await?;
    }

    trip_after = trip_after.filter(|after| after.start != current_trip.end as i64);
    if let Some(after) = trip_after.as_mut() {
        // we need to update the trip to start at the end of the current trip
        after.start = current_trip.end as i64;

        if after.end <= after.start {
            return Err(anyhow::anyhow!(
                "The trip after the current trip would become invalid: start = {} end = {}",
                after.start,
                after.end
            ));
        }
    }

    if let Some(description) = data.description {
        current_trip.description = Some(description);
    }

    if !data.users.is_empty() {
        current_trip.users = data.users.clone();
    }

    validate_trip(
        &mut tx,
        current_trip.clone(),
        TripValidationConfig {
            disable_start_check: false,
            ignore_id: Some(current_trip.id),
            ignore_gaps: true,
        },
    )
    .await?;

    if let Some(TripEntry { id, end, .. }) = trip_before {
        sqlx::query("update trips set end = ? where id = ?")
            .bind(end)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }

    if let Some(TripEntry { id, start, .. }) = trip_after {
        sqlx::query("update trips set start = ? where id = ?")
            .bind(start)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }

    sqlx::query("update trips set start = ?, end = ?, description = ? where id = ?")
        .bind(current_trip.start as i64)
        .bind(current_trip.end as i64)
        .bind(current_trip.description)
        .bind(current_trip.id)
        .execute(&mut *tx)
        .await?;

    // update the users associated with the trip:
    if !data.users.is_empty() {
        sqlx::query("delete from trip_users where trip_id = ?")
            .bind(current_trip.id)
            .execute(&mut *tx)
            .await?;

        for user_id in current_trip.users {
            sqlx::query("insert into trip_users (trip_id, user_id) values (?, ?)")
                .bind(current_trip.id)
                .bind(user_id)
                .execute(&mut *tx)
                .await?;
        }
    }

    tx.commit().await?;

    Ok(())
}

pub async fn update_trip(
    auth_session: AuthSession,
    Json(data): Json<TripData>,
) -> ApiResult<Option<()>> {
    match query_update_trip(auth_session.backend().db(), data).await {
        Ok(_) => ApiResult::empty(),
        Err(e) => ApiResult::error(format!("Failed to update trip: {:?}", e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::test_db;

    use pretty_assertions::assert_eq;

    // there is no user with the id 99
    #[tokio::test]
    async fn test_failed_update_changes_nothing() {
        let db = test_db(&[
            "insert into users values (1, 'a', '')",
            "insert into trips values (1, '2024-03-01T10:00:00+00:00', 0, 10, null)",
            "insert into trips values (2, '2024-03-02T10:00:00+00:00', 10, 20, null)",
            "insert into trip_users values (1, 1), (2, 1)",
        ])
        .await;
        // this also has to move the start of the second trip
        let data = serde_json::json!({ "original_end": 10, "end": 15, "users": [99] });

        let result = query_update_trip(&db, serde_json::from_value(data).unwrap()).await;
        assert!(result.is_err());

        let trips: Vec<(i64, i64)> = sqlx::query_as("select start, end from trips order by id")
            .fetch_all(&db)
            .await
            .unwrap();
        assert_eq!(vec![(0, 10), (10, 20)], trips);

        let users: Vec<(i64, i64)> = sqlx::query_as("select * from trip_users order by trip_id")
            .fetch_all(&db)
            .await
            .unwrap();
        assert_eq!(vec![(1, 1), (2, 1)], users);
    }
}
