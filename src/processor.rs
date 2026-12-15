use std::collections::{BTreeMap, HashMap};

use crate::error::Error;
use crate::event::{Cents, Command, Method, Time};
use crate::funding::{CreditCard, Funding, GiftCard, total_available};
use crate::purchase::{CardCharge, Purchase, plan_draws, surcharge};

#[derive(Debug, Default)]
struct Customer {
    gift_ids: Vec<String>,
    purchase_ids: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Processor {
    rates: HashMap<String, u64>,
    gifts: HashMap<String, GiftCard>,
    cards: HashMap<String, CreditCard>,
    purchases: HashMap<String, Purchase>,
    customers: BTreeMap<String, Customer>,
    forfeited: Cents,
}

impl Processor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn apply(&mut self, now: Time, command: &Command) -> Result<(), Error> {
        match command {
            Command::Rate { zip, bps } => {
                self.rates.insert(zip.clone(), *bps);
                Ok(())
            }
            Command::Gift {
                customer,
                gift_id,
                amount,
                expires_at,
            } => self.add_gift(now, customer, gift_id, *amount, *expires_at),
            Command::Card {
                customer,
                card_id,
                limit,
            } => self.add_card(customer, card_id, *limit),
            Command::Buy {
                purchase_id,
                customer,
                zip,
                amount,
                method,
            } => self.buy(now, purchase_id, customer, zip, *amount, method),
            Command::Refund {
                purchase_id,
                amount,
            } => self.refund(now, purchase_id, *amount),
        }
    }

    fn add_gift(
        &mut self,
        now: Time,
        customer: &str,
        gift_id: &str,
        amount: Cents,
        expires_at: Time,
    ) -> Result<(), Error> {
        if self.gifts.contains_key(gift_id) {
            return Err(Error::DuplicateId(gift_id.to_string()));
        }
        if expires_at <= now {
            return Err(Error::AlreadyExpired {
                gift_id: gift_id.to_string(),
                expires_at,
            });
        }

        let gift = GiftCard {
            id: gift_id.to_string(),
            balance: amount,
            expires_at,
        };
        self.gifts.insert(gift_id.to_string(), gift);
        self.customers
            .entry(customer.to_string())
            .or_default()
            .gift_ids
            .push(gift_id.to_string());
        Ok(())
    }

    fn add_card(&mut self, customer: &str, card_id: &str, limit: Cents) -> Result<(), Error> {
        if self.cards.contains_key(card_id) {
            return Err(Error::DuplicateId(card_id.to_string()));
        }
        let card = CreditCard {
            id: card_id.to_string(),
            owner: customer.to_string(),
            limit,
            owed: 0,
        };
        self.cards.insert(card_id.to_string(), card);
        self.customers.entry(customer.to_string()).or_default();
        Ok(())
    }

