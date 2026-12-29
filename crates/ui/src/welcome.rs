use std::sync::{Arc, OnceLock};
use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    div, img, point, px, rgb, size, svg, Animation, AnimationExt, Context, Image, ImageFormat,
    IntoElement, ObjectFit, Render, Role, StyledImage, Transformation, Window,
};
use gpui_kit::base::StyledExt;

use crate::design::{
    COLOR_ACCENT_TEXT, COLOR_SETUP_HOVER, COLOR_SETUP_OUTLINE, COLOR_SETUP_SELECTED, COLOR_VIOLET,
};
use crate::onboarding_sound::Sound;
use crate::window::MainWindow;

pub(crate) const EXIT_DURATION: Duration = Duration::from_millis(520);
macro_rules! word_svg {
    ($word:literal) => {
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="380" height="64" viewBox="0 0 380 64"><text x="0" y="50" font-family="Segoe UI, sans-serif" font-weight="600" font-size="48">"#,
            $word,
            ".</text></svg>"
        ).as_bytes()
    };
}
const WELCOME_WORDS: [&str; 3] = ["Workspace", "Studyhub", "Schoolplatform"];
const WORD_INTERVAL: Duration = Duration::from_secs(4);
const WORD_IMAGES: [&[u8]; 3] = [
    word_svg!("Workspace"),
    word_svg!("Studyhub"),
    word_svg!("Schoolplatform"),
];
const WORD_WIDTHS: [f32; 3] = [250.0, 210.0, 345.0];
const ARTWORK: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/welcome-cosmos.png"
));
const MARK: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/flowspire-mark.svg"
));

fn artwork() -> Arc<Image> {
    static IMAGE: OnceLock<Arc<Image>> = OnceLock::new();
    IMAGE
        .get_or_init(|| Arc::new(Image::from_bytes(ImageFormat::Png, ARTWORK.to_vec())))
        .clone()
}

