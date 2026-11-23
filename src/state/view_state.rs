use freya::radio::{ChannelSelection, DataReducer, RadioChannel};

#[derive(Default, Debug, PartialEq)]
pub struct ViewState {
    page: Pages,
}

impl ViewState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn page(&self) -> Pages {
        self.page
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy, Default)]
pub enum Pages {
    #[default]
    Main,
    AddEntity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ViewStateChannel {
    Page,
}

impl RadioChannel<ViewState> for ViewStateChannel {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ViewStateAction {
    GoTo(Pages),
}

impl ViewState {
    fn go_to(&mut self, page: Pages) -> ChannelSelection<ViewStateChannel> {
        self.page = page;

        ChannelSelection::Select(ViewStateChannel::Page)
    }
}

impl DataReducer for ViewState {
    type Channel = ViewStateChannel;
    type Action = ViewStateAction;

    fn reduce(&mut self, action: Self::Action) -> ChannelSelection<Self::Channel> {
        match action {
            ViewStateAction::GoTo(page) => self.go_to(page),
        }
    }
}
