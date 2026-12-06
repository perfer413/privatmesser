//server
use std::net::SocketAddr;
use rsa::{Generate, PrivateKey, PublicKey};
use rsa::pkcs8::{EncodePublicKey, LineEnding};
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
                    println!("{:?}", msg.clone())
                } else if msg.is_close() {
                    break;
                }
            }
            else => break,
        }
    }

    println!("client {} is off", peer_addr);
}                        
