use serde::Deserialize;

#[derive(Debug, thiserror::Error, Clone, PartialEq)]
pub enum ApiError {
    #[error("{message}")]
    Api { status: u16, code: String, message: String },

    #[error("You appear to be offline. Check your connection and try again.")]
    Network,

    #[error("The request timed out. Please try again.")]
    Timeout,

    #[error("We could not read the server response. Please try again.")]
    Decode,

    #[error("Your session has ended. Please sign in again.")]
    NoSession,
}

#[derive(Debug, Deserialize)]
pub struct ErrorEnvelope {
    pub error: ErrorBody,
}

#[derive(Debug, Deserialize)]
pub struct ErrorBody {
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub message: String,
}

impl ApiError {
    pub fn from_parts(status: u16, code: impl Into<String>, message: impl Into<String>) -> Self {
        let message = message.into();
        Self::Api {
            status,
            code: code.into(),
            message: if message.trim().is_empty() {
                "Something went wrong. Please try again.".to_string()
            } else {
                message
            },
        }
    }

    pub fn code(&self) -> Option<&str> {
        match self {
            ApiError::Api { code, .. } if !code.is_empty() => Some(code),
            _ => None,
        }
    }

    /// The API asks for a fresh PIN approval before money can move.
    pub fn needs_pin(&self) -> bool {
        self.code() == Some("pin_required")
    }

    pub fn needs_verification(&self) -> bool {
        matches!(self.code(), Some("kyc_required") | Some("email_unverified"))
    }

    pub fn is_kyc_required(&self) -> bool {
        self.code() == Some("kyc_required")
    }

    pub fn is_unauthorized(&self) -> bool {
        matches!(self, ApiError::Api { status: 401, .. }) || matches!(self, ApiError::NoSession)
    }

    pub fn message(&self) -> String {
        self.to_string()
    }
}
