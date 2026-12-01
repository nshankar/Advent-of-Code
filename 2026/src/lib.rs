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
