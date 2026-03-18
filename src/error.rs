pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, PartialEq)]
pub struct AppError {
    message: String,
}

impl AppError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}
