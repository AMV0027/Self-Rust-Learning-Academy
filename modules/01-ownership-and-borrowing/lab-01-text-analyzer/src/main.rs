fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

fn longest_word(text: &str) -> &str {
    text.split_whitespace()
        .max_by_key(|word| word.len())
        .unwrap_or("")
}

fn main() {
    let sample = String::from("Rust gives you memory safety without garbage collection");
    println!("Text: \"{sample}\"");
    println!("Words: {}", count_words(&sample));
    println!("Longest word: \"{}\"", longest_word(&sample));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_words() {
        assert_eq!(count_words("hello world"), 2);
        assert_eq!(count_words("   "), 0);
    }

    #[test]
    fn test_longest_word() {
        assert_eq!(longest_word("one three eleven"), "eleven");
        assert_eq!(longest_word(""), "");
    }
}
