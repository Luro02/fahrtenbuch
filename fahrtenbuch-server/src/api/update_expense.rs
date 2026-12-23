use std::collections::HashSet;

use axum::Json;

use serde::Deserialize;
use sqlx::SqlitePool;

use crate::auth::{AuthSession, UserId};
use crate::response::ApiResult;

#[derive(Debug, Clone, Deserialize)]
pub struct ExpenseData {
    id: i64,
    #[serde(default)]
    amount: Option<u64>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    users: HashSet<UserId>,
}

async fn query_update_expense(db: &SqlitePool, data: ExpenseData) -> anyhow::Result<()> {
    // take the write lock immediately, so nothing can change between the checks and the writes
    let mut tx = db.begin_with("begin immediate").await?;

    if let Some(amount) = data.amount {
        if amount == 0 {
            return Err(anyhow::anyhow!("The amount must be greater than 0"));
        }

        sqlx::query("update expenses set amount = ? where id = ?")
            .bind(amount as i64)
            .bind(data.id)
            .execute(&mut *tx)
            .await?;
    }

    if let Some(description) = data.description {
        sqlx::query("update expenses set description = ? where id = ?")
            .bind(description)
            .bind(data.id)
            .execute(&mut *tx)
            .await?;
    }

    if !data.users.is_empty() {
        sqlx::query("delete from expense_users where expense_id = ?")
            .bind(data.id)
            .execute(&mut *tx)
            .await?;

        for user_id in data.users {
            sqlx::query("insert into expense_users (expense_id, user_id) values (?, ?)")
                .bind(data.id)
                .bind(user_id)
                .execute(&mut *tx)
                .await?;
        }
    }

    tx.commit().await?;

    Ok(())
}

pub async fn update_expense(
    auth_session: AuthSession,
    Json(data): Json<ExpenseData>,
) -> ApiResult<Option<()>> {
    match query_update_expense(auth_session.backend().db(), data).await {
        Ok(_) => ApiResult::empty(),
        Err(e) => ApiResult::error(format!("Failed to update expense: {:?}", e)),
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
            "insert into expenses values (1, '2024-03-01T10:00:00+00:00', 100, 'old')",
            "insert into expense_users values (1, 1)",
        ])
        .await;
        let data =
            serde_json::json!({ "id": 1, "amount": 200, "description": "new", "users": [99] });

        let result = query_update_expense(&db, serde_json::from_value(data).unwrap()).await;
        assert!(result.is_err());

        let expense: (i64, String) = sqlx::query_as("select amount, description from expenses")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!((100, "old".to_string()), expense);

        let users: Vec<(i64,)> = sqlx::query_as("select user_id from expense_users")
            .fetch_all(&db)
            .await
            .unwrap();
        assert_eq!(vec![(1,)], users);
    }
}
