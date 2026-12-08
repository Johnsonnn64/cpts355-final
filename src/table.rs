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

pub fn load_table(_directory: &Path, _table_name: &str) -> Result<Table, String> {
    Err("CSV loading is not implemented yet.".into())
}
