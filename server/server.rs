//server
use ecies_post_quantum::config::AsymmetricAlgorithm;
use ecies_post_quantum::utils::generate_keypair;
use ecies_post_quantum::{decrypt, encrypt};
use std::net::SocketAddr;
//use rsa::pkcs8::{LineEnding, DecodePublicKey};
//use rsa::{PublicKey, Pkcs1v15Encrypt, Generate, PrivateKey};
use futures::{SinkExt, StreamExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast;
use tokio_tungstenite::{accept_async, tungstenite::Message};
//use rsa::pkcs8::EncodePublicKey;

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

    //let priv_key = PrivateKey::generate();
    //let pub_key = PublicKey::from(&priv_key);
    //let pub_key_modif = format!( "{}", pub_key.to_public_key_pem(LineEnding::LF).expect("publick key is not convertation"));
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
                            let all_ok: &[u8] = b"all ok";
                            let all_ok_msg = encrypt(pub_key_client, all_ok).expect("encryption failed");
                            write.send(all_ok_msg.clone().into()).await.expect("publick key error");
                            write.send(publick_key_server.as_bytes().into()).await.expect("publick key error");
                            let mut client_all_ok = read.next().await.expect("error").expect("error");
                            let client_all_ok = client_all_ok.into_data();
                            let client_all_ok = decrypt(secret_key_server.as_bytes(), &client_all_ok).expect("error");
                            println!("{}", String::from_utf8_lossy(&client_all_ok));
                            //let pub_key_modif = format!( "000 {}", pub_key_client.to_public_key_pem(LineEnding::LF).expect("publick key is not convertation"));
                            //let pub_key_serv_modif = pub_key.to_public_key_pem(LineEnding::LF).expect("publick key is not convertation");
                            //write.send(Message::Text(pub_key_serv_modif.clone().into())).await.expect("publick key error");
                            //let b = read.next().await.unwrap().unwrap().into_data();
                            //let a = decrypting(&priv_key, &b);
                            //println!("{}", a)
                        }
                        else if indificator == b"001 " {
                            //let authentication = decrypting(&priv_key, &input_mes[4..]);
                            //println!("{:?}", authentication);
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

//кодирование
//fn encrypting(pub_key: &PublicKey, message: &str) -> Vec<u8> {
//    let mut rng = rand::rng();
//    let encrypted_message = pub_key.encrypt(&mut rng, Pkcs1v15Encrypt, message.as_bytes()).expect("error rsa");
//    return encrypted_message;
//}

//расшифровка
//fn decrypting(priv_key: &PrivateKey, message: &[u8]) -> String {
//    let decrypted_bytes = priv_key.decrypt(Pkcs1v15Encrypt, message).expect("error convertation key");
//    let decmes = String::from_utf8(decrypted_bytes);
//    return decmes.expect("error return");
//}
