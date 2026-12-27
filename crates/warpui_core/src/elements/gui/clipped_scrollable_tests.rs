use std::time::Duration;

use instant::Instant;
use pathfinder_geometry::vector::vec2f;

use super::{ClippedScrollStateHandle, ClippedScrollable, ScrollTarget, ScrollToPositionMode};
use crate::elements::{Axis, ConstrainedBox, Empty, Flex, ParentElement, SavePosition, Stack};
use crate::event::ScrollPhase;
use crate::platform::WindowStyle;
use crate::units::{IntoPixels, Pixels};
use crate::{App, Element, Entity, EntityIdSet, Presenter, TypedActionView, WindowInvalidation};

macro_rules! assert_float_eq {
    ($lhs:expr, $rhs:expr) => {{
        let lhs = $lhs;
        let rhs = $rhs;
        assert!(
            (lhs - rhs).abs() < f32::EPSILON,
            "{} ({}) != {} ({})",
            lhs,
            stringify!($lhs),
            rhs,
            stringify!($rhs)
        );
    }};
}

#[derive(Default)]
struct View {
    scroll_handle: ClippedScrollStateHandle,
}

impl Entity for View {
    type Event = ();
}

impl crate::core::View for View {
    fn ui_name() -> &'static str {
        "View"
    }

    fn render(&self, _: &crate::AppContext) -> Box<dyn crate::Element> {
        let mut children = vec![];
        for i in 0..10 {
            children.push(
                SavePosition::new(
                    ConstrainedBox::new(Empty::new().finish())
                        .with_height(20.)
                        .with_width(100.)
                        .finish(),
                    &format!("child_{i}"),
                )
                .finish(),
            );
        }

        let mut stack = Stack::new();
        stack.add_child(
            ClippedScrollable::new(
                Axis::Vertical,
                Flex::column().with_children(children).finish(),
                self.scroll_handle.clone(),
            )
            .finish(),
        );
        stack.finish()
    }
}

impl TypedActionView for View {
    type Action = ();
}

#[test]
fn test_scroll_to_position() {
    App::test((), |mut app| async move {
        let app = &mut app;
        let (window_id, view) = app.add_window(WindowStyle::NotStealFocus, |_| View::default());

        let mut presenter = Presenter::new(window_id);

        let mut updated = EntityIdSet::default();
        updated.insert(app.root_view_id(window_id).unwrap());
        let invalidation = WindowInvalidation {
            updated,
            ..Default::default()
        };

        let scroll_state = view.read(app, |view, _| view.scroll_handle.clone());
        let window_size = vec2f(100., 100.);
        let scale_factor = 1.;

        app.update(move |ctx| {
            presenter.invalidate(invalidation.clone(), ctx);
            // The `ClippedScrollable` has 10 elements in total, each with a height of 20.
            // The window height is 100 so, with a scroll top of 0, the first 5 elements should be
            // in view.
            presenter.build_scene(window_size, scale_factor, None, ctx);

            // An element fully below the scrollable area should be the last item in view
            // after we scroll to it.
            scroll_state.scroll_to_position(ScrollTarget {
                position_id: "child_6".to_string(),
                mode: ScrollToPositionMode::FullyIntoView,
            });
            presenter.invalidate(invalidation.clone(), ctx);
            presenter.build_scene(window_size, scale_factor, None, ctx);
            assert_float_eq!(scroll_state.scroll_start().as_f32(), 40.);

            // An element fully above the scrollable area should be the first item in view after
            // it's scrolled to.
            scroll_state.scroll_to_position(ScrollTarget {
                position_id: "child_1".to_string(),
                mode: ScrollToPositionMode::FullyIntoView,
            });
            presenter.invalidate(invalidation.clone(), ctx);
            presenter.build_scene(window_size, scale_factor, None, ctx);
            assert_float_eq!(scroll_state.scroll_start().as_f32(), 20.);

            // An element fully within the viewport should no-op.
            scroll_state.scroll_to_position(ScrollTarget {
                position_id: "child_3".to_string(),
                mode: ScrollToPositionMode::FullyIntoView,
            });
            presenter.invalidate(invalidation.clone(), ctx);
            presenter.build_scene(window_size, scale_factor, None, ctx);
            assert_float_eq!(scroll_state.scroll_start().as_f32(), 20.);

            // An element that is partially above the viewport should be scrolled fully within the viewport.
            // First, make the scroll top 1.0 pixels. We need to call build scene after this so the
            // position cache is updated appropriately.
            scroll_state.clipped_scroll_data.lock().scroll_start_px = (1_f32).into_pixels();
            presenter.invalidate(invalidation.clone(), ctx);
            presenter.build_scene(window_size, scale_factor, None, ctx);

            // Now we can invoke the scroll to position API and verify the correct result.
            scroll_state.scroll_to_position(ScrollTarget {
                position_id: "child_0".to_string(),
                mode: ScrollToPositionMode::FullyIntoView,
            });
            presenter.invalidate(invalidation.clone(), ctx);
            presenter.build_scene(window_size, scale_factor, None, ctx);
            assert_float_eq!(scroll_state.scroll_start().as_f32(), 0.);

            // An element that is partially below the viewport should be scrolled fully within the viewport.
            // First, make the scroll top 1.0 pixels. We need to call build scene after this so the
            // position cache is updated appropriately.
            scroll_state.clipped_scroll_data.lock().scroll_start_px = (1_f32).into_pixels();
            presenter.invalidate(invalidation.clone(), ctx);
            presenter.build_scene(window_size, scale_factor, None, ctx);

            // Now we can invoke the scroll to position API and verify the correct result.
            scroll_state.scroll_to_position(ScrollTarget {
                position_id: "child_5".to_string(),
                mode: ScrollToPositionMode::FullyIntoView,
            });
            presenter.invalidate(invalidation.clone(), ctx);
            presenter.build_scene(window_size, scale_factor, None, ctx);
            assert_float_eq!(scroll_state.scroll_start().as_f32(), 20.);
        });
    });
}

