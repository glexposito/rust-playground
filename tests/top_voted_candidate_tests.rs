use algorithms::top_voted_candidate::TopVotedCandidate;

#[test]
fn top_voted_candidate_returns_leader_at_query_times() {
    let top_voted_candidate =
        TopVotedCandidate::new(vec![0, 1, 1, 0, 0, 1, 0], vec![0, 5, 10, 15, 20, 25, 30]);

    assert_eq!(top_voted_candidate.q(3), 0);
    assert_eq!(top_voted_candidate.q(12), 1);
    assert_eq!(top_voted_candidate.q(25), 1);
    assert_eq!(top_voted_candidate.q(15), 0);
    assert_eq!(top_voted_candidate.q(24), 0);
    assert_eq!(top_voted_candidate.q(8), 1);
}
