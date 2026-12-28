use crate::appearance::Appearance;
use crate::code::icon_from_file_path;
use crate::drive::DriveObjectType;
use crate::drive::cloud_object_styling::warp_drive_icon_color;
use crate::editor::EditorView;
use crate::pane_group::PaneGroup;
use crate::pane_group::PaneId;
use crate::pane_group::TabBarHoverIndex;
use crate::pane_group::TerminalPane;
use crate::pane_group::WorkflowPane;
use crate::pane_group::pane::IPaneType;
use crate::terminal::CLIAgent;
use crate::themes::theme::Fill as ThemeFill;
use crate::ui_components::agent_icon::terminal_view_agent_icon_variant;
use crate::ui_components::icon_with_status::IconWithStatusVariant;
use crate::ui_components::icon_with_status::render_icon_with_status;
use crate::workspace::Workspace;
use crate::workspace::tab_group::TabGroupId;
use pathfinder_color::ColorU;
use pathfinder_geometry::vector::vec2f;
use warp_core::ui::Icon as WarpIcon;
use warp_core::ui::theme::Fill as WarpThemeFill;
use warp_core::ui::theme::color::internal_colors;
use warpui::AppContext;
use warpui::ViewHandle;
use warpui::elements::ChildAnchor;
use warpui::elements::ConstrainedBox;
use warpui::elements::Container;
use warpui::elements::CornerRadius;
use warpui::elements::Element;
use warpui::elements::Fill as ElementFill;
use warpui::elements::OffsetPositioning;
use warpui::elements::ParentAnchor;
use warpui::elements::ParentElement;
use warpui::elements::ParentOffsetBounds;
use warpui::elements::Radius;
use warpui::elements::Stack;
use warpui::ui_components::components::UiComponent;
use warpui::ui_components::components::UiComponentStyles;
use warpui::ui_components::text_input::TextInput;

