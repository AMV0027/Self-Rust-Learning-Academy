use std::env;

#[derive(Debug, PartialEq)]
struct Task {
    id: usize,
    title: String,
    done: bool,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    println!("CLI Todo Manager starter. Args received: {args:?}");
    println!("Follow projects/01-cli-todo-manager/README.md to implement Milestone 1-4.");
}
