#![allow(unused_variables)]
use core::num;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::Write;

use itertools::Itertools;

#[derive(Debug, Clone)]
enum Tokens {
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Star,
    Dot,
    Comma,
    Plus,
    Semicolon,
    Minus,
    Slash,
    Equal,
    EqualEqual,
    Eof,
    Bang,
    BangEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    String,
    Number,
    Identifier,
    And,
    Class,
    Else,
    False,
    For,
    Fun,
    If,
    Nil,
    Or,
    Print,
    Return,
    Super,
    This,
    True,
    Var,
    While,
}

impl Tokens {
    fn to_string(&self) -> String {
        match self {
            Tokens::LeftParen => String::from("LEFT_PAREN"),
            Tokens::RightParen => String::from("RIGHT_PAREN"),
            Tokens::LeftBrace => String::from("LEFT_BRACE"),
            Tokens::RightBrace => String::from("RIGHT_BRACE"),
            Tokens::Star => String::from("STAR"),
            Tokens::Dot => String::from("DOT"),
            Tokens::Comma => String::from("COMMA"),
            Tokens::Plus => String::from("PLUS"),
            Tokens::Semicolon => String::from("SEMICOLON"),
            Tokens::Minus => String::from("MINUS"),
            Tokens::Slash => String::from("SLASH"),
            Tokens::Equal => String::from("EQUAL"),
            Tokens::EqualEqual => String::from("EQUAL_EQUAL"),
            Tokens::Bang => String::from("BANG"),
            Tokens::BangEqual => String::from("BANG_EQUAL"),
            Tokens::Less => String::from("LESS"),
            Tokens::LessEqual => String::from("LESS_EQUAL"),
            Tokens::Greater => String::from("GREATER"),
            Tokens::GreaterEqual => String::from("GREATER_EQUAL"),
            Tokens::String => String::from("STRING"),
            Tokens::Number => String::from("NUMBER"),
            Tokens::Identifier => String::from("IDENTIFIER"),
            Tokens::And => String::from("AND"),
            Tokens::Class => String::from("CLASS"),
            Tokens::Else => String::from("ELSE"),
            Tokens::False => String::from("FALSE"),
            Tokens::For => String::from("FOR"),
            Tokens::Fun => String::from("FUN"),
            Tokens::If => String::from("IF"),
            Tokens::Nil => String::from("NIL"),
            Tokens::Or => String::from("OR"),
            Tokens::Print => String::from("PRINT"),
            Tokens::Return => String::from("RETURN"),
            Tokens::Super => String::from("SUPER"),
            Tokens::This => String::from("THIS"),
            Tokens::True => String::from("TRUE"),
            Tokens::Var => String::from("VAR"),
            Tokens::While => String::from("WHILE"),
            Tokens::Eof => String::from("EOF"),
        }
    }
}

struct TokAtr {
    lexeme: String,
    literal: String,
    line: u64,
    token_type: Tokens,
}
impl TokAtr {
    fn new(lexeme: String, literal: String, line: u64, token_type: Tokens) -> Self {
        Self {
            lexeme,
            literal,
            line,
            token_type,
        }
    }

    fn tok_string(&self) -> String {
        self.token_type.to_string()
    }

    fn to_string(&self) -> String {
        let mut out_line = self.tok_string();
        out_line.push(' ');
        out_line.push_str(&self.lexeme);
        out_line.push(' ');
        out_line.push_str(self.literal.as_str());
        out_line
    }
}

