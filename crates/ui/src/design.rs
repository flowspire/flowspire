//! Shared visual tokens for the native desktop interface.
//! See docs/DESIGN_GUIDE.md for their roles and the reference direction.

pub(crate) const UI_FONT: &str = if cfg!(target_os = "windows") {
    "Segoe UI"
} else if cfg!(target_os = "macos") {
    "Helvetica Neue"
} else {
    "DejaVu Sans"
};

pub(crate) const CONTAINER_CORNER_RADIUS: f32 = 16.0;
pub(crate) const CONTROL_CORNER_RADIUS: f32 = 9.0;
pub(crate) const NAVIGATION_ROW_CORNER_RADIUS: f32 = 10.0;
pub(crate) const RAIL_WIDTH: f32 = 50.0;
pub(crate) const SIDEBAR_WIDTH: f32 = 202.0;
pub(crate) const WORKSPACE_TITLEBAR_HEIGHT: f32 = 36.0;
pub(crate) const CHROME_CONTROL_SIZE: f32 = 28.0;
pub(crate) const CHROME_ICON_SIZE: f32 = 16.0;
pub(crate) const CHROME_CORNER_RADIUS: f32 = 10.0;
pub(crate) const WINDOW_ICON_SIZE: f32 = 14.0;
pub(crate) const WINDOW_FRAME_INSET: f32 = 4.0;
pub(crate) const WINDOW_CONTROL_WIDTH: f32 = CHROME_CONTROL_SIZE;
pub(crate) const WINDOW_CONTROL_HEIGHT: f32 = CHROME_CONTROL_SIZE;
pub(crate) const WINDOW_CONTROL_GAP: f32 = 4.0;
pub(crate) const NAVIGATION_ICON_CORNER_RADIUS: f32 = 10.0;

pub(crate) const COLOR_WORKSPACE: u32 = 0x131418;
pub(crate) const COLOR_SIDEBAR: u32 = COLOR_WORKSPACE;
pub(crate) const COLOR_FRAME: u32 = 0x1b1d22;
pub(crate) const COLOR_CARD: u32 = COLOR_WORKSPACE;
pub(crate) const COLOR_FIELD: u32 = 0x191a1e;
pub(crate) const COLOR_SELECTED: u32 = 0x25282f;
pub(crate) const COLOR_HOVER: u32 = 0x2d3038;
pub(crate) const COLOR_BORDER: u32 = 0x292c33;
pub(crate) const COLOR_WORKSPACE_OUTLINE: u32 = 0x3b3d49;
pub(crate) const COLOR_TEXT: u32 = 0xe9eaee;
pub(crate) const COLOR_TEXT_MUTED: u32 = 0x9295a0;
pub(crate) const COLOR_ICON: u32 = 0xa2a5ae;

pub(crate) const LIGHT_WORKSPACE: u32 = 0xe4e5ea;
pub(crate) const LIGHT_FRAME: u32 = 0xf5f6f8;
pub(crate) const LIGHT_CARD: u32 = 0xffffff;
pub(crate) const LIGHT_FIELD: u32 = 0xeef0f3;
pub(crate) const LIGHT_SELECTED: u32 = 0xe0e4ea;
pub(crate) const LIGHT_HOVER: u32 = 0xe5e8ed;
pub(crate) const LIGHT_BORDER: u32 = 0xd2d6dd;
pub(crate) const LIGHT_OUTLINE: u32 = 0xb9c0ca;
pub(crate) const LIGHT_TEXT: u32 = 0x20242a;
pub(crate) const LIGHT_TEXT_MUTED: u32 = 0x59616d;

pub(crate) const COLOR_VIOLET: u32 = 0x9675ff;
pub(crate) const COLOR_ACCENT_SELECTED: u32 = 0x3b3d49;
pub(crate) const COLOR_ACCENT_TEXT: u32 = COLOR_TEXT;
pub(crate) const COLOR_SETUP_SELECTED: u32 = COLOR_SELECTED;
pub(crate) const COLOR_SETUP_OUTLINE: u32 = COLOR_WORKSPACE_OUTLINE;
pub(crate) const COLOR_SETUP_HOVER: u32 = COLOR_HOVER;
pub(crate) const COLOR_SETUP_PRIMARY: u32 = 0xedeef1;
pub(crate) const COLOR_SETUP_PRIMARY_TEXT: u32 = 0x20242a;
pub(crate) const COLOR_SETUP_ACTIVE: u32 = 0xd7d9de;
pub(crate) const COLOR_SUCCESS: u32 = 0x46ce82;
pub(crate) const COLOR_PROGRESS: u32 = 0xf4b741;
pub(crate) const LIGHT_SUCCESS: u32 = 0x167344;
pub(crate) const LIGHT_PROGRESS: u32 = 0x865600;
pub(crate) const COLOR_SUCCESS_SURFACE: u32 = COLOR_SELECTED;
pub(crate) const COLOR_SUCCESS_BORDER: u32 = COLOR_BORDER;
