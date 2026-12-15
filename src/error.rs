use std::fmt;

use crate::event::Cents;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    UnknownEventType(String),
    WrongFieldCount {
        kind: String,
        expected: usize,
        found: usize,
    },
    BadNumber(String),
    BadMethod(String),
    ZeroAmount,
    RateTooHigh(u64),

    DuplicateId(String),
    AlreadyExpired {
        gift_id: String,
        expires_at: u64,
    },
    UnknownGift(String),
    UnknownCard(String),
    UnknownCustomer(String),
    UnknownZip(String),
    InsufficientFunds {
        needed: Cents,
        available: Cents,
    },
    UnknownPurchase(String),
    RefundTooLarge {
        requested: Cents,
        refundable: Cents,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnknownEventType(kind) => write!(f, "error unknown_event_type {kind}"),
            Error::WrongFieldCount {
                kind,
                expected,
                found,
            } => {
                write!(f, "error wrong_field_count {kind} {expected} {found}")
            }
            Error::BadNumber(text) => write!(f, "error bad_number {text}"),
            Error::BadMethod(text) => write!(f, "error bad_method {text}"),
            Error::ZeroAmount => write!(f, "error zero_amount"),
            Error::RateTooHigh(bps) => write!(f, "error rate_too_high {bps}"),
            Error::DuplicateId(id) => write!(f, "error duplicate_id {id}"),
            Error::AlreadyExpired {
                gift_id,
                expires_at,
            } => {
                write!(f, "error already_expired {gift_id} {expires_at}")
            }
            Error::UnknownGift(id) => write!(f, "error unknown_gift {id}"),
            Error::UnknownCard(id) => write!(f, "error unknown_card {id}"),
            Error::UnknownCustomer(name) => write!(f, "error unknown_customer {name}"),
            Error::UnknownZip(zip) => write!(f, "error unknown_zip {zip}"),
            Error::InsufficientFunds { needed, available } => {
                write!(f, "error insufficient_funds {needed} {available}")
            }
            Error::UnknownPurchase(id) => write!(f, "error unknown_purchase {id}"),
            Error::RefundTooLarge {
                requested,
                refundable,
            } => {
                write!(f, "error refund_too_large {requested} {refundable}")
            }
        }
    }
}
