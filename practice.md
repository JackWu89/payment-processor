# Rust Practice: A Payment Processor

A system design exercise for rustlings `00_intro` to `18_iterators`. The input
and output formats are fixed. Every type, module and function is yours to
design.

---

## 1. The problem

### What you are building

A store's payment processor. It reads a list of **events**, one per line, and
tracks customers' money:

- A **customer** owns any number of **gift cards** and **credit cards**.
- A **gift card** has a balance and an expiry time.
- A **credit card** has a credit limit and an amount owed.
- A **purchase** is paid with gift cards, a credit card, or both.
- Paying by credit card adds a **surcharge**: a percentage fee. The
  percentage depends on the purchase's **zip code**.
- A purchase can be **refunded**, all at once or in parts.
- **Queries** ask about the current state, such as a card's balance.

### The input: one event per line

Every line has this shape:

```text
timestamp,TYPE,field,field,...
```

- **Column 1** is always the timestamp: when the event happens.
- **Column 2** is always the event type, such as `RATE` or `BUY`.
- **The remaining columns** depend on the type (table below).
- Spaces around each field are ignored: `1, GIFT, alice` = `1,GIFT,alice`.
- Blank lines and lines starting with `#` are skipped.

**Change events** update the state. If they succeed, they produce no output.

| Type     | Columns after the type                         | Example line                            | Meaning                                                                                             |
| -------- | ---------------------------------------------- | --------------------------------------- | --------------------------------------------------------------------------------------------------- |
| `RATE`   | `zip, bps`                                     | `0,RATE,94103,300`                      | From now on, card payments in zip 94103 pay a 3% surcharge.                                         |
| `GIFT`   | `customer, gift_id, amount, expires_at`        | `1,GIFT,alice,g1,2000,50`               | Give alice gift card g1 holding 2000 cents. It stops working at time 50.                            |
| `CARD`   | `customer, card_id, limit`                     | `2,CARD,alice,visa,50000`               | Give alice credit card visa with a 50000-cent limit. She owes 0.                                    |
| `BUY`    | `purchase_id, customer, zip, amount, method`   | `10,BUY,p1,alice,94103,3000,split:visa` | Purchase p1: alice spends 3000 cents in zip 94103, paying with gift cards first and visa for the rest. |
| `REFUND` | `purchase_id, amount`                          | `20,REFUND,p1,500`                      | Give back 500 cents of purchase p1.                                                                 |

**Queries** produce one output line each.

| Type            | Columns after the type | Example line            | Asks for                                             |
| --------------- | ---------------------- | ----------------------- | ---------------------------------------------------- |
| `GIFT_BALANCE`  | `gift_id`              | `11,GIFT_BALANCE,g1`    | gift card g1's balance                               |
| `CARD_BALANCE`  | `card_id`              | `11,CARD_BALANCE,visa`  | how much card visa owes and has left                 |
| `PURCHASE_INFO` | `purchase_id`          | `11,PURCHASE_INFO,p1`   | how purchase p1 was paid                             |
| `STATEMENT`     | `customer`             | `11,STATEMENT,alice`    | alice's total spending and purchases                 |
| `SURCHARGES`    | none                   | `11,SURCHARGES`         | total surcharges collected per zip                   |
| `TOP`           | `n`                    | `11,TOP,3`              | the 3 customers who spent the most                   |
| `BREAKAGE`      | none                   | `11,BREAKAGE`           | gift card money that can never be spent              |

**What each field holds.**

| Field                                       | Holds                                                         |
| ------------------------------------------- | ------------------------------------------------------------- |
| `customer`, `gift_id`, `card_id`, `purchase_id`, `zip` | Text names, such as `alice`, `g1`, `visa`, `p1`, `94103` |
| `amount`, `limit`                           | Money in cents                                                |
| `bps`                                       | A surcharge rate in basis points: `300` = 3%                  |
| `timestamp`, `expires_at`                   | A point in time                                               |
| `n`                                         | A count                                                       |
| `method`                                    | How a BUY is paid (below)                                     |

**Payment methods** (the last column of `BUY`):

| `method`     | Meaning                                                      |
| ------------ | ------------------------------------------------------------ |
| `gift`       | Pay only with the customer's gift cards.                     |
| `card:visa`  | Pay only with credit card `visa`.                            |
| `split:visa` | Use the gift cards first, and credit card `visa` pays the rest. |

