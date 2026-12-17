// Topic 4.1: Scope, Move, Reassignment, Clone, and Copy
// Real-life analogy: Physical concert tickets, document photocopies, and sticky notes.

fn main() {
    // --- 1. Variable Scope & Heap Allocation (String) ---
    {
        let guest_name = String::from("Aarav"); // Allocated on the heap.
        println!("Guest checked in: {guest_name}");
    } // `guest_name` goes out of scope here -> Rust automatically frees its memory.

    // --- 2. Move (Transferring Ownership) ---
    // Think of `ticket_holder_1` as holding the only physical concert ticket.
    let ticket_holder_1 = String::from("VIP-PASS-101");
    let ticket_holder_2 = ticket_holder_1; // Ownership MOVES to `ticket_holder_2`.

    // println!("{ticket_holder_1}"); // Compile error! `ticket_holder_1` no longer owns the ticket.
    println!("Ticket now owned by holder 2: {ticket_holder_2}");

    // --- 3. Scope and Assignment (Replacing an Owned Value) ---
    let mut active_book = String::from("The Hobbit");
    println!("Started reading: {active_book}");
    active_book = String::from("The Rust Book"); // "The Hobbit" is dropped immediately!
    println!("Currently reading: {active_book}");

    // --- 4. Clone (Deep Copy on the Heap) ---
    // Like photocopying a signed contract: both people get their own independent copy.
    let original_contract = String::from("Lease Agreement #42");
    let backup_contract = original_contract.clone();
    println!("Original: {original_contract} | Backup: {backup_contract}");

    // --- 5. Copy (Stack-Only Types) ---
    // Primitives (integers, floats, bools, chars) live on the stack and implement `Copy`.
    // Like writing a hotel room number on two sticky notes: both remain valid.
    let room_number = 305;
    let spare_note_room = room_number;
    println!("Room: {room_number}, Spare note: {spare_note_room}");
}
