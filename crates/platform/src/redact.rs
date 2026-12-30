//! `Debug` that prints no field, for a DTO that carries a password or a token (S03, ADR 0010).

/// Implements `Debug` for each named type as `Name { *** }`. A `?value` in a log line then never
/// writes a secret, whatever fields the type gains later.
#[macro_export]
macro_rules! redacted_debug {
    ($($name:ident),+ $(,)?) => {
        $(impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(concat!(stringify!($name), " { *** }"))
            }
        })+
    };
}

pub use crate::redacted_debug;
