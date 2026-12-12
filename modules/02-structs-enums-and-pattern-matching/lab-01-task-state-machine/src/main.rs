#[derive(Debug, PartialEq)]
enum TaskStatus {
    Pending,
    InProgress(u8),
    Completed,
}

struct Task {
    id: u32,
    title: String,
    status: TaskStatus,
}

impl Task {
    fn new(id: u32, title: &str) -> Self {
        Self {
            id,
            title: title.to_string(),
            status: TaskStatus::Pending,
        }
    }

    fn set_status(&mut self, status: TaskStatus) {
        self.status = status;
    }

    fn summary(&self) -> String {
        let state = match &self.status {
            TaskStatus::Pending => "Pending".to_string(),
            TaskStatus::InProgress(pct) => format!("InProgress ({pct}%)"),
            TaskStatus::Completed => "Completed".to_string(),
        };
        format!("Task #{}: {} -> {}", self.id, self.title, state)
    }
}

fn main() {
    let mut task = Task::new(1, "Build API");
    println!("{}", task.summary());

    task.set_status(TaskStatus::InProgress(50));
    println!("{}", task.summary());

    task.set_status(TaskStatus::Completed);
    println!("{}", task.summary());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_transitions() {
        let mut task = Task::new(42, "Write tests");
        assert_eq!(task.status, TaskStatus::Pending);
        task.set_status(TaskStatus::InProgress(80));
        assert_eq!(task.status, TaskStatus::InProgress(80));
        task.set_status(TaskStatus::Completed);
        assert_eq!(task.status, TaskStatus::Completed);
    }
}
