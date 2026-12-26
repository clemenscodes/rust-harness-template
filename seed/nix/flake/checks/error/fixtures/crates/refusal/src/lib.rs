mod error;
pub struct ParseError { pub reason_text: String, pub inner: anyhow::Error }
pub struct Record { pub message: String, pub description: String }
pub fn try_read(path_text: &str) -> Result<String, String> {
    std::fs::read_to_string(path_text).map_err(|failure| format!("{failure} at {path_text}"))
}
pub fn try_name(path_text: &str) -> Result<String, String> {
    match std::fs::read_to_string(path_text) {
        Ok(text) => Ok(text.to_string()),
        Err(error) => Err(format!("{}", error)),
    }
}
pub fn try_other(path_text: &str) -> Result<String, String> {
    std::fs::read_to_string(path_text).map_err(ToString::to_string)
}

mod erased {
    use stack_domain_driven_design_core::adapter;
    use stack_domain_driven_design_core::{adapter::error::Error as AdapterError, other};
    use stack_domain_driven_design_core::adapter::error;
    pub struct Plain { pub first: adapter::error::Error, pub second: Option<AdapterError>, pub third: error::Error, pub fourth: stack_domain_driven_design_core::adapter::error::Error, pub fine: other::Error }
    pub enum Port { Unavailability(std::sync::Arc<AdapterError>), Kind { kind: std::io::ErrorKind } }
}
#[cfg(test)]
mod tests {
    #[test]
    fn error_text() {
        let error = std::io::Error::other("x");
        let _ = error.to_string();
    }
}
