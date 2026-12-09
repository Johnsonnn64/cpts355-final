//! Recursive-descent parser: turns the token stream from `crate::lexer`
//! into a single `SelectQuery` from `crate::ast`.

use crate::ast::{Columns, ComparisonOp, Condition, Literal, SelectQuery};
use crate::lexer::Token;

/// Parser state: the token slice plus how much of it has been consumed.
struct Parser<'a> {
    tokens: &'a [Token],
    position: usize,
}

impl<'a> Parser<'a> {
    /// The next token, or `None` once the input is exhausted.
    fn peek(&self) -> Option<&'a Token> {
        self.tokens.get(self.position)
    }

    /// Consume the current token.
    fn advance(&mut self) {
        self.position += 1;
    }

    /// Consume `expected`, or fail. `expected_as` is how the token is
    /// spelled in the error message (e.g. "SELECT" vs. debug "Select").
    fn expect(&mut self, expected: &Token, expected_as: &str) -> Result<(), String> {
        match self.peek() {
            Some(token) if token == expected => {
                self.advance();
                Ok(())
            }
            found => Err(format!("Expected {}, found {}.", expected_as, describe(found))),
        }
    }

    /// Consume an identifier, describing failures in terms of `expected`.
    fn parse_identifier(&mut self, expected: &str) -> Result<String, String> {
        match self.peek() {
            Some(Token::Identifier(name)) => {
                self.advance();
                Ok(name.clone())
            }
            found => Err(format!("Expected {}, found {}.", expected, describe(found))),
        }
    }

    /// `*` or a nonempty comma-separated list of column names.
    fn parse_columns(&mut self) -> Result<Columns, String> {
        if self.peek() == Some(&Token::Star) {
            // A lone `*`: an identifier after it is rejected later by the
            // FROM check, so mixed `*`/named lists fail naturally.
            self.advance();
            return Ok(Columns::All);
        }
        let mut names = vec![self.parse_identifier("a column name or '*' after SELECT")?];
        while self.peek() == Some(&Token::Comma) {
            self.advance();
            names.push(self.parse_identifier("a column name after ','")?);
        }
        Ok(Columns::Named(names))
    }

    /// `identifier comparison literal`; the leading WHERE was already consumed.
    fn parse_condition(&mut self) -> Result<Condition, String> {
        let column = self.parse_identifier("a column name after WHERE")?;
        let operator = match self.peek() {
            Some(Token::Equal) => ComparisonOp::Equal,
            Some(Token::NotEqual) => ComparisonOp::NotEqual,
            Some(Token::LessThan) => ComparisonOp::LessThan,
            Some(Token::GreaterThan) => ComparisonOp::GreaterThan,
            Some(Token::LessEqual) => ComparisonOp::LessEqual,
            Some(Token::GreaterEqual) => ComparisonOp::GreaterEqual,
            found => {
                return Err(format!(
                    "Expected a comparison operator (=, !=, <, >, <=, >=), found {}.",
                    describe(found)
                ));
            }
        };
        self.advance();
        let value = match self.peek() {
            Some(Token::Number(number)) => Literal::Number(*number),
            Some(Token::StringLiteral(text)) => Literal::Text(text.clone()),
            found => {
                return Err(format!(
                    "Expected a number or string literal, found {}.",
                    describe(found)
                ));
            }
        };
        // Consume the literal that was just read.
        self.advance();
        Ok(Condition {
            column,
            operator,
            value,
        })
    }

    /// SELECT columns FROM table [WHERE condition] [";"]
    fn parse_select(&mut self) -> Result<SelectQuery, String> {
        self.expect(&Token::Select, "SELECT")?;
        let columns = self.parse_columns()?;
        self.expect(&Token::From, "FROM")?;
        let table = self.parse_identifier("a table name after FROM")?;
        let condition = if self.peek() == Some(&Token::Where) {
            self.advance();
            Some(self.parse_condition()?)
        } else {
            None
        };
        // One optional trailing semicolon; anything else is rejected below.
        if self.peek() == Some(&Token::Semicolon) {
            self.advance();
        }
        if let Some(token) = self.peek() {
            return Err(format!("Unexpected token {:?} after end of query.", token));
        }
        Ok(SelectQuery {
            columns,
            table,
            condition,
        })
    }
}

