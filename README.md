# Mini SQL

A lightweight, read-only SQL interpreter written in Rust for the CPT_S 355 final project. Mini SQL executes simple SQL queries against CSV files without relying on an existing database engine.

## Features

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

Place CSV files with header rows in the `data/` directory. For example, `students.csv` is accessible as the `students` table.

```sql
SELECT * FROM students;
SELECT name, gpa FROM students WHERE gpa >= 3.5;
SELECT name FROM students WHERE major = 'CS';
```

Enter `.exit` to quit.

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

**Status:** In development. The features and usage above describe the intended MVP.
