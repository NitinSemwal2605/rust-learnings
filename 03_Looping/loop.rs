fn main() {
    let mut count = 0;
    println!("Printing a few numbers :");

    loop {
        count += 1;
        println!("{}", count);

        if count == 5 {
            break;
        }
    }
    println!("It's Over !!")
}
