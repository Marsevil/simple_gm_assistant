use freya::{
    prelude::Element,
    radio::{ChannelSelection, DataReducer, RadioChannel},
};

#[derive(Default, Debug, PartialEq)]
pub struct ViewState {
    page: Pages,
    popup: Option<Element>,
}

impl ViewState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn page(&self) -> Pages {
        self.page
    }

    pub fn popup(&self) -> Option<&Element> {
        self.popup.as_ref()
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
    Popup,
}

impl RadioChannel<ViewState> for ViewStateChannel {}

#[derive(Debug, Clone, PartialEq)]
pub enum ViewStateAction {
    GoTo(Pages),
    OpenPopup(Element),
    ClosePopup,
}

impl ViewState {
    fn go_to(&mut self, page: Pages) -> ChannelSelection<ViewStateChannel> {
        self.page = page;

        ChannelSelection::Select(ViewStateChannel::Page)
    }

    fn open_popup(&mut self, element: Element) -> ChannelSelection<ViewStateChannel> {
        self.popup = Some(element);

        ChannelSelection::Select(ViewStateChannel::Popup)
    }

    fn close_popup(&mut self) -> ChannelSelection<ViewStateChannel> {
        self.popup = None;

        ChannelSelection::Select(ViewStateChannel::Popup)
    }
}

impl DataReducer for ViewState {
    type Channel = ViewStateChannel;
    type Action = ViewStateAction;

    fn reduce(&mut self, action: Self::Action) -> ChannelSelection<Self::Channel> {
        match action {
            ViewStateAction::GoTo(page) => self.go_to(page),
            ViewStateAction::OpenPopup(element) => self.open_popup(element),
            ViewStateAction::ClosePopup => self.close_popup(),
        }
    }
}
