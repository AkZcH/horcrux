use horcrux_core::{EpochShare, RefreshShareResponse, Share};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HolderState {
    pub x: u128,
    pub y: u128,
    pub epoch: u64,
    pub is_refreshing: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HolderError {
    NotFound,
    WrongEpoch,
    RefreshInProgress,
}

impl HolderState {
    pub fn new(x: u128, y: u128, epoch: u64) -> Self {
        Self {
            x,
            y,
            epoch,
            is_refreshing: false,
        }
    }

    pub fn get_share(&self, requested_epoch: u64) -> Result<EpochShare, HolderError> {
        if self.is_refreshing {
            return Err(HolderError::RefreshInProgress);
        }

        if requested_epoch != self.epoch {
            return Err(HolderError::NotFound);
        }

        Ok(EpochShare::from((
            self.epoch,
            Share {
                x: self.x,
                y: self.y,
            },
        )))
    }

    pub fn refresh(&mut self, request_epoch: u64) -> Result<RefreshShareResponse, HolderError> {
        if self.is_refreshing {
            return Err(HolderError::RefreshInProgress);
        }

        if request_epoch != self.epoch {
            return Err(HolderError::WrongEpoch);
        }

        self.is_refreshing = true;
        self.epoch += 1;
        self.is_refreshing = false;

        Ok(RefreshShareResponse {
            new_epoch: self.epoch,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{HolderError, HolderState};

    #[test]
    fn serves_share_for_matching_epoch() {
        let state = HolderState::new(3, 912_381_231, 5);

        let share = state.get_share(5).unwrap();

        assert_eq!(share.epoch, 5);
        assert_eq!(share.x, 3);
        assert_eq!(share.y, 912_381_231);
    }

    #[test]
    fn rejects_share_requests_while_refreshing() {
        let mut state = HolderState::new(3, 10, 5);
        state.is_refreshing = true;

        let result = state.get_share(5);

        assert_eq!(result, Err(HolderError::RefreshInProgress));
    }

    #[test]
    fn rejects_missing_epoch_on_get_share() {
        let state = HolderState::new(3, 10, 5);

        let result = state.get_share(4);

        assert_eq!(result, Err(HolderError::NotFound));
    }

    #[test]
    fn refresh_increments_epoch_without_changing_identity() {
        let mut state = HolderState::new(3, 10, 5);

        let response = state.refresh(5).unwrap();

        assert_eq!(response.new_epoch, 6);
        assert_eq!(state.x, 3);
        assert_eq!(state.y, 10);
        assert_eq!(state.epoch, 6);
        assert!(!state.is_refreshing);
    }

    #[test]
    fn refresh_rejects_stale_epoch() {
        let mut state = HolderState::new(3, 10, 5);

        let result = state.refresh(4);

        assert_eq!(result, Err(HolderError::WrongEpoch));
        assert_eq!(state.epoch, 5);
        assert!(!state.is_refreshing);
    }

    #[test]
    fn refresh_rejects_when_already_refreshing() {
        let mut state = HolderState::new(3, 10, 5);
        state.is_refreshing = true;

        let result = state.refresh(5);

        assert_eq!(result, Err(HolderError::RefreshInProgress));
        assert_eq!(state.epoch, 5);
    }
}
