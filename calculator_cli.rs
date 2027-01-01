use std::io::{self, Write};

fn calculate(a: f64, op: &str, b: f64) -> Result<f64, String> {
    match op {
        "+" => Ok(a + b),
        "-" => Ok(a - b),
        "*" => Ok(a * b),
        "/" if b == 0.0 => Err("Cannot divide by zero".to_string()),
        "/" => Ok(a / b),
        "**" => Ok(a.powf(b)),
        _ => Err(format!("Unknown operator: {op}")),
    }
}

fn parse_number(text: &str) -> Result<f64, String> {
    text.parse()
        .map_err(|_| format!("Not a valid number: {text}"))
}

fn evaluate(line: &str) -> Result<f64, String> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    match parts.as_slice() {
        [a, op, b] => calculate(parse_number(a)?, op, parse_number(b)?),
        _ => Err("Use the format: 2 + 3".to_string()),
    }
}

fn main() -> io::Result<()> {
    println!("Operators: + - * / **   Type 'quit' to exit.");

    loop {
        print!("> ");
        io::stdout().flush()?;

        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            break; // End of input
        }

        match line.trim() {
            "" => continue,
            "quit" | "exit" => break,
            input => match evaluate(input) {
                Ok(result) => println!("{result}"),
                Err(e) => println!("Error: {e}"),
            },
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_expressions() {
        assert_eq!(evaluate("2 + 3"), Ok(5.0));
        assert_eq!(evaluate("5 - 2"), Ok(3.0));
        assert_eq!(evaluate("4 * 3"), Ok(12.0));
        assert_eq!(evaluate("10 / 4"), Ok(2.5));
        assert!((evaluate("2 ** 3").unwrap() - 8.0).abs() < 1e-9);
    }

    #[test]
    fn rejects_bad_input() {
        assert!(evaluate("1 / 0").is_err());
        assert!(evaluate("2 +").is_err());
        assert!(evaluate("two + 3").is_err());
        assert!(evaluate("2 % 3").is_err());
    }
}
