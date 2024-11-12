pub mod resp_data;
mod resp_parser;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

fn ping_response() -> String {
    let string_response = "PONG";
    resp_parser::convert_to_resp(string_response, resp_data::RespDataType::SimpleString)
}

fn echo_response(string_input: &str) -> String {
    let mut string_input_vec = string_input.split(" ");
    if let Some(s) = string_input_vec.nth(1) {
        resp_parser::convert_to_resp(s, resp_data::RespDataType::BulkString)
    } else {
        resp_parser::convert_to_resp("", resp_data::RespDataType::BulkString)
    }
}

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:6379").await.unwrap();
    println!("connection made");
    loop {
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
                                    socket.write_all(response.as_bytes()).await.unwrap();
                                }
                                if string_input.contains("ECHO") {
                                    let response = echo_response(&string_input);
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
