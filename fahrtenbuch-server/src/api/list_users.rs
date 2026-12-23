use axum_extra::extract::Query;

use serde::Deserialize;

use crate::auth::{AuthSession, UserId};
use crate::response::ApiResult;
use crate::username::Username;

#[derive(Debug, Clone, Deserialize)]
pub struct ListUsersOptions {}

pub async fn list_users(
    auth_session: AuthSession,
    Query(_options): Query<ListUsersOptions>,
) -> ApiResult<Vec<(UserId, Username)>> {
    match auth_session.backend().list_users().await {
        Ok(data) => ApiResult::ok(data),
        Err(e) => ApiResult::error(format!("Failed to read list: {:?}", e)),
    }
}
