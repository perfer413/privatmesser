//client
use rsa::{Generate, PrivateKey, PublicKey};
use futures::{SinkExt, StreamExt};
use tokio_tungstenite::{connect_async, tungstenite::Message};
use rsa::pkcs8::{EncodePublicKey, LineEnding};

#[tokio::main]
async fn main() {
    let url = "ws://localhost:8080";

    let (ws_stream, _response) = connect_async(url)
        .await
        .expect("server is not connect");

    let (mut write, mut read) = ws_stream.split();

    let priv_key = PrivateKey::generate();
    let pub_key = PublicKey::from(&priv_key);
    
    write.send(Message::Text(pub_key.to_public_key_pem(LineEnding::LF).expect("publick key is not convertation").into())).await.expect("publick key error");

    println!("{}", pub_key.to_public_key_pem(LineEnding::LF).expect("publick key is not convertation"));
}
