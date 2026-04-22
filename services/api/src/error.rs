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
    #[error("failed to bind the API TCP listener")]
    TcpBinding,
    #[error("failed to read or inspect the incoming TCP stream: {}", .0)]
    StreamParsing(String),
    #[error("failed to write the response to the TCP stream: {}", .0)]
    StreamWriting(String),
}

#[derive(Debug, thiserror::Error)]
pub enum VaultError {
    #[error("Vault request failed: {}", .0)]
    SecretsFetch(String),
    #[error("Vault response body did not match the expected secret schema: {}", .0)]
    SecretsParse(String),
    #[error("secret `{}` was not found in the Vault response", .0)]
    MissingSecret(String),
    #[error("secret `{}` was not present in the in-memory cache", .0)]
    CacheMiss(String),
    #[error("secret `{}` cannot be save to in-memory cache", .0)]
    CacheWrite(String),
}

#[derive(Debug, thiserror::Error)]
pub enum GithubError {
    #[error(transparent)]
    InvalidTagVersion(#[from] VersionParseError),
    #[error("GitHub releases request failed: {}", .0)]
    FetchError(String),
    #[error("GitHub releases response body did not match the expected schema: {}", .0)]
    ParseError(String),
}

#[derive(Debug, thiserror::Error)]
pub enum VersionParseError {
    #[error("release tag is missing a major version component")]
    MissingMajor,
    #[error("release tag is missing a minor version component")]
    MissingMinor,
    #[error("release tag is missing a patch version component")]
    MissingPatch,
    #[error("release tag major version is not a valid number")]
    InvalidMajor,
    #[error("release tag minor version is not a valid number")]
    InvalidMinor,
    #[error("release tag patch version is not a valid number")]
    InvalidPatch,
}

#[derive(Debug, thiserror::Error)]
pub enum CratesError {
    #[error("Crate not found")]
    CrateNotFound,
    #[error("crate is already on the latest version")]
    AlreadyLatest,
    #[error("requested version was not found in the crate metadata")]
    VersionNotFound,
    #[error("invalid crate request format; expected `crate:version` entries")]
    InvalidRequestFormat,
    #[error("crates.io request failed: {}", .0)]
    FetchError(String),
    #[error("crates.io response body did not match the expected schema: {}", .0)]
    ParseError(String),
    #[error("invalid tool type")]
    InvalidTool,
    #[error(transparent)]
    InvalidTagVersion(#[from] VersionParseError),
}

#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    #[error("OpenAI Responses API request failed: {}", .0)]
    FetchError(String),
    #[error("OpenAI Responses API body did not match the expected schema: {}", .0)]
    ParseError(String),
}

#[derive(Debug, thiserror::Error)]
pub enum HandlerError {
    #[error("crates.io request failed while collecting crate metadata: {}", .0)]
    FetchError(String),
    #[error("crates.io response body did not match the expected crate metadata schema: {}", .0)]
    ParseError(String),
}

#[derive(Debug, thiserror::Error)]
pub enum ParserError {
    #[error("invalid dependency entry format")]
    InvalidDepFormat,
    #[error("request parsing produced an unexpected split result")]
    InvalidSplitResult,
    #[error("invalid tool type")]
    InvalidTool,
}

#[derive(Debug, thiserror::Error)]
pub enum RequestError {
    #[error("failed to read the client request: {}", .0)]
    InvalidRequest(String),
    #[error("client request was empty")]
    EmptyRequest,
}
