use wasmedge_wasi_socket::ToSocketAddrs;

fn main() -> std::io::Result<()> {
    let mut addresses = ("localhost", 3000).to_socket_addrs()?;
    let address = addresses
        .find(|address| address.ip().is_loopback() && address.port() == 3000)
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::AddrNotAvailable,
                "expected a loopback address for localhost",
            )
        })?;
    println!("localhost resolves to {address}");
    Ok(())
}
