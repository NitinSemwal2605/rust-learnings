fn main(){
    let mut sum: u32 = 0;

    let mut even_count: u32 = 0;
    let mut odd_count: u32 = 0;

    for number in 1..=50{
        
        // Stop when number reaches 40
        if number == 40 {
            break;
        }

        // Skip numbers divisible by 3
        if number % 3 == 0 {
            continue;
        }

        // Add to sum and count even/odd numbers
        sum += number;

        if number % 2 == 0 {
            even_count += 1;
        } else {
            odd_count += 1;
        }
    }

    // Display results
    println!("Sum of numbers (excluding multiples of 3 and stopping at 40): {}", sum);
    println!("Count of even numbers: {}", even_count);
    println!("Count of odd numbers: {}", odd_count);

    // Calculate and display average
    // We need to cast to float for division
    let average = sum as f64 / (even_count + odd_count) as f64;
    println!("Average of the numbers processed: {:.2}", average);
}