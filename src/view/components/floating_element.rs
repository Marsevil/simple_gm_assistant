//! The component represent a floating element that's drawn on top of the others.
//! It shows inner element centered in the parent rect and add a transparent black background.
//! The component is shown as soon as it's instanciated.
//! The component accept any Element as child.

use freya::{
    animation::{AnimNum, Ease, Function, OnCreation, use_animation},
    prelude::*,
};

/// The root element of the floating element.
/// Displays content centered in the parent rect with a transparent background.
#[derive(Debug, PartialEq, Clone, Default)]
pub struct FloatingElement {
    pub(crate) theme: Option<PopupThemePartial>,
    key: DiffKey,
    children: Vec<Element>,
    on_close_request: Option<EventHandler<()>>,
}

impl FloatingElement {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn on_close_request(mut self, value: impl Into<EventHandler<()>>) -> Self {
        self.on_close_request = Some(value.into());
        self
    }

    pub fn child(mut self, child: impl Into<Element>) -> Self {
        self.children.push(child.into());
        self
    }

    pub fn children(mut self, children: Vec<Element>) -> Self {
        self.children = children;
        self
    }
}

impl KeyExt for FloatingElement {
    fn key_mut(&mut self) -> &mut DiffKey {
        &mut self.key
    }
}

impl ChildrenExt for FloatingElement {
    fn children_mut(&mut self) -> &mut Vec<Element> {
        &mut self.children
    }
}

impl Component for FloatingElement {
    fn render(&self) -> impl IntoElement {
        let on_close_request = {
            let handler = self.on_close_request.clone();
            move || {
                if let Some(h) = &handler {
                    h.call(())
                }
            }
        };

        let spawn_animation = use_animation(|conf| {
            conf.on_creation(OnCreation::Run);

            AnimNum::new(25., 150.)
                .time(250)
                .ease(Ease::Out)
                .function(Function::Expo)
        });

        rect()
            .position(Position::new_absolute())
            .width(Size::percent(100.))
            .height(Size::percent(100.))
            .layer(Layer::Overlay)
            .background(Color::BLACK.with_a(spawn_animation.read().value() as u8))
            .shadow(Shadow::new().y(4.).blur(5.).color((0, 0, 0, 30)))
            .center()
            .on_press(move |_| on_close_request())
            .child(FloatingElementContent::new().children(self.children.clone()))
    }
}

/// The content shown by the floating element.
#[derive(Debug, PartialEq, Default)]
pub struct FloatingElementContent {
    pub(crate) theme: Option<PopupThemePartial>,
    diff_key: DiffKey,
    children: Vec<Element>,
}

impl FloatingElementContent {
    pub fn new() -> Self {
        Self::default()
    }
}

impl KeyExt for FloatingElementContent {
    fn key_mut(&mut self) -> &mut DiffKey {
        &mut self.diff_key
    }
}

impl ChildrenExt for FloatingElementContent {
    fn children_mut(&mut self) -> &mut Vec<Element> {
        &mut self.children
    }
}

impl Component for FloatingElementContent {
    fn render(&self) -> impl IntoElement {
        let PopupTheme {
            background,
            color,
            width,
            height,
            min_width,
            min_height,
            max_width,
            max_height,
            padding,
            spacing,
        } = get_theme!(&self.theme, PopupThemePreference, "popup");

        let spawn_animation = use_animation(|conf| {
            conf.on_creation(OnCreation::Run);

            (
                AnimNum::new(0.8, 1.)
                    .time(250)
                    .ease(Ease::Out)
                    .function(Function::Expo),
                AnimNum::new(0.8, 1.)
                    .time(250)
                    .ease(Ease::Out)
                    .function(Function::Expo),
            )
        });

        let on_press = |event: Event<PressEventData>| {
            event.stop_propagation();
        };

        rect()
            .color(color)
            .background(background)
            .width(width)
            .height(height)
            .min_width(min_width)
            .min_height(min_height)
            .max_width(max_width)
            .max_height(max_height)
            .spacing(spacing)
            .padding(padding)
            .opacity(spawn_animation.read().0.value())
            .scale(spawn_animation.read().1.value())
            .on_press(on_press)
            .children(self.children.clone())
    }

    fn render_key(&self) -> DiffKey {
        self.diff_key.clone()
    }
}
