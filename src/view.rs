//! The `baht_text` MiniJinja filter.

use laravel::view::minijinja::value::{Kwargs, Value, ValueKind};
use laravel::view::minijinja::{Environment, Error, ErrorKind};

use crate::amount::Amount;

/// Adds the filter to a MiniJinja environment.
pub(crate) fn register(environment: &mut Environment<'static>) {
    environment.add_filter("baht_text", baht_text);
}

fn baht_text(value: &Value, kwargs: Kwargs) -> Result<Value, Error> {
    let unit = kwargs.get::<Option<bool>>("unit")?.unwrap_or(true);
    kwargs.assert_all_used()?;

    let Some(amount) = read(value)? else {
        return Ok(Value::from(()));
    };

    Ok(Value::from(if unit {
        amount.baht_text()
    } else {
        amount.number_text()
    }))
}

/// Reads an integer, a float, or decimal text, which is how a `Decimal` field serializes. Null and
/// undefined read as nothing.
fn read(value: &Value) -> Result<Option<Amount>, Error> {
    if value.is_none() || value.is_undefined() {
        return Ok(None);
    }

    if value.kind() == ValueKind::Number {
        if value.is_integer() {
            if let Ok(integer) = i128::try_from(value.clone()) {
                return Ok(Some(Amount::from(integer)));
            }
            if let Ok(integer) = u128::try_from(value.clone()) {
                return Ok(Some(Amount::from(integer)));
            }
        } else if let Ok(float) = f64::try_from(value.clone()) {
            return Amount::try_from(float)
                .map(Some)
                .map_err(|error| invalid(&error.to_string()));
        }
        return Err(unreadable(&value.to_string()));
    }

    let Some(text) = value.as_str() else {
        return Err(unreadable(&value.to_string()));
    };
    text.parse::<Amount>()
        .map(Some)
        .map_err(|error| invalid(&error.to_string()))
}

fn unreadable(value: &str) -> Error {
    invalid(&format!(
        "can't read `{value}` as an amount; give a number or a decimal string such as `1234.50`"
    ))
}

fn invalid(reason: &str) -> Error {
    Error::new(ErrorKind::InvalidOperation, format!("`baht_text` {reason}"))
}
