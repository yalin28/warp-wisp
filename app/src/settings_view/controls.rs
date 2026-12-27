use pathfinder_geometry::vector::vec2f;
use warp_core::ui::builder::UiBuilder;
use warpui::elements::new_scrollable::{ScrollableAppearance, SingleAxisConfig};
use warpui::elements::{
    ClippedScrollStateHandle, CornerRadius, CrossAxisAlignment, Element, Fill, Flex, Hoverable,
    MainAxisAlignment, MainAxisSize, MouseStateHandle, NewScrollable, ParentElement, Radius,
    ScrollbarWidth,
};
use warpui::fonts::Weight;
use warpui::ui_components::button::{ButtonVariant, TextAndIcon, TextAndIconAlignment};
use warpui::ui_components::components::{Coords, UiComponent, UiComponentStyles};
use warpui::ui_components::slider::{Slider, SliderStateHandle};
use warpui::ui_components::switch::{Switch, SwitchStateHandle};
use warpui::ui_components::text_input::TextInput;
use warpui::{AppContext, SingletonEntity, ViewContext, ViewHandle};

use crate::appearance::Appearance;
use crate::editor::{EditorView, TextOptions};
use crate::menu::{Menu, MenuVariant};
use crate::ui_components::icons::Icon;
use crate::view_components::dropdown::{DropdownAction, DropdownStyle, TOP_MENU_BAR_HEIGHT};
use crate::view_components::{Dropdown, DropdownItemAction, FilterableDropdown};
use crate::warp_wisp;

pub(super) const LABEL_SIZE: f32 = 14.;
pub(super) const DETAIL_SIZE: f32 = 13.;
pub(super) const CONTROL_WIDTH: f32 = 220.;
pub(super) const CONTROL_HEIGHT: f32 = TOP_MENU_BAR_HEIGHT;
pub(super) const CONTROL_RADIUS: f32 = 9.;

pub(super) fn control_width(default: f32) -> f32 {
    if warp_wisp::is_active() {
        CONTROL_WIDTH
    } else {
        default
    }
}

pub(super) fn editor_text(appearance: &Appearance) -> TextOptions {
    if warp_wisp::is_active() {
        TextOptions::ui_text(Some(DETAIL_SIZE), appearance)
    } else {
        TextOptions::ui_font_size(appearance)
    }
}

pub(super) fn field_style(appearance: &Appearance) -> UiComponentStyles {
    let theme = appearance.theme();
    UiComponentStyles::default()
        .set_font_size(DETAIL_SIZE)
        .set_font_color(theme.active_ui_text_color().into_solid())
        .set_height(CONTROL_HEIGHT)
        .set_padding(Coords::uniform(6.).left(10.).right(10.))
        .set_border_color(theme.foreground().with_opacity(14).into())
        .set_border_width(1.)
        .set_border_radius(CornerRadius::with_all(Radius::Pixels(CONTROL_RADIUS)))
}

pub(super) fn action_button(
    appearance: &Appearance,
    mouse_state: MouseStateHandle,
    icon: Icon,
    label: String,
) -> Hoverable {
    let theme = appearance.theme();
    let style = field_style(appearance)
        .set_width(CONTROL_WIDTH)
        .set_font_weight(Weight::Normal)
        .set_padding(Coords::default());
    appearance
        .ui_builder()
        .button(ButtonVariant::Outlined, mouse_state)
        .with_style(style)
        .with_hovered_styles(style.set_background(theme.foreground().with_opacity(5).into()))
        .with_clicked_styles(style.set_background(theme.foreground().with_opacity(9).into()))
        .with_text_and_icon_label(
            TextAndIcon::new(
                TextAndIconAlignment::IconFirst,
                label,
                icon.to_warpui_icon(theme.active_ui_text_color()),
                MainAxisSize::Max,
                MainAxisAlignment::Center,
                vec2f(16., 16.),
            )
            .with_inner_padding(4.),
        )
        .build()
}

pub(super) fn settings_slider(appearance: &Appearance, handle: SliderStateHandle) -> Slider {
    let slider = appearance.ui_builder().slider(handle);
    if !warp_wisp::is_active() {
        return slider;
    }
    let theme = appearance.theme();
    slider
        .with_thumb_size(14.)
        .with_thumb_fill(theme.accent().into())
        .with_track_fill(theme.foreground().with_opacity(15).into())
}

fn settings_menu() -> Menu<DropdownAction> {
    Menu::new().with_menu_variant(MenuVariant::InsetScrollable(Default::default()))
}

