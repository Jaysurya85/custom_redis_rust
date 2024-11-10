#![allow(unused_imports)]
use std::io::{Read, Write};
use std::net::TcpListener;

fn ping_output(input: &String) -> &str {
    let actual_input = &input[5..];
    if actual_input.len() == 0 {
        return "PONG";
    }
    actual_input.trim()
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();
    println!("connection made");
    for stream in listener.incoming() {
        match stream {
            Ok(mut socket) => {
                println!("accepted new connection {:?}", socket);
                let mut buffer = [0; 512];
                match socket.read(&mut buffer) {
                    Ok(bytes_read) => {
                        let input: String =
                            String::from_utf8_lossy(&buffer[..bytes_read]).to_string();
                        if input.contains("PING") {
                            let output = ping_output(&input);
                            println!("+{}/r/n", output);
                        }
                    }
                    Err(e) => println!("Error occured {:?}", e),
                };
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
