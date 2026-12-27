//! Runtime behavior and chrome defaults for the WarpWisp product slice.

use warp_core::features::FeatureFlag;

pub fn is_active() -> bool {
    // The standalone bundle always enables WarpWisp. Let the linker discard full-app branches
    // while keeping the runtime override available to tests and development builds.
    cfg!(all(
        feature = "warp_wisp",
        feature = "release_bundle",
        not(any(test, feature = "integration_tests", debug_assertions))
    )) || FeatureFlag::WarpWisp.is_enabled()
}

#[cfg(target_os = "macos")]
pub(crate) fn request_interactive_redraw<T: warpui::Entity>(ctx: &mut warpui::ViewContext<T>) {
    use warpui::platform::mac::WindowExt;

    if is_active()
        && let Some(window) = ctx.windows().platform_window(ctx.window_id())
    {
        window.as_ref().request_interactive_redraw();
        #[cfg(feature = "warp_wisp")]
        {
            unsafe extern "C" {
                fn warp_wisp_check_frame_pending() -> bool;
                fn warp_wisp_check_frame_drawn();
            }
            // SAFETY: AppKit dispatch and frame callbacks run on the same main thread.
            if unsafe { warp_wisp_check_frame_pending() } {
                ctx.on_next_frame_drawn(|| unsafe { warp_wisp_check_frame_drawn() });
            }
        }
    }
}

/// Continuous, low-chrome terminal presentation with optional block dividers.
pub fn uses_continuous_terminal_chrome() -> bool {
    is_active() || FeatureFlag::MinimalistUI.is_enabled()
}

/// Capsule-style tab bar controls (rounded pills).
pub fn uses_capsule_tab_bar() -> bool {
    is_active()
}

#[cfg(test)]
#[path = "warp_wisp_tests.rs"]
mod tests;
