use std::io::{self, BufRead, Write};
use std::path::Path;

use crate::ast::SelectQuery;
use crate::evaluator::QueryResult;
use crate::lexer::Token;
use crate::{evaluator, lexer, parser, table};

pub fn run_query(input: &str, data_dir: &Path) -> Result<QueryResult, String> {
    let query = parse_query(input)?;
    let table = table::load_table(data_dir, &query.table).map_err(|e| format!("Table: {e}"))?;
    evaluator::execute(&query, &table).map_err(|e| format!("Evaluator: {e}"))
}

fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    lexer::lex(input).map_err(|e| format!("Lexer: {e}"))
}

fn parse_query(input: &str) -> Result<SelectQuery, String> {
    parser::parse(&tokenize(input)?).map_err(|e| format!("Parser: {e}"))
}

pub fn run_repl(data_dir: &Path) -> io::Result<()> {
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut line = String::new();

    writeln!(output, "Mini SQL Interpreter")?;
    writeln!(output, "Type .help for commands or .exit to quit.\n")?;

    loop {
        write!(output, "sql> ")?;
        output.flush()?;
        line.clear();
        if input.read_line(&mut line)? == 0 {
            writeln!(output)?;
            break;
        }

        let query = line.trim();
        if query.is_empty() {
            continue;
        }
        if query == ".exit" {
            break;
        }

        if query.starts_with('.') {
            let (command, argument) = query.split_once(char::is_whitespace).unwrap_or((query, ""));
            let argument = argument.trim_start();
            match command {
                ".help" if argument.is_empty() => write_help(&mut output)?,
                ".tokens" if !argument.is_empty() => {
                    write_inspection(&mut output, tokenize(argument))?;
                }
                ".ast" if !argument.is_empty() => {
                    write_inspection(&mut output, parse_query(argument))?;
                }
                ".tokens" | ".ast" => writeln!(output, "Usage: {command} <query>")?,
                ".help" | ".exit" => writeln!(output, "Usage: {command}")?,
                _ => writeln!(
                    output,
                    "Unknown command {command:?}. Type .help for commands."
                )?,
            }
        } else {
            match run_query(query, data_dir) {
                Ok(result) => write_result(&mut output, &result)?,
                Err(error) => writeln!(output, "{error}")?,
            }
        }
        writeln!(output)?;
    }
    Ok(())
}

fn write_help(output: &mut impl Write) -> io::Result<()> {
    writeln!(
        output,
        "Planned query syntax\n  \
         SELECT * | column [, column ...] FROM table [WHERE column op literal] [;]\n  \
         Operators: =, !=, <, >, <=, >=\n  \
         Literals: numbers or single-quoted text\n\n\
         Commands\n  \
         .help            Show this help\n  \
         .tokens <query>  Show the query tokens\n  \
         .ast <query>     Show the AST (parser pending)\n  \
         .exit            Quit"
    )
}

fn write_inspection(
    output: &mut impl Write,
    result: Result<impl std::fmt::Debug, String>,
) -> io::Result<()> {
    match result {
        Ok(value) => writeln!(output, "{value:#?}"),
        Err(error) => writeln!(output, "{error}"),
    }
}

fn write_result(output: &mut impl Write, result: &QueryResult) -> io::Result<()> {
    let mut widths: Vec<_> = result
        .columns
        .iter()
        .map(|name| name.chars().count())
        .collect();
    for row in &result.rows {
        for (width, cell) in widths.iter_mut().zip(row) {
            *width = (*width).max(cell.chars().count());
        }
    }

    write_row(output, &result.columns, &widths)?;
    let divider: Vec<_> = widths.iter().map(|width| "-".repeat(*width)).collect();
    write_row(output, &divider, &widths)?;
    for row in &result.rows {
        write_row(output, row, &widths)?;
    }

    let count = result.rows.len();
    let noun = if count == 1 { "row" } else { "rows" };
    writeln!(output, "\n{count} {noun} returned.")
}

fn write_row(output: &mut impl Write, row: &[String], widths: &[usize]) -> io::Result<()> {
    if let Some((last, leading)) = row.split_last() {
        for (cell, &width) in leading.iter().zip(widths) {
            write!(output, "{cell:width$}  ")?;
        }
        write!(output, "{last}")?;
    }
    writeln!(output)
}
