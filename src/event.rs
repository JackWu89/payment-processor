use crate::error::Error;

pub type Cents = u64;
pub type Time = u64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Method {
    Gift,
    Card(String),
    Split(String),
}

impl Method {
    pub fn card_id(&self) -> Option<&str> {
        match self {
            Method::Gift => None,
            Method::Card(id) | Method::Split(id) => Some(id),
        }
    }

    pub fn uses_gifts(&self) -> bool {
        matches!(self, Method::Gift | Method::Split(_))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Rate {
        zip: String,
        bps: u64,
    },
    Gift {
        customer: String,
        gift_id: String,
        amount: Cents,
        expires_at: Time,
    },
    Card {
        customer: String,
        card_id: String,
        limit: Cents,
    },
    Buy {
        purchase_id: String,
        customer: String,
        zip: String,
        amount: Cents,
        method: Method,
    },
    Refund {
        purchase_id: String,
        amount: Cents,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Query {
    GiftBalance { gift_id: String },
    CardBalance { card_id: String },
    PurchaseInfo { purchase_id: String },
    Statement { customer: String },
    Surcharges,
    Top { n: u64 },
    Breakage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Command(Command),
    Query(Query),
}

pub fn parse_line(line: &str) -> Result<(Time, Event), Error> {
    let fields: Vec<&str> = line.split(',').map(str::trim).collect();

    let [ts_text, kind, args @ ..] = fields.as_slice() else {
        return Err(Error::UnknownEventType(String::new()));
    };

    let expected =
        expected_fields(kind).ok_or_else(|| Error::UnknownEventType(kind.to_string()))?;
    if args.len() != expected {
        return Err(Error::WrongFieldCount {
            kind: kind.to_string(),
            expected,
            found: args.len(),
        });
    }

    let ts = number(ts_text)?;
    let event = build(kind, args)?;
    validate(&event)?;
    Ok((ts, event))
}

fn expected_fields(kind: &str) -> Option<usize> {
    let n = match kind {
        "RATE" => 2,
        "GIFT" => 4,
        "CARD" => 3,
        "BUY" => 5,
        "REFUND" => 2,
        "GIFT_BALANCE" | "CARD_BALANCE" | "PURCHASE_INFO" | "STATEMENT" | "TOP" => 1,
        "SURCHARGES" | "BREAKAGE" => 0,
        _ => return None,
    };
    Some(n)
}

fn build(kind: &str, args: &[&str]) -> Result<Event, Error> {
    let event = match (kind, args) {
        ("RATE", [zip, bps]) => Event::Command(Command::Rate {
            zip: zip.to_string(),
            bps: number(bps)?,
        }),
        ("GIFT", [customer, gift_id, amount, expires_at]) => Event::Command(Command::Gift {
            customer: customer.to_string(),
            gift_id: gift_id.to_string(),
            amount: number(amount)?,
            expires_at: number(expires_at)?,
        }),
        ("CARD", [customer, card_id, limit]) => Event::Command(Command::Card {
            customer: customer.to_string(),
            card_id: card_id.to_string(),
            limit: number(limit)?,
        }),
        ("BUY", [purchase_id, customer, zip, amount, method]) => Event::Command(Command::Buy {
            purchase_id: purchase_id.to_string(),
            customer: customer.to_string(),
            zip: zip.to_string(),
            amount: number(amount)?,
            method: parse_method(method)?,
        }),
        ("REFUND", [purchase_id, amount]) => Event::Command(Command::Refund {
            purchase_id: purchase_id.to_string(),
            amount: number(amount)?,
        }),
        ("GIFT_BALANCE", [gift_id]) => Event::Query(Query::GiftBalance {
            gift_id: gift_id.to_string(),
        }),
        ("CARD_BALANCE", [card_id]) => Event::Query(Query::CardBalance {
            card_id: card_id.to_string(),
        }),
        ("PURCHASE_INFO", [purchase_id]) => Event::Query(Query::PurchaseInfo {
            purchase_id: purchase_id.to_string(),
        }),
        ("STATEMENT", [customer]) => Event::Query(Query::Statement {
            customer: customer.to_string(),
        }),
        ("SURCHARGES", []) => Event::Query(Query::Surcharges),
        ("TOP", [n]) => Event::Query(Query::Top { n: number(n)? }),
        ("BREAKAGE", []) => Event::Query(Query::Breakage),
        _ => return Err(Error::UnknownEventType(kind.to_string())),
    };
    Ok(event)
}

fn validate(event: &Event) -> Result<(), Error> {
    match event {
        Event::Command(
            Command::Gift { amount, .. }
            | Command::Card { limit: amount, .. }
            | Command::Buy { amount, .. }
            | Command::Refund { amount, .. },
        ) if *amount == 0 => Err(Error::ZeroAmount),
        Event::Command(Command::Rate { bps, .. }) if *bps > 10_000 => Err(Error::RateTooHigh(*bps)),
        _ => Ok(()),
    }
}

fn number(text: &str) -> Result<u64, Error> {
    text.parse::<u64>()
        .map_err(|_| Error::BadNumber(text.to_string()))
}

fn parse_method(text: &str) -> Result<Method, Error> {
    match text.split_once(':') {
        None if text == "gift" => Ok(Method::Gift),
        Some(("card", id)) if !id.is_empty() => Ok(Method::Card(id.to_string())),
        Some(("split", id)) if !id.is_empty() => Ok(Method::Split(id.to_string())),
        _ => Err(Error::BadMethod(text.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_refund() {
        assert_eq!(
            parse_line("9,REFUND,p1,500"),
            Ok((
                9,
                Event::Command(Command::Refund {
                    purchase_id: "p1".into(),
                    amount: 500
                })
            ))
        );
    }

    #[test]
    fn reports_bad_number() {
        assert_eq!(
            parse_line("9,REFUND,p1,abc"),
            Err(Error::BadNumber("abc".into()))
        );
    }

    #[test]
    fn trims_spaces() {
        assert_eq!(
            parse_line(" 1, GIFT_BALANCE , g1 "),
            Ok((
                1,
                Event::Query(Query::GiftBalance {
                    gift_id: "g1".into()
                })
            ))
        );
    }
}
