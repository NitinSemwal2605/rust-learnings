fn main() {
    let numbers = [1, 2, 3, 4, 5, 6];

    let mut product = 1;
    let mut i = 0;
    let n = numbers.len();

    while i < n {
        product *= numbers[i];
        i += 1;
    }

    println!("Product: {}", product);
}
