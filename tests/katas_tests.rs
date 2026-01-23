use algorithms::katas::{determine_time, who_eats_who};

#[test]
fn tes_determine_time() {
    assert_eq!(
        determine_time(vec!["00:30:00", "02:30:00", "00:15:00"]),
        true
    );
    assert_eq!(determine_time(vec![]), true);
    assert_eq!(
        determine_time(vec!["04:30:00", "02:00:00", "01:30:00", "16:00:00"]),
        true
    );
    assert_eq!(determine_time(vec!["12:00:00", "12:00:00"]), true);
    assert_eq!(determine_time(vec!["12:00:00", "12:00:01"]), false);
    assert_eq!(
        determine_time(vec!["06:00:00", "12:00:00", "06:30:00"]),
        false
    );
}

#[test]
fn test_who_eats_who() {
    let zoo = "fox,bug,chicken,grass,sheep";
    let expected = vec![
        "fox,bug,chicken,grass,sheep",
        "chicken eats bug",
        "fox eats chicken",
        "sheep eats grass",
        "fox eats sheep",
        "fox",
    ];

    let actual = who_eats_who(zoo);

    assert_eq!(actual, expected)
}
