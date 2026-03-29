fn is_valid_password(password: &str) -> bool {
    let has_upper = password.chars().any(|ch| ch.is_ascii_uppercase());
    let has_lower = password.chars().any(|ch| ch.is_ascii_lowercase());
    let has_digit = password.chars().any(|ch| ch.is_ascii_digit());
    let has_symbol = password.chars().any(|ch| !ch.is_ascii_alphanumeric());

    password.len() >= 8 && has_upper && has_lower && has_digit && has_symbol
}

fn main() {
    let password = std::env::args().nth(1).unwrap_or_default();
    println!("{}", is_valid_password(&password));
}

#[cfg(test)]
mod tests {
    use super::is_valid_password;

    #[test]
    fn validates_password_policy() {
        assert!(is_valid_password("Passw0rd!"));
        assert!(!is_valid_password("password"));
    }
}
