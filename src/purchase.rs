use crate::event::{Cents, Time};
use crate::funding::GiftCard;

pub fn surcharge(card_part: Cents, bps: u64) -> Cents {
    card_part * bps / 10_000
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draw {
    pub gift_id: String,
    pub cents: Cents,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardCharge {
    pub card_id: String,
    pub base: Cents,
}

#[derive(Debug, Clone)]
pub struct Purchase {
    pub id: String,
    pub zip: String,
    pub ts: Time,
    pub amount: Cents,
    pub rate_bps: u64,
    pub draws: Vec<Draw>,
    pub card: Option<CardCharge>,
    pub surcharge: Cents,
    pub refunded: Cents,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefundPlan {
    pub card_part: Cents,
    pub surcharge_back: Cents,
    pub gift_returns: Vec<Draw>,
}

impl Purchase {
    pub fn card_base(&self) -> Cents {
        self.card.as_ref().map_or(0, |c| c.base)
    }

    pub fn refundable(&self) -> Cents {
        self.amount - self.refunded
    }

    pub fn net_spend(&self) -> Cents {
        self.amount - self.refunded
    }

    pub fn net_surcharge(&self) -> Cents {
        self.surcharge - surcharge(self.card_refunded(self.refunded), self.rate_bps)
    }

    fn card_refunded(&self, total: Cents) -> Cents {
        total.min(self.card_base())
    }

    pub fn plan_refund(&self, amount: Cents) -> RefundPlan {
        let before = self.refunded;
        let after = before + amount;

        let card_before = self.card_refunded(before);
        let card_after = self.card_refunded(after);
        let surcharge_back =
            surcharge(card_after, self.rate_bps) - surcharge(card_before, self.rate_bps);

        let mut gift_returns = Vec::new();
        let mut start = self.card_base();
        for draw in self.draws.iter().rev() {
            let end = start + draw.cents;
            let lo = before.max(start);
            let hi = after.min(end);
            if hi > lo {
                gift_returns.push(Draw {
                    gift_id: draw.gift_id.clone(),
                    cents: hi - lo,
                });
            }
            start = end;
        }

        RefundPlan {
            card_part: card_after - card_before,
            surcharge_back,
            gift_returns,
        }
    }
}

pub fn plan_draws<'a>(gifts: impl IntoIterator<Item = &'a GiftCard>, amount: Cents) -> Vec<Draw> {
    let mut left = amount;
    let mut draws = Vec::new();
    for gift in gifts {
        if left == 0 {
            break;
        }
        let take = gift.balance.min(left);
        if take > 0 {
            draws.push(Draw {
                gift_id: gift.id.clone(),
                cents: take,
            });
            left -= take;
        }
    }
    draws
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p2() -> Purchase {
        Purchase {
            id: "p2".into(),
            zip: "94103".into(),
            ts: 11,
            amount: 5000,
            rate_bps: 300,
            draws: vec![Draw {
                gift_id: "g1".into(),
                cents: 500,
            }],
            card: Some(CardCharge {
                card_id: "visa".into(),
                base: 4500,
            }),
            surcharge: 135,
            refunded: 0,
        }
    }

    #[test]
    fn refund_goes_to_card_then_gifts() {
        let mut p = p2();
        let first = p.plan_refund(1999);
        assert_eq!(
            first,
            RefundPlan {
                card_part: 1999,
                surcharge_back: 59,
                gift_returns: vec![]
            }
        );

        p.refunded = 1999;
        let second = p.plan_refund(2601);
        assert_eq!(second.card_part, 2501);
        assert_eq!(second.surcharge_back, 76);
        assert_eq!(
            second.gift_returns,
            vec![Draw {
                gift_id: "g1".into(),
                cents: 100
            }]
        );
    }
}
