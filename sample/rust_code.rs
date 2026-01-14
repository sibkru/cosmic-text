use std::collections::HashMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <filename>", args[0]);
        return Err("Invalid arguments".into());
    }

    let filename = &args[1];
    let contents = std::fs::read_to_string(filename)?;

    // Count word frequencies using iterators and closures
    let word_counts: HashMap<&str, usize> =
        contents
            .split_whitespace()
            .fold(HashMap::new(), |mut acc, word| {
                *acc.entry(word).or_insert(0) += 1;
                acc
            });

    // Filter words appearing more than once
    let repeated: Vec<_> = word_counts
        .iter()
        .filter(|(_, &count)| count > 1)
        .map(|(&word, &count)| (word, count))
        .collect();

    // Sort by frequency (descending) then alphabetically
    let mut sorted = repeated;
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));

    for (word, count) in sorted.iter().take(10) {
        println!("{}: {}", word, count);
    }

    // Demonstrate pattern matching with Option and Result
    let maybe_first = sorted.first();
    match maybe_first {
        Some((word, count)) => {
            println!("Most common: '{}' ({} times)", word, count);
        }
        None => {
            println!("No repeated words found");
        }
    }

    // Use if-let for simpler cases
    if let Some((word, _)) = sorted.get(1) {
        println!("Second most common: '{}'", word);
    }

    // Chained comparisons and operators that form ligatures
    let x = 10;
    let y = 20;
    let z = 30;

    // These operators form ligatures: ->, =>, ==, !=, <=, >=, |>, ::
    let _result = if x != y && y <= z { Some(x) } else { None };

    // Lambda/closure syntax
    let transform = |n: i32| n * 2;
    let filtered: Vec<_> = (0..10).filter(|&x| x != 5).collect();

    println!("Transform: {}", transform(21));
    println!("Filtered: {:?}", filtered);

    Ok(())
}

// Generic function with trait bounds
fn process<T: std::fmt::Display + Clone>(items: &[T]) -> Vec<String> {
    items.iter().map(|item| format!("{}", item)).collect()
}

// Struct with derive macros
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Config {
    name: String,
    value: i32,
    enabled: bool,
}

impl Config {
    fn new(name: &str, value: i32) -> Self {
        Self {
            name: name.to_string(),
            value,
            enabled: true,
        }
    }

    fn toggle(&mut self) -> &mut Self {
        self.enabled = !self.enabled;
        self
    }
}

// Tests module
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_new() {
        let config = Config::new("test", 42);
        assert_eq!(config.name, "test");
        assert_eq!(config.value, 42);
        assert!(config.enabled);
    }

    #[test]
    fn test_config_toggle() {
        let mut config = Config::new("test", 0);
        assert!(config.enabled);
        config.toggle();
        assert!(!config.enabled);
    }
}
