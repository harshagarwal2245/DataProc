use std::io;
use thiserror::Error;

/// Errors that can occur during parsing a file
#[derive(Debug, Error)]
pub enum ParserError {
    #[error("I/O Error: {0}")]
    IoError(#[from] io::Error),

    #[error("Invalid file format: {0}")]
    InvalidFormat(String),

    #[error("Empty file")]
    EmptyFile,
}

/// Errors that can occur during processing
#[derive(Debug, Error)]
pub enum ProcessorError {
    #[error("Parser error: {0}")]
    Parse(#[from] ParserError),

    #[error("No data to process")]
    EmptyData,
}