**The surcharge is never in the input.** You compute it. `RATE` sets a
zip's rate. `BUY` names a zip, and you look up that zip's rate. The surcharge
applies only to the part a credit card pays:

```text
surcharge(card_part, bps) = card_part * bps / 10_000      (integer division, rounds down)
```

### The output

```rust
// src/lib.rs, the one fixed function
pub fn process(input: &str) -> Vec<String>
```

`process` takes the whole input as one string and returns the output lines.

- A successful change event outputs nothing.
- An error or a query outputs one line: `<line number>: <text>`.
- The **line number** is the line's position in the input, counting from 1.
  Skipped lines still count. It is **not** the timestamp.

### A full example

```text
line  input                                   output
1     0,RATE,94103,300
2     1,GIFT,alice,g1,2000,50
3     2,CARD,alice,visa,50000
4     10,BUY,p1,alice,94103,3000,split:visa
5     11,CARD_BALANCE,visa                    5: card visa owed=1030 available=48970
6     12,BUY,p1,alice,94103,100,gift          6: error duplicate_id p1
```

- Line 1: zip 94103 charges 3%.
- Lines 2–3: alice gets gift card g1 (2000) and card visa (limit 50000).
- Line 4: p1 costs 3000. g1 pays 2000. visa pays the other 1000, plus a 3%
  surcharge of 30, so visa now owes 1030.
- Line 5: visa can still spend 50000 − 1030 = 48970.
- Line 6: the id p1 is already used, so this BUY fails and changes nothing.

### Rules that apply everywhere

1. **A failed event changes nothing.** If a purchase can't be paid in full, no
   card is touched.
2. **Errors don't stop processing.** Output the error and go to the next line.
3. **No `.unwrap()` or `.expect()`** in library code.
4. All numbers fit in a `u64`, and no calculation overflows one.

### How to work

- Answer each stage's **design questions** in a sentence or two before you
  write the code.
- Each stage lists the files to create or change. The files are suggestions;
  you can merge, split or rename them.
- Module rules:
  - Only `process` is public outside the crate. In `lib.rs`, write
    `mod name;`, not `pub mod name;`.
  - Mark items other modules need with `pub` (or `pub(crate)`).
  - Modules reach each other through `crate::`, e.g.
    `use crate::event::Event;`.
- Use `src/main.rs` as a playground: call `practice::process` on an example
  input and print the lines with `cargo run`.
- Run the tests when a stage is done (Section 4).

### What you'll practice

| Rust topic                    | Where it fits                                     |
| ----------------------------- | ------------------------------------------------- |
| enums with data, `match`      | events, payment methods, errors                   |
| structs and `impl`            | gift cards, credit cards, purchases, the processor |
| `HashMap`, `BTreeMap`         | lookups by id; output sorted by key               |
| `Option`, `Result`, `?`       | parsing, lookups, every step that can fail        |
| traits and default methods    | what gift and credit cards share; `Display`       |
| generics with trait bounds    | code that works for any funding source            |
| lifetimes                     | a report that borrows from the processor          |
| iterators                     | choosing gift cards, totals, sorting, reports     |
| modules and `pub`             | `src/lib.rs` plus your submodules                 |

---

## 2. Stages

Each stage adds one feature. Output formats and error codes are in Section 3.

### Stage 1: Parse lines

**Goal.** Turn each line into an event value, or into an error. Nothing is
applied yet, so only bad lines produce output.

```text
"9,REFUND,p1,500"   →  a REFUND event: ts 9, purchase p1, amount 500
"9,REFUND,p1,abc"   →  error bad_number abc
```

**Files.**

| Action | File           | What goes in it                                                                     |
| ------ | -------------- | ----------------------------------------------------------------------------------- |
| create | `src/error.rs` | An error type for every failure, and how it prints as `error <code> <args>`.        |
| create | `src/event.rs` | An event type, and a function that parses one line into an event or an error.      |
| edit   | `src/lib.rs`   | `mod error; mod event;` and `process`: loop over lines, parse, collect error lines. |
| edit   | `src/main.rs`  | A playground that runs `practice::process` on an example and prints the result.     |

**Steps.**

