pub mod collections;
pub mod new_types;
pub mod state;
pub mod view;

#[cfg(target_os = "android")]
mod android;

#[cfg(not(target_os = "android"))]
pub mod desktop;

use std::rc::Rc;

use crate::state::{
    AppState, EntityBuilder,
    effect::{Effect, EffectType},
};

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
            .effects([
                Effect::new(
                    Rc::<str>::from("Wet").try_into().unwrap(),
                    4,
                    EffectType::Neutral,
                ),
                Effect::new(
                    Rc::<str>::from("Bleeding").try_into().unwrap(),
                    3,
                    EffectType::Malus,
                ),
            ])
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
            .effects([Effect::new(
                Rc::<str>::from("Mage shield").try_into().unwrap(),
                10,
                EffectType::Bonus,
            )])
            .build(),
    ];

    AppState::from_entities(entities)
}
