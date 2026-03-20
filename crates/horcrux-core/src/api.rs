use crate::Share;
use serde::{Deserialize, Serialize};

pub type Epoch = u64;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EpochShare {
    pub epoch: Epoch,
    pub x: u128,
    pub y: u128,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GetShareQuery {
    pub epoch: Epoch,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefreshShareRequest {
    pub epoch: Epoch,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefreshShareResponse {
    pub new_epoch: Epoch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShareValidationError {
    ZeroX,
}

impl EpochShare {
    pub fn validate(&self) -> Result<(), ShareValidationError> {
        if self.x == 0 {
            return Err(ShareValidationError::ZeroX);
        }

        Ok(())
    }

    pub fn share(&self) -> Result<Share, ShareValidationError> {
        self.validate()?;

        Ok(Share {
            x: self.x,
            y: self.y,
        })
    }
}

impl From<(Epoch, Share)> for EpochShare {
    fn from((epoch, share): (Epoch, Share)) -> Self {
        Self {
            epoch,
            x: share.x,
            y: share.y,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{EpochShare, GetShareQuery, RefreshShareRequest, RefreshShareResponse, ShareValidationError};

    #[test]
    fn epoch_share_rejects_zero_x() {
        let share = EpochShare {
            epoch: 5,
            x: 0,
            y: 42,
        };

        assert_eq!(share.validate(), Err(ShareValidationError::ZeroX));
    }

    #[test]
    fn share_query_serializes_to_expected_json() {
        let query = GetShareQuery { epoch: 7 };

        let json = serde_json::to_string(&query).unwrap();

        assert_eq!(json, r#"{"epoch":7}"#);
    }

    #[test]
    fn refresh_messages_round_trip() {
        let request = RefreshShareRequest { epoch: 5 };
        let response = RefreshShareResponse { new_epoch: 6 };

        let request_json = serde_json::to_string(&request).unwrap();
        let response_json = serde_json::to_string(&response).unwrap();

        assert_eq!(
            serde_json::from_str::<RefreshShareRequest>(&request_json).unwrap(),
            request
        );
        assert_eq!(
            serde_json::from_str::<RefreshShareResponse>(&response_json).unwrap(),
            response
        );
        assert_eq!(response_json, r#"{"new_epoch":6}"#);
    }
}
