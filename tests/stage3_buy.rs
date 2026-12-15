use practice::process;

// alice: g1 (2000, expires 50), g2 (1500, expires 20), visa (limit 50000)
// bob:   g3 (1000, expires 10), amex (limit 10000)
const BASE: &str = "0,RATE,94103,300
0,RATE,73301,0
1,GIFT,alice,g1,2000,50
1,GIFT,alice,g2,1500,20
2,CARD,alice,visa,50000
2,CARD,bob,amex,10000
3,GIFT,bob,g3,1000,10";

/// Runs BASE followed by `events`, and compares the output with the line
/// number prefixes removed.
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
fn base_has_no_output() {
    check("", &[]);
}

#[test]
fn gift_only_draws_earliest_expiry_first() {
    check(
        "10,BUY,p1,alice,94103,3000,gift
10,PURCHASE_INFO,p1
10,GIFT_BALANCE,g1
10,GIFT_BALANCE,g2",
        &[
            "purchase p1 amount=3000 gifts=g2:1500,g1:1500 card=- surcharge=0 refunded=0",
            "gift g1 balance=500 expires_at=50",
            "gift g2 balance=0 expires_at=20",
        ],
    );
}

#[test]
fn gift_ties_on_expiry_break_by_id() {
    check(
        "4,GIFT,amy,gb,100,50
4,GIFT,amy,ga,100,50
4,GIFT,amy,gc,100,40
5,BUY,p1,amy,73301,150,gift
5,PURCHASE_INFO,p1",
        &["purchase p1 amount=150 gifts=gc:100,ga:50 card=- surcharge=0 refunded=0"],
    );
}

#[test]
fn gift_only_insufficient_changes_nothing() {
    check(
        "10,BUY,p1,alice,94103,3501,gift
10,GIFT_BALANCE,g1
10,GIFT_BALANCE,g2
10,PURCHASE_INFO,p1",
        &[
            "error insufficient_funds 3501 3500",
            "gift g1 balance=2000 expires_at=50",
            "gift g2 balance=1500 expires_at=20",
            "error unknown_purchase p1",
        ],
    );
}

#[test]
fn expired_gift_cards_are_skipped() {
    // at t=20, g2 (expires 20) is no longer usable
    check(
        "20,BUY,p1,alice,94103,2001,gift
20,BUY,p1,alice,94103,2000,gift
20,PURCHASE_INFO,p1
20,GIFT_BALANCE,g2",
        &[
            "error insufficient_funds 2001 2000",
            "purchase p1 amount=2000 gifts=g1:2000 card=- surcharge=0 refunded=0",
            "gift g2 balance=1500 expires_at=20",
        ],
    );
}

#[test]
fn card_only_charges_surcharge() {
    check(
        "12,BUY,p3,alice,94103,2000,card:visa
12,PURCHASE_INFO,p3
12,CARD_BALANCE,visa
12,GIFT_BALANCE,g1",
        &[
            "purchase p3 amount=2000 gifts=- card=visa:2000 surcharge=60 refunded=0",
            "card visa owed=2060 available=47940",
            "gift g1 balance=2000 expires_at=50",
        ],
    );
}

#[test]
fn surcharge_rounds_down() {
    // 3% of 1999 = 59.97, 3% of 33 = 0.99
    check(
        "12,BUY,p1,alice,94103,1999,card:visa
12,BUY,p2,alice,94103,33,card:visa
12,PURCHASE_INFO,p1
12,PURCHASE_INFO,p2",
        &[
            "purchase p1 amount=1999 gifts=- card=visa:1999 surcharge=59 refunded=0",
            "purchase p2 amount=33 gifts=- card=visa:33 surcharge=0 refunded=0",
        ],
    );
}

#[test]
fn split_uses_gift_first_then_card() {
    check(
        "10,BUY,p1,alice,94103,3000,gift
11,BUY,p2,alice,94103,5000,split:visa
11,PURCHASE_INFO,p2
11,GIFT_BALANCE,g1
11,CARD_BALANCE,visa",
        &[
            "purchase p2 amount=5000 gifts=g1:500 card=visa:4500 surcharge=135 refunded=0",
            "gift g1 balance=0 expires_at=50",
            "card visa owed=4635 available=45365",
        ],
    );
}

#[test]
fn split_covered_by_gifts_does_not_touch_card() {
    check(
        "10,BUY,p1,alice,94103,1000,split:visa
10,PURCHASE_INFO,p1
10,CARD_BALANCE,visa",
        &[
            "purchase p1 amount=1000 gifts=g2:1000 card=- surcharge=0 refunded=0",
            "card visa owed=0 available=50000",
        ],
    );
}

