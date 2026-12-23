use axum::Json;

use super::{AuthSession, Credentials};
use crate::response::ApiResult;

pub async fn login(
    auth_session: AuthSession,
    Json(creds): Json<Credentials>,
) -> ApiResult<Option<()>> {
    let user = match auth_session.authenticate(creds).await {
        Ok(Some(user)) => user,
        Ok(None) => {
            return ApiResult::error("Failed to login: Invalid credentials".to_string());
        }
        Err(_) => return ApiResult::error("Failed to login.".to_string()),
    };

    if let Err(err) = auth_session.login(&user).await {
        return ApiResult::error(format!("Failed to login: {:?}", err));
    }

    ApiResult::empty()
}
