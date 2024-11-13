pub mod resp_data;
mod resp_parser;
use std::collections::HashMap;
use std::sync::Arc;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::Mutex;

fn ping_response() -> String {
    let string_response = "PONG";
    resp_parser::convert_to_resp(string_response, resp_data::RespDataType::SimpleString)
}

fn echo_response(string_input: &str) -> String {
    let string_input_vec: Vec<&str> = string_input.split(" ").collect();
    let output = string_input_vec[1];
    resp_parser::convert_to_resp(output, resp_data::RespDataType::BulkString)
}

fn set_response(string_input: &str, map: &mut HashMap<String, String>) -> String {
    let string_input_vec: Vec<&str> = string_input.split(" ").collect();
    let key = string_input_vec[1];
    let value = string_input_vec[2];
    map.insert(key.to_string(), value.to_string());
    let output = "OK";
    resp_parser::convert_to_resp(output, resp_data::RespDataType::SimpleString)
}

fn get_response(string_input: &str, map: &HashMap<String, String>) -> String {
    let string_input_vec: Vec<&str> = string_input.split(" ").collect();
    let input = string_input_vec[1];
    match map.get(input) {
        Some(output) => {
            println!("output is {}", output);
            resp_parser::convert_to_resp(output, resp_data::RespDataType::BulkString)
        }
        None => resp_parser::convert_to_resp("", resp_data::RespDataType::BulkString),
    }
}
#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:6379").await.unwrap();
    println!("connection made");
    let redis_storage: Arc<Mutex<HashMap<String, String>>> = Arc::new(Mutex::new(HashMap::new()));
    loop {
        let arc_map = Arc::clone(&redis_storage);
        match listener.accept().await {
            Ok((mut socket, _)) => {
                println!("accepted new connection {:?}", socket);
                tokio::spawn(async move {
                    println!("inside spawn");
                    let mut buffer = [0; 512];
                    loop {
                        let bytes_read = socket.read(&mut buffer).await.unwrap();
                        if bytes_read == 0 {
                            break;
                        }
                        match String::from_utf8(buffer[..bytes_read].to_vec()) {
                            Ok(resp_input) => {
                                let string_input = resp_parser::convert_to_string(&resp_input);
                                println!("input is {}", string_input);
                                if string_input.contains("PING") {
                                    let response = ping_response();
                                    println!("output is {}", response);
                                    socket.write_all(response.as_bytes()).await.unwrap();
                                } else if string_input.contains("ECHO") {
                                    let response = echo_response(&string_input);
                                    println!("output is {}", response);
                                    socket.write_all(response.as_bytes()).await.unwrap();
                                } else if string_input.contains("SET") {
                                    let mut map = arc_map.lock().await;
                                    let response = set_response(&string_input, &mut map);
                                    println!("output is {}", response);
                                    socket.write_all(response.as_bytes()).await.unwrap();
                                } else if string_input.contains("GET") {
                                    let map = arc_map.lock().await;
                                    let response = get_response(&string_input, &map);
                                    println!("output is {}", response);
                                    socket.write_all(response.as_bytes()).await.unwrap();
                                }
                            }
                            Err(e) => panic!("Wrong input {:?}", e),
                        }
                    }
                });
            }
            Err(e) => {
                println!("There was an error {:}", e);
            }
        };
    }
}
