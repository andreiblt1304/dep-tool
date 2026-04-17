pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Api(#[from] ApiError),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Github(#[from] GithubError),
    #[error(transparent)]
    Crates(#[from] CratesError),
    #[error(transparent)]
    Agent(#[from] AgentError),
    #[error(transparent)]
    Handler(#[from] HandlerError),
    #[error(transparent)]
    Parser(#[from] ParserError),
    #[error(transparent)]
    Request(#[from] RequestError),
}

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("Error at binding TCP listener")]
    TcpBinding,
    #[error("Error at stream parsing: {}", .0)]
    StreamParsing(String),
    #[error("Error at stream writing: {}", .0)]
    StreamWriting(String),
}

#[derive(Debug, thiserror::Error)]
pub enum VaultError {
    #[error("Error at fetching secrets from vault: {}", .0)]
    SecretsFetch(String),
    #[error("Error at parsing secrets from JSON: {}", .0)]
    SecretsParse(String),
    #[error("Error at parsing data from response: {}", .0)]
    SecretsData(String),
    #[error("Couldn't lock state during cache_get")]
    CacheStateLock,
}

#[derive(Debug, thiserror::Error)]
pub enum GithubError {
    #[error(transparent)]
    InvalidTagVersion(#[from] VersionParseError),
    #[error("Error at fetching GH API data: {}", .0)]
    FetchError(String),
    #[error("Error at parsing to response type: {}", .0)]
    ParseError(String),
}

#[derive(Debug, thiserror::Error)]
pub enum VersionParseError {
    #[error("Missing major release")]
    MissingMajor,
    #[error("Missing minor release")]
    MissingMinor,
    #[error("Missing patch release")]
    MissingPatch,
    #[error("Major invalid number")]
    InvalidMajor,
    #[error("Minor invalid number")]
    InvalidMinor,
    #[error("Patch invalid number")]
    InvalidPatch,
}

#[derive(Debug, thiserror::Error)]
pub enum CratesError {
    #[error("Crate not found")]
    CrateNotFound,
    #[error("Latest version")]
    AlreadyLatest,
    #[error("Version not found")]
    VersionNotFound,
    #[error("Invalid crate -> version format")]
    InvalidRequestFormat,
    #[error("Error at fetching Crates API data: {}", .0)]
    FetchError(String),
    #[error("Error at parsing to response type: {}", .0)]
    ParseError(String),
    #[error("Invalid tool type")]
    InvalidTool,
    #[error(transparent)]
    InvalidTagVersion(#[from] VersionParseError),
}

#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    #[error("Error at fetching OpenAI API data: {}", .0)]
    FetchError(String),
    #[error("Error at parsing to response type: {}", .0)]
    ParseError(String),
}

#[derive(Debug, thiserror::Error)]
pub enum HandlerError {
    #[error("Error at fetching Crates API data: {}", .0)]
    FetchError(String),
    #[error("Error at parsing to response type: {}", .0)]
    ParseError(String),
}

#[derive(Debug, thiserror::Error)]
pub enum ParserError {
    #[error("Invalid format of dependency key value")]
    InvalidDepFormat,
    #[error("Invalid split result")]
    InvalidSplitResult,
    #[error("Invalid tool type")]
    InvalidTool,
}

#[derive(Debug, thiserror::Error)]
pub enum RequestError {
    #[error("Error at reading request: {}", .0)]
    InvalidRequest(String),
    #[error("Empty request")]
    EmptyRequest,
}
