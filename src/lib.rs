pub mod collections;
pub mod new_types;
pub mod state;
pub mod view;

#[cfg(target_os = "android")]
mod android;

#[cfg(not(target_os = "android"))]
pub mod desktop;

use std::rc::Rc;

use crate::state::{AppState, EntityBuilder};

#[cfg(target_os = "android")]
use winit::platform::android::activity::AndroidApp;

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(droid_app: AndroidApp) {
    android::launch_android(droid_app);
}

pub(crate) fn new_dummy_state() -> AppState {
    let entities = vec![
        EntityBuilder::default()
            .label(Rc::<str>::from("Ergo").try_into().unwrap())
            .score(17)
            .max_health(20)
            .build(),
        EntityBuilder::default()
            .label(Rc::<str>::from("Fawynn").try_into().unwrap())
            .score(8)
            .max_health(12)
            .build(),
        EntityBuilder::default()
            .label(Rc::<str>::from("Harmonie").try_into().unwrap())
            .score(8)
            .max_health(14)
            .build(),
    ];

    AppState::from_entities(entities)
}
