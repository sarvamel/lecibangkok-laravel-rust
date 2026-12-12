use laravel::time::Timestamp;

pub(crate) fn now() -> Timestamp {
    laravel::now().into()
}