pub(crate) fn htab_group_position_id(group_id: TabGroupId) -> String {
    format!("horizontal_tabs:group:{group_id:?}")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum SummaryPaneKind {
    Terminal,
    OzAgent { is_ambient: bool },
    CLIAgent { agent: CLIAgent, is_ambient: bool },
    Code { title: String },
    CodeDiff,
    File,
    Notebook { is_plan: bool },
    Workflow { is_ai_prompt: bool },
    Settings,
    EnvVarCollection,
    AIFact,
    AIDocument,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum SummaryPaneKindIcons {
    Single(SummaryPaneKind),
    Pair {
        primary: SummaryPaneKind,
        secondary: SummaryPaneKind,
    },
}

pub(super) fn any_workspace_pane_being_dragged(workspace: &Workspace, app: &AppContext) -> bool {
    workspace
        .tabs
        .iter()
        .any(|tab| tab.pane_group.as_ref(app).any_pane_being_dragged(app))
}

pub(super) fn show_before_indicator(
    hovered_tab_index: Option<TabBarHoverIndex>,
    insert_index: usize,
    expected_group: Option<TabGroupId>,
) -> bool {
    hovered_tab_index
        == Some(TabBarHoverIndex::BeforeTab {
            index: insert_index,
            group: expected_group,
        })
}

enum TypedPane<'a> {
    Terminal(&'a TerminalPane),
    Code,
    CodeDiff,
    File,
    Notebook { is_plan: bool },
    Workflow { is_ai_prompt: bool },
    Settings,
    EnvVarCollection,
    AIFact,
    AIDocument,
    Other,
}

impl TypedPane<'_> {
    fn summary_pane_kind(&self, title: &str, app: &AppContext) -> SummaryPaneKind {
        match self {
            TypedPane::Terminal(terminal_pane) => {
                let terminal_view = terminal_pane.terminal_view(app);
                let terminal_view = terminal_view.as_ref(app);
                // Route through the shared helper so summary mode agrees with
                // `resolve_icon_with_status_variant` on what the tab represents.
                match terminal_view_agent_icon_variant(terminal_view, app) {
                    Some(IconWithStatusVariant::OzAgent { is_ambient, .. }) => {
                        SummaryPaneKind::OzAgent { is_ambient }
                    }
                    Some(IconWithStatusVariant::CLIAgent {
                        agent, is_ambient, ..
                    }) => SummaryPaneKind::CLIAgent { agent, is_ambient },
                    None => SummaryPaneKind::Terminal,
                }
            }
            TypedPane::Code => SummaryPaneKind::Code {
                title: title.to_string(),
            },
            TypedPane::CodeDiff => SummaryPaneKind::CodeDiff,
            TypedPane::File => SummaryPaneKind::File,
            TypedPane::Notebook { is_plan } => SummaryPaneKind::Notebook { is_plan: *is_plan },
            TypedPane::Workflow { is_ai_prompt } => SummaryPaneKind::Workflow {
                is_ai_prompt: *is_ai_prompt,
            },
            TypedPane::Settings => SummaryPaneKind::Settings,
            TypedPane::EnvVarCollection => SummaryPaneKind::EnvVarCollection,
            TypedPane::AIFact => SummaryPaneKind::AIFact,
            TypedPane::AIDocument => SummaryPaneKind::AIDocument,
            TypedPane::Other => SummaryPaneKind::Other,
        }
    }
}
impl PaneGroup {
    fn resolve_pane_type(&self, pane_id: PaneId, app: &AppContext) -> TypedPane<'_> {
        match pane_id.pane_type() {
            IPaneType::Terminal => TypedPane::Terminal(
                self.downcast_pane_by_id::<TerminalPane>(pane_id)
                    .expect("IPaneType::Terminal must correspond to a TerminalPane"),
            ),
            IPaneType::Code => TypedPane::Code,
            IPaneType::CodeDiff => TypedPane::CodeDiff,
            IPaneType::File => TypedPane::File,
            IPaneType::Notebook
            | IPaneType::Workflow
            | IPaneType::EnvVarCollection
            | IPaneType::AIFact
            | IPaneType::AIDocument
                if crate::warp_wisp::is_active() =>
            {
                TypedPane::Other
            }
            IPaneType::Notebook => TypedPane::Notebook { is_plan: false },
            IPaneType::Workflow => {
                let is_ai_prompt = self
                    .downcast_pane_by_id::<WorkflowPane>(pane_id)
                    .map(|wp| {
                        let wv = wp.get_view(app);
                        wv.as_ref(app).is_agent_mode_workflow()
                    })
                    .unwrap_or(false);
                TypedPane::Workflow { is_ai_prompt }
            }
            IPaneType::Settings => TypedPane::Settings,
            IPaneType::EnvVarCollection => TypedPane::EnvVarCollection,
            IPaneType::AIFact => TypedPane::AIFact,
            IPaneType::AIDocument => TypedPane::AIDocument,
            #[cfg(any(test, feature = "server_transport"))]
            IPaneType::NetworkLog => TypedPane::Other,
            IPaneType::GetStarted | IPaneType::DeferredPlaceholder => TypedPane::Other,
            #[cfg(test)]
            IPaneType::Dummy => TypedPane::Other,
        }
    }
}

pub(super) fn pane_summary_kind(
    pane_group: &PaneGroup,
    pane_id: PaneId,
    app: &AppContext,
) -> Option<SummaryPaneKind> {
    let pane = pane_group.pane_by_id(pane_id)?;
    let pane_configuration = pane.pane_configuration();
    let pane_configuration = pane_configuration.as_ref(app);
    let title = pane_configuration.title().trim();
    let typed = pane_group.resolve_pane_type(pane_id, app);
    Some(typed.summary_pane_kind(title, app))
}

pub(crate) fn render_inline_tab_rename_editor(
    rename_editor: &ViewHandle<EditorView>,
    appearance: &Appearance,
    app: &AppContext,
) -> Box<dyn Element> {
    let editor_line_height = rename_editor
        .as_ref(app)
        .line_height(app.font_cache(), appearance);
    TextInput::new(
        rename_editor.clone(),
        UiComponentStyles::default()
            .set_height(editor_line_height)
            .set_background(ElementFill::None)
            .set_border_radius(CornerRadius::with_all(Radius::Pixels(0.)))
            .set_border_width(0.),
    )
    .build()
    .finish()
}

