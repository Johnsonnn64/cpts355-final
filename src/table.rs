use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    pub name: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    pub fn column_index(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|column| column == name)
    }
}

pub fn load_table(directory: &Path, table_name: &str) -> Result<Table, String> {
    // Validate table name.
    if !is_valid_table_name(table_name) {
        return Err(format!("Invalid table name: {}", table_name));
    }
    // Construct file path.
    let file_path = directory.join(format!("{}.csv", table_name));

    // Open CSV file.
    let file = match std::fs::File::open(&file_path) {
        Ok(file) => file,
        Err(e) => return Err(format!("Failed to open file: {}", e)),
    };
    let mut reader = csv::Reader::from_reader(file);

    // Retrieve column headers.
    let headers = reader
        .headers()
        .map_err(|e| format!("Failed to read headers: {}", e))?
        .clone();

    // Check if the headers are empty.
    if headers.is_empty() {
        return Err("CSV file has no headers.".into());
    }

    // Check if an individual header is empty, or if there are duplicate headers.
    let mut seen = std::collections::HashSet::new();

    for header in headers.iter() {
        if header.trim().is_empty() {
            return Err("CSV file has an empty header.".into());
        }

        if !seen.insert(header) {
            return Err(format!("Duplicate header found: {}", header));
        }
    }

    // Retrieve rows.
    let mut rows = Vec::new();
    for result in reader.records() {
        let record = result.map_err(|e| format!("Failed to read record: {}", e))?;
        rows.push(record.iter().map(|s| s.to_string()).collect());
    }

    // Return Table.
    Ok(Table {
        name: table_name.to_string(),
        columns: headers.iter().map(|s| s.to_string()).collect(),
        rows,
    })
}

fn is_valid_table_name(name: &str) -> bool {
    // TODO

    let mut chars = name.chars();

    // retrieve the first character
    let first_char = match chars.next() {
        Some(c) => c,
        None => return false, // empty string is not a valid table name
    };

    // first character must be a letter or underscore
    if !first_char.is_ascii_alphabetic() && first_char != '_' {
        return false;
    }

    // all subsequent characters must be letters, digits, or underscores
    for c in chars {
        if !c.is_ascii_alphanumeric() && c != '_' {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper function to create a temporary CSV file for testing
    fn load_test_csv(contents: &str) -> Result<Table, String> {
        let directory = std::env::temp_dir().join(format!(
            "mini_sql_test_{:?}_{}",
            std::thread::current().id(),
            std::process::id()
        ));

        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("test.csv"), contents).unwrap();

        let result = load_table(&directory, "test");

        std::fs::remove_dir_all(&directory).unwrap();

        result
    }

    // Test case for loading a valid table
    #[test]
    fn test_load_valid_table() {
        let table = load_table(Path::new("data"), "students").unwrap();

        assert_eq!(table.name, "students");
        assert_eq!(table.columns, vec!["name", "major", "gpa"]);
        assert!(!table.rows.is_empty());

        for row in &table.rows {
            assert_eq!(row.len(), 3);
        }
    }

    // Test case for column index functionality
    #[test]
    fn test_column_index() {
        let table = load_table(Path::new("data"), "students").unwrap();

        assert_eq!(table.column_index("name"), Some(0));
        assert_eq!(table.column_index("major"), Some(1));
        assert_eq!(table.column_index("gpa"), Some(2));
        assert_eq!(table.column_index("unknown"), None);
    }

    // Test case for invalid table names
    #[test]
    fn test_invalid_table_name() {
        assert!(load_table(Path::new("data"), "../students").is_err());
        assert!(load_table(Path::new("data"), "").is_err());
        assert!(load_table(Path::new("data"), "123students").is_err());
    }

    // Test case for empty CSV file
    #[test]
    fn test_missing_file() {
        assert!(load_table(Path::new("data"), "nonexistent_table").is_err());
    }

    // Test case for empty CSV file
    #[test]
    fn test_empty_csv() {
        assert!(load_test_csv("").is_err());
    }

    // Test case for CSV file with empty header
    #[test]
    fn test_empty_header() {
        assert!(load_test_csv("id,,age\n1,Alice,20").is_err());
    }

    // Test case for CSV file with duplicate headers
    #[test]
    fn test_duplicate_headers() {
        assert!(load_test_csv("id,name,name\n1,Alice,Smith").is_err());
    }

    // Test case for CSV file with inconsistent rows
    #[test]
    fn test_inconsistent_rows() {
        assert!(load_test_csv("id,name\n1,Alice,20").is_err());
        assert!(load_test_csv("id,name\n1").is_err());
    }

    // Test case for CSV file with only headers and no rows
    #[test]
    fn test_header_only() {
        let table = load_test_csv("id,name,age").unwrap();

        assert_eq!(table.columns, vec!["id", "name", "age"]);
        assert!(table.rows.is_empty());
    }

    // Test case for CSV file with quoted values
    #[test]
    fn test_quoted_values() {
        let table = load_test_csv("id,name\n1,\"Smith, John\"").unwrap();

        assert_eq!(table.rows[0][1], "Smith, John");
    }
}
