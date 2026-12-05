use std::fmt;

/// Input this crate can't read as an amount: text that isn't a decimal number, or a float that
/// isn't finite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    message: String,
}

impl Error {
    pub(crate) fn unreadable(input: &str, reason: impl fmt::Display) -> Self {
        Self {
            message: format!(
                "can't read `{input}` as an amount: {reason}; give a decimal number such as `1234.50`"
            ),
        }
    }

    pub(crate) fn not_finite(value: f64) -> Self {
        Self {
            message: format!("can't write `{value}` in words: the amount must be a finite number"),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}