    fn buy(
        &mut self,
        now: Time,
        purchase_id: &str,
        customer: &str,
        zip: &str,
        amount: Cents,
        method: &Method,
    ) -> Result<(), Error> {
        if self.purchases.contains_key(purchase_id) {
            return Err(Error::DuplicateId(purchase_id.to_string()));
        }
        if !self.customers.contains_key(customer) {
            return Err(Error::UnknownCustomer(customer.to_string()));
        }
        let rate_bps = *self
            .rates
            .get(zip)
            .ok_or_else(|| Error::UnknownZip(zip.to_string()))?;

        let card = match method.card_id() {
            None => None,
            Some(card_id) => match self.cards.get(card_id) {
                Some(card) if card.owner == customer => Some(card),
                _ => return Err(Error::UnknownCard(card_id.to_string())),
            },
        };

        let usable = if method.uses_gifts() {
            self.usable_gifts(customer, now)
        } else {
            Vec::new()
        };
        let gift_total = total_available(usable.iter().copied(), now);

        let gift_part = match method {
            Method::Gift if gift_total < amount => {
                return Err(Error::InsufficientFunds {
                    needed: amount,
                    available: gift_total,
                });
            }
            Method::Gift => amount,
            Method::Card(_) => 0,
            Method::Split(_) => amount.min(gift_total),
        };
        let draws = plan_draws(usable.iter().copied(), gift_part);

        let card_base = amount - gift_part;
        let fee = surcharge(card_base, rate_bps);
        if let Some(card) = card {
            let needed = card_base + fee;
            if !card.can_cover(needed, now) {
                return Err(Error::InsufficientFunds {
                    needed,
                    available: card.available(),
                });
            }
        }
        let charge = match card {
            Some(card) if card_base > 0 => Some(CardCharge {
                card_id: card.id.clone(),
                base: card_base,
            }),
            _ => None,
        };

        for draw in &draws {
            if let Some(gift) = self.gifts.get_mut(&draw.gift_id) {
                gift.balance -= draw.cents;
            }
        }
        if let Some(charge) = &charge
            && let Some(card) = self.cards.get_mut(&charge.card_id)
        {
            card.owed += charge.base + fee;
        }
        if let Some(c) = self.customers.get_mut(customer) {
            c.purchase_ids.push(purchase_id.to_string());
        }
        self.purchases.insert(
            purchase_id.to_string(),
            Purchase {
                id: purchase_id.to_string(),
                zip: zip.to_string(),
                ts: now,
                amount,
                rate_bps,
                draws,
                card: charge,
                surcharge: fee,
                refunded: 0,
            },
        );
        Ok(())
    }

    fn usable_gifts(&self, customer: &str, now: Time) -> Vec<&GiftCard> {
        let Some(c) = self.customers.get(customer) else {
            return Vec::new();
        };
        let mut gifts: Vec<&GiftCard> = c
            .gift_ids
            .iter()
            .filter_map(|id| self.gifts.get(id))
            .filter(|g| g.available_at(now) > 0)
            .collect();
        gifts.sort_by(|a, b| (a.expires_at, &a.id).cmp(&(b.expires_at, &b.id)));
        gifts
    }

    fn refund(&mut self, now: Time, purchase_id: &str, amount: Cents) -> Result<(), Error> {
        let purchase = self
            .purchases
            .get_mut(purchase_id)
            .ok_or_else(|| Error::UnknownPurchase(purchase_id.to_string()))?;
        let refundable = purchase.refundable();
        if amount > refundable {
            return Err(Error::RefundTooLarge {
                requested: amount,
                refundable,
            });
        }

        let plan = purchase.plan_refund(amount);

        if let Some(charge) = &purchase.card
            && let Some(card) = self.cards.get_mut(&charge.card_id)
        {
            card.owed -= plan.card_part + plan.surcharge_back;
        }
        for back in &plan.gift_returns {
            match self.gifts.get_mut(&back.gift_id) {
                Some(gift) if gift.is_usable(now) => gift.balance += back.cents,
                _ => self.forfeited += back.cents,
            }
        }
        purchase.refunded += amount;
        Ok(())
    }

    pub fn gift(&self, id: &str) -> Option<&GiftCard> {
        self.gifts.get(id)
    }

    pub fn card(&self, id: &str) -> Option<&CreditCard> {
        self.cards.get(id)
    }

    pub fn purchase(&self, id: &str) -> Option<&Purchase> {
        self.purchases.get(id)
    }

    pub fn purchases(&self) -> impl Iterator<Item = &Purchase> {
        self.purchases.values()
    }

    pub fn gifts(&self) -> impl Iterator<Item = &GiftCard> {
        self.gifts.values()
    }

    pub fn customer_names(&self) -> impl Iterator<Item = &str> {
        self.customers.keys().map(String::as_str)
    }

    pub fn purchases_of(&self, customer: &str) -> Option<impl Iterator<Item = &Purchase>> {
        let c = self.customers.get(customer)?;
        Some(
            c.purchase_ids
                .iter()
                .filter_map(|id| self.purchases.get(id)),
        )
    }

    pub fn forfeited(&self) -> Cents {
        self.forfeited
    }
}
