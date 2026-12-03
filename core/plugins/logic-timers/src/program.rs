use std::time::Duration;

use thiserror::Error;

/// How many outputs a step can name, `o0` through `o9`.
pub const OUTPUT_COUNT: usize = 10;

/// How many outputs `o*` reaches. A plugin publishes `OUTPUT_COUNT` of them,
/// and the broadcast step covers the first eight.
pub const BROADCAST_OUTPUTS: usize = 8;

#[derive(Debug, Error)]
pub enum ProgramError {
    #[error("invalid step '{step}': expected '<operation>-<argument>'")]
    Shape { step: String },

    #[error("invalid step '{step}': '{operation}' is not an operation")]
    UnknownOperation { step: String, operation: String },

    #[error("invalid step '{step}': a wait is not allowed in this program")]
    WaitNotAllowed { step: String },

    #[error("invalid step '{step}': {reason}")]
    BadArgument { step: String, reason: String },
}

/// One instruction of a program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step<Value> {
    Wait(Duration),
    SetOutput { index: usize, value: Value },
    SetAllOutputs(Value),
}

/// What a timer runs: a list of steps, read from a config string such as
/// `"o0-on w-1s o0-off"`, where the separator is a space or a `|`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program<Value> {
    steps: Vec<Step<Value>>,
    total_time: Duration,
}

/// Reads the argument of an output step, which is what tells a binary timer
/// from a percent one.
pub type ParseValue<Value> = fn(&str) -> Result<Value, String>;

impl<Value: Copy> Program<Value> {
    pub fn parse(
        source: &str,
        can_wait: bool,
        parse_value: ParseValue<Value>,
    ) -> Result<Self, ProgramError> {
        let mut steps = Vec::new();

        for config in source.split([' ', '|']).filter(|part| !part.is_empty()) {
            steps.push(parse_step(config, can_wait, parse_value)?);
        }

        let total_time = steps
            .iter()
            .filter_map(|step| match step {
                Step::Wait(delay) => Some(*delay),
                _ => None,
            })
            .sum();

        Ok(Self { steps, total_time })
    }

    pub fn steps(&self) -> &[Step<Value>] {
        &self.steps
    }

    /// How long the program waits in all, which is what progress is measured
    /// against. Zero for a program with no wait in it.
    pub fn total_time(&self) -> Duration {
        self.total_time
    }
}

fn parse_step<Value: Copy>(
    config: &str,
    can_wait: bool,
    parse_value: ParseValue<Value>,
) -> Result<Step<Value>, ProgramError> {
    let mut parts = config.split('-');

    let (Some(operation), Some(argument), None) = (parts.next(), parts.next(), parts.next()) else {
        return Err(ProgramError::Shape {
            step: config.to_owned(),
        });
    };

    if operation == "w" {
        if !can_wait {
            return Err(ProgramError::WaitNotAllowed {
                step: config.to_owned(),
            });
        }

        return Ok(Step::Wait(parse_wait(config, argument)?));
    }

    let value = || {
        parse_value(argument).map_err(|reason| ProgramError::BadArgument {
            step: config.to_owned(),
            reason,
        })
    };

    if operation == "o*" {
        return Ok(Step::SetAllOutputs(value()?));
    }

    if let Some(digit) = operation.strip_prefix('o')
        && digit.len() == 1
        && let Ok(index) = digit.parse::<usize>()
    {
        debug_assert!(index < OUTPUT_COUNT);
        return Ok(Step::SetOutput {
            index,
            value: value()?,
        });
    }

    Err(ProgramError::UnknownOperation {
        step: config.to_owned(),
        operation: operation.to_owned(),
    })
}

