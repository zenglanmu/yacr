
pub fn parse(text: &str) -> CadResult<Statement> {
    let tokens = tokenize(text)?;
    let mut parser = Parser {
        text,
        tokens,
        index: 0,
    };
    let statement = parser.statement()?;
    parser.expect_end()?;
    Ok(statement)
}

struct Parser<'a> {
    text: &'a str,
    tokens: Vec<Token>,
    index: usize,
}
