pub mod resp_data;
mod resp_parser;
use std::collections::HashMap;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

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

async fn set_response(string_input: &str, arc_map: &Arc<Mutex<HashMap<String, String>>>) -> String {
    let mut map = arc_map.lock().await;
    let string_input_vec: Vec<&str> = string_input.split(" ").collect();
    let key = string_input_vec[1].to_string();
    let value = string_input_vec[2].to_string();
    map.insert(key.clone(), value);
    if string_input_vec.len() > 3 {
        let time_in_millis: u64 = string_input_vec[4].parse().expect("Not a integer");
        set_counter(time_in_millis, key, arc_map).await;
    }
    let output = "OK";
    resp_parser::convert_to_resp(output, resp_data::RespDataType::SimpleString)
}

async fn set_counter(
    time_in_millis: u64,
    key: String,
    arc_map: &Arc<Mutex<HashMap<String, String>>>,
) {
    let arc_map_copy = Arc::clone(&arc_map);
    tokio::spawn(async move {
        thread::sleep(Duration::from_millis(time_in_millis));
        let mut map = arc_map_copy.lock().await;
        match map.remove(&key) {
            Some(value) => println!("key removed {}", value),
            None => panic!("no key to remove"),
        };
    });
}

// fn set_timed_response(
//     string_input: &str,
//     time_in_milli_seconds: u64,
//     map: &mut HashMap<String, String>,
// ) -> String {
//     let string_input_vec: Vec<&str> = string_input.split(" ").collect();
//     let key = string_input_vec[1].to_string();
//     let value = string_input_vec[2].to_string();
//     map.insert(key.clone(), value);
//     tokio::spawn(async move {
//         thread::sleep(Duration::from_millis(time_in_milli_seconds));
//         match map.remove(&key) {
//             Some(value) => println!("key removed {}", value),
//             None => panic!("no key to remove"),
//         };
//     });
//     let output = "OK";
//     resp_parser::convert_to_resp(output, resp_data::RespDataType::SimpleString)
// }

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

fn extract_command(string_input: &str) -> &str {
    let input_vec = string_input.split(" ").nth(0);
    match input_vec {
        Some(command) => command,
        None => "",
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
                                let command = extract_command(&string_input);
                                let response = match command {
                                    "PING" => ping_response(),
                                    "ECHO" => echo_response(&string_input),
                                    "SET" => set_response(&string_input, &arc_map).await,
                                    "GET" => {
                                        let map = arc_map.lock().await;
                                        get_response(&string_input, &map)
                                    }
                                    _ => panic!("wrong command"),
                                };
                                println!("response is {}", response);
                                socket.write_all(response.as_bytes()).await.unwrap();
                            }
                            Err(e) => panic!("Wrong input {:?}", e),
                        };
                    }
                });
            }
            Err(e) => {
                println!("There was an error {:}", e);
            }
        };
    }
}
