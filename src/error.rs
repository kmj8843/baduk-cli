use std::fmt;

#[derive(Debug)]
pub enum BadukError {
    IllegalMove(String),
    SgfError(String),
    IoError(String),
    InvalidCoordinate(String),
    GameOver(String),
}

impl fmt::Display for BadukError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BadukError::IllegalMove(msg) => write!(f, "ERROR: {msg}"),
            BadukError::SgfError(msg) => write!(f, "ERROR: SGF 오류 - {msg}"),
            BadukError::IoError(msg) => write!(f, "ERROR: 파일 오류 - {msg}"),
            BadukError::InvalidCoordinate(msg) => write!(f, "ERROR: 잘못된 좌표 - {msg}"),
            BadukError::GameOver(msg) => write!(f, "ERROR: 게임 종료 - {msg}"),
        }
    }
}

impl std::error::Error for BadukError {}

impl From<std::io::Error> for BadukError {
    fn from(e: std::io::Error) -> Self {
        BadukError::IoError(e.to_string())
    }
}

impl From<sgf_parse::SgfParseError> for BadukError {
    fn from(e: sgf_parse::SgfParseError) -> Self {
        BadukError::SgfError(format!("{e:?}"))
    }
}
