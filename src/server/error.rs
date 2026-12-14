
use std::{fmt, io, net::TcpListener};

#[derive(Debug, PartialEq)]
pub enum ServerError {
    UnknownError,
    InvalidPort,
    EmptyPort,
    PortInUse,
    InvalidAddress,
    EmptyAddress,
    AddrNotAvailable,
    PermissionDenied,
    Bind(io::Error),
}

impl std::error::Error for ServerError { 
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ServerError::Bind(e) => Some(e),
            _ => None,
        }
    }
}

impl fmt::Display for ServerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self {
            ServerError::UnknownError => write!(f, "There was an unknow error. Probably due to some external library. Please contact support for more information."),
            ServerError::InvalidPort => write!(f, "Port value must be a numeric value between 0 and 65535!"),
            ServerError::EmptyPort => write!(f, "Must specify a port value!"),
            ServerError::PortInUse => write!(f, "Defined port is already being us by another service!"),
            ServerError::InvalidAddress => write!(f, "Address must be a valid IP address or hostname!"),
            ServerError::EmptyAddress => write!(f, "Must specify an address to bind!"),
            ServerError::AddrNotAvailable => write!(f, "This address does not belong to this machine!"),
            ServerError::PermissionDenied => write!(f, "Not allowd to bind to this port!"),
            ServerError::Bind(e) => write!(f, "Could not start the server! {e}"),
        }
    }
}

