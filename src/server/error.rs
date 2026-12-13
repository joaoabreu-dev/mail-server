
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum ServerError {
    InvalidPort,
    EmptyPort,
    InvalidAddress,
    EmptyAddress,
}

impl std::error::Error for ServerError {  }

impl fmt::Display for ServerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self {
            ServerError::InvalidPort => write!(f, "Invalid port value!"),
            ServerError::EmptyPort => write!(f, "Empty port number!"),
            ServerError::InvalidAddress => write!(f, "Invalid address!"),
            ServerError::EmptyAddress => write!(f, "Must specify an address to bind.")
        }
    }
}

