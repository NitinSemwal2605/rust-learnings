fn main() {
    let numbers = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let mut product = 1;

    for number in 1..=10 {
        product = number * number
    }

    println!("The product of square of numbers from 1 to 10: {}", product);
}
