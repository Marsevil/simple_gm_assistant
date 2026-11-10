mod window;

use freya::{
    android::AndroidPlugin,
    prelude::{LaunchConfig, WindowConfig, launch},
};
use freya_radio::hooks::RadioStation;
use freya_winit::renderer::NativeEvent;
use winit::{
    event_loop::EventLoop,
    platform::android::{EventLoopBuilderExtAndroid, activity::AndroidApp},
};

use crate::{
    new_dummy_state,
    state::{AppState, AppStateChannel},
    view::windows::MainWindow,
};

use window::AndroidWindow;

pub fn launch_android(droid_app: AndroidApp) {
    init_logger();

    let event_loop = EventLoop::<NativeEvent>::with_user_event()
        .with_android_app(droid_app.clone())
        .build()
        .expect("Failed to build event loop");

    let state =
        RadioStation::<AppState, AppStateChannel>::create_global(if cfg!(feature = "devdata") {
            new_dummy_state()
        } else {
            Default::default()
        });

    let window = WindowConfig::new_app(AndroidWindow::with_app(MainWindow::new(state)))
        .with_window_handle(|window| {
            window.set_ime_allowed(true);
        });

    // log::trace!("Start android app.");
    launch(
        LaunchConfig::new()
            .with_plugin(AndroidPlugin::new(droid_app))
            .with_window(window)
            .with_event_loop(event_loop),
    );
}

fn init_logger() {
    let max_log_level = if cfg!(feature = "log-debug") {
        log::LevelFilter::Debug
    } else {
        log::LevelFilter::Warn
    };

    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(max_log_level)
            .with_tag("simple_gm_assistant"),
    );
}
