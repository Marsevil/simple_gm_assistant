use freya::android::hooks::use_android_window_insets;
use freya::prelude::*;
use freya_core::element::AppComponent;

pub struct AndroidWindow<C: Component + Clone> {
    inner: C,
}

impl<C: Component + Clone> AndroidWindow<C> {
    pub fn with_component(inner: C) -> AndroidWindow<C> {
        Self { inner }
    }
}

impl AndroidWindow<AppComponent> {
    pub fn with_app(inner: impl App + 'static) -> AndroidWindow<AppComponent> {
        Self::with_component(AppComponent::new(inner))
    }
}

impl<C: Component + Clone> App for AndroidWindow<C> {
    fn render(&self) -> impl IntoElement {
        let android_state = use_android_window_insets();

        let window_insets = use_memo(move || {
            let android_state = android_state.read();

            let bottom = android_state.ime_height + android_state.gestures_height;
            let top = android_state.system_bar_height;

            let window_insets = Gaps::new(top, 0f32, bottom, 0f32);

            log::debug!("window_insets = {:?}", window_insets);

            window_insets
        });

        rect()
            .theme_background()
            .padding(window_insets())
            .child(self.inner.clone())
    }
}
