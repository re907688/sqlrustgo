pub mod executor;
pub mod parser;
pub mod storage;
pub mod types;

use thiserror::Error;

#[derive(Error, Debug, Clone, PartialEq)]
pub enum SqlError {
    #[error("解析错误: {0}")]
    ParseError(String),
    #[error("执行错误: {0}")]
    ExecuteError(String),
    #[error("存储错误: {0}")]
    StorageError(String),
    #[error("类型错误: {0}")]
    TypeError(String),
    #[error("未实现: {0}")]
    NotImplemented(String),
}

pub type Result<T> = std::result::Result<T, SqlError>;
