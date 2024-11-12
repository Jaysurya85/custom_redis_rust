// use tokio::io::{AsyncReadExt, AsyncWriteExt};
// use tokio::net::TcpListener;
//
//
// #[tokio::main]
// async fn main() {
//     let listener = TcpListener::bind("127.0.0.1:6379").await.unwrap();
//     println!("connection made");
//     loop {
//         match listener.accept().await {
//             Ok((mut socket, _)) => {
//                 println!("accepted new connection {:?}", socket);
//                 tokio::spawn(async move {
//                     println!("inside spawn");
//                     let mut buffer = [0; 512];
//                     loop {
//                         let bytes_read = socket.read(&mut buffer).await.unwrap();
//                         if bytes_read == 0 {
//                             break;
//                         }
//                         socket.write(b"+PONG\r\n").await.unwrap();
//                     }
//                 });
//             }
//             Err(e) => {
//                 println!("There was an error {:}", e);
//             }
//         };
//     }
// }
use std::io;
pub mod resp_data;
mod resp_parser;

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

fn main() {
    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(_n) => {
            let string_input = resp_parser::convert_to_string(&input);
            println!("input is {}", string_input);
            if string_input.contains("PING") {
                let response = ping_response();
                println!("{}", response);
            }
            if string_input.contains("ECHO") {
                let response = echo_response(&string_input);
                println!("{}", response);
            }
        }
        Err(e) => {
            println!("error : {}", e);
        }
    }
}