pub(super) fn filterable_dropdown<A: DropdownItemAction>(
    width: f32,
    ctx: &mut ViewContext<FilterableDropdown<A>>,
) -> FilterableDropdown<A> {
    let mut dropdown = if warp_wisp::is_active() {
        FilterableDropdown::new_with_menu(settings_menu(), ctx)
    } else {
        FilterableDropdown::new(ctx)
    };
    dropdown.set_top_bar_max_width(control_width(width));
    dropdown.set_menu_width(width, ctx);
    if warp_wisp::is_active() {
        dropdown.set_style(field_style(Appearance::as_ref(ctx)));
        dropdown.set_vertical_margin(0.);
    }
    dropdown
}

pub(super) fn settings_text_input(
    editor: &ViewHandle<EditorView>,
    appearance: &Appearance,
    mut style: UiComponentStyles,
    ctx: &AppContext,
) -> TextInput<EditorView> {
    if warp_wisp::is_active() {
        let theme = appearance.theme();
        let border = style.border_color.unwrap_or_else(|| {
            theme
                .foreground()
                .with_opacity(if editor.is_focused(ctx) { 28 } else { 14 })
                .into()
        });
        style = style
            .merge(field_style(appearance))
            .set_background(theme.background().into())
            .set_border_color(border);
    }
    appearance
        .ui_builder()
        .text_input(editor.clone())
        .with_style(style)
}

pub(super) fn settings_dropdown<A: DropdownItemAction>(
    ctx: &mut ViewContext<Dropdown<A>>,
) -> Dropdown<A> {
    if !warp_wisp::is_active() {
        return Dropdown::new(ctx);
    }
    let mut dropdown = Dropdown::new_with_menu(settings_menu(), ctx);
    dropdown.set_style(DropdownStyle::ActionButtonSecondary, ctx);
    dropdown.set_border_radius(CornerRadius::with_all(Radius::Pixels(CONTROL_RADIUS)), ctx);
    dropdown.set_font_size(DETAIL_SIZE, ctx);
    dropdown.set_padding(Coords::uniform(5.).left(10.).right(10.), ctx);
    dropdown.set_vertical_margin(0., ctx);
    dropdown.set_top_bar_max_width(CONTROL_WIDTH);
    dropdown.set_match_menu_width_to_top_bar(true, ctx);
    dropdown
}

#[cfg(feature = "local_tty")]
pub(super) fn path_setting<A: DropdownItemAction>(
    label: &str,
    dropdown: &ViewHandle<Dropdown<A>>,
    editor: Option<&ViewHandle<EditorView>>,
    valid: bool,
    appearance: &Appearance,
    ctx: &AppContext,
) -> Box<dyn Element> {
    use super::settings_page::{LocalOnlyIconState, render_dropdown_item};

    let row = render_dropdown_item(
        appearance,
        label,
        None,
        None,
        LocalOnlyIconState::Hidden,
        None,
        dropdown,
    );
    let Some(editor) = editor else { return row };
    let style = UiComponentStyles {
        border_color: (!valid).then(|| crate::themes::theme::Fill::error().into()),
        ..Default::default()
    };
    Flex::column()
        .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_spacing(8.)
        .with_child(row)
        .with_child(
            settings_text_input(editor, appearance, style, ctx)
                .build()
                .finish(),
        )
        .finish()
}

pub(super) trait SettingsSwitch {
    fn settings_switch(&self, state: SwitchStateHandle) -> Switch;
}

impl SettingsSwitch for UiBuilder {
    fn settings_switch(&self, state: SwitchStateHandle) -> Switch {
        if !warp_wisp::is_active() {
            return self.switch(state);
        }
        let theme = self.warp_theme();
        let track = UiComponentStyles::default()
            .set_height(16.)
            .set_background(theme.foreground().with_opacity(12).into());
        Switch::new(
            state,
            track,
            Some(track.set_background(theme.foreground().with_opacity(18).into())),
            Some(track.set_background(theme.accent().into())),
            Some(track.set_background(theme.foreground().with_opacity(7).into())),
        )
        .with_thumb_inset(2.)
    }
}

pub(super) fn scrollbar() -> ScrollableAppearance {
    ScrollableAppearance::new(ScrollbarWidth::Custom(5.), true)
}

pub(super) fn vertical_scroll(
    handle: ClippedScrollStateHandle,
    child: Box<dyn Element>,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let foreground = appearance.theme().foreground();
    NewScrollable::vertical(
        SingleAxisConfig::Clipped { handle, child },
        foreground.with_opacity(20).into(),
        foreground.with_opacity(40).into(),
        Fill::None,
    )
    .with_vertical_scrollbar(scrollbar())
    .with_smooth_scrolling()
    .finish()
}
