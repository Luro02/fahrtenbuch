use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use axum_extra::extract::Query;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use sqlx::{QueryBuilder, SqlitePool};

use crate::auth::{AuthBackendError, AuthSession, UserId};
use crate::response::ApiResult;
use crate::utils::{self, SqlBuilderExt};

#[derive(Debug, Clone, Deserialize)]
pub struct ListExpensesOptions {
    #[serde(default)]
    pub start: Option<DateTime<Utc>>,
    #[serde(default)]
    pub end: Option<DateTime<Utc>>,
    /// Only list expenses for specific user(s).
    #[serde(default)]
    pub users: Vec<UserId>,
}

#[derive(Debug, Clone, FromRow)]
pub struct ExpenseEntry {
    id: i64,
    created_at: DateTime<Utc>,
    amount: i64,
    description: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Expense {
    pub id: i64,
    pub created_at: DateTime<Utc>,
    pub amount: i64,
    pub description: Option<String>,
    pub users: HashSet<UserId>,
}

impl Expense {
    /// Returns the amount of money the user has prepaid for the expense.
    pub fn amount_for(&self, user_id: UserId) -> u64 {
        if self.users.contains(&user_id) {
            let iterator = utils::divide_equally(self.amount as u64, self.users.len() as u64);
            let sorted_users = utils::sorted_vec(self.users.iter());

            iterator
                .zip(sorted_users)
                .find_map(
                    |(amount, uid)| {
                        if uid == &user_id {
                            Some(amount)
                        } else {
                            None
                        }
                    },
                )
                .unwrap_or_default()
        } else {
            0
        }
    }
}

async fn query_options(
    db: &SqlitePool,
    options: ListExpensesOptions,
) -> Result<Vec<Expense>, AuthBackendError> {
    let mut builder = QueryBuilder::new("select * from expenses where true");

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
            .push(" and id in (select expense_id from expense_users where ")
            .push_in("user_id", options.users)
            .push(")");
    }

    let trip_entries: Vec<ExpenseEntry> = builder.build_query_as().fetch_all(db).await?;

    let mut users_builder =
        QueryBuilder::new("select expense_id, user_id from expense_users where ");

    users_builder.push_in("expense_id", trip_entries.iter().map(|entry| entry.id));

    // expense_id, users
    let mut expense_mapping: HashMap<i64, HashSet<i64>> = users_builder
        .build_query_as::<'_, (i64, i64)>()
        .fetch_all(db)
        .await?
        .into_iter()
        .fold(HashMap::new(), |mut map, (expense_id, user_id)| {
            map.entry(expense_id).or_default().insert(user_id);
            map
        });

    let mut result = Vec::new();
    for entry in trip_entries {
        let users = expense_mapping.remove(&entry.id).unwrap_or_default();
        result.push(Expense {
            id: entry.id,
            created_at: entry.created_at,
            amount: entry.amount,
            description: entry.description,
            users,
        });
    }

    result.sort_by_cached_key(|element| Reverse(element.created_at));

    Ok(result)
}

pub async fn list_expenses(
    auth_session: AuthSession,
    Query(options): Query<ListExpensesOptions>,
) -> ApiResult<Vec<Expense>> {
    match query_options(auth_session.backend().db().await, options).await {
        Ok(data) => ApiResult::ok(data),
        Err(e) => ApiResult::error(format!("Failed to list_expenses: {:?}", e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
             insert into expenses values (1, '2024-03-01T10:00:00+00:00', 100, null),
                 (2, '2024-03-03T10:00:00+00:00', 100, null),
                 (3, '2024-03-05T10:00:00+00:00', 100, null);
             insert into expense_users values (1, 1), (1, 2), (2, 2), (3, 3);",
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
