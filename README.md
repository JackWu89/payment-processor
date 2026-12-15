# Rust Payment Processor (learning project)

A toy project I built while learning Rust. It is a small payment processor
that reads store events (gift cards, credit cards, purchases, refunds) and
answers queries about balances and spending.

It is a practice exercise based on the
[rustlings](https://github.com/rust-lang/rustlings) topics `00_intro` to
`18_iterators`. The full spec is in [`practice.md`](practice.md).

## What it does

Input is one event per line: `timestamp,TYPE,field,...`

```text
0,RATE,94103,300
1,GIFT,alice,g1,2000,50
2,CARD,alice,visa,50000
10,BUY,p1,alice,94103,3000,split:visa
11,CARD_BALANCE,visa
12,BUY,p1,alice,94103,100,gift
```

Output:

```text
5: card visa owed=1030 available=48970
6: error duplicate_id p1
```

- Purchases can be paid with gift cards, a credit card, or both (`split`).
- Credit card payments add a surcharge that depends on the zip code.
- Purchases can be refunded in full or in parts.
- Events are processed in timestamp order, not input order.
- A failed event changes nothing, and errors don't stop processing.
- Queries: `GIFT_BALANCE`, `CARD_BALANCE`, `PURCHASE_INFO`, `STATEMENT`,
  `SURCHARGES`, `TOP`, `BREAKAGE`.

## Rust concepts practiced

| Concept                       | Where                                            |
| ----------------------------- | ------------------------------------------------ |
| enums with data, `match`      | events, payment methods, errors                  |
| structs and `impl`            | gift cards, credit cards, purchases, processor   |
| `HashMap`, `BTreeMap`         | lookups by id; output sorted by key              |
| `Option`, `Result`, `?`       | parsing and every step that can fail             |
| traits, `Display`             | shared behavior of funding sources; output text  |
| generics with trait bounds    | code that works for any funding source           |
| lifetimes                     | reports that borrow from the processor           |
| iterators                     | choosing gift cards, totals, sorting, reports    |
| modules and visibility        | `lib.rs` exposes only `process`                  |

No `.unwrap()` or `.expect()` in library code.

## Project layout

```text
src/
├── lib.rs         pub fn process(input: &str) -> Vec<String>
├── main.rs        playground: runs an example input
├── event.rs       parsing lines into events
├── error.rs       error types
├── funding.rs     gift cards and credit cards
├── purchase.rs    purchases and refunds
├── processor.rs   state and event handling
└── report.rs      query output
tests/             integration tests, one file per stage
```

## Run it

```bash
cargo run     # run the example in src/main.rs
cargo test    # run all tests
```
