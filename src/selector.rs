use crate::keccak::keccak256;

pub fn selector_for(signature: &str) -> Result<[u8; 4], String> {
    let signature = signature.trim();
    if signature.is_empty() {
        return Err("signature is empty".to_string());
    }
    if signature.chars().any(char::is_whitespace) {
        return Err("signature must not contain whitespace".to_string());
    }
    if !signature.contains('(') || !signature.ends_with(')') {
        return Err(format!("invalid signature: {signature}"));
    }
    let digest = keccak256(signature.as_bytes());
    Ok([digest[0], digest[1], digest[2], digest[3]])
}

pub fn to_hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(&mut output, "{byte:02x}");
    }
    output
}
