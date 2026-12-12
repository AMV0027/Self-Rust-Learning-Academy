fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * (9.0 / 5.0) + 32.0
}

fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * (5.0 / 9.0)
}

fn km_to_miles(km: f64) -> f64 {
    km * 0.621371
}

fn print_celsius_table(start: i32, end: i32){
    for c in start..=end {
        let f = celsius_to_fahrenheit(c as f64);
        println!("{c}°C = {:.2}°F", f);
    }

}

fn main() {
    println!("=== Rust Unit Converter ===");
    let c = 100.0;
    println!("{c}°C = {:.2}°F", celsius_to_fahrenheit(c));

    let f = 32.0;
    println!("{f}°F = {:.2}°C", fahrenheit_to_celsius(f));

    let start = 0.0;
    let end = 100.0;
    print_celsius_table(start as i32, end as i32);

    let km = 5.0;
    println!("{km} km = {:.2} miles", km_to_miles(km));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_celsius_to_fahrenheit() {
        assert!((celsius_to_fahrenheit(0.0) - 32.0).abs() < 1e-6);
        assert!((celsius_to_fahrenheit(100.0) - 212.0).abs() < 1e-6);
    }

    #[test]
    fn test_fahrenheit_to_celsius() {
        assert!((fahrenheit_to_celsius(32.0) - 0.0).abs() < 1e-6);
        assert!((fahrenheit_to_celsius(212.0) - 100.0).abs() < 1e-6);
    }
}
