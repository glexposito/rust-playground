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
            if let Some(next) = node.get_mut(subpath) {
                node = next;
            } else {
                return false;
            }
        }

        let new_path = subpaths.last().unwrap();

        if node.contains(new_path) {
            return false;
        }

        node.add(new_path, value);
        true
    }

    pub fn get(&self, path: &str) -> i32 {
        let subpaths = FileSystem::get_subpaths(path);

        let mut node = &self.root;

        for subpath in subpaths {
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

    pub fn get(&self, segment: &str) -> Option<&Node> {
        self.nodes.get(segment)
    }

    pub fn get_mut(&mut self, segment: &str) -> Option<&mut Node> {
        self.nodes.get_mut(segment)
    }

    pub fn contains(&self, segment: &str) -> bool {
        self.nodes.contains_key(segment)
    }

    pub fn add(&mut self, segment: &str, value: i32) {
        self.nodes.insert(segment.to_string(), Node::new(value));
    }
}
