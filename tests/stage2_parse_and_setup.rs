use practice::process;

/// Runs `input` and compares the output lines.
fn check(input: &str, expected: &[&str]) {
    assert_eq!(process(input), expected, "\ninput:\n{input}");
}

#[test]
fn empty_input_gives_no_output() {
    check("", &[]);
    check("\n   \n# only a comment\n", &[]);
}

#[test]
fn setup_events_print_nothing() {
    check(
        "0,RATE,94103,300
1,GIFT,alice,g1,2000,50
2,CARD,alice,visa,50000",
        &[],
    );
}

#[test]
fn balance_queries() {
    check(
        "0,RATE,94103,300
1,GIFT,alice,g1,2000,50
2,CARD,alice,visa,50000
3,GIFT_BALANCE,g1
3,CARD_BALANCE,visa",
        &[
            "4: gift g1 balance=2000 expires_at=50",
            "5: card visa owed=0 available=50000",
        ],
    );
}

#[test]
fn balance_queries_for_unknown_ids() {
    check(
        "1,GIFT,alice,g1,2000,50
2,GIFT_BALANCE,nope
2,CARD_BALANCE,g1
2,PURCHASE_INFO,p1
2,STATEMENT,bob",
        &[
            "2: error unknown_gift nope",
            "3: error unknown_card g1",
            "4: error unknown_purchase p1",
            "5: error unknown_customer bob",
        ],
    );
}

#[test]
fn line_numbers_count_skipped_lines() {
    check(
        "# header

1,GIFT,alice,g1,2000,50
   # indented comment
2,GIFT_BALANCE,g1",
        &["5: gift g1 balance=2000 expires_at=50"],
    );
}

#[test]
fn fields_are_trimmed() {
    check(
        "  3 , CARD ,  bob , amex , 10000
4 , CARD_BALANCE , amex  ",
        &["2: card amex owed=0 available=10000"],
    );
}

#[test]
fn rate_zero_and_max_are_valid() {
    check("0,RATE,73301,0\n0,RATE,1,10000", &[]);
}

#[test]
fn unknown_event_type() {
    check(
        "7,PAY,x
7,buy,p1,a,1,1,gift
7",
        &[
            "1: error unknown_event_type PAY",
            "2: error unknown_event_type buy",
            "3: error unknown_event_type ",
        ],
    );
}

#[test]
fn wrong_field_count() {
    check(
        "8,BUY,p0,alice,94103,100
8,REFUND,p0,1,2
8,RATE
8,BREAKAGE,now
8,GIFT_BALANCE",
        &[
            "1: error wrong_field_count BUY 5 4",
            "2: error wrong_field_count REFUND 2 3",
            "3: error wrong_field_count RATE 2 0",
            "4: error wrong_field_count BREAKAGE 0 1",
            "5: error wrong_field_count GIFT_BALANCE 1 0",
        ],
    );
}

#[test]
fn bad_numbers() {
    check(
        "x,RATE,94103,300
-1,RATE,94103,300
9,BUY,p0,alice,94103,ten,gift
9,GIFT,alice,g1,12.50,50
9,CARD,alice,visa,99999999999999999999
9,TOP,three",
        &[
            "1: error bad_number x",
            "2: error bad_number -1",
            "3: error bad_number ten",
            "4: error bad_number 12.50",
            "5: error bad_number 99999999999999999999",
            "6: error bad_number three",
        ],
    );
}

#[test]
fn bad_methods() {
    check(
        "9,BUY,p0,alice,94103,100,cash
9,BUY,p0,alice,94103,100,card:
9,BUY,p0,alice,94103,100,debit:visa
9,BUY,p0,alice,94103,100,GIFT
9,BUY,p0,alice,94103,100,split",
        &[
            "1: error bad_method cash",
            "2: error bad_method card:",
            "3: error bad_method debit:visa",
            "4: error bad_method GIFT",
            "5: error bad_method split",
        ],
    );
}

#[test]
fn zero_amounts_and_rate_limit() {
    check(
        "9,REFUND,p1,0
9,BUY,p1,alice,94103,0,gift
9,GIFT,alice,g1,0,50
9,CARD,alice,visa,0
0,RATE,94103,10001",
        &[
            "1: error zero_amount",
            "2: error zero_amount",
            "3: error zero_amount",
            "4: error zero_amount",
            "5: error rate_too_high 10001",
        ],
    );
}

#[test]
fn first_parse_error_wins() {
    check(
        "x,NOPE
x,REFUND,p1
x,REFUND,p1,y
1,GIFT,a,g,x,y
1,BUY,p,a,z,x,cash
1,BUY,p,a,z,0,cash
1,GIFT,a,g,0,y",
        &[
            // unknown type beats wrong field count
            "1: error unknown_event_type NOPE",
            // wrong field count beats a bad timestamp
            "2: error wrong_field_count REFUND 2 1",
            // bad timestamp beats a bad amount
            "3: error bad_number x",
            // numbers are checked left to right
            "4: error bad_number x",
            // bad number beats bad method
            "5: error bad_number x",
            // bad method beats zero amount
            "6: error bad_method cash",
            // every number parses before any value check
            "7: error bad_number y",
        ],
    );
}

#[test]
fn duplicate_instrument_ids() {
    check(
        "1,GIFT,alice,g1,2000,50
2,CARD,alice,visa,50000
5,GIFT,bob,g1,100,60
5,CARD,bob,visa,100
6,GIFT_BALANCE,g1
6,CARD_BALANCE,visa",
        &[
            "3: error duplicate_id g1",
            "4: error duplicate_id visa",
            "5: gift g1 balance=2000 expires_at=50",
            "6: card visa owed=0 available=50000",
        ],
    );
}

#[test]
fn gift_card_already_expired() {
    check(
        "6,GIFT,dave,g9,100,6
7,GIFT,dave,g8,100,6
7,GIFT_BALANCE,g9",
        &[
            "1: error already_expired g9 6",
            "2: error already_expired g8 6",
            "3: error unknown_gift g9",
        ],
    );
}

#[test]
fn duplicate_beats_already_expired() {
    check(
        "1,GIFT,amy,g1,100,50
60,GIFT,amy,g1,100,6",
        &["2: error duplicate_id g1"],
    );
}
