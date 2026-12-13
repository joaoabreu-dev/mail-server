
use std::{
    env,
    net::{TcpListener}
};

#[derive(Debug, PartialEq)]
pub enum ServerState {
    Off,
    Waiting,
    Idle,
    Full,
}
#[derive(Debug)]
pub struct Server {
    pub state: ServerState,
    pub listener: Option<TcpListener>,
}

impl Server {
    pub fn new() -> Self {
        Self { state: ServerState::Idle, listener: None }
    }

    pub fn start(&mut self) {
        let address = env::var("ADDRESS").expect("ADDRESS not defined.");
        let port = env::var("PORT").expect("PORT not defined.");

        println!("Port: {}", port);

        let bind = format!("{}:{}", address, port);

        let listener = TcpListener::bind(&bind).unwrap();
        
        self.listener = Some(listener);
        self.state = ServerState::Waiting;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_server_new() {
        let server = Server::new();

        assert_eq!(server.state, ServerState::Idle);
        assert!(server.listener.is_none());
    }
   
    #[test]
    fn test_server_start() {
        dotenvy::dotenv().expect("Error");

        let mut server = Server::new();

        server.start();

        assert_eq!(server.state, ServerState::Waiting);
        assert!(!server.listener.is_none());
    }

}
