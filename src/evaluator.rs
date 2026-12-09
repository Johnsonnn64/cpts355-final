use crate::ast::{ComparisonOp, Columns, Literal, SelectQuery};
use crate::table::Table;

#[derive(Debug, Clone, PartialEq)]
pub struct QueryResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// Execute a parsed SELECT query against an already loaded table.
pub fn execute(query: &SelectQuery, table: &Table) -> Result<QueryResult, String> {
    // Resolve and validate every projected column before scanning rows.
    let (result_columns, projection_indices) = match &query.columns {
        Columns::All => (table.columns.clone(), (0..table.columns.len()).collect()),
        Columns::Named(names) => {
            if names.is_empty() {
                return Err("SELECT must contain at least one column.".into());
            }

            let mut indices = Vec::with_capacity(names.len());
            for name in names {
                let index = table
                    .column_index(name)
                    .ok_or_else(|| format!("Unknown column in SELECT: {name:?}."))?;
                indices.push(index);
            }
            (names.clone(), indices)
        }
    };

 // Validate the WHERE column even when the table contains no rows.
    let condition_index = match &query.condition {
        Some(condition) => Some(
            table
                .column_index(&condition.column)
                .ok_or_else(|| format!("Unknown column in WHERE: {:?}.", condition.column))?,
        ),
        None => None,
    };

    let mut result_rows = Vec::new();

    for (row_number, row) in table.rows.iter().enumerate() {
        let matches = match (&query.condition, condition_index) {
            (Some(condition), Some(column_index)) => {
                let cell = row.get(column_index).ok_or_else(|| {
                    format!(
                        "Row {} does not contain the WHERE column {:?}.",
                        row_number + 1,
                        condition.column
                    )
                })?;
                compare_cell(cell, &condition.value, &condition.operator).map_err(|error| {
                    format!(
                        "Invalid value in row {} for WHERE column {:?}: {error}",
                        row_number + 1,
                        condition.column
                    )
                })?
            }
            _ => true,
        };

        if matches {
            let mut projected_row = Vec::with_capacity(projection_indices.len());
            for (&column_index, column_name) in
                projection_indices.iter().zip(result_columns.iter())
            {
                let cell = row.get(column_index).ok_or_else(|| {
                    format!(
                        "Row {} does not contain the selected column {:?}.",
                        row_number + 1,
                        column_name
                    )
                })?;
                projected_row.push(cell.clone());
            }
            result_rows.push(projected_row);
        }
    }

    Ok(QueryResult {
        columns: result_columns,
        rows: result_rows,
    })
}

/// Compare one table cell with a parsed SQL literal.
fn compare_cell(
    cell: &str,
    literal: &Literal,
    operator: &ComparisonOp,
) -> Result<bool, String> {
    match literal {
        Literal::Number(number) => {
            if !number.is_finite() {
                return Err("numeric literal must be finite".into());
            }

            let value = cell
                .parse::<f64>()
                .map_err(|_| format!("{cell:?} is not a valid number"))?;
            if !value.is_finite() {
                return Err(format!("{cell:?} is not a finite number"));
            }

            Ok(apply_comparison(value, *number, operator))
        }
        Literal::Text(text) => Ok(apply_comparison(cell, text.as_str(), operator)),
    }
}

/// Apply the requested comparison operator to two values of the same type.
fn apply_comparison<T: PartialOrd + PartialEq>(
    left: T,
    right: T,
    operator: &ComparisonOp,
) -> bool {
    match operator {
        ComparisonOp::Equal => left == right,
        ComparisonOp::NotEqual => left != right,
        ComparisonOp::LessThan => left < right,
        ComparisonOp::GreaterThan => left > right,
        ComparisonOp::LessEqual => left <= right,
        ComparisonOp::GreaterEqual => left >= right,
    }
}
