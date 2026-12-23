use std::collections::HashSet;

use axum::Json;

use chrono::{DateTime, Utc};
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::auth::{AuthSession, UserId};
use crate::response::ApiResult;

#[derive(Debug, Clone, Deserialize)]
pub struct ExpenseData {
    #[serde(default)]
    created_at: Option<DateTime<Utc>>,
    amount: u64,
    #[serde(default)]
    description: Option<String>,
    users: HashSet<UserId>,
}

async fn query_add_expense(db: &SqlitePool, data: ExpenseData) -> anyhow::Result<()> {
    // take the write lock immediately, so nothing can change between the checks and the writes
    let mut tx = db.begin_with("begin immediate").await?;

    if data.users.is_empty() {
        return Err(anyhow::anyhow!("No users provided"));
    }

    let created_at = data.created_at.unwrap_or_else(Utc::now);
    let expense_id =
        sqlx::query("insert into expenses (created_at, amount, description) values (?, ?, ?)")
            .bind(created_at)
            .bind(data.amount as i64)
            .bind(data.description)
            .execute(&mut *tx)
            .await?
            .last_insert_rowid();

    for user_id in data.users {
        sqlx::query("insert into expense_users (expense_id, user_id) values (?, ?)")
            .bind(expense_id)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;

    Ok(())
}

pub async fn add_expense(
    auth_session: AuthSession,
    Json(data): Json<ExpenseData>,
) -> ApiResult<Option<()>> {
    match query_add_expense(auth_session.backend().db(), data).await {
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
        let data = serde_json::json!({ "amount": 100, "users": [1, 99] });

        let result = query_add_expense(&db, serde_json::from_value(data).unwrap()).await;
        assert!(result.is_err());

        let expenses: Vec<(i64,)> = sqlx::query_as("select id from expenses")
            .fetch_all(&db)
            .await
            .unwrap();
        assert_eq!(Vec::<(i64,)>::new(), expenses);
    }
}
