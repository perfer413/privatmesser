//server
use std::net::SocketAddr;
use rsa::pkcs8::{LineEnding, DecodePublicKey};
use rsa::{PublicKey, Pkcs1v15Encrypt, Generate, PrivateKey};
use futures::{SinkExt, StreamExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast;
use tokio_tungstenite::{accept_async, tungstenite::Message};

#[tokio::main]
async fn main() {
    let addr = "localhost:8080";
    let listener = TcpListener::bind(addr).await.expect("server is not start");
    let (tx, _rx) = broadcast::channel::<(SocketAddr, Message)>(100);

    while let Ok((stream, peer_addr)) = listener.accept().await {
        println!("client is on");
        let tx = tx.clone();
        let mut rx = tx.subscribe();
        
        tokio::spawn(async move {
            addcl(stream, peer_addr, tx, rx).await;
        });
    }
}

async fn addcl(
    stream: TcpStream,
    peer_addr: SocketAddr,
    tx: broadcast::Sender<(SocketAddr, Message)>,
    mut rx: broadcast::Receiver<(SocketAddr, Message)>,
) {
    let Ok(ws_stream) = accept_async(stream).await else { return };
    let (mut write, mut read) = ws_stream.split();

    loop {
        tokio::select! {
            Some(Ok(msg)) = read.next() => {
                if msg.is_text() || msg.is_binary() {
                    let input_mes = msg.to_text().expect("error message");
                    println!("{}", input_mes);
                    if input_mes.len() >= 2{
                        let indificator = &input_mes[0..3];
                        if indificator == "00 " {
                            let pub_key = PublicKey::from_public_key_pem(&input_mes[3..]).expect("error key is not in format");
                            let all_ok = "all ok";
                            write.send(Message::Binary(encrypting(input_mes, all_ok).into())).await;
                        }
                    }
                } else if msg.is_close() {
                    break;
                }
            }
            else => break,
        }
    }

    println!("client {} is off", peer_addr);
}  

//расшифровка
fn decrypting(pub_key: &PrivateKey, message: &[u8]) -> String {
    let decrypted_bytes = pub_key.decrypt(Pkcs1v15Encrypt, message).expect("error convertation key");
    let decmes = String::from_utf8(decrypted_bytes);
    return decmes.expect("error return");
}

//кодирование(первоначальное для ключа)
fn encrypting(input_mes: &str, message: &str) -> Vec<u8> {
    let mut rng = rand::rng();
    let pub_key = PublicKey::from_public_key_pem(&input_mes[3..]).expect("error key is not in format");
    let encrypted_message = pub_key.encrypt(&mut rng, Pkcs1v15Encrypt, message.as_bytes()).expect("error rsa");
    return encrypted_message;
}