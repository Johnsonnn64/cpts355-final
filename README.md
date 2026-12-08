# Mini SQL

A lightweight, read-only SQL interpreter in development for the CPT_S 355 final project. Mini SQL is written in Rust and designed to query CSV files directly.

## Planned features

- Load CSV files as tables.
- Select all or specific columns using `SELECT` and `FROM`.
- Filter rows with an optional `WHERE` clause.
- Support numeric and string comparisons: `=`, `!=`, `<`, `>`, `<=`, `>=`.
- Display results and error messages in an interactive CLI.

## Usage

Install Rust and Cargo, then run from the project root:

```bash
cargo run -- ./data
```

The CLI defaults to `./data` when you omit the directory argument. Try `.help` or inspect the lexer with `.tokens SELECT name FROM students WHERE gpa >= 3.5;`. Enter `.exit` to quit.

The sample CSV is `data/students.csv`. When query execution is implemented, `FROM students` will refer to that file. These examples show the planned syntax.

```sql
SELECT * FROM students;
SELECT name, gpa FROM students WHERE gpa >= 3.5;
SELECT name FROM students WHERE major = 'CS';
```

## Architecture

```text
SQL Input -> Lexer -> Parser (AST) -> Evaluator -> Results
                                         ^
                                         |
                                     CSV Table
```

| Component | Contributor |
| --- | --- |
| Lexer and CLI | John Cha |
| Parser and AST | Nicholas Cruz |
| CSV data management | Ethan Karasha |
| Query evaluator | Alex Deng |

See [MINI_SQL_PLAN.md](MINI_SQL_PLAN.md) for the implementation specification.

**Status:** The lexer and interactive shell are implemented. SQL parsing, CSV loading, and evaluation have shared interfaces and are pending implementation.
