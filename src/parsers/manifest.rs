use std::collections::HashMap;
use std::path::Path;

use anyhow::{bail, Context, Result};

#[derive(Debug, Clone, PartialEq)]
pub enum ManifestValue {
    String(String),
    Bool(bool),
    Int(i64),
    List(Vec<ManifestValue>),
    Dict(HashMap<String, ManifestValue>),
    None,
}

impl ManifestValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            ManifestValue::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            ManifestValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_list(&self) -> Option<&[ManifestValue]> {
        match self {
            ManifestValue::List(l) => Some(l),
            _ => None,
        }
    }

    pub fn as_string_list(&self) -> Vec<String> {
        match self {
            ManifestValue::List(l) => l.iter().filter_map(|v| v.as_str().map(String::from)).collect(),
            _ => vec![],
        }
    }
}

pub type Manifest = HashMap<String, ManifestValue>;

pub fn parse_manifest(path: &Path) -> Result<Manifest> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Cannot read {}", path.display()))?;

    let tokens = tokenize(&content)?;
    let mut pos = 0;

    while pos < tokens.len() && tokens[pos] != Token::LBrace {
        pos += 1;
    }

    if pos >= tokens.len() {
        bail!("No dict found in manifest file");
    }

    let (value, _) = parse_dict(&tokens, pos)?;
    match value {
        ManifestValue::Dict(map) => Ok(map),
        _ => bail!("Expected dict at top level"),
    }
}

//! Tokenizer

#[derive(Debug, PartialEq)]
enum Token {
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    LParen,
    RParen,
    Comma,
    Colon,
    String(String),
    Bool(bool),
    Int(i64),
    None,
}

fn tokenize(input: &str) -> Result<Vec<Token>> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let mut i = 0;

    while i < len {
        if chars[i].is_whitespace() {
            i += 1;
            continue;
        }

        if chars[i] == '#' {
            while i < len && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }

        let tok = match chars[i] {
            '{' => Some(Token::LBrace),
            '}' => Some(Token::RBrace),
            '[' => Some(Token::LBracket),
            ']' => Some(Token::RBracket),
            '(' => Some(Token::LParen),
            ')' => Some(Token::RParen),
            ',' => Some(Token::Comma),
            ':' => Some(Token::Colon),
            _ => Option::None,
        };
        if let Some(t) = tok {
            tokens.push(t);
            i += 1;
            continue;
        }

        if i + 2 < len
            && ((chars[i] == '"' && chars[i + 1] == '"' && chars[i + 2] == '"')
                || (chars[i] == '\'' && chars[i + 1] == '\'' && chars[i + 2] == '\''))
        {
            let quote = chars[i];
            i += 3;
            let mut s = String::new();
            while i + 2 < len
                && !(chars[i] == quote && chars[i + 1] == quote && chars[i + 2] == quote)
            {
                s.push(chars[i]);
                i += 1;
            }
            if i + 2 < len {
                i += 3;
            }
            tokens.push(Token::String(s));
            continue;
        }

        if chars[i] == '"' || chars[i] == '\'' {
            let quote = chars[i];
            i += 1;
            let mut s = String::new();
            while i < len && chars[i] != quote {
                if chars[i] == '\\' && i + 1 < len {
                    i += 1;
                    match chars[i] {
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        'r' => s.push('\r'),
                        '\\' => s.push('\\'),
                        '\'' => s.push('\''),
                        '"' => s.push('"'),
                        _ => {
                            s.push('\\');
                            s.push(chars[i]);
                        }
                    }
                } else {
                    s.push(chars[i]);
                }
                i += 1;
            }
            if i < len {
                i += 1;
            }
            tokens.push(Token::String(s));
            continue;
        }

        if chars[i].is_alphabetic() || chars[i] == '_' {
            let mut word = String::new();
            while i < len && (chars[i].is_alphanumeric() || chars[i] == '_') {
                word.push(chars[i]);
                i += 1;
            }
            match word.as_str() {
                "True" => tokens.push(Token::Bool(true)),
                "False" => tokens.push(Token::Bool(false)),
                "None" => tokens.push(Token::None),
                _ => {
                    //? skip
                }
            }
            continue;
        }

        if chars[i].is_ascii_digit()
            || (chars[i] == '-' && i + 1 < len && chars[i + 1].is_ascii_digit())
        {
            let mut num_str = String::new();
            if chars[i] == '-' {
                num_str.push('-');
                i += 1;
            }
            while i < len && chars[i].is_ascii_digit() {
                num_str.push(chars[i]);
                i += 1;
            }
            if i < len && chars[i] == '.' {
                i += 1;
                while i < len && chars[i].is_ascii_digit() {
                    i += 1;
                }
            }
            let n: i64 = num_str.parse().unwrap_or(0);
            tokens.push(Token::Int(n));
            continue;
        }

        i += 1;
    }

    Ok(tokens)
}

