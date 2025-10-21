// ============================
// Expose modules for the crate
// ============================

pub mod errors;
pub mod parser;
pub mod processor;
pub mod utils;

// ============================
// Common structs used across modules
// ============================

/// Represents a single parsed record from any file format
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub id: u32,
    pub name: String,
    pub value: i32,
}
