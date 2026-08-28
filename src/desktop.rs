use freya::{
    prelude::{LaunchConfig, WindowConfig, launch},
    radio::RadioStation,
};

use crate::{
    init_logger, new_dummy_state,
    state::{AppState, AppStateChannel},
    view::windows::MainWindow,
};

pub fn launch_desktop() {
    let state_initializer = if cfg!(feature = "devdata") {
        new_dummy_state
    } else {
        Default::default
    };

    let state = RadioStation::<AppState, AppStateChannel>::create_global(state_initializer());

    init_logger();

    // *Start* your app with a window and its root component
    launch(LaunchConfig::new().with_window(WindowConfig::new_app(MainWindow::new(state))))
}
