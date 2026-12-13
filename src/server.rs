
mod state;
mod error;

use std::{
    net::{TcpListener, IpAddr, SocketAddr},
};

use state::ServerState;
use error::ServerError;

#[derive(Debug)]
pub struct Server {
    pub socket: SocketAddr,
    pub state: ServerState,
    pub listener: Option<TcpListener>,
}

impl Server {
    pub fn new(port: String, address: String) -> Result<Self, ServerError> {
        
        let port = Self::parse_port(port)?;
        let ip = Self::parse_ipaddr(address)?;
        
        let socket = SocketAddr::new(ip, port);
        Ok(Self { socket: socket, state: ServerState::Idle, listener: None })
    }

    fn parse_port(port: String) -> Result<u16, ServerError> {
        if port.is_empty() {
            return Err(ServerError::EmptyPort);
        }

        let port_parsed: Result<u16, _> = port.parse();

        if port_parsed.is_err() {
            return Err(ServerError::InvalidPort);
        }

        Ok(port_parsed.unwrap())
    } 

    fn parse_ipaddr(address: String) -> Result<IpAddr, ServerError> {
        if address.is_empty() {
            return Err(ServerError::EmptyAddress);
        }

        let ip = address.parse::<IpAddr>();

        if ip.is_err() {
            return Err(ServerError::InvalidAddress);
        }

        Ok(ip.unwrap())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_success() {
        let port = String::from("4567");
        let address = String::from("127.0.0.1");
        let server = Server::new(port, address);

        assert!(!server.is_err());
        assert!(server.as_ref().unwrap().listener.is_none());
        assert_eq!(server.as_ref().unwrap().state, ServerState::Idle);
    }

    #[test]
    fn new_reject_empty_port() {
        let port = String::new();
        let address = String::from("127.0.0.1");
        let server = Server::new(port, address);
    
        assert_eq!(server.unwrap_err(), ServerError::EmptyPort);
    }

    #[test]
    fn new_reject_text_port() {
        let port = String::from("abcd");
        let address = String::from("127.0.0.1");

        let server = Server::new(port, address);

        assert_eq!(server.unwrap_err(), ServerError::InvalidPort);
    }

    #[test]
    fn new_reject_empty_address() {
        let port = String::from("4567");
        let address = String::new();

        let server = Server::new(port, address);

        assert_eq!(server.unwrap_err(), ServerError::EmptyAddress);
    }

    #[test]
    fn new_reject_invalid_address() {
        let port = String::from("4567");
        let address = String::from("smtp.server.com");

        let server = Server::new(port, address);

        assert_eq!(server.unwrap_err(), ServerError::InvalidAddress);
    }
}
