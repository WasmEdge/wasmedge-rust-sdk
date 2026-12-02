use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = env::args().nth(1).ok_or("expected a filename")?;
    let greeting = env::var("EXAMPLE_GREETING")?;
    let text = fs::read_to_string(&file)?;
    let first_line = text.lines().next().ok_or("expected a nonempty file")?;
    println!("{greeting} from WASI! {file} starts with {first_line}");
    Ok(())
}
