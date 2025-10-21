use super::super::{Record, errors::ParserError, parser::Parser};

/// Text Parser implementing the Parser trait
pub struct TextParser;

impl Parser for TextParser {
    fn parse(&self, input: &str) -> Result<Vec<Record>, ParserError> {
        let mut records = Vec::new();

        // Check for empty input
        if input.trim().is_empty() {
            return Err(ParserError::EmptyFile);
        }

        for (i, line) in input.lines().enumerate() {
            let line = line.trim();

            // Skip empty lines
            if line.is_empty() {
                continue;
            }

            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() != 3 {
                return Err(ParserError::InvalidFormat(format!(
                    "Line {} does not have 3 fields",
                    i + 1
                )));
            }

            let id = parts[0]
                .parse::<u32>()
                .map_err(|_| ParserError::InvalidFormat(format!("Invalid id on line {}", i + 1)))?;
            let name = parts[1].to_string();
            let value = parts[2].parse::<i32>().map_err(|_| {
                ParserError::InvalidFormat(format!("Invalid value on line {}", i + 1))
            })?;

            records.push(Record { id, name, value });
        }
        Ok(records)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::libs::{Record, errors::ParserError};

    #[test]
    fn test_text_parser_valid() {
        let input = "1 Alpha 10\n2 Beta 20";
        let parser = TextParser;
        let records = parser.parse(input).unwrap();
        assert_eq!(
            records,
            vec![
                Record {
                    id: 1,
                    name: "Alpha".into(),
                    value: 10
                },
                Record {
                    id: 2,
                    name: "Beta".into(),
                    value: 20
                }
            ]
        );
    }

    #[test]
    fn test_text_parser_empty_file() {
        let parser = TextParser;
        let err = parser.parse("").unwrap_err();
        assert!(matches!(err, ParserError::EmptyFile));
    }

    #[test]
    fn test_text_parser_invalid_format() {
        let input = "1 Alpha\n2 Beta 20"; // Line 1 missing value
        let parser = TextParser;
        let err = parser.parse(input).unwrap_err();
        assert!(matches!(err, ParserError::InvalidFormat(_)));
    }
}
