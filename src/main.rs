use std::{
        net::{ TcpListener, TcpStream },
        io::{ BufReader, prelude::* }        
    };

fn main() {
    let listener = TcpListener::bind("127.0.0.1:4567").unwrap();

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        
        println!("Connection Established");

        handle_connection(stream);
    }
}

fn handle_connection(mut stream: TcpStream) {
    let response = String::from("220 mail.example.com ESMTP\r\n");

    stream.write_all(response.as_bytes()).unwrap();
}
