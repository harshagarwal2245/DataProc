# DataProcessor

[![Build Status](https://img.shields.io/github/actions/workflow/status/harshagarwal2245/DataProc/ci.yml?branch=main)](https://github.com/harshagarwal2245/DataProc/actions)
[![Rust Version](https://img.shields.io/badge/rust-stable-blue)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)

**DataProcessor** is a modular data processing framework in Rust that demonstrates the use of **Strategy** and **Dependency Inversion** design patterns. It supports CSV, JSON, and plain text files, providing a unified interface to parse and process data files into structured `Record` objects.

---

## **Problem Statement**

Modern applications often need to process data from multiple file formats (CSV, JSON, plain text, etc.). Writing separate parsing logic for each format leads to **code duplication**, tight coupling, and difficulty in extending functionality.  

**DataProcessor** solves this by providing:  

- A **unified interface** to process multiple file formats.  
- A **modular architecture** that makes it easy to add new parsers without changing core processing logic.  
- **Robust error handling** for malformed or empty files.  
- A **tested and CI/CD-ready framework** suitable for integration into larger projects.  

---

## **Design Patterns used**

### **1. Strategy Pattern**
The **Strategy Pattern** is used to decouple the parsing algorithm from the processing workflow.  
- Parsers (`CsvParser`, `JsonParser`, `TextParser`) implement a common `Parser` trait.  
- `Processor` can use any parser without knowing the underlying implementation.  

**Benefit**: Easy to extend the framework by adding new parsers without modifying the core processing logic.

### **2. Dependency Inversion Principle**
High-level modules (e.g., `Processor`) **depend on abstractions** (`Parser` trait) rather than concrete implementations.  
- Ensures loose coupling and promotes testability and flexibility.  
- Parsers can evolve independently while Processor orchestrates the workflow generically.


---

## Architecture 
![dataproc Component Diagram](doc/componentdiag.png)
![dataproc Sequence Diagram](doc/sequencediag.png)
---

## **Features**

- Parse **CSV, JSON, and Text files** into a unified `Record` structure.  
- Robust **error handling** with custom `ParserError` and `ProcessorError`.  
- Modular architecture using Rust **modules and traits**.  
- Fully **unit tested** and **integration tested**.  
- Ready for **CI/CD pipelines** with GitHub Actions.  
- Easily extendable to support additional file formats.  

---

## Usage

### 1. Clone the repository
```bash
git clone https://github.com/yourusername/dataproc.git
cd dataproc
```

### 2. Build and run
```bash
cargo build --release
cargo run
```

### 3. Interactive CLI
 - For CSV file::
   ```bash
cargo run --release -- data/sample.csv csv

```
---
## Project Structure
```bash
dataproc/
├── Cargo.toml
├── README.md
├── src/
│   ├── main.rs
│   ├── lib.rs
|   ├── libs/
│       ├── errors.rs
│       ├── utils.rs
│       ├── processor.rs
│       └── parser/
│          ├── csv_parser.rs
│          ├── json_parser.rs
│          └── text_parser.rs
└── tests/
    └── integration_test.rs
```