pub(super) fn render_summary_pane_kind_icons(
    icons: SummaryPaneKindIcons,
    total_size: f32,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    match icons {
        SummaryPaneKindIcons::Single(kind) => {
            render_summary_pane_kind_icon_circle(kind, total_size, appearance)
        }
        SummaryPaneKindIcons::Pair { primary, secondary } => {
            // The secondary icon sits at the BR of the primary at roughly badge
            // proportions, with a small cutout ring separating it from the primary.
            let primary_total = total_size;
            let secondary_total = total_size * 0.5;
            let ring_padding = secondary_total * 0.1;
            let primary_icon =
                render_summary_pane_kind_icon_circle(primary, primary_total, appearance);
            let secondary_icon =
                render_summary_pane_kind_icon_circle(secondary, secondary_total, appearance);
            let secondary_with_ring = Container::new(secondary_icon)
                .with_uniform_padding(ring_padding)
                .with_background(theme.background())
                .with_corner_radius(CornerRadius::with_all(Radius::Percentage(50.)))
                .finish();

            // Same 45° placement as `render_with_optional_status_badge`: secondary's
            // center sits on the primary circle's edge.
            let primary_radius = primary_total / 2.;
            let secondary_outer = secondary_total + ring_padding * 2.;
            let secondary_radius = secondary_outer / 2.;
            let secondary_corner_offset = primary_radius * std::f32::consts::FRAC_1_SQRT_2
                + secondary_radius
                - primary_total / 2.;

            let mut stack = Stack::new().with_child(
                ConstrainedBox::new(primary_icon)
                    .with_width(primary_total)
                    .with_height(primary_total)
                    .finish(),
            );
            stack.add_positioned_child(
                secondary_with_ring,
                OffsetPositioning::offset_from_parent(
                    vec2f(secondary_corner_offset, secondary_corner_offset),
                    ParentOffsetBounds::Unbounded,
                    ParentAnchor::BottomRight,
                    ChildAnchor::BottomRight,
                ),
            );
            ConstrainedBox::new(stack.finish())
                .with_width(primary_total)
                .with_height(primary_total)
                .finish()
        }
    }
}

// Inline rendering for non-agent summary kinds — for an icon (e.g. Terminal, Code,
// Notebook) sized to fill its `total_size` bounding box.
const SUMMARY_INLINE_ICON_RATIO: f32 = 2. / 3.;
const SUMMARY_INLINE_PADDING_RATIO: f32 = (1. - SUMMARY_INLINE_ICON_RATIO) / 2.;

pub(super) fn render_summary_pane_kind_icon_circle(
    kind: SummaryPaneKind,
    total_size: f32,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    // Route all Warp agent kinds, plus ambient CLI agents, through
    // `render_icon_with_status` so their circle and cloud treatment stays consistent
    // with the pane row.
    if let Some(variant) = ambient_agent_variant(&kind) {
        return render_icon_with_status(variant, total_size, 0., theme, theme.background());
    }
    let icon_size = total_size * SUMMARY_INLINE_ICON_RATIO;
    let padding = total_size * SUMMARY_INLINE_PADDING_RATIO;
    let (icon_element, background): (Box<dyn Element>, ElementFill) = match kind {
        SummaryPaneKind::OzAgent { .. } => unreachable!("handled by ambient_agent_variant"),
        SummaryPaneKind::CLIAgent { agent, .. } => {
            let icon_color = agent.brand_icon_color();
            let icon_element = agent
                .icon()
                .map(|icon| {
                    icon.to_warpui_icon(WarpThemeFill::Solid(icon_color))
                        .finish()
                })
                .unwrap_or_else(|| {
                    WarpIcon::Terminal
                        .to_warpui_icon(theme.sub_text_color(theme.background()))
                        .finish()
                });
            (
                icon_element,
                ThemeFill::Solid(
                    agent
                        .brand_color()
                        .unwrap_or(ColorU::new(100, 100, 100, 255)),
                )
                .into(),
            )
        }
        SummaryPaneKind::Code { title } => (
            icon_from_file_path(&title, appearance).unwrap_or_else(|| {
                WarpIcon::Code2
                    .to_warpui_icon(theme.sub_text_color(theme.background()))
                    .finish()
            }),
            internal_colors::fg_overlay_2(theme).into(),
        ),
        SummaryPaneKind::Terminal
        | SummaryPaneKind::CodeDiff
        | SummaryPaneKind::File
        | SummaryPaneKind::Notebook { .. }
        | SummaryPaneKind::Workflow { .. }
        | SummaryPaneKind::Settings
        | SummaryPaneKind::EnvVarCollection
        | SummaryPaneKind::AIFact
        | SummaryPaneKind::AIDocument
        | SummaryPaneKind::Other => {
            let (icon, icon_color) = summary_pane_kind_icon(kind, appearance);
            (
                icon.to_warpui_icon(icon_color).finish(),
                internal_colors::fg_overlay_2(theme).into(),
            )
        }
    };
    Container::new(
        ConstrainedBox::new(icon_element)
            .with_width(icon_size)
            .with_height(icon_size)
            .finish(),
    )
    .with_uniform_padding(padding)
    .with_background(background)
    .with_corner_radius(CornerRadius::with_all(Radius::Pixels(
        (icon_size + padding * 2.) / 2.,
    )))
    .finish()
}

