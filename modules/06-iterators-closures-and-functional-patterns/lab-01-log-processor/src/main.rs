fn extract_errors(logs: &str) -> Vec<&str> {
    logs.lines()
        .filter_map(|line| line.trim().strip_prefix("ERROR: "))
        .collect()
}

fn main() {
    let logs = "\
        INFO: Server started on port 8080\n\
        ERROR: DB connection failed\n\
        WARN: High memory usage\n\
        ERROR: Timeout on /api/users\n";

    let errors = extract_errors(logs);
    println!("Error count: {}", errors.len());
    println!("Errors: {errors:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_errors() {
        let logs = "INFO: ok\nERROR: boom\nWARN: meh\nERROR: crash";
        assert_eq!(extract_errors(logs), vec!["boom", "crash"]);
    }
}
