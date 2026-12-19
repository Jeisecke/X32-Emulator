pub mod fader;
pub mod knob;
pub mod led_button;
pub mod meter;
pub mod scribble;

pub use fader::motorized_fader;
pub use knob::{
    discrete_knob, discrete_knob_hardware_plain, rotary_knob, rotary_knob_bipolar,
    rotary_knob_hardware_plain, x32_compact_bar, x32_dial, x32_mini_fader,
};
pub use led_button::{led_button, LedColor};
pub use meter::{
    channel_status_leds, gr_meter_vertical, level_meter_vertical, tft_main_meter_bridge,
};
pub use scribble::{scribble_strip_ex, scribble_strip_ex_link};

/// Converts `raw_scroll_delta.y` into a proportional step multiplier that works smoothly
/// with both discrete mouse wheels (~40 px/notch) and continuous macOS trackpads.
pub fn scroll_step_scale(raw_scroll_y: f32) -> f32 {
    if raw_scroll_y.abs() <= 0.05 {
        return 0.0;
    }
    (raw_scroll_y / 40.0).clamp(-2.0, 2.0)
}
