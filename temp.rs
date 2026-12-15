fn iseven(num: i32) {
    if num % 2 == 0 {
        println!("Number is Even");
    } else {
        println!("Number is Odd");
    }
}

fn main() {
    println!("Hello, World!");

    let num: i32 = 12;
    iseven(num);
}
