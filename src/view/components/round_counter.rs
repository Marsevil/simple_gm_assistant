use freya::{prelude::*, radio::use_radio};

use crate::state::AppStateChannel;

#[derive(Clone, PartialEq, Default)]
pub struct RoundCounter {}

/// Use the app state and retrieve the round number and show text.
/// The component add 1 to be human readable.
impl RoundCounter {
    pub fn new() -> Self {
        Default::default()
    }
}

impl Component for RoundCounter {
    fn render(&self) -> impl IntoElement {
        let round = use_radio(AppStateChannel::NbRound).read().round_num();

        format!("{}", round.saturating_add(1))
    }
}
