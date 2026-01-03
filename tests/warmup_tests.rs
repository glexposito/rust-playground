use algorithms::warmup::counting_valleys;
use algorithms::warmup::jumping_on_clouds;
use algorithms::warmup::sock_merchant;

#[test]
fn sock_merchant_counts_pairs() {
    assert_eq!(sock_merchant(&[10, 20, 20, 10, 10, 30, 50, 10, 20]), 3);
}

#[test]
fn counting_valleys_sample_path_returns_one() {
    let path: &str = "UDDDUDUU";
    assert_eq!(counting_valleys(&path), 1);
}

#[test]
fn jumping_on_clouds_skips_thunderheads_returns_four() {
    assert_eq!(jumping_on_clouds(&[0, 0, 1, 0, 0, 1, 0]), 4);
}
