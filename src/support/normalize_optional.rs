use crate::error::{LeciError, LeciResult};

const MAX_TEXT_BYTES: usize = 255;

pub(crate) fn normalize_optional(value: Option<String>) -> LeciResult<Option<String>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let text = value.trim();

    if text.is_empty() {
        return Ok(None);
    }

    if text.len() > MAX_TEXT_BYTES {
        return Err(LeciError::InvalidValue { value: text.to_owned() });
    }

    Ok(Some(text.to_owned()))
}