1. Split the input into lines. Skip blank and `#` lines, but keep counting.
2. Split each line on `,` and trim each field.
3. Check the line (rules below) and build the event.
4. For a bad line, output `<line number>: error ...`.

**Rules.** Check in this order and report only the first problem:

| Order | Check                                                                                          | Error                                         |
| ----- | ---------------------------------------------------------------------------------------------- | --------------------------------------------- |
| 1     | Column 2 is one of the 12 types (case-sensitive). A line with no column 2 has type `""`.        | `unknown_event_type <type>`                   |
| 2     | The number of columns after the type matches the tables in Section 1.                          | `wrong_field_count <type> <expected> <found>` |
| 3     | Every number field parses as a `u64`. Check left to right, starting with the timestamp.        | `bad_number <text>`                           |
| 4     | The method is `gift`, `card:<id>` or `split:<id>`, with a non-empty `<id>`.                    | `bad_method <text>`                           |
| 5     | GIFT `amount`, CARD `limit`, BUY `amount` and REFUND `amount` are not 0.                       | `zero_amount`                                 |
| 5     | RATE `bps` is at most 10000.                                                                   | `rate_too_high <bps>`                         |

Number fields are the timestamp, `bps`, `amount`, `expires_at`, `limit` and `n`.
Ids and zips are text, so they are never checked as numbers.

**Example.**

```text
line  input                                   output
1     0,RATE,94103,300
2     7,PAY,x                                 2: error unknown_event_type PAY
3     8,BUY,p0,alice,94103,100                3: error wrong_field_count BUY 5 4
4     9,BUY,p0,alice,94103,ten,gift           4: error bad_number ten
5     9,BUY,p0,alice,94103,100,cash           5: error bad_method cash
6     9,REFUND,p1,0                           6: error zero_amount
7     0,RATE,94103,10001                      7: error rate_too_high 10001
```

**Design questions.**

- How do you represent an event so the compiler rejects nonsense, such as a
  REFUND with a zip code?
- How do you represent errors so parsing code doesn't need to know the output
  text format?

---

### Stage 2: Rates, gift cards and credit cards

**Goal.** Apply `RATE`, `GIFT` and `CARD`, and answer `GIFT_BALANCE` and
`CARD_BALANCE`.

**Files.**

| Action | File               | What goes in it                                                         |
| ------ | ------------------ | ----------------------------------------------------------------------- |
| create | `src/funding.rs`   | Gift cards, credit cards, and what they have in common.                 |
| create | `src/processor.rs` | The state (rates, customers, cards) and applying `RATE`, `GIFT`, `CARD`. |
| create | `src/report.rs`    | Query output text: `GIFT_BALANCE` and `CARD_BALANCE` for now.           |
| edit   | `src/lib.rs`       | `mod funding; mod processor; mod report;`; `process` applies each event and collects output. |

**Rules.**

| Event          | Effect                                          | Errors, in order                                                                                 |
| -------------- | ----------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| `RATE`         | Sets the zip's rate, replacing any earlier one. | none                                                                                             |
| `GIFT`         | Adds a gift card with `balance = amount`.       | `duplicate_id <gift_id>`; then `already_expired <gift_id> <expires_at>` if `expires_at <= timestamp` |
| `CARD`         | Adds a credit card with `owed = 0`.             | `duplicate_id <card_id>`                                                                         |
| `GIFT_BALANCE` | Outputs the gift card.                          | `unknown_gift <gift_id>`                                                                         |
| `CARD_BALANCE` | Outputs the credit card.                        | `unknown_card <card_id>`                                                                         |

- A gift card is **usable** while `timestamp < expires_at`. After that, its
  balance stays but can't be spent.
- A credit card can pay up to `limit - owed`.
- A customer **exists** after their first successful GIFT or CARD.
- Gift card, credit card and purchase ids are separate namespaces: a gift card
  and a credit card can both be called `x`.

**Example.**

```text
line  input                                   output
1     0,RATE,94103,300
2     1,GIFT,alice,g1,2000,50
3     1,GIFT,alice,g2,1500,20
4     2,CARD,alice,visa,50000
5     5,GIFT,bob,g1,100,60                    5: error duplicate_id g1
6     6,GIFT,dave,g9,100,6                    6: error already_expired g9 6
7     7,GIFT_BALANCE,g2                       7: gift g2 balance=1500 expires_at=20
8     7,CARD_BALANCE,visa                     8: card visa owed=0 available=50000
9     7,GIFT_BALANCE,g9                       9: error unknown_gift g9
```

