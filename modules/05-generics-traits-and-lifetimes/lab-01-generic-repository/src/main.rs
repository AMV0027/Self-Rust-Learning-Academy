use std::collections::HashMap;

trait Repository<T> {
    fn save(&mut self, id: u32, item: T);
    fn find_by_id(&self, id: u32) -> Option<&T>;
}

struct InMemoryRepo<T> {
    items: HashMap<u32, T>,
}

impl<T> InMemoryRepo<T> {
    fn new() -> Self {
        Self {
            items: HashMap::new(),
        }
    }
}

impl<T> Repository<T> for InMemoryRepo<T> {
    fn save(&mut self, id: u32, item: T) {
        self.items.insert(id, item);
    }

    fn find_by_id(&self, id: u32) -> Option<&T> {
        self.items.get(&id)
    }
}

#[derive(Debug, PartialEq)]
struct User {
    id: u32,
    name: String,
}

fn main() {
    let mut repo = InMemoryRepo::new();
    repo.save(
        1,
        User {
            id: 1,
            name: "Alice".to_string(),
        },
    );
    println!("Saved user #1: Alice");
    println!("Found: {:?}", repo.find_by_id(1));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_save_and_find() {
        let mut repo = InMemoryRepo::new();
        let user = User {
            id: 10,
            name: "Bob".to_string(),
        };
        repo.save(10, user);
        assert_eq!(repo.find_by_id(10).map(|u| u.name.as_str()), Some("Bob"));
        assert_eq!(repo.find_by_id(99), None);
    }
}