fn reveal(progress: f32, start: f32, end: f32) -> f32 {
    let t = ((progress - start) / (end - start)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Decorative atmosphere shown only on the welcome screen.
pub(crate) struct OnboardingAtmosphere;

impl Render for OnboardingAtmosphere {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let image = img(artwork()).object_fit(ObjectFit::Cover).size_full();
        let image = if cx.reduce_motion() {
            image.into_any_element()
        } else {
            image
                .with_animation(
                    "onboarding-atmosphere-reveal",
                    Animation::new(Duration::from_millis(1450)).with_max_fps(30.0),
                    |image, progress| image.opacity(reveal(progress, 0.0, 1.0)),
                )
                .into_any_element()
        };
        div()
            .id("onboarding-atmosphere")
            .absolute()
            .top(px(0.0))
            .left(px(0.0))
            .size_full()
            .overflow_hidden()
            .aria_hidden()
            .bg(rgb(0x080511))
            .child(
                div()
                    .absolute()
                    .top(px(-16.0))
                    .bottom(px(-16.0))
                    .left(px(-16.0))
                    .right(px(-16.0))
                    .child(image),
            )
    }
}

impl MainWindow {
    pub(crate) fn schedule_welcome_words(cx: &mut Context<Self>, generation: u64) {
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(WORD_INTERVAL).await;
            let keep_running = this.update(cx, |this, cx| {
                if this.welcome_word_generation != generation
                    || this.welcome_dismissed
                    || this.welcome_leaving
                    || this.preferences.complete
                    || cx.reduce_motion()
                {
                    return false;
                }
                this.welcome_word_index = (this.welcome_word_index + 1) % WELCOME_WORDS.len();
                this.welcome_word_flipped = true;
                cx.notify();
                true
            });
            if !matches!(keep_running, Ok(true)) {
                break;
            }
        })
        .detach();
    }

    fn restart_welcome_words(&mut self, cx: &mut Context<Self>) {
        self.welcome_word_index = 0;
        self.welcome_word_flipped = false;
        self.welcome_word_generation = self.welcome_word_generation.wrapping_add(1);
        if !cx.reduce_motion() {
            Self::schedule_welcome_words(cx, self.welcome_word_generation);
        }
    }

    fn welcome_heading(&self) -> impl IntoElement {
        let index = self.welcome_word_index;
        let word = WELCOME_WORDS[index];
        let previous = (index + WELCOME_WORDS.len() - 1) % WELCOME_WORDS.len();
        let face = div().relative().w(px(WORD_WIDTHS[index])).h(px(64.0));
        let face = if self.welcome_word_flipped {
            face.with_animation(
                ("welcome-word-flip", index),
                Animation::new(Duration::from_millis(520)).with_max_fps(60.0),
                move |face, progress| {
                    // Two adjacent faces share an edge as the cube turns.
                    let t = reveal(progress, 0.0, 1.0);
                    let angle = t * std::f32::consts::FRAC_PI_2;
                    let old_scale = angle.cos().max(0.001);
                    let new_scale = angle.sin().max(0.001);
                    let image = |word_index: usize, scale: f32, offset: f32, opacity: f32| {
                        svg()
                            .data(WORD_IMAGES[word_index])
                            .absolute()
                            .left(px(0.0))
                            .top(px(0.0))
                            .w(px(380.0))
                            .h(px(64.0))
                            .text_color(rgb(COLOR_ACCENT_TEXT))
                            .opacity(opacity)
                            .with_transformation(
                                Transformation::scale(size(1.0, scale))
                                    .with_translation(point(px(0.0), px(offset))),
                            )
                    };
                    face.w(px(
                        WORD_WIDTHS[previous] * (1.0 - t) + WORD_WIDTHS[index] * t
                    ))
                    .child(image(
                        previous,
                        old_scale,
                        -32.0 * angle.sin(),
                        0.65 + 0.35 * old_scale,
                    ))
                    .child(image(
                        index,
                        new_scale,
                        32.0 * angle.cos(),
                        0.65 + 0.35 * new_scale,
                    ))
                },
            )
            .into_any_element()
        } else {
            face.child(
                svg()
                    .data(WORD_IMAGES[index])
                    .absolute()
                    .left(px(0.0))
                    .top(px(0.0))
                    .w(px(380.0))
                    .h(px(64.0))
                    .text_color(rgb(COLOR_ACCENT_TEXT)),
            )
            .into_any_element()
        };
        div()
            .id("welcome-heading")
            .role(Role::Heading)
            .aria_label(format!("Welcome to your {word}."))
            .mt(px(7.0))
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(12.0))
            .text_size(px(48.0))
            .font_semibold()
            .text_color(rgb(0xf5f0ff))
            .child("Welcome to your")
            .child(face)
    }

    pub(crate) fn welcome_page(&self, reduce_motion: bool) -> impl IntoElement {
        let content = div()
            .w_full()
            .max_w(px(850.0))
            .px(px(20.0))
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .mt(px(23.0))
                    .text_size(px(11.0))
                    .letter_spacing(px(2.0))
                    .font_semibold()
                    .text_color(rgb(COLOR_ACCENT_TEXT))
                    .child("YOUR EXTENSION WORKSPACE"),
            )
            .child(self.welcome_heading())
            .child(
                div()
                    .w_full()
                    .max_w(px(550.0))
                    .mt(px(13.0))
                    .text_size(px(16.0))
                    .line_height(px(25.0))
                    .text_center()
                    .text_color(rgb(0xc0b9d1))
                    .child("A native workspace that brings your chosen extensions together in one place."),
            );
        let content = if reduce_motion {
            content.into_any_element()
        } else {
            content
                .with_animation(
                    "welcome-content-reveal",
                    Animation::new(Duration::from_millis(1900)).with_max_fps(30.0),
                    |content, progress| content.opacity(reveal(progress, 0.35, 1.0)),
                )
                .into_any_element()
        };

        div()
            .id("welcome-scene")
            .size_full()
            .relative()
            .overflow_hidden()
            .opacity(if self.welcome_leaving { 0.0 } else { 1.0 })
            .transitions(|transition| transition.opacity(Duration::from_millis(180)))
            .child(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .relative()
                    .top(px(if self.welcome_leaving { -4.0 } else { 0.0 }))
                    .transitions(|transition| transition.top(Duration::from_millis(220)))
                    .child(content),
            )
    }

    // Shared controls sit outside both animated scenes.
    pub(crate) fn setup_brand(&self) -> impl IntoElement {
        div()
            .absolute()
            .top(px(22.0))
            .left(px(22.0))
            .flex()
            .items_center()
            .gap(px(7.0))
            .child(
                svg()
                    .data(MARK)
                    .size(px(22.0))
                    .text_color(rgb(COLOR_VIOLET)),
            )
            .child(
                div()
                    .text_size(px(15.0))
                    .font_semibold()
                    .text_color(rgb(
                        if self.welcome_dismissed && self.preferences.light_theme() {
                            0x242428
                        } else {
                            0xf5f0ff
                        },
                    ))
                    .child("Flowspire"),
            )
    }

    pub(crate) fn setup_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .absolute()
            .bottom(px(22.0))
            .right(px(22.0))
            .h(px(36.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .justify_end()
            .when(self.welcome_dismissed, |row| {
                row.child(
                    div()
                        .id("setup-back")
                        .role(Role::Button)
                        .aria_label("Back")
                        .tab_index(0)
                        .size(px(36.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(7.0))
                        .border_1()
                        .border_color(rgb(COLOR_SETUP_OUTLINE))
                        .bg(rgb(COLOR_SETUP_SELECTED))
                        .hover(|style| style.bg(rgb(COLOR_SETUP_HOVER)))
                        .focus_visible(|style| style.border_color(rgb(COLOR_ACCENT_TEXT)))
                        .cursor_pointer()
                        .child(
                            svg()
                                .data(include_bytes!(concat!(
                                    env!("CARGO_MANIFEST_DIR"),
                                    "/../../assets/icons/arrow-left.svg"
                                )))
                                .size(px(16.0))
                                .text_color(rgb(0xe9e9eb)),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.preferences.step > 0 {
                                this.setup_direction = -1.0;
                                this.preferences.step -= 1;
                                this.save_preferences_silent(cx);
                                this.play_onboarding_sound(Sound::Back);
                            } else {
                                this.welcome_dismissed = false;
                                this.restart_welcome_words(cx);
                                this.setup_direction = 0.0;
                                this.play_onboarding_sound(Sound::Back);
                                cx.notify();
                            }
                        })),
                )
            })
            .child(crate::onboarding::action(
                if self.welcome_dismissed && self.preferences.step >= 3 {
                    "Enter Flowspire"
                } else {
                    "Continue"
                },
                true,
                self.preferences.light_theme(),
                |this, cx| {
                    if this.welcome_leaving {
                        return;
                    }
                    if this.welcome_dismissed {
                        this.advance_setup(cx);
                    } else {
                        this.complete_welcome(cx);
                    }
                },
                cx,
            ))
    }

    pub(crate) fn setup_enter(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let scene = div()
            .id("setup-scene")
            .absolute()
            .top(px(0.0))
            .left(px(0.0))
            .size_full()
            .child(self.onboarding_page(cx));
        if cx.reduce_motion() {
            scene.into_any_element()
        } else {
            scene
                .with_animation(
                    "setup-enter",
                    Animation::new(EXIT_DURATION).with_max_fps(60.0),
                    |layer, progress| {
                        let visible = reveal(progress, 0.12, 0.95);
                        layer.opacity(visible)
                    },
                )
                .into_any_element()
        }
    }

    fn complete_welcome(&mut self, cx: &mut Context<Self>) {
        if self.welcome_leaving || self.welcome_dismissed {
            return;
        }
        self.setup_direction = 0.0;
        self.play_onboarding_sound(Sound::Next);
        if cx.reduce_motion() {
            self.welcome_dismissed = true;
            cx.notify();
            return;
        }

        self.welcome_leaving = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(EXIT_DURATION).await;
            let _ = this.update(cx, |this, cx| {
                this.welcome_leaving = false;
                this.welcome_dismissed = true;
                cx.notify();
            });
        })
        .detach();
    }
}
