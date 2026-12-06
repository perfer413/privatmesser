use rsa::{Generate, PrivateKey, PublicKey};

fn main() {
    let priv_key = PrivateKey::generate();
    let pub_key = PublicKey::from(&priv_key);
    println!("{:?}", pub_key);
}
