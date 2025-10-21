use super::{
    Record,
    errors::{ParserError, ProcessorError},
    parser::Parser,
    utils::read_file,
};

/// Generic Processor that works with any parser strategy
pub struct Processor;

impl Processor {
    /// Process a file using a given parser
    ///
    /// # Arguments
    /// * `parser` - Any parser implementing Parser
    /// * `file_path` - Path to the input file
    pub fn process<'a, P>(parser: &P, file_path: &str) -> Result<Vec<Record>, ProcessorError>
    where
        P: Parser,
    {
        // Read file contents
        let content = read_file(file_path)?;

        // Parse the content using the parser strategy
        let records = parser.parse(&content)?;

        if records.is_empty() {
            return Err(ProcessorError::EmptyData);
        }

        Ok(records)
    }
}
