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

// https://leetcode.com/problems/find-all-lonely-numbers-in-the-array/
pub fn find_lonely(nums: Vec<i32>) -> Vec<i32> {
    let mut frequency: HashMap<i32, usize> = HashMap::new();

    for num in nums.iter() {
        *frequency.entry(*num).or_insert(0) += 1;
    }

    let mut lonely_nums: Vec<i32> = vec![];

    for num in nums.iter() {
        if frequency[num] == 1
            && !frequency.contains_key(&(num + 1))
            && !frequency.contains_key(&(num - 1))
        {
            lonely_nums.push(*num);
        }
    }

    lonely_nums
}
