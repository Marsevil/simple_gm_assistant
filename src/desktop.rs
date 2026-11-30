use freya::{
    prelude::{LaunchConfig, WindowConfig, launch},
    radio::RadioStation,
};

use crate::{
    new_dummy_state,
    state::{AppState, AppStateChannel},
    view::windows::MainWindow,
};

use log::Record;
use log4rs::{
    Config,
    append::console::ConsoleAppender,
    config::{Appender, Root},
    filter::{Filter, Response},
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

fn init_logger() {
    let log_level = if cfg!(feature = "log-debug") {
        log::LevelFilter::Debug
    } else {
        log::LevelFilter::Warn
    };

    log4rs::init_config(
        Config::builder()
            .appender(
                Appender::builder()
                    .filter(Box::new(InternalFilter {}))
                    .build("stdout", Box::new(ConsoleAppender::builder().build())),
            )
            .build(Root::builder().appender("stdout").build(log_level))
            .unwrap(),
    )
    .unwrap();
}

/// Enable package log only.
#[derive(Debug)]
struct InternalFilter {}

impl Filter for InternalFilter {
    fn filter(&self, record: &Record<'_>) -> Response {
        if record
            .module_path()
            .is_some_and(|val| val.starts_with("simple_gm_assistant"))
        {
            Response::Accept
        } else {
            Response::Reject
        }
    }
}
