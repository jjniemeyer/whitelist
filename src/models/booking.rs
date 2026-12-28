use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::types::{BookingId, PhoneNumber};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(type_name = "booking_status", rename_all = "lowercase")]
pub enum BookingStatus {
    Pending,
    Approved,
    Denied,
}

impl BookingStatus {
    /// `None` for pending, which isn't an answer.
    pub fn as_answer(&self) -> Option<Answer> {
        match self {
            Self::Pending => None,
            Self::Approved => Some(Answer::Accept),
            Self::Denied => Some(Answer::Reject),
        }
    }

    /// What the pages call it.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Pending => "Waiting",
            Self::Approved => "Accepted",
            Self::Denied => "Rejected",
        }
    }
}

/// What a user can say to a waiting booking.
#[derive(Debug, Clone, Copy)]
pub enum Answer {
    Accept,
    Reject,
}

impl From<Answer> for BookingStatus {
    fn from(answer: Answer) -> Self {
        match answer {
            Answer::Accept => Self::Approved,
            Answer::Reject => Self::Denied,
        }
    }
}

#[derive(Debug, Serialize, FromRow)]
pub struct Booking {
    pub id: BookingId,
    pub caller_name: String,
    pub caller_phone: PhoneNumber,
    pub caller_email: Option<String>,
    pub call_reason: Option<String>,
    pub status: BookingStatus,
    pub created_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateBooking {
    pub caller_name: String,
    pub caller_phone: String,
    pub caller_email: Option<String>,
    pub call_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateBookingStatus {
    pub status: BookingStatus,
}

#[derive(Debug, Deserialize)]
pub struct BookingListParams {
    pub status: Option<BookingStatus>,
}
