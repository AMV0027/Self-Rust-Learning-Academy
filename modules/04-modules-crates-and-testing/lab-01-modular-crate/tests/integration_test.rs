use lab_01_modular_crate::greet;

#[test]
fn integration_greet() {
    assert_eq!(greet("World"), "Hello, World!");
}
