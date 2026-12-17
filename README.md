# privatmesser

```bash
git clone https://github.com/perfer413/privatmesser.git
cd ./privatmesser
openssl req -x509 -newkey rsa:2048 -sha256 -nodes -days 365 \
  -keyout server-key.pem -out server-cert.pem \
  -subj "/CN=localhost" \
  -addext "subjectAltName=DNS:localhost" \
  -addext "basicConstraints=critical,CA:TRUE"
cargo run --bin server > server.log 2>&1 &
cargo run --bin client
