
use mail_server::server::Server;

use std::{
    error::Error,
    env
};

fn main() -> Result<(), Box<dyn Error>> {

    dotenvy::dotenv()?;
    
    let mut server = Server::new();

    server.start();

    Ok(())
}