#[test]
fn split_with_no_usable_gift_is_all_card() {
    // bob's g3 expired at 10; 73301 has a 0% rate
    check(
        "16,BUY,p7,bob,73301,7000,split:amex
16,PURCHASE_INFO,p7
16,CARD_BALANCE,amex",
        &[
            "purchase p7 amount=7000 gifts=- card=amex:7000 surcharge=0 refunded=0",
            "card amex owed=7000 available=3000",
        ],
    );
}

#[test]
fn card_limit_includes_surcharge() {
    // 10000 + 3% = 10300 > 10000; 9708 + 291 = 9999
    check(
        "4,BUY,p1,bob,94103,10000,card:amex
4,BUY,p1,bob,94103,9708,card:amex
4,CARD_BALANCE,amex
4,BUY,p2,bob,73301,2,card:amex",
        &[
            "error insufficient_funds 10300 10000",
            "card amex owed=9999 available=1",
            "error insufficient_funds 2 1",
        ],
    );
}

#[test]
fn split_failure_changes_nothing() {
    // gifts cover 3500, card part 49500 + 3% = 50985 > 50000
    check(
        "10,BUY,p1,alice,94103,53000,split:visa
10,GIFT_BALANCE,g1
10,GIFT_BALANCE,g2
10,CARD_BALANCE,visa
10,PURCHASE_INFO,p1",
        &[
            "error insufficient_funds 50985 50000",
            "gift g1 balance=2000 expires_at=50",
            "gift g2 balance=1500 expires_at=20",
            "card visa owed=0 available=50000",
            "error unknown_purchase p1",
        ],
    );
}

#[test]
fn surcharge_uses_rate_at_purchase_time() {
    check(
        "10,BUY,p1,alice,94103,1000,card:visa
11,RATE,94103,500
12,BUY,p2,alice,94103,1000,card:visa
12,PURCHASE_INFO,p1
12,PURCHASE_INFO,p2",
        &[
            "purchase p1 amount=1000 gifts=- card=visa:1000 surcharge=30 refunded=0",
            "purchase p2 amount=1000 gifts=- card=visa:1000 surcharge=50 refunded=0",
        ],
    );
}

#[test]
fn buy_errors() {
    check(
        "12,BUY,p4,bob,94103,500,card:visa
12,BUY,p4,bob,94103,500,split:nope
13,BUY,p5,carol,94103,100,gift
14,BUY,p6,bob,60601,100,gift
15,BUY,p1,alice,94103,100,gift
16,BUY,p1,bob,94103,100,card:amex",
        &[
            // visa belongs to alice
            "error unknown_card visa",
            "error unknown_card nope",
            "error unknown_customer carol",
            "error unknown_zip 60601",
            "error duplicate_id p1",
        ],
    );
}

#[test]
fn buy_error_order() {
    check(
        "5,BUY,p1,alice,94103,100,gift
6,BUY,p1,carol,60601,100,card:nope
6,BUY,p2,carol,60601,100,card:nope
6,BUY,p2,alice,60601,100,card:nope
6,BUY,p2,alice,94103,999999,card:nope",
        &[
            "error duplicate_id p1",
            "error unknown_customer carol",
            "error unknown_zip 60601",
            "error unknown_card nope",
        ],
    );
}

#[test]
fn expired_gift_card_owner_cannot_buy_later() {
    check(
        "6,GIFT,dave,g9,100,6
7,BUY,p1,dave,94103,10,gift",
        &["error already_expired g9 6", "error unknown_customer dave"],
    );
}

#[test]
fn failed_purchase_id_can_be_reused() {
    check(
        "12,BUY,p3,bob,73301,2050,card:amex
15,BUY,p7,bob,73301,9000,split:amex
16,BUY,p7,bob,73301,7000,split:amex
16,CARD_BALANCE,amex",
        &[
            "error insufficient_funds 9000 7950",
            "card amex owed=9050 available=950",
        ],
    );
}

#[test]
fn ids_live_in_separate_namespaces() {
    check(
        "4,GIFT,amy,x,100,50
4,CARD,amy,x,100
5,BUY,x,amy,73301,10,gift
5,GIFT_BALANCE,x
5,CARD_BALANCE,x
5,PURCHASE_INFO,x",
        &[
            "gift x balance=90 expires_at=50",
            "card x owed=0 available=100",
            "purchase x amount=10 gifts=x:10 card=- surcharge=0 refunded=0",
        ],
    );
}
