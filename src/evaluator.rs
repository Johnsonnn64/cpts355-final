use crate::ast::SelectQuery;
use crate::table::Table;

#[derive(Debug, Clone, PartialEq)]
pub struct QueryResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

pub fn execute(_query: &SelectQuery, _table: &Table) -> Result<QueryResult, String> {
    Err("Query evaluation is not implemented yet.".into())
}
