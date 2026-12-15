// rustup target add wasm32-wasip1
// rustc hello.rs --target=wasm32-wasip1 -o hello.wasm
fn main() {
    for arg in std::env::args() {
        println!("[hello] arg: {}", arg);
    }

    let val = std::env::var("ENV").expect("failed to get environment variable: ENV");
    println!("[hello] ENV={val}");

    println!("[hello] Done!");
}
