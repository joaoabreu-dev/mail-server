
use mail_server::server::Server;

use std::{
    error::Error,
    env
};

fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv()?;
    
    let address = env::var("ADDRESS").expect("ADDRESS not defined.");
    let port = env::var("PORT").expect("PORT not defined.");

    let mut server = Server::new(port, address)?;

    Ok(())
}


