use std::env;
use std::fmt::Display;
use std::str::FromStr;
use tracing::error;

// https://stackoverflow.com/questions/78104768/most-idiomatic-way-to-read-a-numeric-environment-variable-in-rust

pub fn parse_env<T>(variable: &str) -> Option<T>
where
    T: FromStr,
    <T as FromStr>::Err: Display,
{
    env::var(variable)
        //.map_err(|error| error!("{error}: {variable}"))
        .ok()
        .and_then(|raw| {
            raw.parse::<T>()
                .map_err(|error| error!("{error}: {raw}"))
                .ok()
        })
}
