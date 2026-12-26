pub struct Report {
    line: String,
}

fn compose(error: LockError) -> Report {
    Report { line: error.to_string() }
}

fn compose_foreign_text(error: LockError) -> ParseError {
    ParseError::Syntax { foreign_text: error.to_string() }
}

fn compose_foreign_shorthand(error: LockError) -> ParseError {
    let foreign_messages = error.to_string();
    ParseError::Syntax { foreign_messages }
}
