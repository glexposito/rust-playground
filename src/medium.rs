use std::collections::HashMap;

// https://leetcode.com/problems/group-anagrams/
pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
    let mut groups: HashMap<String, Vec<String>> = HashMap::new();

    for word in strs.iter() {
        let mut chars: Vec<char> = word.chars().collect();
        chars.sort();

        let key = chars.into_iter().collect();

        groups
            .entry(key)
            .or_insert_with(Vec::new)
            .push(word.clone());
    }

    groups.into_values().collect()
}
