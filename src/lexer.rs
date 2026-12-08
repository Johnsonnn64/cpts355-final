use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Select,
    From,
    Where,
    Identifier(String),
    Number(f64),
    StringLiteral(String),
    Star,
    Comma,
    Semicolon,
    Equal,
    NotEqual,
    LessThan,
    GreaterThan,
    LessEqual,
    GreaterEqual,
}

pub fn lex(input: &str) -> Result<Vec<Token>, String> {
    let mut chars = input.chars().peekable();
    let mut tokens = Vec::new();

    while let Some(character) = chars.next() {
        let token = match character {
            character if character.is_whitespace() => continue,
            'a'..='z' | 'A'..='Z' | '_' => {
                let mut name = String::from(character);
                while let Some(next) = chars.next_if(|ch| ch.is_ascii_alphanumeric() || *ch == '_')
                {
                    name.push(next);
                }
                match name.to_ascii_uppercase().as_str() {
                    "SELECT" => Token::Select,
                    "FROM" => Token::From,
                    "WHERE" => Token::Where,
                    _ => Token::Identifier(name),
                }
            }
            '-' | '0'..='9' => lex_number(character, &mut chars)?,
            '\'' => lex_string(&mut chars)?,
            '*' => Token::Star,
            ',' => Token::Comma,
            ';' => Token::Semicolon,
            '=' => Token::Equal,
            '<' if chars.next_if_eq(&'=').is_some() => Token::LessEqual,
            '>' if chars.next_if_eq(&'=').is_some() => Token::GreaterEqual,
            '!' if chars.next_if_eq(&'=').is_some() => Token::NotEqual,
            '<' => Token::LessThan,
            '>' => Token::GreaterThan,
            '!' => return Err("Expected '=' after '!'.".into()),
            '"' => return Err("Use single quotes for text literals.".into()),
            _ => return Err(format!("Unexpected character {character:?}.")),
        };
        tokens.push(token);
    }
    Ok(tokens)
}

fn lex_number(first: char, chars: &mut Peekable<Chars<'_>>) -> Result<Token, String> {
    let mut number = String::from(first);
    while let Some(digit) = chars.next_if(char::is_ascii_digit) {
        number.push(digit);
    }
    if number == "-" {
        return Err("Expected a digit after '-'.".into());
    }

    if chars.next_if_eq(&'.').is_some() {
        number.push('.');
        let Some(digit) = chars.next_if(char::is_ascii_digit) else {
            return Err(format!(
                "Expected a digit after the decimal point in {number:?}."
            ));
        };
        number.push(digit);
        while let Some(digit) = chars.next_if(char::is_ascii_digit) {
            number.push(digit);
        }
    }

    if let Some(next @ ('a'..='z' | 'A'..='Z' | '_' | '.')) = chars.peek() {
        return Err(format!(
            "Unexpected character {next:?} after number {number:?}."
        ));
    }

    let value = number
        .parse::<f64>()
        .map_err(|_| format!("Invalid number {number:?}."))?;
    if !value.is_finite() {
        return Err(format!("Number {number:?} must be finite."));
    }
    Ok(Token::Number(value))
}

fn lex_string(chars: &mut Peekable<Chars<'_>>) -> Result<Token, String> {
    let mut value = String::new();
    for character in chars.by_ref() {
        if character == '\'' {
            return Ok(Token::StringLiteral(value));
        }
        value.push(character);
    }
    Err("Unterminated text literal.".into())
}
