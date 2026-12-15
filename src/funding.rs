use crate::event::{Cents, Time};

pub trait Funding {
    fn available_at(&self, now: Time) -> Cents;

    fn can_cover(&self, amount: Cents, now: Time) -> bool {
        self.available_at(now) >= amount
    }
}

pub fn total_available<'a, F>(sources: impl IntoIterator<Item = &'a F>, now: Time) -> Cents
where
    F: Funding + 'a,
{
    sources.into_iter().map(|s| s.available_at(now)).sum()
}

#[derive(Debug, Clone)]
pub struct GiftCard {
    pub id: String,
    pub balance: Cents,
    pub expires_at: Time,
}

impl GiftCard {
    pub fn is_usable(&self, now: Time) -> bool {
        now < self.expires_at
    }
}

impl Funding for GiftCard {
    fn available_at(&self, now: Time) -> Cents {
        if self.is_usable(now) { self.balance } else { 0 }
    }
}

#[derive(Debug, Clone)]
pub struct CreditCard {
    pub id: String,
    pub owner: String,
    pub limit: Cents,
    pub owed: Cents,
}

impl CreditCard {
    pub fn available(&self) -> Cents {
        self.limit - self.owed
    }
}

impl Funding for CreditCard {
    fn available_at(&self, _now: Time) -> Cents {
        self.available()
    }
}
