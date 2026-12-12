use std::sync::{Arc, Mutex};
use std::thread;

fn run_jobs(job_count: usize) -> usize {
    let completed = Arc::new(Mutex::new(0usize));
    let mut handles = Vec::with_capacity(job_count);

    for id in 1..=job_count {
        let completed_ref = Arc::clone(&completed);
        let handle = thread::spawn(move || {
            println!("Worker processed job {id}");
            let mut count = completed_ref.lock().expect("mutex poisoned");
            *count += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().expect("worker thread panicked");
    }

    let total = *completed.lock().expect("mutex poisoned");
    total
}

fn main() {
    let total = run_jobs(4);
    println!("Final completed count: {total}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_run_jobs() {
        assert_eq!(run_jobs(5), 5);
    }
}
