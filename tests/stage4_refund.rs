use practice::process;

// After BASE:
//   g1 = 0, g2 = 0, visa owed 4635
//   p1: 3000, gift draws g2:1500 then g1:1500
//   p2: 5000, gift draw g1:500, visa 4500 + 135 surcharge at 300 bps
const BASE: &str = "0,RATE,94103,300
1,GIFT,alice,g1,2000,50
1,GIFT,alice,g2,1500,20
2,CARD,alice,visa,50000
10,BUY,p1,alice,94103,3000,gift
11,BUY,p2,alice,94103,5000,split:visa";

fn check(events: &str, expected: &[&str]) {
    let input = format!("{BASE}\n{events}");
    let got: Vec<String> = process(&input)
        .into_iter()
        .map(|line| match line.split_once(": ") {
            Some((_, rest)) => rest.to_string(),
            None => line,
        })
        .collect();
    assert_eq!(got, expected, "\nevents:\n{events}");
}

#[test]
fn base_state() {
    check(
        "12,GIFT_BALANCE,g1
12,GIFT_BALANCE,g2
12,CARD_BALANCE,visa",
        &[
            "gift g1 balance=0 expires_at=50",
            "gift g2 balance=0 expires_at=20",
            "card visa owed=4635 available=45365",
        ],
    );
}

#[test]
fn refund_errors() {
    check(
        "12,REFUND,p9,10
12,REFUND,p1,3001
12,REFUND,p1,1000
12,REFUND,p1,2001
12,REFUND,p1,2000
12,REFUND,p1,1
12,PURCHASE_INFO,p1",
        &[
            "error unknown_purchase p9",
            "error refund_too_large 3001 3000",
            "error refund_too_large 2001 2000",
            "error refund_too_large 1 0",
            "purchase p1 amount=3000 gifts=g2:1500,g1:1500 card=- surcharge=0 refunded=3000",
        ],
    );
}

#[test]
fn card_portion_is_refunded_first() {
    // 1000 back on the card, plus 3% of 1000 = 30 surcharge
    check(
        "12,REFUND,p2,1000
12,CARD_BALANCE,visa
12,GIFT_BALANCE,g1
12,PURCHASE_INFO,p2",
        &[
            "card visa owed=3605 available=46395",
            "gift g1 balance=0 expires_at=50",
            "purchase p2 amount=5000 gifts=g1:500 card=visa:4500 surcharge=135 refunded=1000",
        ],
    );
}

#[test]
fn partial_refunds_return_the_whole_surcharge_in_the_end() {
    // first: card 1999, surcharge floor(59.97) = 59 -> owed 4635 - 2058 = 2577
    // second: card 2501, surcharge 135 - 59 = 76, then 100 back to g1
    check(
        "20,REFUND,p2,1999
20,CARD_BALANCE,visa
21,REFUND,p2,2601
21,CARD_BALANCE,visa
21,GIFT_BALANCE,g1",
        &[
            "card visa owed=2577 available=47423",
            "card visa owed=0 available=50000",
            "gift g1 balance=100 expires_at=50",
        ],
    );
}

#[test]
fn many_tiny_refunds_do_not_leak_surcharge() {
    let mut events = String::from("12,BUY,p3,alice,94103,1000,card:visa\n12,CARD_BALANCE,visa\n");
    for i in 0..10 {
        events.push_str(&format!("{},REFUND,p3,100\n", 13 + i));
    }
    events.push_str("30,CARD_BALANCE,visa");
    check(
        &events,
        &[
            "card visa owed=5665 available=44335",
            "card visa owed=4635 available=45365",
        ],
    );
}

#[test]
fn refund_uses_rate_recorded_at_purchase() {
    check(
        "15,RATE,94103,900
16,REFUND,p2,4500
16,CARD_BALANCE,visa",
        &["card visa owed=0 available=50000"],
    );
}

#[test]
fn gift_portions_refund_in_reverse_draw_order() {
    // p1 drew g2 then g1, so g1 gets money back first
    check(
        "12,REFUND,p1,1000
12,GIFT_BALANCE,g1
12,GIFT_BALANCE,g2
13,REFUND,p1,800
13,GIFT_BALANCE,g1
13,GIFT_BALANCE,g2
13,CARD_BALANCE,visa",
        &[
            "gift g1 balance=1000 expires_at=50",
            "gift g2 balance=0 expires_at=20",
            "gift g1 balance=1500 expires_at=50",
            "gift g2 balance=300 expires_at=20",
            "card visa owed=4635 available=45365",
        ],
    );
}

#[test]
fn refund_to_an_expired_gift_card_is_forfeited() {
    // at t=25, g2 (expires 20) is expired, g1 (expires 50) is not
    check(
        "25,REFUND,p1,2000
25,GIFT_BALANCE,g1
25,GIFT_BALANCE,g2",
        &[
            "gift g1 balance=1500 expires_at=50",
            "gift g2 balance=0 expires_at=20",
        ],
    );
}

#[test]
fn refunded_gift_money_can_be_spent_again() {
    check(
        "12,REFUND,p1,1500
13,BUY,p3,alice,94103,1500,gift
13,PURCHASE_INFO,p3
13,GIFT_BALANCE,g1",
        &[
            "purchase p3 amount=1500 gifts=g1:1500 card=- surcharge=0 refunded=0",
            "gift g1 balance=0 expires_at=50",
        ],
    );
}
