use std::collections::HashMap;

pub struct Logger {
    logs: HashMap<String, i32>,
}

impl Logger {
    pub fn new() -> Self {
        Self {
            logs: HashMap::new(),
        }
    }

    pub fn should_print_message(&mut self, timestamp: i32, message: String) -> bool {
        if let Some(last) = self.logs.get(&message) {
            if timestamp < *last + 10 {
                return false;
            }
        }

        self.logs.insert(message, timestamp);
        true
    }
}
