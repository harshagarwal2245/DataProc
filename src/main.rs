use std::io::{self, Write};
mod libs;

use libs::{
    errors::ProcessorError,
    parser::{Parser, csv_parser::CsvParser, json_parser::JsonParser, text_parser::TextParser},
    processor::Processor,
};

fn main() {
    println!("Welcome to Dataproc - modular data processor in Rust!\n");

    // Prompt user for file path
    print!("Enter file path: ");
    io::stdout().flush().unwrap();
    let mut file_path = String::new();
    io::stdin()
        .read_line(&mut file_path)
        .expect("Failed to read input");
    let file_path = file_path.trim();

    // Prompt user for file type
    print!("Enter file type (csv/json/text): ");
    io::stdout().flush().unwrap();
    let mut file_type = String::new();
    io::stdin()
        .read_line(&mut file_type)
        .expect("Failed to read input");
    let file_type = file_type.trim().to_lowercase();

    // Dispatch based on user choice
    let result = match file_type.as_str() {
        "csv" => {
            let parser = CsvParser;
            Processor::process(&parser, file_path)
        }
        "json" => {
            let parser = JsonParser;
            Processor::process(&parser, file_path)
        }
        "text" => {
            let parser = TextParser;
            Processor::process(&parser, file_path)
        }
        _ => {
            eprintln!("Unsupported file type: {}", file_type);
            return;
        }
    };

    // Handle result
    match result {
        Ok(records) => {
            println!("\nParsed Records:");
            for record in records {
                println!("{:?}", record);
            }
        }
        Err(e) => eprintln!("Error processing file: {:?}", e),
    }
}