**Design questions.**

- Gift cards and credit cards both answer "how much can you pay at time `t`?".
  Would a shared trait help? What would a generic function over it do?
- Do cards live inside a customer, or in maps keyed by card id? What does each
  choice make easy or hard?

---

### Stage 3: Purchases

**Goal.** Apply `BUY` and answer `PURCHASE_INFO`.

**Files.**

| Action | File               | What goes in it                                                     |
| ------ | ------------------ | ------------------------------------------------------------------- |
| create | `src/purchase.rs`  | The purchase record, and splitting an amount between gift cards and a card. |
| edit   | `src/processor.rs` | Store purchases and apply `BUY`.                                    |
| edit   | `src/report.rs`    | Answer `PURCHASE_INFO`.                                             |
| edit   | `src/lib.rs`       | `mod purchase;`                                                     |

**Errors**, checked in this order:

1. `duplicate_id <purchase_id>`: the id is taken. A failed BUY doesn't take
   its id.
2. `unknown_customer <customer>`
3. `unknown_zip <zip>`: no RATE has set this zip yet.
4. `unknown_card <card_id>`: for `card:` and `split:`, the card doesn't exist
   **or belongs to another customer**.
5. `insufficient_funds <needed> <available>`: see the table below.

**Which gift cards pay.** For `gift` and `split`, use the customer's gift cards
that are usable now and have a balance above 0. Spend them earliest
`expires_at` first; on a tie, smaller id first. Empty each card before moving
to the next.

**How the amount is split.**

| Method       | Gift cards pay              | Card pays (`card_base`) | Fails when                               | `needed` / `available`                   |
| ------------ | --------------------------- | ----------------------- | ---------------------------------------- | ---------------------------------------- |
| `gift`       | `amount`                    | 0                       | usable gift total < `amount`             | `amount` / usable gift total             |
| `card:<id>`  | 0                           | `amount`                | `card_base + surcharge` > card available | `card_base + surcharge` / card available |
| `split:<id>` | `min(amount, usable gifts)` | `amount - gift part`    | same as `card:`                          | same as `card:`                          |

**Charging the card.**

- `surcharge = surcharge(card_base, rate)`, using the zip's rate **at the
  time of the purchase**. Later RATE events don't change it.
- The card's `owed` goes up by `card_base + surcharge`.
- If `card_base` is 0 (gift cards covered a `split` in full), the card isn't
  charged.

**Example.**

```text
line  input                                   output
1     0,RATE,94103,300
2     1,GIFT,alice,g1,2000,50
3     1,GIFT,alice,g2,1500,20
4     2,CARD,alice,visa,50000
5     10,BUY,p1,alice,94103,3000,gift
6     11,BUY,p2,alice,94103,5000,split:visa
7     12,BUY,p3,alice,94103,100,gift          7: error insufficient_funds 100 0
8     12,PURCHASE_INFO,p1                     8: purchase p1 amount=3000 gifts=g2:1500,g1:1500 card=- surcharge=0 refunded=0
9     12,PURCHASE_INFO,p2                     9: purchase p2 amount=5000 gifts=g1:500 card=visa:4500 surcharge=135 refunded=0
10    12,CARD_BALANCE,visa                    10: card visa owed=4635 available=45365
```

- p1 spends g2 first (expires at 20, before g1 at 50): g2 1500, g1 1500.
- p2 uses the 500 left on g1. visa pays 4500 + 3% surcharge 135 = 4635.
- p3 fails: both gift cards are empty.

**Design questions.**

- You need to find the usable gift cards, then lower their balances. Can you
  hold references into a collection while you change it? If not, how do you
  split the work into two steps?
- How do you make sure a failed BUY changes nothing? Check everything first,
  then apply? Or build the change and commit it at the end?
- What must a purchase record so a later refund can return money to the right
  places?

---

### Stage 4: Refunds

**Goal.** Apply `REFUND`: return money from a purchase, in one refund or
several.

**Files.**

| Action | File               | What goes in it                                                 |
| ------ | ------------------ | --------------------------------------------------------------- |
| edit   | `src/purchase.rs`  | Splitting a refund back across the card and the gift cards.     |
| edit   | `src/processor.rs` | Apply `REFUND`, and keep a running total of forfeited money.    |

