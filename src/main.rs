
use mail_server::server::Server;

use std::{
    error::Error,
    env,
    process::ExitCode,
};

fn run() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv()?;
    
    let address = env::var("ADDRESS").expect("ADDRESS not defined.");
    let port = env::var("PORT").expect("PORT not defined.");

    let mut _server = Server::new(port, address)?;

    Ok(())

}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}


