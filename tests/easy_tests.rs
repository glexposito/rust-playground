use algorithms::easy::two_sum;

#[test]
fn two_sum_returns_indices() {
    assert_eq!(two_sum(vec![2, 7, 11, 15], 9), vec![1, 0]);
}