/// Render a token for error messages; `None` means end of input.
fn describe(token: Option<&Token>) -> String {
    match token {
        Some(token) => format!("{:?}", token),
        None => "end of input".to_string(),
    }
}

/// Parse one complete SELECT statement from `tokens`.
pub fn parse(tokens: &[Token]) -> Result<SelectQuery, String> {
    Parser {
        tokens,
        position: 0,
    }
    .parse_select()
}

#[cfg(test)]
mod tests {
    use super::parse;
    use crate::ast::{Columns, ComparisonOp, Condition, Literal, SelectQuery};
    use crate::lexer::lex;

    /// Lex and parse in one step.
    fn parse_sql(sql: &str) -> Result<SelectQuery, String> {
        let tokens = lex(sql)?;
        parse(&tokens)
    }

    #[test]
    fn parses_select_star_with_semicolon() {
        let query = parse_sql("SELECT * FROM students;").unwrap();
        assert_eq!(
            query,
            SelectQuery {
                columns: Columns::All,
                table: "students".to_string(),
                condition: None,
            }
        );
    }

    #[test]
    fn parses_named_columns_without_semicolon() {
        let query = parse_sql("SELECT name, age FROM students").unwrap();
        assert_eq!(query.table, "students");
        assert_eq!(query.condition, None);
        assert_eq!(
            query.columns,
            Columns::Named(vec!["name".to_string(), "age".to_string()])
        );
    }

    #[test]
    fn allows_repeated_column_names() {
        let query = parse_sql("SELECT name, name FROM students").unwrap();
        assert_eq!(
            query.columns,
            Columns::Named(vec!["name".to_string(), "name".to_string()])
        );
    }

    #[test]
    fn parses_lowercase_keywords_and_string_literal() {
        let query = parse_sql("select name from students where major = 'CS'").unwrap();
        assert_eq!(
            query,
            SelectQuery {
                columns: Columns::Named(vec!["name".to_string()]),
                table: "students".to_string(),
                condition: Some(Condition {
                    column: "major".to_string(),
                    operator: ComparisonOp::Equal,
                    value: Literal::Text("CS".to_string()),
                }),
            }
        );
    }

    #[test]
    fn parses_float_literal_with_greater_equal() {
        let query = parse_sql("SELECT * FROM grades WHERE gpa >= 3.5").unwrap();
        let condition = query.condition.expect("expected a WHERE condition");
        assert_eq!(condition.column, "gpa");
        assert_eq!(condition.operator, ComparisonOp::GreaterEqual);
        assert_eq!(condition.value, Literal::Number(3.5));
    }

    #[test]
    fn parses_all_six_comparison_operators() {
        let cases = [
            ("=", ComparisonOp::Equal),
            ("!=", ComparisonOp::NotEqual),
            ("<", ComparisonOp::LessThan),
            (">", ComparisonOp::GreaterThan),
            ("<=", ComparisonOp::LessEqual),
            (">=", ComparisonOp::GreaterEqual),
        ];
        for (symbol, operator) in cases {
            let sql = format!("SELECT * FROM t WHERE a {} 1", symbol);
            let query = parse_sql(&sql).unwrap();
            let condition = query.condition.unwrap();
            assert_eq!(condition.column, "a");
            assert_eq!(condition.operator, operator);
            assert_eq!(condition.value, Literal::Number(1.0));
        }
    }

    #[test]
    fn rejects_empty_input() {
        assert_eq!(
            parse_sql(""),
            Err("Expected SELECT, found end of input.".to_string())
        );
    }

    #[test]
    fn rejects_malformed_queries() {
        let cases = [
            "SELECT FROM students",
            "SELECT name students",
            "SELECT * name FROM t",
            "SELECT name, FROM t",
            "SELECT * FROM",
            "SELECT * FROM t WHERE",
            "SELECT * FROM t WHERE a =",
            "SELECT * FROM t WHERE a 5",
            "SELECT * FROM t; SELECT * FROM t",
            "SELECT * FROM t extra",
        ];
        for sql in cases {
            assert!(parse_sql(sql).is_err(), "expected an error for: {}", sql);
        }
    }

    #[test]
    fn rejects_tokens_after_the_query_end() {
        assert_eq!(
            parse_sql("SELECT * FROM t; SELECT * FROM t"),
            Err("Unexpected token Select after end of query.".to_string())
        );
    }
}
