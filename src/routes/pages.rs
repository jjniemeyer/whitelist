use askama::Template;
use axum::{
    Form,
    extract::{Path, State},
    http::{StatusCode, header},
    response::{Html, IntoResponse, Redirect, Response},
};

use crate::auth::{AuthSession, Credentials, CurrentUser};
use crate::db::bookings;
use crate::error::AppError;
use crate::models::booking::{Answer, Booking, BookingStatus};
use crate::state::AppState;
use crate::types::{BookingId, UserId};

#[derive(Template)]
#[template(path = "login.html")]
struct LoginPage {
    failed: bool,
}

#[derive(Template)]
#[template(path = "requests.html")]
struct RequestsPage {
    user_name: String,
    waiting: Vec<Booking>,
    answered: Vec<Booking>,
}

/// GET /style.css
pub async fn style() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("../../static/style.css"),
    )
}

/// GET /login
pub async fn login_form(session: AuthSession) -> Result<Response, AppError> {
    if session.user().await.is_some() {
        return Ok(Redirect::to("/requests").into_response());
    }
    let page = LoginPage { failed: false };
    Ok(Html(page.render()?).into_response())
}

/// POST /login
pub async fn login(
    session: AuthSession,
    Form(credentials): Form<Credentials>,
) -> Result<Response, AppError> {
    let Some(user) = session.authenticate(credentials).await? else {
        let page = LoginPage { failed: true };
        let body = Html(page.render()?);
        return Ok((StatusCode::UNAUTHORIZED, body).into_response());
    };
    session.login(&user).await?;
    Ok(Redirect::to("/requests").into_response())
}

/// POST /logout
pub async fn logout(session: AuthSession) -> Result<Redirect, AppError> {
    session.logout().await?;
    Ok(Redirect::to("/login"))
}

/// GET /requests
pub async fn requests(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Html<String>, AppError> {
    let (waiting, answered) = bookings::list(&state.pool, user.id, None)
        .await?
        .into_iter()
        .partition(|b| matches!(b.status, BookingStatus::Pending));
    let page = RequestsPage {
        user_name: user.name,
        waiting,
        answered,
    };
    Ok(Html(page.render()?))
}

/// POST /requests/{id}/accept
pub async fn accept(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<BookingId>,
) -> Result<Redirect, AppError> {
    resolve(&state, user.id, id, Answer::Accept).await
}

/// POST /requests/{id}/reject
pub async fn reject(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<BookingId>,
) -> Result<Redirect, AppError> {
    resolve(&state, user.id, id, Answer::Reject).await
}

async fn resolve(
    state: &AppState,
    user_id: UserId,
    id: BookingId,
    answer: Answer,
) -> Result<Redirect, AppError> {
    match bookings::resolve(&state.pool, user_id, id, answer).await {
        // If it was answered before, the list shows how.
        Ok(_) | Err(AppError::AlreadyAnswered) => Ok(Redirect::to("/requests")),
        Err(e) => Err(e),
    }
}
