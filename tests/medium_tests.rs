use algorithms::medium::{find_lonely, group_anagrams, max_area};

#[test]
fn group_anagrams_returns_grouped_anagrams() {
    let words: Vec<String> = vec!["eat", "tea", "tan", "ate", "nat", "bat"]
        .into_iter()
        .map(String::from)
        .collect();

    let mut result = group_anagrams(words);

    for group in &mut result {
        group.sort();
    }

    result.sort();

    let mut expected = vec![
        vec!["bat".to_string()],
        vec!["nat".to_string(), "tan".to_string()],
        vec!["ate".to_string(), "eat".to_string(), "tea".to_string()],
    ];

    for group in &mut expected {
        group.sort();
    }
    expected.sort();

    assert_eq!(result, expected);
}

#[test]
fn find_lonely_returns_lonely_numbers() {
    let nums = vec![10, 6, 5, 8];
    assert_eq!(find_lonely(nums), vec![10, 8]);
}

#[test]
fn max_area_returns_container_with_most_water() {
    let height = vec![1, 8, 6, 2, 5, 4, 8, 3, 7];
    assert_eq!(max_area(height), 49);
}
