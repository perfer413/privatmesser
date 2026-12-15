//client
use ecies_post_quantum::config::AsymmetricAlgorithm;
use ecies_post_quantum::utils::generate_keypair;
use ecies_post_quantum::{decrypt, encrypt};
//use rsa::{Generate, PrivateKey, PublicKey, Pkcs1v15Encrypt};
use futures::{SinkExt, StreamExt};
use tokio_tungstenite::{connect_async, tungstenite::Message};
//use rsa::pkcs8::{DecodePublicKey, EncodePublicKey, LineEnding};
use std::io;


#[tokio::main]
async fn main() {
    let url = "ws://localhost:8080";

    let Ok((secret_key, publick_key)) = generate_keypair(AsymmetricAlgorithm::MlKem768) else { todo!() };

    let (ws_stream, _response) = connect_async(url)
        .await
        .expect("server is not connect");

    let (mut write, mut read) = ws_stream.split();

    //let priv_key = PrivateKey::generate();
    //let pub_key = PublicKey::from(&priv_key);
    let mut auth = String::new();
    let mut username = String::new();
    let mut paswd = String::new();
    //let pub_key_modif = format!( "000 {}", pub_key.to_public_key_pem(LineEnding::LF).expect("publick key is not convertation"));

    //write.send(Message::Text(pub_key_modif.into())).await.expect("publick key error");
    let mut pub_key_input = vec![b'0' , b'0', b'0', b' '];
    pub_key_input.extend_from_slice(publick_key.as_bytes());
    write.send(pub_key_input.into()).await.expect("publick key error");
    let mut server_all_ok = read.next().await.expect("error").expect("error");
    let server_all_ok = server_all_ok.into_data();
    let server_all_ok = decrypt(secret_key.as_bytes(), &server_all_ok).expect("error");
    println!("{}", String::from_utf8_lossy(&server_all_ok));

    let server_key = read.next().await.expect("stream closed").expect("read failed");
    let server_key: &[u8] = &server_key.into_data();
    let all_ok: &[u8] = b"all ok";
    let all_ok_msg = encrypt(server_key, all_ok).expect("encryption failed");
    write.send(all_ok_msg.clone().into()).await.expect("publick key error");
    //let pub_key_server = PublicKey::from_public_key_pem(&server_key).expect("error key is not in format");

    //println!("{}", server_key);

    //write.send(Message::Binary(encrypting(&pub_key_server, all_ok).into())).await;
    //println!("{}", all_ok);

    println!("1 - регистрация, 2 - вход");
    io::stdin().read_line(&mut auth).expect("Failed to read line");
    println!("напиши свой тэг или тэг который хочешь");
    io::stdin().read_line(&mut username).expect("Failed to read line");
    println!("напиши пароль");
    io::stdin().read_line(&mut paswd).expect("Failed to read line");
    let authentication = format!("{} {} {}", auth.trim(), username.trim(), paswd.trim());
    println!("{}", authentication);

    //let auth_in_msg = encrypting(&pub_key_server, &authentication);
    //vec добавляет начальные байты для проверки
    let mut msg_to_auth = vec![b'0' , b'0', b'1', b' '];
    //добавляем сами пороли
    //msg_to_auth.extend(auth_in_msg);
    //write.send(Message::Binary(msg_to_auth.into())).await;

    loop {
        
    }
}

//расшифровка
//fn decrypting(priv_key: &PrivateKey, message: &[u8]) -> String {
//    let decrypted_bytes = priv_key.decrypt(Pkcs1v15Encrypt, message).expect("error convertation key");
//    let decmes = String::from_utf8(decrypted_bytes);
//    return decmes.expect("error return");
//}

//кодирование
//fn encrypting(pub_key: &PublicKey, message: &str) -> Vec<u8> {
//    let mut rng = rand::rng();
//    let encrypted_message = pub_key.encrypt(&mut rng, Pkcs1v15Encrypt, message.as_bytes()).expect("error rsa");
//    return encrypted_message;
//}
