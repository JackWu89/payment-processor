const INPUT: &str = "\
0,RATE,94103,300
0,RATE,73301,0
1,GIFT,alice,g1,2000,50
3,GIFT,bob,g3,1000,10
12,BUY,p3,bob,94103,2000,card:amex
16,BUY,p7,bob,73301,7000,split:amex
10,BUY,p1,alice,94103,1500,gift
30,STATEMENT,bob
30,TOP,5
30,SURCHARGES
30,BREAKAGE
9,BREAKAGE
12,CARD_BALANCE,amex
2,CARD,bob,amex,10000";

fn main() {
    for line in practice::process(INPUT) {
        println!("{line}");
    }
}
