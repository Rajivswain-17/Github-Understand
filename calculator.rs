fn add(a: f64, b: f64) -> f64 {
    a + b
}

fn subtract(a: f64, b: f64) -> f64 {
    a - b
}

fn multiply(a: f64, b: f64) -> f64 {
    a * b
}

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        return Err("Cannot divide by zero".to_string());
    }
    Ok(a / b)
}

fn power(a: f64, b: f64) -> f64 {
    a.powf(b)
}

fn main() {
    println!("2 + 3 = {}", add(2.0, 3.0));
    println!("5 - 2 = {}", subtract(5.0, 2.0));
    println!("4 * 3 = {}", multiply(4.0, 3.0));
    match divide(10.0, 2.0) {
        Ok(result) => println!("10 / 2 = {result}"),
        Err(e) => eprintln!("Error: {e}"),
    }
    println!("2 ** 3 = {}", power(2.0, 3.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_operations() {
        assert_eq!(add(2.0, 3.0), 5.0);
        assert_eq!(subtract(5.0, 2.0), 3.0);
        assert_eq!(multiply(4.0, 3.0), 12.0);
        assert_eq!(divide(10.0, 2.0), Ok(5.0));
        assert!((power(2.0, 3.0) - 8.0).abs() < 1e-9);
    }

    #[test]
    fn divide_by_zero_is_an_error() {
        assert!(divide(1.0, 0.0).is_err());
    }
}
