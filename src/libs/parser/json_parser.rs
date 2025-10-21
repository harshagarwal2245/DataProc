use super::super::{Record, errors::ParserError, parser::Parser};
use serde::Deserialize;

/// Internal struct to deserialize JSON
#[derive(Debug, Deserialize)]
struct JsonRecord {
    id: u32,
    name: String,
    value: i32,
}

/// JSON Parser implementing the Parser trait
pub struct JsonParser;

impl Parser for JsonParser {
    fn parse(&self, input: &str) -> Result<Vec<Record>, ParserError> {
        // Check for empty input
        if input.trim().is_empty() {
            return Err(ParserError::EmptyFile);
        }

        // Deserialize JSON array
        let json_records: Vec<JsonRecord> = serde_json::from_str(input)
            .map_err(|e| ParserError::InvalidFormat(format!("JSON parse error: {}", e)))?;

        // Map to common Record struct
        let records = json_records
            .into_iter()
            .map(|r| Record {
                id: r.id,
                name: r.name,
                value: r.value,
            })
            .collect();

        Ok(records)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::libs::{Record, errors::ParserError};

    #[test]
    fn test_json_parser_valid() {
        let input = r#"[{"id":1,"name":"Alpha","value":10},{"id":2,"name":"Beta","value":20}]"#;
        let parser = JsonParser;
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
    fn test_json_parser_empty_file() {
        let parser = JsonParser;
        let err = parser.parse("").unwrap_err();
        assert!(matches!(err, ParserError::EmptyFile));
    }

    #[test]
    fn test_json_parser_invalid_format() {
        let input = r#"{"id":1,"name":"Alpha","value":10}"#; // Not an array
        let parser = JsonParser;
        let err = parser.parse(input).unwrap_err();
        assert!(matches!(err, ParserError::InvalidFormat(_)));
    }
}
