mod hang;
mod error;
use crate::Error;
use super::error::Error as Other;
use crate::{error::Error as Third, hang};

pub enum Error {
    Plain,
}

pub struct ReaderError {
    pub path_text: String,
}

type Error = ReaderError;

impl TryFrom<u8> for ReaderError {
    type Error = ReaderError;

    fn try_from(_: u8) -> Result<Self, Self::Error> {
        Err(ReaderError { path_text: String::new() })
    }
}

pub struct LogEntry {
    pub error_text: String,
}

pub fn compose_entry(error: std::io::Error) -> LogEntry {
    LogEntry { error_text: error.to_string() }
}

pub fn compose_shorthand(error: std::io::Error) -> LogEntry {
    let error_text = error.to_string();
    LogEntry { error_text }
}

pub fn compose_variant(error: std::io::Error) -> Result<(), String> {
    Err(format!("{error}"))
}

pub fn compose_mapping(path_text: &str) -> Result<String, String> {
    std::fs::read_to_string(path_text).map_err(|error| error.to_string())
}

pub fn write_error(error: std::io::Error, errors: &mut Vec<String>) {
    errors.push(format!("{error}\n"));
    let body_bytes = error.to_string().into_bytes();
    send_body(body_bytes);
    eprintln!("{error}");
}

fn send_body(_: Vec<u8>) {}