**Errors**, checked in this order:

1. `unknown_purchase <purchase_id>`
2. `refund_too_large <requested> <refundable>`, where
   `refundable = purchase amount - total refunded so far`.

**Where refunded money goes.** Across all refunds of a purchase, money goes
back in this fixed order:

1. The credit card, up to `card_base`.
2. Then the gift cards, in **reverse** of the order they were spent, each up to
   what was taken from it.

Example: `card_base = 4500` and 500 was taken from g1. The first 4500 refunded
go to the card; the next 500 go to g1. So a refund of 1999 then one of 2601
gives: card 1999; then card 2501 and g1 100.

**Returning money to the card.** `owed` goes down by the card part **plus**
its share of the surcharge. Compute the share from running totals, so rounding
never loses a cent:

```text
card_refunded  = min(total refunded, card_base)
surcharge back = surcharge(card_refunded after, rate) - surcharge(card_refunded before, rate)
```

`rate` is the rate stored with the purchase. After a full refund, the whole
surcharge has come back.

**Returning money to a gift card.** If the card is still usable at the
refund's timestamp, its balance goes up. If it has expired, the money is
**forfeited**: add it to a running forfeited total and change no balance.

**Example.** Lines 1–6 are the same as in Stage 3.

```text
line  input                                   output
1     0,RATE,94103,300
2     1,GIFT,alice,g1,2000,50
3     1,GIFT,alice,g2,1500,20
4     2,CARD,alice,visa,50000
5     10,BUY,p1,alice,94103,3000,gift
6     11,BUY,p2,alice,94103,5000,split:visa
7     20,REFUND,p2,1999
8     20,CARD_BALANCE,visa                    8: card visa owed=2577 available=47423
9     21,REFUND,p2,2601
10    21,CARD_BALANCE,visa                    10: card visa owed=0 available=50000
11    25,REFUND,p1,2000
12    25,GIFT_BALANCE,g1                      12: gift g1 balance=1600 expires_at=50
13    25,GIFT_BALANCE,g2                      13: gift g2 balance=0 expires_at=20
14    26,REFUND,p1,1001                       14: error refund_too_large 1001 1000
```

| Line | Card part | Surcharge back | Gift part                                       |
| ---- | --------- | -------------- | ----------------------------------------------- |
| 7    | 1999      | 59 − 0 = 59    | none                                            |
| 9    | 2501      | 135 − 59 = 76  | 100 to g1                                       |
| 11   | none      | none           | 1500 to g1, 500 to g2 (expired, so forfeited)   |

**Design questions.**

- How little can a purchase store to track refunds? (One number is enough.)
- Which parts of a refund can be computed by functions that change nothing, so
  the code that changes state stays small?

---

### Stage 5: Time order and reports

**Goal.** Handle events that arrive out of order, and answer `STATEMENT`,
`SURCHARGES`, `TOP` and `BREAKAGE`.

**Files.**

| Action | File            | What goes in it                                                               |
| ------ | --------------- | ----------------------------------------------------------------------------- |
| edit   | `src/lib.rs`    | In `process`: sort events by timestamp before applying, sort output by line number. |
| edit   | `src/report.rs` | Answer `STATEMENT`, `SURCHARGES`, `TOP` and `BREAKAGE`.                       |

Final layout:

```text
src/
├── lib.rs         pub fn process; mod declarations
├── main.rs        playground
├── error.rs       Stage 1
├── event.rs       Stage 1
├── funding.rs     Stage 2
├── processor.rs   Stages 2-4
├── purchase.rs    Stages 3-4
└── report.rs      Stages 2, 3, 5
```

**Time order.**

1. After parsing, sort events by timestamp. Equal timestamps keep their input
   order (use a stable sort). Then apply them in that order.
2. A query sees every event sorted before it. A query with timestamp 9 at the
   end of the input shows the state at time 9.
3. Output is still sorted by **input line number**.

**Definitions, per purchase.**

- **Net spend** = `amount - total refunded`.
- **Net surcharge** = `surcharge - surcharge(card_refunded, rate)`. It is 0
  after a full refund.

**Reports.**

