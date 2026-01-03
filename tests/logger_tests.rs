use algorithms::logger::Logger;

#[test]
fn test_should_print_message() {
    let mut logger = Logger::new();
    assert!(logger.should_print_message(1, "foo".to_string())); // return true, next allowed timestamp for "foo" is 1 + 10 = 11
    assert!(logger.should_print_message(2, "bar".to_string())); // return true, next allowed timestamp for "bar" is 2 + 10 = 12
    assert!(!logger.should_print_message(3, "foo".to_string())); // 3 < 11, return false
    assert!(!logger.should_print_message(8, "bar".to_string())); // 8 < 12, return false
    assert!(!logger.should_print_message(10, "foo".to_string())); // 10 < 11, return false
    assert!(logger.should_print_message(11, "foo".to_string())); // 11 >= 11, return true, next allowed timestamp for "foo" is 11 + 10 = 21
}
