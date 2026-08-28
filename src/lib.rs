pub mod collections;
pub mod desktop;
pub mod new_types;
pub mod state;
pub mod view;

#[cfg(target_os = "android")]
mod android;

use log4rs::{
    Config,
    append::console::ConsoleAppender,
    config::{Appender, Root},
};

use crate::state::{AppState, EntityBuilder};

#[cfg(target_os = "android")]
use winit::platform::android::activity::AndroidApp;

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(droid_app: AndroidApp) {
    android::launch_android(droid_app);
}

fn new_dummy_state() -> AppState {
    let entities = vec![
        EntityBuilder::default()
            .label("Ergo".try_into().unwrap())
            .score(17)
            .max_health(20)
            .build(),
        EntityBuilder::default()
            .label("Fawynn".try_into().unwrap())
            .score(8)
            .max_health(12)
            .build(),
        EntityBuilder::default()
            .label("Harmonie".try_into().unwrap())
            .score(8)
            .max_health(14)
            .build(),
    ];

    AppState::from_entities(entities)
}

fn init_logger() {
    let log_level = if cfg!(feature = "debug-log") {
        log::LevelFilter::Debug
    } else {
        log::LevelFilter::Warn
    };

    log4rs::init_config(
        Config::builder()
            .appender(
                Appender::builder().build("stdout", Box::new(ConsoleAppender::builder().build())),
            )
            .build(Root::builder().appender("stdout").build(log_level))
            .unwrap(),
    )
    .unwrap();
}