fn lexer(to_parse: String) {
    let mut tok_vec: Vec<TokAtr>;
    tok_vec = vec![];
    let valid_chars_map = HashMap::from([
        ('(', Tokens::LeftParen),
        (')', Tokens::RightParen),
        ('{', Tokens::LeftBrace),
        ('}', Tokens::RightBrace),
        ('*', Tokens::Star),
        ('.', Tokens::Dot),
        (',', Tokens::Comma),
        ('+', Tokens::Plus),
        (';', Tokens::Semicolon),
        ('-', Tokens::Minus),
        ('/', Tokens::Slash),
        ('=', Tokens::Equal),
        ('!', Tokens::Bang),
        ('<', Tokens::Less),
        ('>', Tokens::Greater),
    ]);
    let mut if_error: u8 = 0;
    let mut lines: u64 = 1;
    let mut chars = to_parse.chars().peekable();
    while let Some(i) = chars.next() {
        if i == '"' {
            let literal: String = chars.by_ref().peeking_take_while(|&x| x != '"').collect();
            if chars.next_if(|&x| x == '"').is_some() {
                let mut lex_str = String::from("");
                lex_str.push('"');
                lex_str.push_str(&literal);
                lex_str.push('"');
                tok_vec.push(TokAtr::new(lex_str, literal, lines, Tokens::String));
                continue;
            } else {
                eprintln!("[line {lines}] Error: Unterminated string.");
                if_error = 1;
                continue;
            }
        } else if i.is_numeric() {
            let mut front_num = String::from(i);
            let mut literal_out = String::from(i);
            let num_lit: String = chars
                .by_ref()
                .peeking_take_while(|&x| x.is_numeric() && x != '.')
                .collect();
            front_num.push_str(&num_lit);
            literal_out.push_str(&num_lit);
            if chars.next_if(|&x| x == '.').is_some() {
                front_num.push('.');
                literal_out.push('.');
            } else {
                literal_out.push_str(".0");
            }
            let sec_num_lit: String = chars
                .by_ref()
                .peeking_take_while(|&x| x.is_numeric())
                .collect();
            front_num.push_str(&sec_num_lit);
            literal_out.push_str(&sec_num_lit);
            let mut zeros = literal_out.chars();
            let mut range = literal_out.len();
            while zeros.next_back() == Some('0') {
                range -= 1;
            }
            literal_out.replace_range(range..literal_out.len(), "");
            if literal_out.ends_with('.') {
                literal_out.push('0');
            }
            tok_vec.push(TokAtr::new(front_num, literal_out, lines, Tokens::Number));
            continue;
        } else if i == '_' || i.is_alphabetic() {
            let mut out_str = String::from(i);
            let ident: String = chars
                .by_ref()
                .peeking_take_while(|&x| x.is_alphabetic() || x.is_numeric() || x == '_')
                .collect();
            out_str.push_str(&ident);
            match out_str.as_str() {
                "and" => tok_vec.push(TokAtr::new(
                    out_str,
                    String::from("null"),
                    lines,
                    Tokens::And,
                )),
                "class" => tok_vec.push(TokAtr::new(
                    out_str,
                    String::from("null"),
                    lines,
                    Tokens::Class,
                )),
                "else" => tok_vec.push(TokAtr::new(
                    out_str,
                    String::from("null"),
                    lines,
                    Tokens::Else,
                )),
                "false" => tok_vec.push(TokAtr::new(
                    out_str,
                    String::from("null"),
                    lines,
                    Tokens::False,
                )),
                "for" => tok_vec.push(TokAtr::new(
                    out_str,
                    String::from("null"),
                    lines,
                    Tokens::For,
                )),
                "fun" => tok_vec.push(TokAtr::new(
                    out_str,
                    String::from("null"),
                    lines,
                    Tokens::Fun,
                )),
                "if" => tok_vec.push(TokAtr::new(
                    out_str,
                    String::from("null"),
                    lines,
                    Tokens::If,
                )),
                "nil" => tok_vec.push(TokAtr::new(
                    out_str,
                    String::from("null"),
                    lines,
                    Tokens::Nil,
                )),
                "or" => tok_vec.push(TokAtr::new(
                    out_str,
                    String::from("null"),
                    lines,
                    Tokens::Or,
                )),
                "print" => tok_vec.push(TokAtr::new(
                    out_str,
                    String::from("null"),
                    lines,
                    Tokens::Print,
                )),
                "return" => tok_vec.push(TokAtr::new(
                    out_str,
                    String::from("null"),
                    lines,
                    Tokens::Return,
                )),
                "super" => tok_vec.push(TokAtr::new(
                    out_str,
                    String::from("null"),
                    lines,
                    Tokens::Super,
                )),
                "this" => tok_vec.push(TokAtr::new(
                    out_str,
                    String::from("null"),
                    lines,
                    Tokens::This,
                )),
                "true" => tok_vec.push(TokAtr::new(
                    out_str,
                    String::from("null"),
                    lines,
                    Tokens::True,
                )),
                "var" => tok_vec.push(TokAtr::new(
                    out_str,
                    String::from("null"),
                    lines,
                    Tokens::Var,
                )),
                "while" => tok_vec.push(TokAtr::new(
                    out_str,
                    String::from("null"),
                    lines,
                    Tokens::While,
                )),
                _ => tok_vec.push(TokAtr::new(
                    out_str,
                    String::from("null"),
                    lines,
                    Tokens::Identifier,
                )),
            }
            continue;
        } else if i == '=' && chars.next_if(|&x| x == '=') == Some('=') {
            tok_vec.push(TokAtr::new(
                String::from("=="),
                String::from("null"),
                lines,
                Tokens::EqualEqual,
            ));
            continue;
        } else if i == '\n' {
            lines += 1;
            continue;
        } else if i.is_whitespace() {
            continue;
        } else if i == '!' && chars.next_if(|&x| x == '=') == Some('=') {
            tok_vec.push(TokAtr::new(
                String::from("!="),
                String::from("null"),
                lines,
                Tokens::BangEqual,
            ));
            continue;
        } else if i == '<' && chars.next_if(|&x| x == '=') == Some('=') {
            tok_vec.push(TokAtr::new(
                String::from("<="),
                String::from("null"),
                lines,
                Tokens::LessEqual,
            ));
            continue;
        } else if i == '>' && chars.next_if(|&x| x == '=') == Some('=') {
            tok_vec.push(TokAtr::new(
                String::from(">="),
                String::from("null"),
                lines,
                Tokens::GreaterEqual,
            ));
            continue;
        } else if i == '/' && chars.next_if(|&x| x == '/') == Some('/') {
            while chars.next_if(|&x| x != '\n').is_some() {}
            continue;
        }
        let lex_type = i.to_string();
        match valid_chars_map.get(&i) {
            Some(tok_type) => {
                let tok_atrs = TokAtr::new(lex_type, String::from("null"), lines, tok_type.clone());
                tok_vec.push(tok_atrs);
            }
            None => {
                if_error = 1;
                eprintln!("[line {lines}] Error: Unexpected character: {lex_type}");
                continue;
            }
        }
    }

    tok_vec.push(TokAtr::new(
        String::from(""),
        String::from("null"),
        1,
        Tokens::Eof,
    ));
    printer(tok_vec);
    if if_error == 1 {
        std::process::exit(65);
    }
}

fn printer(tok_vec: Vec<TokAtr>) {
    for i in tok_vec {
        println!("{}", i.to_string());
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} tokenize <filename>", args[0]);
        return;
    }

    let command = &args[1];
    let filename = &args[2];

    match command.as_str() {
        "tokenize" => {
            // You can use print statements as follows for debugging, they'll be visible when running tests.
            eprintln!("Logs from your program will appear here!");

            let file_contents = fs::read_to_string(filename).unwrap_or_else(|_| {
                eprintln!("Failed to read file {}", filename);
                String::new()
            });

            // TODO: Uncomment the code below to pass the first stage
            if !file_contents.is_empty() {
                lexer(file_contents);
            } else {
                println!("EOF  null"); // Placeholder, replace this line when implementing the scanner
            }
        }
        _ => {
            eprintln!("Unknown command: {}", command);
        }
    }
}
