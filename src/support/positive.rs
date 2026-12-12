use crate::error::{LeciError, LeciResult};

pub(crate) fn positive(value: i64) -> LeciResult<i64> {
    if value <= 0 {
        return Err(LeciError::InvalidQuantity(value));
    }

    Ok(value)
}
