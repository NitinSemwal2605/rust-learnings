// Topic 4.2: References and Borrowing (&T and &mut T)
// Real-life analogy: Multiple people reading a restaurant menu, vs. one editor updating a shared shopping list.

fn main() {
    // --- 1. Immutable Borrowing (&T) ---
    // Multiple people can read the same menu at the same time without taking ownership of it.
    let menu = String::from("Espresso, Latte, Croissant");
    let reader_1 = &menu;
    let reader_2 = &menu;
    print_menu(reader_1);
    print_menu(reader_2);
    // `menu` is still owned by `main` and valid here!
    println!("Original menu still owned by cafe: {menu}");

    // --- 2. Mutable Borrowing (&mut T) ---
    // Only ONE person can edit the shared shopping cart at a time.
    let mut shopping_cart = String::from("Milk");
    add_item(&mut shopping_cart, "Eggs");
    add_item(&mut shopping_cart, "Coffee");
    println!("Final cart: {shopping_cart}");

    // --- 3. Mixing Immutable and Mutable Borrows (Scope Ends at Last Use) ---
    let mut bank_note = String::from("Balance: $100");
    let view_a = &bank_note;
    let view_b = &bank_note;
    println!("Read-only viewers see -> {view_a} | {view_b}");
    // `view_a` and `view_b` are never used after the line above, so their borrow ends!

    // Now we can safely take a mutable reference to update the note.
    let editor = &mut bank_note;
    editor.push_str(" (Verified)");
    println!("Updated note: {bank_note}");

    // --- 4. Dangling Reference Prevention ---
    // Returning `&String` to a local variable would fail to compile because the local String
    // is dropped when the function ends. Instead, return the owned `String` directly:
    let badge = create_visitor_badge("Maya");
    println!("Issued badge: {badge}");
}

fn print_menu(menu: &str) {
    println!("Reading menu -> {menu}");
}

fn add_item(cart: &mut String, item: &str) {
    cart.push_str(", ");
    cart.push_str(item);
}

fn create_visitor_badge(name: &str) -> String {
    format!("VISITOR-{name}")
}
