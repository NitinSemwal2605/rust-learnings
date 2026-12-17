// Topic 4.1: Ownership and Functions + Returning Ownership
// Real-life analogy: Mailing a package vs. sharing a pin code vs. getting a receipt back.

fn main() {
    // --- 1. Passing Heap Data Moves Ownership ---
    let parcel = String::from("Laptop Order #889");
    ship_parcel(parcel);
    // println!("{parcel}"); // Error! `parcel` was moved into `ship_parcel` and dropped there.

    // --- 2. Passing Stack Data Copies It ---
    let order_id = 889;
    log_order_id(order_id);
    println!("Order ID is still usable in main: #{order_id}");

    // --- 3. Returning Ownership From Functions ---
    let empty_bag = issue_shopping_bag();
    let packed_bag = pack_groceries(empty_bag); // `empty_bag` moves in, `packed_bag` moves out.
    println!("Customer leaves store with: {packed_bag}");
}

fn ship_parcel(item: String) {
    println!("Courier picked up and delivered: {item}");
} // `item` goes out of scope and is dropped here.

fn log_order_id(id: i32) {
    println!("Logged order ID: #{id}");
} // `id` is a Copy type, so the caller's `order_id` is unaffected.

fn issue_shopping_bag() -> String {
    String::from("Reusable Bag") // Ownership moves out to the caller.
}

fn pack_groceries(mut bag: String) -> String {
    bag.push_str(" (Apples, Milk, Bread)");
    bag // Return updated bag, transferring ownership back to `main`.
}
