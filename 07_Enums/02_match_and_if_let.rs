// Chapter 6.2 & 6.3: `match`, Catch-All (`other` / `_`), `if let`, and `let...else`

enum Payment {
    Cash,
    Upi(String),
    Card(u16), // Last 4 digits
}

fn process_payment(amount: u32, method: &Payment) {
    match method {
        Payment::Cash => println!("Paid ₹{amount} in Cash."),
        Payment::Upi(id) => println!("Paid ₹{amount} via UPI ({id})."),
        Payment::Card(last4) => println!("Paid ₹{amount} by Card ending in {last4}."),
    }
}

fn apply_cashback(voucher: Option<u32>) {
    let Some(amount) = voucher else {
        println!("No cashback voucher.");
        return;
    };
    println!("Cashback applied: ₹{amount}!");
}

fn main() {
    // 1. `match` on enum variants
    let pay = Payment::Upi(String::from("nitin@upi"));
    process_payment(500, &Payment::Cash);
    process_payment(1200, &pay);
    process_payment(3000, &Payment::Card(4821));

    // 2. Catch-all (`other`) and `_` placeholder
    let tx_count = 5;
    match tx_count {
        0 => println!("No transactions yet."),
        other => println!("Active user: {other} transactions."),
    }
    match tx_count {
        10 => println!("10th transaction bonus!"),
        other => (), // Ignore all other numbers
    }

    // 3. `if let` (when you only care about one pattern)
    let discount: Option<u32> = Some(150);
    if let Some(off) = discount {
        println!("Discount: ₹{off} off");
    } else {
        println!("No discount.");
    }

    // 4. `let...else` (happy path)
    apply_cashback(Some(100));
    apply_cashback(None);
}
