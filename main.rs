use std::collections::HashMap;

fn main() {
    println!("🦀 Hello, Rust!\n");

    // Ownership and borrowing demo
    let message = String::from("Hello, World!");
    print_message(&message);
    println!("Original: {}\n", message);

    // HashMap demo
    let mut scores: HashMap<&str, i32> = HashMap::new();
    scores.insert("Alice", 95);
    scores.insert("Bob", 87);
    scores.insert("Charlie", 92);

    println!("Scores:");
    for (name, score) in &scores {
        let grade = match score {
            90..=100 => "A",
            80..=89 => "B",
            70..=79 => "C",
            _ => "F",
        };
        println!("  {} : {} ({})", name, score, grade);
    }

    // Iterator demo
    let numbers: Vec<i32> = (1..=10).collect();
    let sum: i32 = numbers.iter().filter(|&&n| n % 2 == 0).sum();
    println!("\nSum of even numbers (1-10): {}", sum);
}

fn print_message(msg: &str) {
    println!("Borrowed: {}", msg);
}