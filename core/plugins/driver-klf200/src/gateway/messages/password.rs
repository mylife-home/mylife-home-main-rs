use super::{Confirm, MessageError, Request};
use crate::gateway::command::Command;

/// The Password field is 32 bytes, table 6.
const PASSWORD_FIELD: usize = 32;

/// The paraphrase is followed by zeros and the last byte of the field must be
/// a null terminator, section 5.1.1, so the paraphrase itself is shorter than
/// the field.
const MAX_PASSWORD: usize = PASSWORD_FIELD - 1;

/// Authenticates the session. Nothing else is accepted before it, section 5.
#[derive(Debug, Clone)]
pub struct PasswordEnterReq {
    pub password: String,
}

impl Request for PasswordEnterReq {
    type Confirm = PasswordEnterCfm;

    const COMMAND: Command = Command::PasswordEnterReq;

    fn write(&self) -> Result<Vec<u8>, MessageError> {
        let password = self.password.as_bytes();

        if password.len() > MAX_PASSWORD {
            return Err(MessageError::FieldTooLong {
                command: Self::COMMAND,
                field: "Password",
                limit: MAX_PASSWORD,
                actual: password.len(),
            });
        }

        let mut data = vec![0; PASSWORD_FIELD];
        data[..password.len()].copy_from_slice(password);

        Ok(data)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordEnterCfm {
    pub success: bool,
}

impl Confirm for PasswordEnterCfm {
    const COMMAND: Command = Command::PasswordEnterCfm;

    fn read(data: &[u8]) -> Result<Self, MessageError> {
        let [status] = data else {
            return Err(MessageError::BadLength {
                command: Self::COMMAND,
                expected: 1,
                actual: data.len(),
            });
        };

        // Table 8.
        let success = match status {
            0 => true,
            1 => false,
            value => {
                return Err(MessageError::BadValue {
                    command: Self::COMMAND,
                    field: "Status",
                    value: *value,
                });
            }
        };

        Ok(Self { success })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pads_the_password_to_the_field_width() {
        let req = PasswordEnterReq {
            password: String::from("velux"),
        };

        let data = req.write().unwrap();

        assert_eq!(data.len(), PASSWORD_FIELD);
        assert_eq!(&data[..5], b"velux");
        assert!(data[5..].iter().all(|byte| *byte == 0));
    }

    #[test]
    fn always_leaves_a_null_terminator() {
        let req = PasswordEnterReq {
            password: "x".repeat(MAX_PASSWORD),
        };

        let data = req.write().unwrap();

        assert_eq!(data.len(), PASSWORD_FIELD);
        assert_eq!(data[PASSWORD_FIELD - 1], 0);
    }

    #[test]
    fn rejects_a_password_that_would_fill_the_terminator() {
        let req = PasswordEnterReq {
            password: "x".repeat(PASSWORD_FIELD),
        };

        assert_eq!(
            req.write(),
            Err(MessageError::FieldTooLong {
                command: Command::PasswordEnterReq,
                field: "Password",
                limit: MAX_PASSWORD,
                actual: PASSWORD_FIELD,
            })
        );
    }

    #[test]
    fn reads_both_defined_statuses() {
        assert!(PasswordEnterCfm::read(&[0]).unwrap().success);
        assert!(!PasswordEnterCfm::read(&[1]).unwrap().success);
    }

    #[test]
    fn rejects_an_undefined_status() {
        assert_eq!(
            PasswordEnterCfm::read(&[2]),
            Err(MessageError::BadValue {
                command: Command::PasswordEnterCfm,
                field: "Status",
                value: 2,
            })
        );
    }

    #[test]
    fn rejects_a_confirm_of_the_wrong_length() {
        assert_eq!(
            PasswordEnterCfm::read(&[]),
            Err(MessageError::BadLength {
                command: Command::PasswordEnterCfm,
                expected: 1,
                actual: 0,
            })
        );
    }
}
