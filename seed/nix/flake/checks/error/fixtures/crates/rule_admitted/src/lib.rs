pub enum LockError {
    Release { span: core::ops::Range<usize> },
}

impl TryFrom<u8> for Lock {
    type Error = LockError;
}

impl core::fmt::Display for LockError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let error = 1;
        write!(formatter, "{}", error.to_string())
    }
}

fn compose_syntax_error(syntax_error: SynError) -> ParserError {
    ParserError::Syntax { line: 1, foreign_message: syntax_error.to_string() }
}

fn compose_manifest_error(error: TomlError) -> DecoderError {
    let foreign_message = error.to_string();
    DecoderError::Syntax { line: 1, foreign_message }
}

fn compose_format_error(error: TomlError) -> DecoderError {
    DecoderError::Syntax { foreign_message: format!("{error}") }
}

fn text() -> &'static str {
    "use crate::Error; enum Error"
}

#[cfg(test)]
mod tests {
    enum Error {}
}
