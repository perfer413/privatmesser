//client
use rsa::{Generate, PrivateKey, PublicKey, Pkcs1v15Encrypt};
use futures::{SinkExt, StreamExt};
use tokio_tungstenite::{connect_async, tungstenite::Message};
use rsa::pkcs8::{EncodePublicKey, LineEnding};
use std::io;


#[tokio::main]
async fn main() {
    let url = "ws://localhost:8080";

    let (ws_stream, _response) = connect_async(url)
        .await
        .expect("server is not connect");

    let (mut write, mut read) = ws_stream.split();

    let priv_key = PrivateKey::generate();
    let pub_key = PublicKey::from(&priv_key);
    let pub_key_modif = format!( "000 {}", pub_key.to_public_key_pem(LineEnding::LF).expect("publick key is not convertation"));

    write.send(Message::Text(pub_key_modif.into())).await.expect("publick key error");

    let b = read.next().await.unwrap().unwrap().into_data();
    let a = decrypting(&priv_key, &b);
    println!("{}", a);
    let mut username = String::new();
    username = "001 ".to_string();
    io::stdin().read_line(&mut username).expect("Failed to read line");
    write.send(Message::Text(username.into())).await.expect("username error");

    while true {

    }

}

//расшифровка
fn decrypting(priv_key: &PrivateKey, message: &[u8]) -> String {
    let decrypted_bytes = priv_key.decrypt(Pkcs1v15Encrypt, message).expect("error convertation key");
    let decmes = String::from_utf8(decrypted_bytes);
    return decmes.expect("error return");
}

//кодирование
fn encrypting(pub_key: &PublicKey, message: &str) -> Vec<u8> {
    let mut rng = rand::rng();
    let encrypted_message = pub_key.encrypt(&mut rng, Pkcs1v15Encrypt, message.as_bytes()).expect("error rsa");
    return encrypted_message;
}