fn trackpad_scroll(
    handle: &ClippedScrollStateHandle,
    delta: f32,
    phase: ScrollPhase,
    now: Instant,
) -> bool {
    handle.scroll_with_motion(
        delta.into_pixels(),
        400.0.into_pixels(),
        300.0.into_pixels(),
        Some(phase),
        now,
    )
}

#[test]
fn trackpad_pulls_hold_until_release_and_spring_back_at_both_edges() {
    let now = Instant::now();
    let release = now + Duration::from_secs(1);
    for (start, delta) in [(0., 2000.), (400., -2000.)] {
        let handle = ClippedScrollStateHandle::new();
        handle.scroll_to(start.into_pixels());
        trackpad_scroll(&handle, delta, ScrollPhase::Tracking, now);
        let held = handle.clipped_scroll_data.lock().motion.unwrap();
        let stretch = held.sample(now).1;
        assert_eq!(handle.scroll_start(), start.into_pixels());
        assert!(stretch * delta < 0. && stretch.abs() < 60.);
        assert_eq!(stretch, held.sample(release).1);

        assert!(handle.release_pull(release));
        assert!(!handle.release_pull(release + Duration::from_millis(15)));
        assert!(!trackpad_scroll(
            &handle,
            delta,
            ScrollPhase::Momentum,
            release
        ));
        let spring = handle.clipped_scroll_data.lock().motion.unwrap();
        assert_eq!(stretch, spring.sample(release).1);
        let halfway = spring.sample(release + Duration::from_millis(90)).1;
        assert!(halfway.abs() < stretch.abs() && halfway * stretch > 0.);
        assert!(spring.sample(release + Duration::from_millis(550)).1.abs() < 0.1);
    }
}

#[test]
fn a_momentum_impact_rebounds_once_and_new_gestures_can_interrupt_it() {
    let handle = ClippedScrollStateHandle::new();
    let now = Instant::now();
    handle.scroll_to(40.0.into_pixels());
    trackpad_scroll(&handle, 22., ScrollPhase::Tracking, now);
    assert_eq!(handle.scroll_start(), 18.0.into_pixels());
    assert!(!handle.release_pull(now));
    assert!(trackpad_scroll(&handle, 30., ScrollPhase::Momentum, now));
    assert_eq!(handle.scroll_start(), Pixels::zero());
    let motion = handle.clipped_scroll_data.lock().motion.unwrap();
    let peak = now + Duration::from_millis(40);
    assert!(motion.sample(peak).1 < motion.sample(now).1);
    assert!(!trackpad_scroll(&handle, 24., ScrollPhase::Momentum, peak));
    assert!(trackpad_scroll(&handle, -50., ScrollPhase::Tracking, peak));
    assert!(handle.scroll_start() > Pixels::zero());
    assert!(handle.clipped_scroll_data.lock().motion.is_none());
}

#[test]
fn reversing_a_pull_releases_stretch_before_scrolling() {
    let handle = ClippedScrollStateHandle::new();
    let now = Instant::now();
    trackpad_scroll(&handle, 20., ScrollPhase::Tracking, now);
    trackpad_scroll(&handle, -5., ScrollPhase::Tracking, now);
    assert_eq!(handle.scroll_start(), Pixels::zero());
    trackpad_scroll(&handle, -23., ScrollPhase::Tracking, now);
    assert!((handle.scroll_start().as_f32() - 8.).abs() < 0.001);
    assert!(handle.clipped_scroll_data.lock().motion.is_none());
}

#[test]
fn wheel_steps_continue_from_the_visible_position_and_jumps_cancel_motion() {
    let handle = ClippedScrollStateHandle::new();
    let now = Instant::now();
    handle.scroll_with_motion(
        (-40.0).into_pixels(),
        400.0.into_pixels(),
        300.0.into_pixels(),
        None,
        now,
    );
    let middle = now + Duration::from_millis(70);
    let first = handle.clipped_scroll_data.lock().motion.unwrap();
    let visible = 40.0 + first.sample(middle).0;
    assert!((0.0..40.0).contains(&visible));

    handle.scroll_with_motion(
        (-40.0).into_pixels(),
        400.0.into_pixels(),
        300.0.into_pixels(),
        None,
        middle,
    );
    let second = handle.clipped_scroll_data.lock().motion.unwrap();
    assert_eq!(handle.scroll_start(), 80.0.into_pixels());
    assert_float_eq!(80.0 + second.sample(middle).0, visible);
    assert_eq!(second.sample(middle + Duration::from_millis(150)).0, 0.0);
    handle.scroll_to(Pixels::zero());
    assert!(handle.clipped_scroll_data.lock().motion.is_none());
}
