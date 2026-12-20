
use csv::ReaderBuilder;
use serde::{Deserialize, Serialize};
use serde_json::to_string_pretty;
use std::env;
use std::fs::File;

// Represents an individual CSV record.
#[derive(Debug, Serialize, Deserialize)]
struct Record {
    name: String,
    email: String,
    age: u32,
}

fn main() {
    // Collect command-line arguments.
    let args: Vec<String> = env::args().collect();

    // Validate the number of arguments.
    if args.len() != 3 {
        eprintln!(
            "Usage: {} <input.csv> <output.json>",
            args[0]
        );
        return;
    }

    // Retrieve input and output file paths.
    let input_path = &args[1];
    let output_path = &args[2];

    // Open the input CSV file.
    let file = File::open(input_path)
        .expect("❌ Failed to open CSV file");

    // Create a CSV reader.
    let mut reader = ReaderBuilder::new()
        .from_reader(file);

    // Create a vector to store the records.
    let mut records: Vec<Record> = Vec::new();

    // Deserialize each CSV row into a Record.
    for result in reader.deserialize::<Record>() {
        let record = result
            .expect("❌ Failed to parse a row");

        records.push(record);
    }

    // Serialize the records into formatted JSON.
    let json = to_string_pretty(&records)
        .expect("❌ Failed to serialize JSON");

    // Write the JSON to the output file.
    std::fs::write(output_path, json)
        .expect("❌ Failed to write JSON");

    // Display the conversion results.
    println!("================================");
    println!("     CSV to JSON Converter");
    println!("================================");

    println!("📂 Input file: {}", input_path);
    println!("📄 Output file: {}", output_path);
    println!("📊 Records converted: {}", records.len());
    println!("✅ Conversion completed successfully!");
}
