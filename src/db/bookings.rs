use sqlx::PgPool;

use crate::error::AppError;
use crate::models::booking::{Answer, Booking, BookingStatus, CreateBooking};
use crate::types::{BookingId, PhoneNumber, UserId};

pub async fn create(
    pool: &PgPool,
    user_id: UserId,
    input: &CreateBooking,
) -> Result<Booking, AppError> {
    let phone = PhoneNumber::parse_north_american(&input.caller_phone)
        .map_err(|e| AppError::BadRequest(e.to_string()))?;

    if let Some(email) = &input.caller_email
        && !email.contains('@')
    {
        return Err(AppError::BadRequest("invalid email format".to_string()));
    }

    let booking = sqlx::query_as::<_, Booking>(
        "INSERT INTO bookings
             (user_id, caller_name, caller_phone, caller_email, call_reason)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING *",
    )
    .bind(user_id)
    .bind(&input.caller_name)
    .bind(phone)
    .bind(&input.caller_email)
    .bind(&input.call_reason)
    .fetch_one(pool)
    .await?;
    Ok(booking)
}

/// Newest first. `None` means every status.
pub async fn list(
    pool: &PgPool,
    user_id: UserId,
    status: Option<BookingStatus>,
) -> Result<Vec<Booking>, AppError> {
    let bookings = sqlx::query_as::<_, Booking>(
        "SELECT * FROM bookings
         WHERE user_id = $1
           AND ($2::booking_status IS NULL OR status = $2)
         ORDER BY created_at DESC",
    )
    .bind(user_id)
    .bind(status)
    .fetch_all(pool)
    .await?;
    Ok(bookings)
}

/// Someone else's booking is `NotFound`, like one that doesn't exist.
pub async fn get(pool: &PgPool, user_id: UserId, id: BookingId) -> Result<Booking, AppError> {
    sqlx::query_as::<_, Booking>("SELECT * FROM bookings WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user_id)
        .fetch_optional(pool)
        .await?
        .ok_or(AppError::NotFound)
}

/// Answer a waiting booking. Only the first answer counts.
pub async fn resolve(
    pool: &PgPool,
    user_id: UserId,
    id: BookingId,
    answer: Answer,
) -> Result<Booking, AppError> {
    let updated = sqlx::query_as::<_, Booking>(
        "UPDATE bookings SET status = $3, resolved_at = NOW()
         WHERE id = $1 AND user_id = $2 AND status = 'pending'
         RETURNING *",
    )
    .bind(id)
    .bind(user_id)
    .bind(BookingStatus::from(answer))
    .fetch_optional(pool)
    .await?;

    match updated {
        Some(booking) => Ok(booking),
        None => {
            // Gives a 404 if there is no such booking.
            get(pool, user_id, id).await?;
            Err(AppError::AlreadyAnswered)
        }
    }
}