/// Maps Warp agents and ambient CLI agents to the shared icon-with-status renderer.
/// Non-ambient CLI agents and non-agent kinds fall back to inline summary rendering.
fn ambient_agent_variant(kind: &SummaryPaneKind) -> Option<IconWithStatusVariant> {
    match kind {
        SummaryPaneKind::OzAgent { is_ambient } => Some(IconWithStatusVariant::OzAgent {
            status: None,
            is_ambient: *is_ambient,
        }),
        SummaryPaneKind::CLIAgent {
            agent,
            is_ambient: true,
        } => Some(IconWithStatusVariant::CLIAgent {
            agent: *agent,
            status: None,
            is_ambient: true,
        }),
        _ => None,
    }
}

fn summary_pane_kind_icon(
    kind: SummaryPaneKind,
    appearance: &Appearance,
) -> (WarpIcon, WarpThemeFill) {
    let theme = appearance.theme();
    let main_text = theme.main_text_color(theme.background());
    let sub_text = theme.sub_text_color(theme.background());
    let drive_color = |object_type: DriveObjectType| -> WarpThemeFill {
        WarpThemeFill::Solid(warp_drive_icon_color(appearance, object_type))
    };

    match kind {
        SummaryPaneKind::Terminal => (WarpIcon::Terminal, main_text),
        // Local agent: Agent-brand glyph with theme main-text color, consistent
        // with the tab row and summary circle.
        // Note: this arm is currently unreachable — OzAgent is matched by the dedicated arm in
        // render_summary_pane_kind_icon_circle before summary_pane_kind_icon is called.
        // Kept for completeness in case callers change.
        SummaryPaneKind::OzAgent { .. } => (WarpIcon::Agent, main_text),
        SummaryPaneKind::CLIAgent { agent, .. } => (
            agent.icon().unwrap_or(WarpIcon::Terminal),
            WarpThemeFill::Solid(agent.brand_icon_color()),
        ),
        SummaryPaneKind::Code { .. } => (WarpIcon::Code2, sub_text),
        SummaryPaneKind::CodeDiff => (WarpIcon::Diff, sub_text),
        SummaryPaneKind::File => (WarpIcon::File, sub_text),
        SummaryPaneKind::Notebook { is_plan } => (
            if is_plan {
                WarpIcon::Compass
            } else {
                WarpIcon::Notebook
            },
            drive_color(DriveObjectType::Notebook {
                is_ai_document: is_plan,
            }),
        ),
        SummaryPaneKind::Workflow { is_ai_prompt } => (
            if is_ai_prompt {
                WarpIcon::Prompt
            } else {
                WarpIcon::Workflow
            },
            if is_ai_prompt {
                drive_color(DriveObjectType::AgentModeWorkflow)
            } else {
                drive_color(DriveObjectType::Workflow)
            },
        ),
        SummaryPaneKind::Settings => (WarpIcon::Gear, main_text),
        SummaryPaneKind::EnvVarCollection => (
            WarpIcon::EnvVarCollection,
            drive_color(DriveObjectType::EnvVarCollection),
        ),
        SummaryPaneKind::AIFact => (WarpIcon::BookOpen, drive_color(DriveObjectType::AIFact)),
        SummaryPaneKind::AIDocument => (WarpIcon::Compass, sub_text),
        SummaryPaneKind::Other => (WarpIcon::File, sub_text),
    }
}
