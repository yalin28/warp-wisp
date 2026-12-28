use super::TerminalModel;

use super::model::grid::grid_handler::TermMode;

pub mod alt_screen_element;

pub fn should_intercept_mouse(model: &TerminalModel, shift: bool) -> bool {
    // Always intercept mouse for a shared session reader since their mouse events
    // will not be processed by the sharer's running terminal app.
    if model.shared_session_status().is_reader() || shift {
        return true;
    }
    // Require some level of mouse tracking to be enabled when the block list is active.
    let mouse_tracking = model.is_alt_screen_active()
        || model.is_term_mode_set(TermMode::MOUSE_REPORT_CLICK)
        || model.is_term_mode_set(TermMode::MOUSE_DRAG)
        || model.is_term_mode_set(TermMode::MOUSE_MOTION);
    !(model.is_term_mode_set(TermMode::SGR_MOUSE) && mouse_tracking)
}
