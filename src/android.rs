use freya::{
    android::AndroidPlugin,
    prelude::{LaunchConfig, WindowConfig, launch},
    radio::RadioStation,
};
use freya_winit::renderer::NativeEvent;
use winit::{
    event_loop::EventLoop,
    platform::android::{EventLoopBuilderExtAndroid, activity::AndroidApp},
};

use crate::{
    state::{AppState, AppStateChannel},
    view::windows::MainWindow,
};

pub fn launch_android(droid_app: AndroidApp) {
    let event_loop = EventLoop::<NativeEvent>::with_user_event()
        .with_android_app(droid_app.clone())
        .build()
        .expect("Failed to build event loop");

    let state = RadioStation::<AppState, AppStateChannel>::create_global(AppState::default());

    let window = WindowConfig::new_app(MainWindow::new(state))
        .with_window_handle(|window| window.set_ime_allowed(true));
    launch(
        LaunchConfig::new()
            .with_plugin(AndroidPlugin::new(droid_app))
            .with_window(window)
            .with_event_loop(event_loop),
    );
}
