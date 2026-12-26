use core::fmt;
use std::io;

#[derive(Debug)]
pub enum Error {
    #[allow(dead_code)]
    Refusal { name_text: String, byte_count: usize },
    Input { path_text: String, source: io::Error },
    Flattening { description: String },
    Opaque(Box<dyn std::error::Error + Send>),
}

pub struct Helper {
    pub(crate) error_message: String,
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Input { source, .. } => source.to_string(),
            _ => String::new(),
        };
        write!(formatter, "{text}")
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Flattening { description: error.to_string() }
    }
}
