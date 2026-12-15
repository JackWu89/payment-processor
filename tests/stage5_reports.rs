use practice::process;

fn check(input: &str, expected: &[&str]) {
    assert_eq!(process(input), expected, "\ninput:\n{input}");
}

const INPUT: &str = "# rates, in basis points
0,RATE,94103,300
0,RATE,10001,250
0,RATE,73301,0

# instruments
1,GIFT,alice,g1,2000,50
1,GIFT,alice,g2,1500,20
2,CARD,alice,visa,50000
3,GIFT,bob,g3,1000,10
5,GIFT,alice,g1,100,60
6,GIFT,dave,g9,100,6

# purchases
10,BUY,p1,alice,94103,3000,gift
11,BUY,p2,alice,94103,5000,split:visa
12,BUY,p3,bob,10001,2000,card:amex
12,BUY,p4,bob,10001,500,card:visa
13,BUY,p5,carol,94103,100,gift
14,BUY,p6,bob,60601,100,gift
15,BUY,p7,bob,73301,9000,split:amex
16,BUY,p7,bob,73301,7000,split:amex
18,RATE,94103,500

# refunds
20,REFUND,p2,1999
21,REFUND,p2,2601
25,REFUND,p1,2000
26,REFUND,p1,1001
27,REFUND,p9,10
28,BUY,p8,alice,94103,2000,split:visa

# bad lines
7,PAY,x
8,BUY,p0,alice,94103,100
9,BUY,p0,alice,94103,ten,gift
9,BUY,p0,alice,94103,100,cash
9,REFUND,p1,0

# arrives late, but its timestamp is early
2,CARD,bob,amex,10000

# queries at the end of time
30,PURCHASE_INFO,p8
30,CARD_BALANCE,visa
30,CARD_BALANCE,amex
30,STATEMENT,alice
30,STATEMENT,bob
30,STATEMENT,dave
30,SURCHARGES
30,TOP,5
30,TOP,1
30,TOP,0
30,BREAKAGE

# queries in the past see the state at their own timestamp
9,BREAKAGE
12,CARD_BALANCE,amex
15,STATEMENT,alice
";

#[test]
fn full_example() {
    check(
        INPUT,
        &[
            "11: error duplicate_id g1",
            "12: error already_expired g9 6",
            "18: error unknown_card visa",
            "19: error unknown_customer carol",
            "20: error unknown_zip 60601",
            "21: error insufficient_funds 9000 7950",
            "29: error refund_too_large 1001 1000",
            "30: error unknown_purchase p9",
            "34: error unknown_event_type PAY",
            "35: error wrong_field_count BUY 5 4",
            "36: error bad_number ten",
            "37: error bad_method cash",
            "38: error zero_amount",
            // g1 had 1500 back from the p1 refund + 100 from p2; rate is now 5%
            "44: purchase p8 amount=2000 gifts=g1:1600 card=visa:400 surcharge=20 refunded=0",
            "45: card visa owed=420 available=49580",
            "46: card amex owed=9050 available=950",
            // p1 1000 + p2 400 + p8 2000; only p8 still carries surcharge
            "47: statement alice spend=3400 surcharge=20 purchases=p1,p2,p8",
            "48: statement bob spend=9000 surcharge=50 purchases=p3,p7",
            "49: error unknown_customer dave",
            "50: surcharges 10001=50 73301=0 94103=20",
            "51: top bob=9000 alice=3400",
            "52: top bob=9000",
            "53: top -",
            // g3 (1000, expired at 10) + 500 forfeited from g2 on the p1 refund
            "54: breakage 1500",
            // at 9, g3 has not expired and nothing is forfeited yet
            "57: breakage 0",
            "58: card amex owed=2050 available=7950",
            "59: statement alice spend=8000 surcharge=135 purchases=p1,p2",
        ],
    );
}

#[test]
fn equal_timestamps_keep_input_order() {
    check(
        "1,RATE,1,0
1,CARD,amy,c1,100
1,BUY,p1,amy,1,100,card:c1
1,BUY,p2,amy,1,1,card:c1
0,RATE,1,0
1,PURCHASE_INFO,p1",
        &[
            "4: error insufficient_funds 1 0",
            "6: purchase p1 amount=100 gifts=- card=c1:100 surcharge=0 refunded=0",
        ],
    );
}

#[test]
fn query_before_event_in_time_does_not_see_it() {
    check(
        "5,CARD,amy,c1,100
4,CARD_BALANCE,c1
5,CARD_BALANCE,c1",
        &[
            "2: error unknown_card c1",
            "3: card c1 owed=0 available=100",
        ],
    );
}

#[test]
fn customer_with_no_purchases() {
    check(
        "1,CARD,amy,c1,100
2,STATEMENT,amy
2,TOP,3",
        &[
            "2: statement amy spend=0 surcharge=0 purchases=-",
            "3: top amy=0",
        ],
    );
}

#[test]
fn statement_orders_purchases_by_time_then_id() {
    check(
        "0,RATE,1,0
1,CARD,amy,c1,1000
5,BUY,pb,amy,1,10,card:c1
5,BUY,pa,amy,1,10,card:c1
3,BUY,pz,amy,1,10,card:c1
6,STATEMENT,amy",
        &["6: statement amy spend=30 surcharge=0 purchases=pz,pa,pb"],
    );
}

#[test]
fn ties_in_top_customers_sort_by_name() {
    check(
        "0,RATE,1,0
0,CARD,zed,cz,1000
0,CARD,amy,ca,1000
0,CARD,mo,cm,1000
1,BUY,p1,zed,1,50,card:cz
1,BUY,p2,amy,1,50,card:ca
2,TOP,3
2,TOP,10",
        &["7: top amy=50 zed=50 mo=0", "8: top amy=50 zed=50 mo=0"],
    );
}

#[test]
fn surcharges_only_list_zips_with_purchases() {
    check(
        "0,RATE,1,100
0,RATE,2,200
0,RATE,3,300
1,CARD,amy,c1,100000
2,BUY,p1,amy,3,1000,card:c1
2,BUY,p2,amy,1,1000,card:c1
3,REFUND,p2,1000
4,SURCHARGES",
        &["8: surcharges 1=0 3=30"],
    );
}

#[test]
fn empty_reports() {
    check(
        "1,SURCHARGES
1,TOP,3
1,BREAKAGE",
        &["1: surcharges -", "2: top -", "3: breakage 0"],
    );
}

#[test]
fn breakage_counts_balances_at_or_after_expiry() {
    check(
        "0,GIFT,amy,g1,700,10
0,GIFT,amy,g2,300,20
9,BREAKAGE
10,BREAKAGE
20,BREAKAGE",
        &["3: breakage 0", "4: breakage 700", "5: breakage 1000"],
    );
}