/// A delay in milliseconds, optionally suffixed with a unit: `1500`, `1500ms`,
/// `30s`, `5m`, `1h`.
fn parse_wait(config: &str, argument: &str) -> Result<Duration, ProgramError> {
    let bad = |reason: String| ProgramError::BadArgument {
        step: config.to_owned(),
        reason,
    };

    let digits_end = argument
        .find(|character: char| !character.is_ascii_digit())
        .unwrap_or(argument.len());

    let (digits, unit) = argument.split_at(digits_end);

    let Ok(count) = digits.parse::<u64>() else {
        return Err(bad(format!("'{argument}' does not start with a delay")));
    };

    let millis = match unit {
        "" | "ms" => Some(1),
        "s" => Some(1000),
        "m" => Some(60 * 1000),
        "h" => Some(60 * 60 * 1000),
        _ => None,
    };

    let Some(millis) = millis else {
        return Err(bad(format!("'{unit}' is not a unit of time")));
    };

    let Some(delay) = count.checked_mul(millis) else {
        return Err(bad(format!("'{argument}' is too long a delay")));
    };

    Ok(Duration::from_millis(delay))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_binary(value: &str) -> Result<bool, String> {
        match value {
            "on" => Ok(true),
            "off" => Ok(false),
            other => Err(format!("'{other}' is not on or off")),
        }
    }

    fn parse(source: &str, can_wait: bool) -> Result<Program<bool>, ProgramError> {
        Program::parse(source, can_wait, parse_binary)
    }

    #[test]
    fn it_reads_a_program_off_one_line() {
        let program = parse("o0-on w-1s o0-off", true).expect("a valid program");

        assert_eq!(
            program.steps(),
            [
                Step::SetOutput {
                    index: 0,
                    value: true
                },
                Step::Wait(Duration::from_secs(1)),
                Step::SetOutput {
                    index: 0,
                    value: false
                },
            ]
        );

        assert_eq!(program.total_time(), Duration::from_secs(1));
    }

    #[test]
    fn a_pipe_separates_steps_as_a_space_does() {
        assert_eq!(
            parse("o0-on|o1-off", true).expect("a valid program"),
            parse("o0-on o1-off", true).expect("a valid program")
        );
    }

    #[test]
    fn an_empty_program_has_no_steps_and_no_time() {
        let program = parse("", false).expect("an empty program");

        assert!(program.steps().is_empty());
        assert_eq!(program.total_time(), Duration::ZERO);
    }

    #[test]
    fn a_broadcast_covers_the_first_eight_outputs() {
        let program = parse("o*-on", false).expect("a valid program");

        assert_eq!(program.steps(), [Step::SetAllOutputs(true)]);
    }

    #[test]
    fn every_output_can_be_named() {
        let program = parse("o0-on o9-off", false).expect("a valid program");

        assert_eq!(
            program.steps(),
            [
                Step::SetOutput {
                    index: 0,
                    value: true
                },
                Step::SetOutput {
                    index: 9,
                    value: false
                },
            ]
        );
    }

    #[test]
    fn a_wait_takes_a_unit_and_defaults_to_milliseconds() {
        let cases = [
            ("w-500", Duration::from_millis(500)),
            ("w-500ms", Duration::from_millis(500)),
            ("w-30s", Duration::from_secs(30)),
            ("w-5m", Duration::from_secs(300)),
            ("w-1h", Duration::from_secs(3600)),
        ];

        for (source, expected) in cases {
            let program = parse(source, true).expect("a valid program");
            assert_eq!(program.steps(), [Step::Wait(expected)], "{source}");
            assert_eq!(program.total_time(), expected, "{source}");
        }
    }

    #[test]
    fn the_waits_add_up_to_the_total_time() {
        let program = parse("w-1s o0-on w-500 o0-off", true).expect("a valid program");

        assert_eq!(program.total_time(), Duration::from_millis(1500));
    }

    #[test]
    fn a_wait_is_refused_where_the_program_cannot_wait() {
        let error = parse("o0-on w-1s", false).expect_err("a wait is not allowed");

        assert!(
            matches!(error, ProgramError::WaitNotAllowed { .. }),
            "{error}"
        );
        assert_eq!(
            error.to_string(),
            "invalid step 'w-1s': a wait is not allowed in this program"
        );
    }

    #[test]
    fn a_malformed_program_names_the_step_that_is_wrong() {
        let cases = [
            ("o0-on nonsense", "invalid step 'nonsense'"),
            ("o0-on o0-on-on", "invalid step 'o0-on-on'"),
            ("o0-on x0-on", "invalid step 'x0-on'"),
            ("o0-on o10-on", "invalid step 'o10-on'"),
            ("o0-on o0-maybe", "invalid step 'o0-maybe'"),
            ("o0-on w-ages", "invalid step 'w-ages'"),
            ("o0-on w-1y", "invalid step 'w-1y'"),
        ];

        for (source, expected) in cases {
            let error = parse(source, true).expect_err(source).to_string();
            assert!(error.starts_with(expected), "{source}: {error}");
        }
    }
}
