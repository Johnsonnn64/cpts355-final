# Mini SQL

A lightweight, read-only SQL interpreter written in Rust for the CPT_S 355 final project. Mini SQL runs queries directly against CSV files in an interactive terminal.

## Supported queries

- Use `SELECT *` for all columns or list the columns you want in order.
- Use `FROM` to name a CSV file without the `.csv` extension. The first row provides the column names.
- Add an optional `WHERE` clause with one comparison. Use `=`, `!=`, `<`, `>`, `<=`, or `>=` with a number or single-quoted text.
- SQL keywords are case-insensitive. Match the spelling and capitalization of the CSV filename and column names.

## Usage

With Rust and Cargo installed, start the interpreter from the project root.

```bash
cargo run -- ./data
```

With no directory argument, the CLI uses `./data` in your working directory. If it is absent, the CLI uses the project checkout's `data` directory when available. An explicit directory argument selects where to look for CSV files. Use an absolute path to select the same directory from anywhere.

`FROM students` reads the included `data/students.csv`. If a CSV file cannot be opened, the error shows the path the CLI tried. Enter one query per line at the `sql>` prompt. The trailing semicolon is optional.

```sql
SELECT * FROM students;
SELECT name, gpa FROM students WHERE gpa >= 3.5;
SELECT name FROM students WHERE major = 'CS';
```

The GPA query returns Alice (`3.9`) and Charlie (`3.7`). The CLI prints column headers and the number of rows returned.

## CLI commands

| Command | Description |
| --- | --- |
| `.help` | Show query syntax and available commands. |
| `.tokens <query>` | Show the tokens produced by the lexer. |
| `.ast <query>` | Show the parsed abstract syntax tree. |
| `.exit` | Quit the interpreter. |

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
