pub mod csv_parser;
pub mod json_parser;
pub mod text_parser;

use super::{Record, errors::ParserError};

pub trait Parser {
    fn parse(&self, input: &str) -> Result<Vec<Record>, ParserError>;
}
