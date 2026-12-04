pub fn number(user_number: &str) -> Option<String> {
    let mut trim = user_number
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect::<String>();

    if trim.len() < 10 {
        return None;
    }

    // length over 10, split code
    if trim.len() > 10 {
        let (code, num) = trim.split_at(trim.len() - 10);
        // Code need start with "1"
        if !code.starts_with("1") {
            return None;
        }
        trim = num.to_string();
    }

    // NXX NXX-XXXX
    // N would be 2-9
    // X would be 0-9
    if let Some(first) = trim.chars().next()
        && let Some(forth) = trim.chars().nth(3)
        && ('2'..='9').contains(&first)
        && ('2'..='9').contains(&forth)
    {
        Some(trim)
    } else {
        None
    }
}
