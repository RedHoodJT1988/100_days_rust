
use rand::Rng;
use std::io::{self, Write};
use std::f64::consts::PI;

// ASCII art dimensions.
const WIDTH: usize = 80;
const HEIGHT: usize = 24;

// Characters ordered from darkest to lightest.
const CHARSET: &[u8] = b"@%#*+=-:. ";

// Convert a brightness value into an ASCII character.
fn map_brightness(value: f64) -> char {
    let value = value.clamp(0.0, 1.0);

    let index =
        (value * (CHARSET.len() - 1) as f64).round() as usize;

    CHARSET[index] as char
}

// Generate an ASCII wave pattern.
fn generate_ascii_wave() {
    println!("🎨 Generating ASCII wave pattern...\n");

    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let fx = x as f64 / WIDTH as f64 * 4.0 * PI;
            let fy = y as f64 / HEIGHT as f64 * 4.0 * PI;

            let brightness =
                (fx.sin() + fy.cos() + 2.0) / 4.0;

            print!("{}", map_brightness(brightness));
        }

        println!();
    }
}

// Generate random ASCII static.
fn generate_random_static() {
    println!("✨ Generating random static...\n");

    // Initialize the random number generator.
    let mut rng = rand::rng();

    for _ in 0..HEIGHT {
        for _ in 0..WIDTH {
            // Generate a random value between 0.0 and 1.0.
            let value: f64 = rng.random();

            print!("{}", map_brightness(value));
        }

        println!();
    }
}

// Application entry point.
fn main() {
    println!("================================");
    println!("      🎭 ASCII Art Generator");
    println!("================================");

    println!("1) Wave Pattern");
    println!("2) Random Static");

    print!("\nChoose a mode: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    match input.trim() {
        "1" => generate_ascii_wave(),
        "2" => generate_random_static(),
        _ => println!("❌ Invalid choice"),
    }
}
