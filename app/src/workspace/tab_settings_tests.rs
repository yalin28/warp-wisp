use warp_core::features::FeatureFlag;

use super::*;
use crate::workspace::header_toolbar_item::HeaderToolbarItemKind;

#[test]
fn wisp_uses_fixed_panel_positions_even_with_a_saved_custom_toolbar() {
    let _wisp = FeatureFlag::WarpWisp.override_enabled(true);
    let config = HeaderToolbarChipSelection::Custom {
        left: vec![HeaderToolbarItemKind::CodeReview],
        right: vec![HeaderToolbarItemKind::ToolsPanel],
    };
    assert_eq!(config.left_items(), [HeaderToolbarItemKind::ToolsPanel]);
    assert!(config.right_items().is_empty());
    assert!(HeaderToolbarChipSelection::Default.right_items().is_empty());
}

#[test]
fn header_toolbar_chip_selection_default_contains_code_review() {
    let _wisp = FeatureFlag::WarpWisp.override_enabled(false);
    let config = HeaderToolbarChipSelection::Default;
    assert!(config.contains_item(&HeaderToolbarItemKind::CodeReview));
}

#[test]
fn header_toolbar_chip_selection_custom_without_code_review_reports_absent() {
    let _wisp = FeatureFlag::WarpWisp.override_enabled(false);
    let config = HeaderToolbarChipSelection::Custom {
        left: vec![HeaderToolbarItemKind::ToolsPanel],
        right: vec![],
    };
    assert!(!config.contains_item(&HeaderToolbarItemKind::CodeReview));
    assert!(config.contains_item(&HeaderToolbarItemKind::ToolsPanel));
}

#[test]
fn header_toolbar_chip_selection_custom_with_code_review_on_left_reports_present() {
    let _wisp = FeatureFlag::WarpWisp.override_enabled(false);
    let config = HeaderToolbarChipSelection::Custom {
        left: vec![HeaderToolbarItemKind::CodeReview],
        right: vec![],
    };
    assert!(config.contains_item(&HeaderToolbarItemKind::CodeReview));
}

#[test]
fn header_toolbar_chip_selection_custom_empty_reports_all_absent() {
    let _wisp = FeatureFlag::WarpWisp.override_enabled(false);
    let config = HeaderToolbarChipSelection::Custom {
        left: vec![],
        right: vec![],
    };
    for item in HeaderToolbarItemKind::all_items() {
        assert!(!config.contains_item(&item));
    }
}
