use algorithms::file_system::FileSystem;

#[test]
fn file_system_test_leet_code_scenario() {
    let mut file_system = FileSystem::new();
    assert!(file_system.create_path("/leet", 1));
    assert!(file_system.create_path("/leet/code", 2));
    assert_eq!(file_system.get("/leet/code"), 2);
    assert!(!file_system.create_path("/c/d", 2));
    assert!(file_system.create_path("/c", -1));
}
