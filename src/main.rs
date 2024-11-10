use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

fn _ping_output(input: &String) -> &str {
    let actual_input = &input[5..];
    if actual_input.len() == 0 {
        return "PONG";
    }
    actual_input.trim()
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
                        socket.write(b"+PONG\r\n").await.unwrap();
                    }
                });
            }
            Err(e) => {
                println!("There was an error {:}", e);
            }
        };
    }
}
