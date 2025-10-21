use super::super::{Record, errors::ParserError, parser::Parser};

pub struct CsvParser;

impl Parser for CsvParser {
    fn parse(&self, input: &str) -> Result<Vec<Record>, ParserError> {
        let mut lines = input.lines();

        let header = lines.next().ok_or(ParserError::EmptyFile)?;

        if header.trim().is_empty() {
            return Err(ParserError::EmptyFile);
        }

        let mut records = Vec::new();

        for (i, line) in lines.enumerate() {
            let parts: Vec<&str> = line.split(",").map(|s| s.trim()).collect();

            if parts.len() != 3 {
                return Err(ParserError::InvalidFormat(format!(
                    "line {} does not have  columns",
                    { i + 2 }
                )));
            }

            let id = parts[0]
                .parse::<u32>()
                .map_err(|_| ParserError::InvalidFormat(format!("Invalid id on line {}", i + 2)))?;
            let name = parts[1].to_string();
            let value = parts[2].parse::<i32>().map_err(|_| {
                ParserError::InvalidFormat(format!("Invalid value on line {}", i + 2))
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
    fn test_csv_parser_valid() {
        let input = "id,name,value\n1,Alpha,10\n2,Beta,20";
        let parser = CsvParser;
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
    fn test_csv_parser_empty_file() {
        let input = "";
        let parser = CsvParser;
        let err = parser.parse(input).unwrap_err();
        assert!(matches!(err, ParserError::EmptyFile));
    }

    #[test]
    fn test_csv_parser_invalid_format() {
        let input = "id,name,value\n1,Alpha\n2,Beta,20";
        let parser = CsvParser;
        let err = parser.parse(input).unwrap_err();
        assert!(matches!(err, ParserError::InvalidFormat(_)));
    }
}
