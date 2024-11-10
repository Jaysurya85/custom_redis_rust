#![allow(unused_imports)]
use std::io::{Read, Write};
use std::net::TcpListener;

fn _ping_output(input: &String) -> &str {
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
                loop {
                    match socket.read(&mut buffer) {
                        Ok(bytes_read) => {
                            let _input: String =
                                String::from_utf8_lossy(&buffer[..bytes_read]).to_string();
                            println!("input is {:?}", &buffer[..bytes_read]);
                            socket.write_all(b"+PONG\r\n").unwrap();
                            // for _ in 0..input.matches("PING").count() {
                            //     socket.write_all(b"+PONG\r\n").unwrap();
                            // }
                        }
                        Err(e) => println!("Error occured {:?}", e),
                    };
                }
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
