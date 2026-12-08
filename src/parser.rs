use crate::ast::SelectQuery;
use crate::lexer::Token;

pub fn parse(_tokens: &[Token]) -> Result<SelectQuery, String> {
    Err("SQL parsing is not implemented yet.".into())
}
