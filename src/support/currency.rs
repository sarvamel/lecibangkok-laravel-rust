use dukupalembang_laravel::Currency;

pub(crate) fn currency(code: &str) -> Currency {
    Currency::new(code, 0).expect("stored currency codes are valid")
}
