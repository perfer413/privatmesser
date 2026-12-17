//server
use ecies_post_quantum::config::AsymmetricAlgorithm;
use ecies_post_quantum::utils::generate_keypair;
use ecies_post_quantum::{decrypt, encrypt};
use std::net::SocketAddr;
use futures::{SinkExt, StreamExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast;
use tokio_tungstenite::{accept_async, tungstenite::Message};
use rcgen::generate_simple_self_signed;
use native_tls::Identity;
use tokio_native_tls::{TlsAcceptor, TlsStream};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("0.0.0.0:8080").await?;
    let (tx, _rx) = broadcast::channel::<(SocketAddr, Message)>(100);

    let cert_pem = std::fs::read("server-cert.pem").expect("cannot read server certificate");
    let key_pem = std::fs::read("server-key.pem").expect("cannot read server private key");

    let identity = Identity::from_pkcs8(&cert_pem, &key_pem)
        .expect("cannot load server identity");

    let acceptor = TlsAcceptor::from(
        native_tls::TlsAcceptor::new(identity).expect("tls acceptor failed")
    );

    while let Ok((stream, peer_addr)) = listener.accept().await {
        let tx = tx.clone();
        let acceptor = acceptor.clone();

        tokio::spawn(async move {
            if let Ok(tls_stream) = acceptor.accept(stream).await {
                addcl(tls_stream, peer_addr, tx).await;
            } else {
                eprintln!("TLS handshake failed for {}", peer_addr);
            }
        });
    }

    Ok(())
}

async fn addcl(
    stream: TlsStream<TcpStream>,
    peer_addr: SocketAddr,
    tx: broadcast::Sender<(SocketAddr, Message)>,
) {
    let Ok(ws_stream) = accept_async(stream).await else { return };
    let (mut write, mut read) = ws_stream.split();

    let Ok((secret_key_server, publick_key_server)) = generate_keypair(AsymmetricAlgorithm::MlKem768) else { todo!() };

    loop {
        tokio::select! {
            Some(Ok(msg)) = read.next() => {
                if msg.is_text() || msg.is_binary() {
                    let input_mes = msg.into_data();
                    println!("{:?}", input_mes);

                    if input_mes.len() >= 4{
                        let indificator = &input_mes[0..4];
                        if indificator == b"000 " {
                            let pub_key_client: &[u8] = &input_mes[4..];
                            println!("{:?}", pub_key_client);  
                            let all_ok: &[u8] = b"publick key is OK";
                            let all_ok_msg = encrypt(pub_key_client, all_ok).expect("encryption failed");
                            write.send(all_ok_msg.clone().into()).await.expect("publick key error");
                            write.send(publick_key_server.as_bytes().into()).await.expect("publick key error");
                            let mut client_all_ok = read.next().await.expect("error").expect("error");
                            let client_all_ok = client_all_ok.into_data();
                            let client_all_ok = decrypt(secret_key_server.as_bytes(), &client_all_ok).expect("error");
                            println!("{}", String::from_utf8_lossy(&client_all_ok));
                        }
                        else if indificator == b"001 " {
                            let mut authentication: &[u8] = &input_mes[4..];
                            let authentication: &[u8] = &decrypt(secret_key_server.as_bytes(), &authentication).expect("error");
                            println!("{:?}", String::from_utf8_lossy(&authentication))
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