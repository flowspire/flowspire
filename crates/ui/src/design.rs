// Windows-style corner radii for containers and interactive controls.
pub(crate) const CONTAINER_CORNER_RADIUS: f32 = 12.0;
pub(crate) const CONTROL_CORNER_RADIUS: f32 = 6.0;
pub(crate) const NAVIGATION_ROW_CORNER_RADIUS: f32 = 7.0;
pub(crate) const RAIL_WIDTH: f32 = 52.0;
pub(crate) const SIDEBAR_WIDTH: f32 = 210.0;
pub(crate) const WORKSPACE_TITLEBAR_HEIGHT: f32 = 30.0;
pub(crate) const WINDOW_FRAME_INSET: f32 = 3.0;
pub(crate) const WINDOW_CONTROL_WIDTH: f32 = 32.0;
pub(crate) const WINDOW_CONTROL_HEIGHT: f32 = WORKSPACE_TITLEBAR_HEIGHT - WINDOW_FRAME_INSET;
pub(crate) const WINDOW_CONTROL_GAP: f32 = WINDOW_FRAME_INSET;
pub(crate) const WINDOW_NOTCH_WIDTH: f32 = 3.0 * WINDOW_CONTROL_WIDTH
    + 2.0 * WINDOW_CONTROL_GAP
    + TITLEBAR_INSET_CORNER_RADIUS
    + WINDOW_FRAME_INSET;
pub(crate) const NAVIGATION_ICON_CORNER_RADIUS: f32 = 8.0;
pub(crate) const TITLEBAR_INSET_CORNER_RADIUS: f32 = 8.0;

pub(crate) const COLOR_WORKSPACE: u32 = 0x171719;
pub(crate) const COLOR_SIDEBAR: u32 = COLOR_WORKSPACE;
pub(crate) const COLOR_FRAME: u32 = 0x1f1f20;
pub(crate) const COLOR_CARD: u32 = COLOR_FRAME;
pub(crate) const COLOR_FIELD: u32 = COLOR_FRAME;
pub(crate) const COLOR_SELECTED: u32 = 0x35363d;
pub(crate) const COLOR_HOVER: u32 = 0x303136;
pub(crate) const COLOR_BORDER: u32 = 0x36363a;
pub(crate) const COLOR_WORKSPACE_OUTLINE: u32 = 0x46464b;
pub(crate) const COLOR_TEXT: u32 = 0xe7e7ec;
pub(crate) const COLOR_TEXT_MUTED: u32 = 0x999aa4;
pub(crate) const COLOR_VIOLET: u32 = 0x916cff;
pub(crate) const COLOR_ACCENT_SELECTED: u32 = 0x51368a;
pub(crate) const COLOR_ACCENT_TEXT: u32 = 0xb9a4ff;
pub(crate) const COLOR_SETUP_SELECTED: u32 = 0x343436;
pub(crate) const COLOR_SETUP_OUTLINE: u32 = 0x49494d;
pub(crate) const COLOR_SETUP_HOVER: u32 = 0x404044;
pub(crate) const COLOR_SETUP_PRIMARY: u32 = 0xe9e9eb;
pub(crate) const COLOR_SETUP_PRIMARY_TEXT: u32 = 0x202022;
pub(crate) const COLOR_SETUP_ACTIVE: u32 = 0xd4d4d8;
pub(crate) const COLOR_SUCCESS: u32 = COLOR_ACCENT_TEXT;
pub(crate) const COLOR_SUCCESS_SURFACE: u32 = COLOR_ACCENT_SELECTED;
pub(crate) const COLOR_SUCCESS_BORDER: u32 = COLOR_BORDER;
