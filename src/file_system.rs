// https://leetcode.com/problems/design-file-system/
// Premium problem; not verified against LeetCode tests.
use std::collections::HashMap;

pub struct FileSystem {
    root: Node,
}

impl FileSystem {
    pub fn new() -> Self {
        Self { root: Node::new(0) }
    }

    pub fn create_path(&mut self, path: &str, value: i32) -> bool {
        let subpaths = FileSystem::get_subpaths(path);

        let mut node = &mut self.root;

        for subpath in subpaths.iter().take(subpaths.len() - 1) {
            if let Some(next) = node.get(subpath) {
                node = next;
            } else {
                return false;
            }
        }

        node.add(subpaths.last().unwrap(), value);
        true
    }

    pub fn get(&mut self, path: &str) -> i32 {
        let subpaths = FileSystem::get_subpaths(path);

        let mut node = &mut self.root;

        for subpath in subpaths.iter() {
            if let Some(next) = node.get(subpath) {
                node = next;
            } else {
                return -1;
            }
        }

        node.value
    }

    fn get_subpaths(path: &str) -> Vec<&str> {
        path.split('/').filter(|s| !s.is_empty()).collect()
    }
}

struct Node {
    value: i32,
    nodes: HashMap<String, Node>,
}

impl Node {
    pub fn new(value: i32) -> Self {
        Self {
            value: value,
            nodes: HashMap::new(),
        }
    }

    pub fn get(&mut self, path: &str) -> Option<&mut Node> {
        self.nodes.get_mut(path)
    }

    pub fn add(&mut self, path: &str, value: i32) {
        self.nodes.insert(path.to_string(), Node::new(value));
    }
}