| Query              | Reports                                                                                                                        | Error                         |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------ | ----------------------------- |
| `STATEMENT,<cust>` | Total net spend, total net surcharge, and the customer's purchase ids sorted by `(timestamp, id)`.                             | `unknown_customer <customer>` |
| `SURCHARGES`       | Total net surcharge per zip, for each zip with at least one purchase, sorted by zip.                                           | none                          |
| `TOP,<n>`          | Customers by total net spend, largest first, ties by name A–Z, at most `n`. Customers with no purchases count, at 0.           | none                          |
| `BREAKAGE`         | Gift card money that will never be spent: balances of gift cards with `expires_at <= timestamp`, plus all forfeited refunds so far. | none                          |

**Example.** Line 14 is out of order: bob's card is created at time 2.

```text
line  input                                   output
1     0,RATE,94103,300
2     0,RATE,73301,0
3     1,GIFT,alice,g1,2000,50
4     3,GIFT,bob,g3,1000,10
5     12,BUY,p3,bob,94103,2000,card:amex
6     16,BUY,p7,bob,73301,7000,split:amex
7     10,BUY,p1,alice,94103,1500,gift
8     30,STATEMENT,bob                        8: statement bob spend=9000 surcharge=60 purchases=p3,p7
9     30,TOP,5                                9: top bob=9000 alice=1500
10    30,SURCHARGES                           10: surcharges 73301=0 94103=60
11    30,BREAKAGE                             11: breakage 1000
12    9,BREAKAGE                              12: breakage 0
13    12,CARD_BALANCE,amex                    13: card amex owed=2060 available=7940
14    2,CARD,bob,amex,10000
```

- At time 16, bob's g3 has expired, so p7 is paid fully by amex (zip 73301
  has rate 0).
- At time 30, g3's 1000 counts as breakage. At time 9 it doesn't yet.
- Line 13 runs after p3: both have timestamp 12, and p3 comes first in the
  input.

**Design questions.**

- Can a statement borrow purchases from the processor instead of copying
  them? What lifetime does it need, and what does that stop the caller from
  doing?
- Which types and functions should be `pub`, and which are private details?

---

## 3. Reference

### 3.1 Output text

Every output line is `<line number>: <text>`, sorted by line number.

| Source          | Text                                                                                                       |
| --------------- | ---------------------------------------------------------------------------------------------------------- |
| any error       | `error <code> <args>`, args separated by one space                                                         |
| `GIFT_BALANCE`  | `gift <id> balance=<balance> expires_at=<expires_at>`                                                      |
| `CARD_BALANCE`  | `card <id> owed=<owed> available=<limit - owed>`                                                           |
| `PURCHASE_INFO` | `purchase <id> amount=<amount> gifts=<draws> card=<card> surcharge=<surcharge> refunded=<total refunded>` |
| `STATEMENT`     | `statement <customer> spend=<net spend> surcharge=<net surcharge> purchases=<ids>`                         |
| `SURCHARGES`    | `surcharges <zip>=<net surcharge> ...`                                                                     |
| `TOP`           | `top <customer>=<net spend> ...`                                                                           |
| `BREAKAGE`      | `breakage <cents>`                                                                                         |

Lists. An empty list is written as `-`.

| Field               | Format                                                    | Example                 |
| ------------------- | --------------------------------------------------------- | ----------------------- |
| `gifts=`            | `gift_id:cents` in the order spent, joined by `,`         | `gifts=g2:1500,g1:1500` |
| `card=`             | `card_id:card_base`, or `-` if the card paid nothing      | `card=visa:4500`        |
| `purchases=`        | ids joined by `,`                                         | `purchases=p1,p2`       |
| `surcharges`, `top` | `key=value` pairs joined by one space                     | `top bob=9000 alice=1500` |

### 3.2 Error codes

| Code                 | Args                  | Stage |
| -------------------- | --------------------- | ----- |
| `unknown_event_type` | `type` (may be empty) | 1     |
| `wrong_field_count`  | `type expected found` | 1     |
| `bad_number`         | `text`                | 1     |
| `bad_method`         | `text`                | 1     |
| `zero_amount`        | none                  | 1     |
| `rate_too_high`      | `bps`                 | 1     |
| `duplicate_id`       | `id`                  | 2, 3  |
| `already_expired`    | `gift_id expires_at`  | 2     |
| `unknown_gift`       | `gift_id`             | 2     |
| `unknown_card`       | `card_id`             | 2, 3  |
| `unknown_customer`   | `customer`            | 3, 5  |
| `unknown_zip`        | `zip`                 | 3     |
| `insufficient_funds` | `needed available`    | 3     |
| `unknown_purchase`   | `purchase_id`         | 3, 4  |
| `refund_too_large`   | `requested refundable` | 4    |