//! Parser

fn parse_dict(tokens: &[Token], mut pos: usize) -> Result<(ManifestValue, usize)> {
    if pos >= tokens.len() || tokens[pos] != Token::LBrace {
        bail!("Expected '{{' at position {}", pos);
    }
    pos += 1;

    let mut map = HashMap::new();

    while pos < tokens.len() && tokens[pos] != Token::RBrace {
        if tokens[pos] == Token::Comma {
            pos += 1;
            continue;
        }

        let key = match &tokens[pos] {
            Token::String(s) => s.clone(),
            _ => bail!("Expected string key, got {:?} at position {}", tokens[pos], pos),
        };
        pos += 1;

        if pos >= tokens.len() || tokens[pos] != Token::Colon {
            bail!("Expected ':' after key '{}' at position {}", key, pos);
        }
        pos += 1;

        let (value, new_pos) = parse_value(tokens, pos)?;
        pos = new_pos;

        map.insert(key, value);
    }

    if pos < tokens.len() {
        pos += 1;
    }

    Ok((ManifestValue::Dict(map), pos))
}

fn parse_list(tokens: &[Token], mut pos: usize) -> Result<(ManifestValue, usize)> {
    pos += 1;
    let mut items = Vec::new();

    while pos < tokens.len() && tokens[pos] != Token::RBracket {
        if tokens[pos] == Token::Comma {
            pos += 1;
            continue;
        }
        let (value, new_pos) = parse_value(tokens, pos)?;
        items.push(value);
        pos = new_pos;
    }

    if pos < tokens.len() {
        pos += 1;
    }

    Ok((ManifestValue::List(items), pos))
}

fn parse_tuple(tokens: &[Token], mut pos: usize) -> Result<(ManifestValue, usize)> {
    pos += 1;
    let mut items = Vec::new();

    while pos < tokens.len() && tokens[pos] != Token::RParen {
        if tokens[pos] == Token::Comma {
            pos += 1;
            continue;
        }
        let (value, new_pos) = parse_value(tokens, pos)?;
        items.push(value);
        pos = new_pos;
    }

    if pos < tokens.len() {
        pos += 1;
    }

    Ok((ManifestValue::List(items), pos))
}

fn parse_value(tokens: &[Token], pos: usize) -> Result<(ManifestValue, usize)> {
    if pos >= tokens.len() {
        bail!("Unexpected end of tokens");
    }

    match &tokens[pos] {
        Token::String(s) => Ok((ManifestValue::String(s.clone()), pos + 1)),
        Token::Bool(b) => Ok((ManifestValue::Bool(*b), pos + 1)),
        Token::Int(n) => Ok((ManifestValue::Int(*n), pos + 1)),
        Token::None => Ok((ManifestValue::None, pos + 1)),
        Token::LBrace => parse_dict(tokens, pos),
        Token::LBracket => parse_list(tokens, pos),
        Token::LParen => parse_tuple(tokens, pos),
        other => bail!("Unexpected token {:?} at position {}", other, pos),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_manifest() {
        let content = r#"{
            'name': 'Test',
            'version': '18.0.1.0.0',
            'license': 'LGPL-3',
            'depends': ['base'],
            'installable': True,
        }"#;

        let tokens = tokenize(content).unwrap();
        let (value, _) = parse_dict(&tokens, 0).unwrap();

        if let ManifestValue::Dict(map) = value {
            assert_eq!(map["name"].as_str(), Some("Test"));
            assert_eq!(map["version"].as_str(), Some("18.0.1.0.0"));
            assert_eq!(map["license"].as_str(), Some("LGPL-3"));
            assert_eq!(map["installable"].as_bool(), Some(true));
            assert_eq!(map["depends"].as_string_list(), vec!["base"]);
        } else {
            panic!("Expected dict");
        }
    }

    #[test]
    fn test_triple_quoted_string() {
        let content = r#"{
            'description': """
                Multi-line description
                with several lines
            """,
        }"#;

        let tokens = tokenize(content).unwrap();
        let (value, _) = parse_dict(&tokens, 0).unwrap();

        if let ManifestValue::Dict(map) = value {
            assert!(map["description"].as_str().unwrap().contains("Multi-line"));
        } else {
            panic!("Expected dict");
        }
    }

    #[test]
    fn test_comments_skipped() {
        let content = r#"# This is a comment
{
    'name': 'Test', # inline comment
    'version': '1.0',
}"#;

        let tokens = tokenize(content).unwrap();
        let (value, _) = parse_dict(&tokens, 0).unwrap();

        if let ManifestValue::Dict(map) = value {
            assert_eq!(map["name"].as_str(), Some("Test"));
        } else {
            panic!("Expected dict");
        }
    }
}
