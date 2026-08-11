use selectors::keccak::keccak256;
use selectors::selector::{selector_for, to_hex};

#[test]
fn empty_input_matches_keccak256_vector() {
    assert_eq!(
        to_hex(&keccak256(b"")),
        "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470"
    );
}

#[test]
fn transfer_selector_matches_known_value() {
    let selector = selector_for("transfer(address,uint256)").expect("valid signature");
    assert_eq!(to_hex(&selector), "a9059cbb");
}

#[test]
fn approve_selector_matches_known_value() {
    let selector = selector_for("approve(address,uint256)").expect("valid signature");
    assert_eq!(to_hex(&selector), "095ea7b3");
}

#[test]
fn whitespace_is_rejected() {
    assert!(selector_for("transfer (address,uint256)").is_err());
}

#[test]
fn missing_parentheses_are_rejected() {
    assert!(selector_for("transfer").is_err());
}
