use super::errors::ParserError;
use std::fs::File;
use std::io::{self, Read};

/// Reads the contents of a file into a String
pub fn read_file(path: &str) -> Result<String, ParserError> {
    let mut file = File::open(path).map_err(ParserError::IoError)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)
        .map_err(ParserError::IoError)?;

    if contents.trim().is_empty() {
        return Err(ParserError::EmptyFile);
    }

    Ok(contents)
}