### 3.3 Useful tools

| Tool                                | What it does                                                          | Example                                                   |
| ----------------------------------- | --------------------------------------------------------------------- | --------------------------------------------------------- |
| `s.split(',')`                      | Splits on every `,`. Empty fields are kept.                           | `"a,,b".split(',')` gives `"a"`, `""`, `"b"`              |
| `.map(str::trim)`                   | Trims each item.                                                      | `line.split(',').map(str::trim).collect::<Vec<_>>()`      |
| `s.split_once(':')`                 | `Some((before, after))` at the first `:`, or `None`.                  | `"card:visa".split_once(':')` is `Some(("card", "visa"))` |
| `v.get(i)`                          | `Option<&T>`: the item, or `None` if out of range.                    | `fields.get(1).copied().unwrap_or("")`                    |
| `opt.ok_or_else(\|\| err)`          | `Some(x)` → `Ok(x)`; `None` → `Err(err)`.                             | `map.get(id).ok_or_else(\|\| ...)`                        |
| `v.join(",")`                       | Joins a `Vec<String>` with a separator.                               | `ids.join(",")`                                           |
| `impl fmt::Display for T`           | Lets `{}` and `.to_string()` print `T`.                               | `write!(f, "error unknown_zip {zip}")`                    |
| `.filter`, `.map`, `.sum`           | Keep some items, change each, add them up.                            | `cards.iter().filter(...).map(...).sum::<u64>()`          |
| `.filter_map`, `.take(n)`, `.rev()` | Keep the `Some` values; stop after `n`; go backwards.                 | `draws.iter().rev()`                                      |
| `.zip(other)`                       | Pairs up items from two iterators.                                    | `a.iter().zip(b.iter())`                                  |
| `v.sort_by_key(\|x\| k)`            | **Stable** sort: equal keys keep their order.                         | `events.sort_by_key(\|(_, e)\| e.ts)`                     |
| `v.sort_by(\|a, b\| ...)`           | Sort with your own comparison. Tuples compare field by field.         | `(a.ts, &a.id).cmp(&(b.ts, &b.id))`                       |
| `ord1.then(ord2)`                   | Uses `ord2` only when `ord1` is `Equal`. `b.cmp(&a)` sorts largest first. | `b.1.cmp(&a.1).then(a.0.cmp(b.0))`                    |
| `map.entry(k).or_insert(0)`         | `&mut` to the value, inserting `0` first if missing.                  | `*totals.entry(zip).or_insert(0) += fee;`                 |

---

## 4. Checking your work

The tests in `tests/` call only `process`, so they work with any design. Run
them when a stage is done:

| After stage | Command                                    |
| ----------- | ------------------------------------------ |
| 2           | `cargo test --test stage2_parse_and_setup` |
| 3           | `cargo test --test stage3_buy`             |
| 4           | `cargo test --test stage4_refund`          |
| 5           | `cargo test --test stage5_reports`         |

- Stage 1 has no test file. Its rules are tested in Stage 2, since a valid line
  produces no output until it's applied. Stage 2 tests also check
  `unknown_purchase` and `unknown_customer` for `PURCHASE_INFO` and
  `STATEMENT`.
- The tests don't compile until `src/lib.rs` has `pub fn process`.
- The old bank exercise is in `archive/`.

---

## 5. Follow-up questions (for discussion)

1. **Idempotency.** A client retries and sends the same REFUND twice. How do
   you detect the duplicate?
2. **Holds.** Real card payments first *authorize* (hold credit) and later
   *capture* it. What new events and states do you need?
3. **Chargebacks.** A customer disputes a card charge with their bank. How is
   a chargeback different from a refund, and who pays the surcharge?
4. **Scale.** Events for millions of customers come from many servers. How do
   you split the work so each customer's events still apply in order?
5. **Late events.** Here you see every event before you start. In a live
   stream, an event can arrive after later ones are applied. Do you replay,
   reject, or apply it out of order? What breaks in each case?
