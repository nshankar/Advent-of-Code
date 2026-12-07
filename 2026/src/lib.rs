use std::str::FromStr;

/// Embeds inputs/<bin name>.txt into the binary at compile time.
#[macro_export]
macro_rules! input {
    () => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/inputs/",
            env!("CARGO_BIN_NAME"),
            ".txt"
        ))
    };
}

pub fn num_or_panic<T>(s: &str) -> T
where
    T: FromStr,
    T::Err: std::fmt::Debug,
{
    s.trim()
        .parse()
        .unwrap_or_else(|e| panic!("failed to parse {s:?}: {e:?}"))
}
