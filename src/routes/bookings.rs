use axum::{
    Json,
    extract::{Path, Query, State},
};

use crate::auth::CurrentUser;
use crate::db::bookings;
use crate::error::AppError;
use crate::models::ApiResponse;
use crate::models::booking::{Booking, BookingListParams, CreateBooking, UpdateBookingStatus};
use crate::state::AppState;
use crate::types::BookingId;

type ApiResult<T> = Result<Json<ApiResponse<T>>, AppError>;

/// POST /api/bookings - Create a booking for the logged-in user
pub async fn create(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Json(input): Json<CreateBooking>,
) -> ApiResult<Booking> {
    let booking = bookings::create(&state.pool, user.id, &input).await?;
    Ok(Json(ApiResponse::success(booking)))
}

/// GET /api/bookings - List bookings, optionally filtered by status
pub async fn list(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Query(params): Query<BookingListParams>,
) -> ApiResult<Vec<Booking>> {
    let list = bookings::list(&state.pool, user.id, params.status).await?;
    Ok(Json(ApiResponse::success(list)))
}

/// GET /api/bookings/{id} - Get a single booking
pub async fn get(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<BookingId>,
) -> ApiResult<Booking> {
    let booking = bookings::get(&state.pool, user.id, id).await?;
    Ok(Json(ApiResponse::success(booking)))
}

/// PATCH /api/bookings/{id} - Approve or deny a booking
pub async fn update_status(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<BookingId>,
    Json(input): Json<UpdateBookingStatus>,
) -> ApiResult<Booking> {
    let answer = input
        .status
        .as_answer()
        .ok_or_else(|| AppError::BadRequest("cannot set status to pending".to_string()))?;
    let booking = bookings::resolve(&state.pool, user.id, id, answer).await?;
    Ok(Json(ApiResponse::success(booking)))
}
