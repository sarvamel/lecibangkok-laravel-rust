use crate::error::{LeciError, LeciResult};

pub(crate) fn amount(value: i64) -> LeciResult<i64> {
    if value <= 0 {
        return Err(LeciError::InvalidAmount(value));
    }

    Ok(value)
}
