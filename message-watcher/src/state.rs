use std::time::SystemTime;

#[derive(Debug, Clone)]
pub struct FileState {
    message_count: usize,
    last_modified: SystemTime,
}

impl FileState {
    pub fn new(message_count: usize) -> Self {
        Self {
            message_count,
            last_modified: SystemTime::now(),
        }
    }

    pub fn message_count(&self) -> usize {
        self.message_count
    }

    pub fn last_modified(&self) -> SystemTime {
        self.last_modified
    }

    pub fn update(&mut self, new_count: usize) {
        self.message_count = new_count;
        self.last_modified = SystemTime::now();
    }
}
