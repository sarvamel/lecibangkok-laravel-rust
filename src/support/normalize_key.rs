use crate::error::{LeciError, LeciResult};

const MAX_KEY_BYTES: usize = 150;

pub(crate) fn normalize_key(value: &str) -> LeciResult<String> {
    let key = value.trim();

    if key.is_empty() || key.len() > MAX_KEY_BYTES || key.chars().any(char::is_whitespace) {
        return Err(LeciError::InvalidValue {
            value: value.to_owned(),
        });
    }

    Ok(key.to_owned())
}
