use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut name = String::new();
    let mut age = String::new();

    print!("Enter your name: ");
    io::stdout().flush()?;
    io::stdin().read_line(&mut name)?;

    print!("Enter your age: ");
    io::stdout().flush()?;
    io::stdin().read_line(&mut age)?;

    match age.trim().parse::<u8>() {
        Ok(age) => {
            println!("Hello, {}!", name.trim());
            println!("You are {} years old.", age);
        }
        Err(_) => println!("Please enter a valid age."),
    }

    Ok(())
}
