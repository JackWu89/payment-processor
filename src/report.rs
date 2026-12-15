use std::collections::BTreeMap;
use std::fmt;

use crate::error::Error;
use crate::event::{Cents, Query, Time};
use crate::processor::Processor;
use crate::purchase::Purchase;

pub fn answer(p: &Processor, now: Time, query: &Query) -> Result<String, Error> {
    match query {
        Query::GiftBalance { gift_id } => {
            let g = p
                .gift(gift_id)
                .ok_or_else(|| Error::UnknownGift(gift_id.clone()))?;
            Ok(format!(
                "gift {} balance={} expires_at={}",
                g.id, g.balance, g.expires_at
            ))
        }
        Query::CardBalance { card_id } => {
            let c = p
                .card(card_id)
                .ok_or_else(|| Error::UnknownCard(card_id.clone()))?;
            Ok(format!(
                "card {} owed={} available={}",
                c.id,
                c.owed,
                c.available()
            ))
        }
        Query::PurchaseInfo { purchase_id } => {
            let pu = p
                .purchase(purchase_id)
                .ok_or_else(|| Error::UnknownPurchase(purchase_id.clone()))?;
            Ok(purchase_info(pu))
        }
        Query::Statement { customer } => Ok(Statement::new(p, customer)?.to_string()),
        Query::Surcharges => Ok(surcharges(p)),
        Query::Top { n } => Ok(top(p, *n)),
        Query::Breakage => Ok(format!("breakage {}", breakage(p, now))),
    }
}

fn purchase_info(p: &Purchase) -> String {
    let gifts = list_or_dash(
        p.draws
            .iter()
            .map(|d| format!("{}:{}", d.gift_id, d.cents))
            .collect(),
        ",",
    );
    let card = match &p.card {
        Some(c) => format!("{}:{}", c.card_id, c.base),
        None => "-".to_string(),
    };
    format!(
        "purchase {} amount={} gifts={gifts} card={card} surcharge={} refunded={}",
        p.id, p.amount, p.surcharge, p.refunded
    )
}

pub struct Statement<'a> {
    customer: &'a str,
    purchases: Vec<&'a Purchase>,
}

impl<'a> Statement<'a> {
    pub fn new(p: &'a Processor, customer: &'a str) -> Result<Self, Error> {
        let mut purchases: Vec<&Purchase> = p
            .purchases_of(customer)
            .ok_or_else(|| Error::UnknownCustomer(customer.to_string()))?
            .collect();
        purchases.sort_by(|a, b| (a.ts, &a.id).cmp(&(b.ts, &b.id)));
        Ok(Statement {
            customer,
            purchases,
        })
    }

    fn spend(&self) -> Cents {
        self.purchases.iter().map(|p| p.net_spend()).sum()
    }

    fn surcharge(&self) -> Cents {
        self.purchases.iter().map(|p| p.net_surcharge()).sum()
    }
}

impl fmt::Display for Statement<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ids = list_or_dash(self.purchases.iter().map(|p| p.id.clone()).collect(), ",");
        write!(
            f,
            "statement {} spend={} surcharge={} purchases={ids}",
            self.customer,
            self.spend(),
            self.surcharge()
        )
    }
}

fn surcharges(p: &Processor) -> String {
    let mut by_zip: BTreeMap<&str, Cents> = BTreeMap::new();
    for pu in p.purchases() {
        *by_zip.entry(pu.zip.as_str()).or_insert(0) += pu.net_surcharge();
    }
    let pairs = by_zip
        .iter()
        .map(|(zip, fee)| format!("{zip}={fee}"))
        .collect();
    format!("surcharges {}", list_or_dash(pairs, " "))
}

fn top(p: &Processor, n: u64) -> String {
    let mut ranked: Vec<(&str, Cents)> = p
        .customer_names()
        .map(|name| {
            let spend = p
                .purchases_of(name)
                .into_iter()
                .flatten()
                .map(Purchase::net_spend)
                .sum();
            (name, spend)
        })
        .collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));

    let n = usize::try_from(n).unwrap_or(usize::MAX);
    let pairs = ranked
        .iter()
        .take(n)
        .map(|(name, spend)| format!("{name}={spend}"))
        .collect();
    format!("top {}", list_or_dash(pairs, " "))
}

fn breakage(p: &Processor, now: Time) -> Cents {
    let expired: Cents = p
        .gifts()
        .filter(|g| !g.is_usable(now))
        .map(|g| g.balance)
        .sum();
    expired + p.forfeited()
}

fn list_or_dash(items: Vec<String>, sep: &str) -> String {
    if items.is_empty() {
        "-".to_string()
    } else {
        items.join(sep)
    }
}
