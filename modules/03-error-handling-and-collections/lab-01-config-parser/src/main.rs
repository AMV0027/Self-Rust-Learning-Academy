use std::collections::HashMap;

#[derive(Debug, PartialEq)]
enum ConfigError {
    InvalidFormat(String),
    EmptyKey,
}

fn parse_config(input: &str) -> Result<HashMap<String, String>, ConfigError> {
    let mut map = HashMap::new();
    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (key, value) = trimmed
            .split_once('=')
            .ok_or_else(|| ConfigError::InvalidFormat(format!("missing '=' in: {trimmed}")))?;
        let key = key.trim();
        if key.is_empty() {
            return Err(ConfigError::EmptyKey);
        }
        map.insert(key.to_string(), value.trim().to_string());
    }
    Ok(map)
}

fn main() {
    let valid = "host=127.0.0.1\nport=8080\n";
    match parse_config(valid) {
        Ok(cfg) => println!("Parsed config: {cfg:?}"),
        Err(e) => eprintln!("Unexpected error: {e:?}"),
    }

    let invalid = "bad_line";
    if let Err(e) = parse_config(invalid) {
        println!("Error on invalid line: {e:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_config() {
        let cfg = parse_config("host = localhost\nport = 3000").expect("valid config");
        assert_eq!(cfg.get("host").map(String::as_str), Some("localhost"));
        assert_eq!(cfg.get("port").map(String::as_str), Some("3000"));
    }

    #[test]
    fn test_invalid_config() {
        let err = parse_config("no_equals_here").unwrap_err();
        assert_eq!(
            err,
            ConfigError::InvalidFormat("missing '=' in: no_equals_here".to_string())
        );
    }
}
