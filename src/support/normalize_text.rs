use crate::error::{LeciError, LeciResult};

const MAX_TEXT_BYTES: usize = 255;

pub(crate) fn normalize_text(value: &str) -> LeciResult<String> {
    let text = value.trim();

    if text.is_empty() || text.len() > MAX_TEXT_BYTES {
        return Err(LeciError::InvalidValue {
            value: value.to_owned(),
        });
    }

    Ok(text.to_owned())
}
