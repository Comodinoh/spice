use std::collections::HashMap;

#[derive(Clone, Debug)]
pub enum LexerError<'a> {
    UnknownToken(&'a str, usize, usize, String),
    DigitAtIdentifierStart(&'a str, usize, usize, String),
    InvalidBinaryLiteral(&'a str, usize, usize, String),
    InvalidHexadecimalLiteral(&'a str, usize, usize, String),
    UnterminatedComment(&'a str, usize, usize),
    UnterminatedStringLiteral(&'a str, usize, usize),
    UnknownEscapeSequence(&'a str, usize, usize, String),
    UnexpectedEOF(&'a str, usize, usize),
}

impl<'a> From<LexerError<'a>> for String {
    fn from(err: LexerError<'a>) -> String {
        match err {
            LexerError::UnknownToken(file, line, column, expr) => {
                format!("ERROR: {file}:{line}:{column}: Unknown token '{expr}'")
            },
            LexerError::DigitAtIdentifierStart(file, line, column, expr) => {
                format!("ERROR: {file}:{line}:{column}: Identifiers like '{expr}' cannot start with digits")
            },
            LexerError::InvalidBinaryLiteral(file, line, column, expr) => {
                format!("ERROR: {file}:{line}:{column}: Invalid binary literal '{expr}'")
            },
            LexerError::InvalidHexadecimalLiteral(file, line, column, expr) => {
                format!("ERROR: {file}:{line}:{column}: Invalid hexadecimal literal '{expr}'")
            },
            LexerError::UnterminatedComment(file, line, column) => {
                format!("ERROR: {file}:{line}:{column}: Comment not closed properly")
            }
            LexerError::UnterminatedStringLiteral(file, line, column) => {
                format!("ERROR: {file}:{line}:{column}: String Literal not closed properly")
            },
            LexerError::UnknownEscapeSequence(file, line, column, seq) => {
                format!("ERROR: {file}:{line}:{column}-{}: Unknown escape sequence '{seq}'", column + 1)
            }
            LexerError::UnexpectedEOF(file, line, column) => {
                format!("ERROR: {file}:{line}:{column}: Unexpected EOF")
            }
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum EscapeSeqKind {
    Bell,
    Backspace,
    Tab,
    Newline,
    VerticalTab,
    FormFeed,
    CarriageReturn,
    Escape,
    Backslash,
    DoubleQuote
}

#[derive(Debug, PartialEq)]
pub enum KeywordKind {
    Int,
    Return,
    Let,
    If,
    Else,
    Proc,
    For,
}

#[derive(Debug, PartialEq)]
pub enum OperatorKind {
    Plus,
    Minus,
    Star,
    Slash,
    Not,
    Assignment,
    Equality,
    Inequality,
    Greater,
    Lesser,
    GreaterOrEqual,
    LesserOrEqual,
}

#[derive(Debug, PartialEq)]
pub enum IntegerLiteralKind {
    Decimal,
    Binary,
    Hexadecimal,
}

#[derive(Debug, PartialEq)]
pub enum TokenKind {
    IntegerLiteral(usize, IntegerLiteralKind),
    FloatingLiteral,
    StringLiteral(bool),
    Keyword(KeywordKind),
    Operator(OperatorKind),
    OpenBrace,
    ClosedBrace,
    Semicolon,
    DoubleColon,
    Arrow,
    Comma,
    OpenParen,
    ClosedParen,
    Identifier,
}

#[derive(Debug, PartialEq)]
#[allow(dead_code)]
pub struct Token<'a> {
    kind: TokenKind,
    line: usize,
    column: usize,
    expr: &'a str,
}

impl<'a> Token<'a> {
    pub fn new(kind: TokenKind, line: usize, column: usize, expr: &'a str) -> Self {
        Self {
            kind,
            line,
            column,
            expr,
        }
    }
}

trait Operator {
    fn get_operator_kind(&self) -> Option<OperatorKind>;
}

trait Keyword {
    fn get_keyword_kind(&self) -> Option<KeywordKind>;
}

trait Identifier {
    fn is_identifier_first(&self) -> bool;
    fn is_identifier_continue(&self) -> bool;
}

trait EscapeSeq {
    fn get_escape_seq_kind(&self) -> Option<EscapeSeqKind>;
}

trait Integer {
    fn is_integer(&self) -> bool;
    fn is_integer_hex(&self) -> bool;
    fn is_integer_bin(&self) -> bool;
}

trait Floating {
    fn is_floating(&self) -> bool;
}

impl Integer for str {
    fn is_integer(&self) -> bool {
        let mut last = '\0';
        for c in self.chars() {
            last = c;
            if !c.is_ascii_digit() && c != '_' {
                return false;
            }
        }

        last != '_'
    }

    
    fn is_integer_hex(&self) -> bool {
        let mut last = '\0';
        for c in self.chars() {
            last = c;
            if !c.is_ascii_digit() && !matches!(c, 'a'..='f'|'A'..='F') && c != '_' {
                return false;
            }
        }

        last != '_'
    }
    
    fn is_integer_bin(&self) -> bool {
        let mut last = '\0';
        for c in self.chars() {
            last = c;
            if c != '0' && c != '1' && c != '_' {
                return false;
            }
        }

        last != '_'
    }
}

impl Floating for str {
    fn is_floating(&self) -> bool {
        let mut found_dot = -1;
        let mut first = '\0';
        let mut last = '\0';
        for (i, c) in self.char_indices() {
            if first == '\0' {
                first = c;
            }

            last = c;
            if !c.is_ascii_digit()  {
                if c != '.' || found_dot != -1 {
                    return false;
                } else {
                    found_dot = i as isize;
                }
            }
        }


        !matches!(last, '.' | '_')
            && !matches!(first, '.' | '_')
            && found_dot != -1
            && self.as_bytes()[found_dot as usize + 1] != b'_'
            && self.as_bytes()[found_dot as usize - 1] != b'_'
    }
}

impl Operator for str {
    fn get_operator_kind(&self) -> Option<OperatorKind> {
        match self {
            "+" => Some(OperatorKind::Plus),
            "-" => Some(OperatorKind::Minus),
            "*" => Some(OperatorKind::Star),
            "/" => Some(OperatorKind::Slash),
            "=" => Some(OperatorKind::Assignment),
            "==" => Some(OperatorKind::Equality),
            "!=" => Some(OperatorKind::Inequality),
            ">" => Some(OperatorKind::Greater),
            ">=" => Some(OperatorKind::GreaterOrEqual),
            "<" => Some(OperatorKind::Lesser),
            "<=" => Some(OperatorKind::LesserOrEqual),
            "!" => Some(OperatorKind::Not),
            _ => None
        }
    }
}

impl Keyword for str {
    fn get_keyword_kind(&self) -> Option<KeywordKind> {
        match self {
            "int" => Some(KeywordKind::Int),
            "return" => Some(KeywordKind::Return),
            "for" => Some(KeywordKind::For),
            "let" => Some(KeywordKind::Let),
            "if" => Some(KeywordKind::If),
            "else" => Some(KeywordKind::Else),
            "proc" => Some(KeywordKind::Proc),
            _ => None,
        }
    }
}

impl EscapeSeq for str {
    fn get_escape_seq_kind(&self) -> Option<EscapeSeqKind> {
        match self {
            "\\a" => Some(EscapeSeqKind::Bell),
            "\\b" => Some(EscapeSeqKind::Backspace),
            "\\t" => Some(EscapeSeqKind::Tab),
            "\\n" => Some(EscapeSeqKind::Newline),
            "\\v" => Some(EscapeSeqKind::VerticalTab),
            "\\f" => Some(EscapeSeqKind::FormFeed),
            "\\r" => Some(EscapeSeqKind::CarriageReturn),
            "\\e" => Some(EscapeSeqKind::Escape),
            "\\\\" => Some(EscapeSeqKind::Backslash),
            "\\\"" => Some(EscapeSeqKind::DoubleQuote),
            _ => None,
        }
    }
}

impl Identifier for char {
    fn is_identifier_first(&self) -> bool {
        matches!(self, 'a'..'z' | 'A'..'Z' | '_')
    }

    fn is_identifier_continue(&self) -> bool {
        matches!(self, 'a'..='z' | 'A'..='Z' | '_' | '0'..='9')
    }
}

pub struct Lexer<'a> {
    pos: usize,
    current_source: &'a str
}

impl<'a> Lexer<'a> {
    pub fn new() -> Self {
        Self {pos: 0, current_source: ""}
    }

    pub fn peek(&self, n: isize) -> Option<char> {
        self.current_source.as_bytes().get(self.pos.checked_add_signed(n)?).map(|x| *x as char)
    }

    pub fn take(&mut self, n: isize) -> Option<char> {
        let peeked = self.peek(n)?;
        self.seek(1);

        Some(peeked)
    }

    pub fn eat(&mut self, expected: char) -> bool {
        if self.peek(0) == Some(expected) { self.seek(1); true } else { false }
    }

    pub fn seek(&mut self, n: isize) -> Option<usize>{
        self.pos = self.pos.checked_add_signed(n)?;

        return Some(self.pos);
    }


    pub fn consume(&mut self, n: isize) -> Option<&'a str>{
        let start = self.pos;
        let mut end = self.pos;

        if let None = self.peek(0) {
            return None;
        }

        for i in 0..n {
            if self.peek(i).is_none() {
                break;
            }

            end += 1;
        }

        self.seek((end - start) as isize);

        Some(&self.current_source[start..end])
    }

    pub fn consume_if(&mut self, filter: fn(c: char) -> bool) -> Option<&'a str> {
        let start = self.pos;
        let mut end = self.pos;

        if self.peek(0).is_none() {
            return None
        }
        
        while let Some(current) = self.peek(0) && filter(current) {
            end += 1;
            self.seek(1);
        }


        Some(&self.current_source[start..end])
    }

    pub fn tokenize(&mut self, file: &'a str, src: &'a str) -> Result<Vec<Token<'a>>, LexerError<'a>> {
        let mut result = vec![];

        self.pos = 0;
        self.current_source = src;

        let mut line = 1_usize;
        let mut line_start = 0_usize;

        while self.pos < src.len() {
            let current = match self.peek(0) {
                Some(p) => p,
                None => return Ok(result)
            };

            match current {
                 '\n' => {
                    self.seek(1);

                    line += 1;
                    line_start = self.pos;

                    continue;
                },
                 '/' => {
                    match self.peek(1) {
                        Some('/') => {
                            self.consume_if(|c| c != '\n');
                            continue;
                        },
                        Some('*') => {
                            self.seek(2);
                            let mut depth = 1;
                            let mut comment_line = line;
                            let mut comment_line_start = line_start;

                            let mut comment_start = self.pos;

                            while depth != 0 {
                                match (self.peek(0), self.peek(1)) {
                                    (None, _) | (_, None) => {return Err(
                                        LexerError::UnterminatedComment(
                                            src,
                                            comment_line,
                                            comment_start - comment_line_start + 1,
                                        )
                                    );},
                                    (Some('/'), Some('*')) => {
                                        depth += 1;
                                        comment_start = self.pos;
                                        self.seek(2);

                                        comment_line = line;
                                        comment_line_start = line_start;
                                    },
                                    (Some('*'), Some('/')) => {
                                        depth -= 1;
                                        self.seek(2);
                                    },
                                    (Some('\n'), _) => {self.seek(1); line += 1; line_start = self.pos;},
                                    _ => { self.seek(1); },
                                }
                            }

                            continue;
                        }
                        _ => {}
                    }
                },
                '"' => {
                    self.seek(1);
                    let start = self.pos;

                    let mut has_escape_seq = false;

                    // We scan the input stream with 2 characters of lookahead
                    // to look for escape sequences or the " string terminator
                    loop {
                        match (self.peek(0), self.peek(1)) {
                            (None, _) => return Err(
                                LexerError::UnterminatedStringLiteral(
                                    file,
                                    line,
                                    start - line_start + 1
                                )
                            ),
                            (Some('\\'), Some(_)) => {
                                let expr = &self.current_source[self.pos..(self.pos+2)];
                                let kind = expr.get_escape_seq_kind();

                                let start = self.pos;

                                if kind.is_none() {
                                    return Err(LexerError::UnknownEscapeSequence(
                                        file,
                                        line,
                                        start - line_start + 1,
                                        String::from(expr),
                                    ));
                                }

                                has_escape_seq = true;

                                self.seek(2);
                            }
                            (Some('"'), _) => {
                                self.seek(1);
                                break;
                            }
                            (Some(_), _)=> {
                                self.seek(1);
                            }
                        }
                    }

                    result.push(Token::new(
                        TokenKind::StringLiteral(has_escape_seq),
                        line,
                        start - line_start + 1,
                        &self.current_source[start..(self.pos-1)],
                    ));
                    continue;
                }

                _ => {}
            }


            if current.is_whitespace() {
                self.seek(1);
                continue;
            }

            let single_tok = match current {
                '{' => Some(TokenKind::OpenBrace),
                '}' => Some(TokenKind::ClosedBrace),
                '(' => Some(TokenKind::OpenParen),
                ')' => Some(TokenKind::ClosedParen),
                ';' => Some(TokenKind::Semicolon),
                ',' => Some(TokenKind::Comma),
                ':' => Some(TokenKind::DoubleColon),
                _ => None,
            };

            if let Some(kind) = single_tok {
                let start = self.pos;
                self.seek(1);

                result.push(Token::new(
                    kind,
                    line,
                    start - line_start + 1,
                    &self.current_source[start..self.pos],
                ));

                continue;
            }

            let expr;

            /*
             *  INTEGERS & FLOATS
             */
            
            if current.is_ascii_digit(){
                let int_kind = match self.peek(1) {
                    Some('x') => IntegerLiteralKind::Hexadecimal,
                    Some('b') => IntegerLiteralKind::Binary,
                    _ => IntegerLiteralKind::Decimal,
                };

                let start = self.pos;
                let mut start_num = 0usize;
                
                if matches!(int_kind, IntegerLiteralKind::Hexadecimal | IntegerLiteralKind::Binary) {
                    self.seek(2);
                    start_num = 2usize;
                }

                match int_kind {
                    IntegerLiteralKind::Decimal => {
                        expr = self.consume_if(|c|
                              !c.is_whitespace() && (c.is_ascii_digit() || c.is_identifier_first() || c == '.')
                        ).unwrap_or_else(|| "");

                        let column = start - line_start + 1;

                        if !expr.is_integer() && !expr.is_floating() {
                            return Err(LexerError::DigitAtIdentifierStart(file, line, column, String::from(expr)));
                        }

                        result.push(Token::new(
                           if expr.is_integer()
                            {TokenKind::IntegerLiteral(start_num, int_kind)}
                           else
                            {TokenKind::FloatingLiteral},
                            line,
                            column,
                            expr,
                        ));
                    },
                    IntegerLiteralKind::Binary => {
                         expr = self.consume_if(|c|
                              !c.is_whitespace() && (c == '0' || c == '1' || c.is_identifier_first())
                         ).unwrap_or_else(|| "");

                        let column = start - line_start - 1;

                        if !expr.is_integer_bin() {
                            return Err(LexerError::InvalidBinaryLiteral(file, line, column,
                                format!("0b{}", expr)
                            ));
                        }

                        result.push(Token::new(
                            TokenKind::IntegerLiteral(start_num, int_kind),
                            line,
                            column,
                            &self.current_source[start..start+expr.len()+2],
                        ));
                    }
                    IntegerLiteralKind::Hexadecimal => {
                         expr = self.consume_if(|c|
                              !c.is_whitespace() && (c.is_ascii_digit() || matches!(c, 'a'..'f'|'A'..'F') || c.is_identifier_first())
                         ).unwrap_or_else(|| "");

                        let column = start - line_start - 1;

                        if !expr.is_integer_hex() {
                            return Err(LexerError::InvalidHexadecimalLiteral(file, line, column,
                                format!("0x{}", expr)
                            ));
                        }

                        result.push(Token::new(
                            TokenKind::IntegerLiteral(start_num, int_kind),
                            line,
                            column,
                            &self.current_source[start..start+expr.len()+2],
                        ));
                    }
                }
                continue;
            }

            /*
             * KEYWORDS & IDENTIFIERS
             */

            if current.is_identifier_first() {
                let start = self.pos;

                expr = self.consume_if(|c|
                    !c.is_whitespace() && c.is_identifier_continue()
                ).unwrap_or_else(|| "");

                let column = start - line_start + 1;

                let keyword_kind = expr.get_keyword_kind();
                if let Some(keyword_kind) = keyword_kind {

                    result.push(Token::new(
                        TokenKind::Keyword(keyword_kind),
                        line,
                        column,
                        expr,
                    ));

                    continue;
                }


                if !expr.is_empty() {
                    result.push(Token::new(
                        TokenKind::Identifier,
                        line,
                        column,
                        expr,
                    ));

                    continue;
                }

                return Err(LexerError::UnknownToken(file, line, start - line_start + 1, String::from(expr)));
            }

            /*
             * BINARY & UNARY OPERATORS
             */

            if let Some(expr) = self.consume(2) {
                let kind = expr.get_operator_kind();

                if let Some(kind) = kind {
                    result.push(Token::new(
                        TokenKind::Operator(kind),
                        line,
                        (self.pos - 2) - line_start + 1,
                        expr
                    ));

                    continue;
                }

                if expr == "->" {
                    result.push(Token::new(
                        TokenKind::Arrow,
                        line,
                        (self.pos - 2) - line_start + 1,
                        expr
                    ));

                    continue;
                }

                self.seek(-2);

                if let Some(expr) = self.consume(1) {
                    let kind = expr.get_operator_kind();

                    if let Some(kind) = kind {
                        result.push(Token::new(
                            TokenKind::Operator(kind),
                            line,
                            (self.pos - 1) - line_start + 1,
                            expr
                        ));

                        continue;
                    }
                }

                self.seek(-1);
            }

            self.seek(1);
        }

        Ok(result)
    }
}

struct Parser {
    
}


fn main() {
    let mut lexer = Lexer::new();

    let args = std::env::args();
    let args: Vec<String> = args.filter(|arg| !arg.starts_with('-'))
        .collect();

    if args.len() < 2 {
        eprintln!("ERROR: Usage: {} <files>", args[0]);

        std::process::exit(1);
    }

    let filenames = args[1..].to_vec();
    let mut file_contents: HashMap<String, String> = HashMap::with_capacity(filenames.len() + 1);

    for filename in filenames {
        file_contents.insert(filename.clone(), match std::fs::read_to_string(&filename) {
            Ok(result) => result,
            Err(e) => match e.kind() {
                std::io::ErrorKind::NotFound => {eprintln!("ERROR: File {filename} not found"); return}
                _ => panic!("ERROR: Cannot open file {filename}: {e}")
            }
        });
    }

    for (name, content) in &file_contents {
        let tokens = lexer.tokenize(name, &content)
            .unwrap_or_else(|e| { eprintln!("{}", String::from(e)); std::process::exit(1); });
        for token in tokens {
            println!("{name}: {token:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_floating() {
        assert!("1234567890.1234567890".is_floating());
        assert!("0.1234567890".is_floating());
        assert!(!"1234567890.1234567890.123456890".is_floating());
        assert!(!"123567890sadc.1234567890".is_floating());
    }

    #[test]
    fn test_is_integer() {
        assert!("1234567890".is_integer());
        assert!(!"1234567890.1234567890".is_integer());
        assert!(!"0.1234567890".is_integer());
        assert!(!"123567890a".is_integer());
    }

    #[test]
    fn test_lexer_punctuation() {
        let mut lexer = Lexer::new();

        let tokens = lexer.tokenize("", "(()) {{
                ,;
         }}").unwrap_or_else(|e| panic!("{}", String::from(e)));

        let expected_tokens = vec![
            Token::new(TokenKind::OpenParen,1, 1,"("),
            Token::new(TokenKind::OpenParen,1, 2,"("),
            Token::new(TokenKind::ClosedParen,1, 3,")"),
            Token::new(TokenKind::ClosedParen,1, 4,")"),
            Token::new(TokenKind::OpenBrace, 1, 6, "{"),
            Token::new(TokenKind::OpenBrace, 1, 7, "{"),

            Token::new(TokenKind::Comma,2, 17,","),
            Token::new(TokenKind::Semicolon,2, 18,";"),

            Token::new(TokenKind::ClosedBrace, 3, 10, "}"),
            Token::new(TokenKind::ClosedBrace, 3, 11, "}"),
        ];

        assert_eq!(tokens, expected_tokens);
    }

    #[test]
    fn test_lexer_identifiers() {
        let mut lexer = Lexer::new();

        let tokens = lexer.tokenize("", "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890_ ABCDEFGHIJKLMNOPQRSTUVWXYabcdefghijklmnopqrstuvwxyzZ1234567890_ _ABCDEFGHIJKLMNOPQRSTUVWXYabcdefghijklmnopqrstuvwxyzZ1234567890 _abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890").unwrap_or_else(|e| panic!("{}", String::from(e)));

        let expected_tokens = vec![
            Token::new(TokenKind::Identifier,1, 1,"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890_"),
            Token::new(TokenKind::Identifier,1, 65,"ABCDEFGHIJKLMNOPQRSTUVWXYabcdefghijklmnopqrstuvwxyzZ1234567890_"),
            Token::new(TokenKind::Identifier,1, 129,"_ABCDEFGHIJKLMNOPQRSTUVWXYabcdefghijklmnopqrstuvwxyzZ1234567890"),
            Token::new(TokenKind::Identifier,1, 193,"_abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890"),
        ];

        assert_eq!(tokens, expected_tokens);

        lexer.tokenize("", "1234567890abcdfghhijklm_").unwrap_err();
    }

    #[test]
    fn test_lexer_numbers() {
        let mut lexer = Lexer::new();

        let tokens = lexer.tokenize("", "1234567890 123456_7890").unwrap_or_else(|e| panic!("{}", String::from(e)));

        let expected_tokens = vec![
            Token::new(TokenKind::IntegerLiteral(0, IntegerLiteralKind::Decimal),1, 1,"1234567890"),
            Token::new(TokenKind::IntegerLiteral(0, IntegerLiteralKind::Decimal),1, 12,"123456_7890"),
        ];

        assert_eq!(tokens, expected_tokens);
    }

    #[test]
    fn test_lexer_operators() {
        let mut lexer = Lexer::new();

        let tokens = lexer.tokenize("", "+-*/==!=<><=>=").unwrap_or_else(|e| panic!("{}", String::from(e)));

        let expected_tokens = vec![
            Token::new(TokenKind::Operator(OperatorKind::Plus),1, 1,"+"),
            Token::new(TokenKind::Operator(OperatorKind::Minus),1, 2,"-"),
            Token::new(TokenKind::Operator(OperatorKind::Star),1, 3,"*"),
            Token::new(TokenKind::Operator(OperatorKind::Slash),1, 4,"/"),
            Token::new(TokenKind::Operator(OperatorKind::Equality),1, 5,"=="),
            Token::new(TokenKind::Operator(OperatorKind::Inequality),1, 7,"!="),
            Token::new(TokenKind::Operator(OperatorKind::Lesser),1, 9,"<"),
            Token::new(TokenKind::Operator(OperatorKind::Greater),1, 10,">"),
            Token::new(TokenKind::Operator(OperatorKind::LesserOrEqual),1, 11,"<="),
            Token::new(TokenKind::Operator(OperatorKind::GreaterOrEqual),1, 13,">="),

        ];

        assert_eq!(tokens, expected_tokens);
    }

}
