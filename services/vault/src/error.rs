use std::fmt::{self, Display};

pub type VaultResult<T> = Result<T, VaultError>;

#[derive(Debug, PartialEq)]
pub struct VaultError {
    message: String,
}

impl VaultError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl Display for VaultError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}
