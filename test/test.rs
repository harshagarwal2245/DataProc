use dataproc::processor::Processor;
use dataproc::parser::{CsvParser, JsonParser, TextParser};
use dataproc::Record;
use std::fs::File;
use std::io::Write;
use tempfile::tempdir;

#[test]
fn test_csv_processor() {
    let dir = tempdir().unwrap();
    let file_path = dir.path().join("sample.csv");
    let mut file = File::create(&file_path).unwrap();
    writeln!(file, "id,name,value\n1,Alpha,10\n2,Beta,20").unwrap();

    let parser = CsvParser;
    let records = Processor::process(&parser, file_path.to_str().unwrap()).unwrap();

    assert_eq!(
        records,
        vec![
            Record { id: 1, name: "Alpha".into(), value: 10 },
            Record { id: 2, name: "Beta".into(), value: 20 }
        ]
    );
}

#[test]
fn test_json_processor() {
    let dir = tempdir().unwrap();
    let file_path = dir.path().join("sample.json");
    let mut file = File::create(&file_path).unwrap();
    writeln!(
        file,
        r#"[{{"id":1,"name":"Alpha","value":10}},{{"id":2,"name":"Beta","value":20}}]"#
    )
    .unwrap();

    let parser = JsonParser;
    let records = Processor::process(&parser, file_path.to_str().unwrap()).unwrap();

    assert_eq!(
        records,
        vec![
            Record { id: 1, name: "Alpha".into(), value: 10 },
            Record { id: 2, name: "Beta".into(), value: 20 }
        ]
    );
}

#[test]
fn test_text_processor() {
    let dir = tempdir().unwrap();
    let file_path = dir.path().join("sample.txt");
    let mut file = File::create(&file_path).unwrap();
    writeln!(file, "1 Alpha 10\n2 Beta 20").unwrap();

    let parser = TextParser;
    let records = Processor::process(&parser, file_path.to_str().unwrap()).unwrap();

    assert_eq!(
        records,
        vec![
            Record { id: 1, name: "Alpha".into(), value: 10 },
            Record { id: 2, name: "Beta".into(), value: 20 }
        ]
    );
}
