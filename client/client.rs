//client
use ecies_post_quantum::config::AsymmetricAlgorithm;
use ecies_post_quantum::utils::generate_keypair;
use ecies_post_quantum::{decrypt, encrypt};
use futures::{SinkExt, StreamExt};
use tokio_tungstenite::{connect_async_tls_with_config,Connector,};
use std::io;


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = "wss://localhost:8080";

    let Ok((secret_key, publick_key)) = generate_keypair(AsymmetricAlgorithm::MlKem768) else { todo!() };

    let cert = native_tls::Certificate::from_pem(
        include_bytes!("../server-cert.pem")
    )?;

    let tls_connector = native_tls::TlsConnector::builder().add_root_certificate(cert).build()?;
    
    let connector = Connector::NativeTls(tls_connector);

    let (ws_stream, _response) = connect_async_tls_with_config(url,None,false,Some(connector),).await.expect("server is not connect");

    let (mut write, mut read) = ws_stream.split();

    let mut auth = String::new();
    let mut username = String::new();
    let mut paswd = String::new();

    let mut pub_key_input = vec![b'0' , b'0', b'0', b' '];
    pub_key_input.extend_from_slice(publick_key.as_bytes());
    write.send(pub_key_input.into()).await.expect("publick key error");
    let mut server_all_ok = read.next().await.expect("error").expect("error");
    let server_all_ok = server_all_ok.into_data();
    let server_all_ok = decrypt(secret_key.as_bytes(), &server_all_ok).expect("error");
    println!("{}", String::from_utf8_lossy(&server_all_ok));

    let server_key = read.next().await.expect("stream closed").expect("read failed");
    let server_key_vec = server_key.into_data();
    let server_key: &[u8] = &server_key_vec;
    let all_ok: &[u8] = b"publick key is OK";
    let all_ok_msg = encrypt(server_key, all_ok).expect("encryption failed");
    write.send(all_ok_msg.clone().into()).await.expect("publick key error");

    println!("1 - регистрация, 2 - вход");
    io::stdin().read_line(&mut auth).expect("Failed to read line");

    println!("напиши свой тэг или тэг который хочешь");
    io::stdin().read_line(&mut username).expect("Failed to read line");

    println!("напиши пароль");
    io::stdin().read_line(&mut paswd).expect("Failed to read line");

    let mut authentication = format!("{} {} {}", auth.trim(), username.trim(), paswd.trim());
    let authentication: &[u8] = authentication.as_bytes();

    pub_key_input = vec![b'0' , b'0', b'1', b' '];
    pub_key_input.extend_from_slice(&encrypt(server_key, authentication).expect("encryption failed"));
    write.send(pub_key_input.clone().into()).await.expect("publick key error");

    Ok(())
}
