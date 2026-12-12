pub struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl Config {
    pub fn build(args: &[String]) -> Result<Self, &'static str> {
        if args.len() < 3 {
            return Err("Usage: minigrep <query> <file_path> [--ignore-case]");
        }
        let query = args[1].clone();
        let file_path = args[2].clone();
        let ignore_case = args.get(3).is_some_and(|flag| flag == "--ignore-case");
        Ok(Self {
            query,
            file_path,
            ignore_case,
        })
    }
}
