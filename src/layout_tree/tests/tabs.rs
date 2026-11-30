use std::collections::HashMap;

use super::{LayoutTree, bound_slot};
use crate::{Axis, Direction, Rect, SlotId};

#[test]
fn persisted_tabs_preserve_the_neighbor_and_restore_split_weights() {
    let [editor, browser, terminal] = [SlotId(1), SlotId(2), SlotId(3)];
    let mut tree =
        LayoutTree::weighted_flat(Axis::Vertical, [(editor, 1), (browser, 3), (terminal, 2)]);
    assert!(tree.create_implicit_split(editor, Direction::Left));
    let output = Rect {
        width: 1200,
        height: 800,
        ..Rect::default()
    };
    let split = tree.placements(output);
    assert!(!tree.toggle_tabbed(editor));
    assert!(tree.toggle_tabbed(browser));
    let mut restored: LayoutTree =
        serde_json::from_value(serde_json::to_value(&tree).unwrap()).unwrap();
    let tabs = restored.placements(output);
    assert_eq!(tabs[0], split[0]);
    assert_eq!(tabs[1].1, tabs[2].1);
    assert_eq!(tabs[1].1.height, output.height);
    assert_eq!(restored.tab_members(terminal), [browser, terminal]);
    assert!(restored.tab_members(editor).is_empty());
    assert!(restored.toggle_tabbed(terminal));
    assert_eq!(restored.placements(output), split);
}

#[test]
fn tabbed_windows_share_the_largest_minimum_and_accept_a_new_dwindle_window() {
    let [first, second, third] = [SlotId(1), SlotId(2), SlotId(3)];
    let mut tree = LayoutTree::flat(Axis::Horizontal, [first, second]);
    assert!(tree.toggle_tabbed(first));
    let output = Rect {
        width: 900,
        height: 600,
        ..Rect::default()
    };
    let minimums = HashMap::from([(first, (800, 300)), (second, (750, 500))]);
    assert!(tree.fitted(output, &minimums).is_none());
    tree.insert_dwindle(third, Some(first), output, None);
    assert_eq!(tree.tab_members(second), [first, third, second]);
    assert!(
        tree.placements(output)
            .iter()
            .all(|(_, frame)| *frame == output)
    );
}

#[test]
fn legacy_split_state_defaults_to_untabbed() {
    let legacy = r#"{"root":{"Split":{"axis":"horizontal","children":[{"weight":1,"node":{"Leaf":1}},{"weight":1,"node":{"Leaf":2}}]}}}"#;
    let tree: LayoutTree = serde_json::from_str(legacy).unwrap();
    assert!(tree.tab_members(SlotId(1)).is_empty());
    assert!(!serde_json::to_string(&tree).unwrap().contains("tabbed"));
}

#[test]
fn closing_a_tab_retires_only_that_slot_and_the_last_pair_resumes_split_layout() {
    let [editor, browser, terminal, slack] = [SlotId(1), SlotId(2), SlotId(3), SlotId(4)];
    let mut tree = LayoutTree::flat(Axis::Vertical, [editor, browser, terminal, slack]);
    assert!(tree.create_implicit_split(editor, Direction::Left));
    assert!(tree.toggle_tabbed(terminal));
    let remaining = [bound_slot(1), bound_slot(2), bound_slot(4)];
    tree.sync(Axis::Horizontal, &remaining);
    assert_eq!(tree.tab_members(slack), [browser, slack]);
    tree.validate(&remaining).unwrap();
    tree.sync(Axis::Horizontal, &remaining[..2]);
    assert!(tree.tab_members(browser).is_empty());
    tree.validate(&remaining[..2]).unwrap();
}

#[test]
fn resizing_and_fitting_tabbed_windows_adjust_the_outer_split() {
    let [editor, browser, terminal] = [SlotId(1), SlotId(2), SlotId(3)];
    let mut tree = LayoutTree::flat(Axis::Vertical, [editor, browser, terminal]);
    assert!(tree.create_implicit_split(editor, Direction::Left));
    assert!(tree.toggle_tabbed(terminal));
    let output = Rect {
        width: 1200,
        height: 800,
        ..Rect::default()
    };
    assert!(tree.resize_by(terminal, crate::ResizeDirection::Grow, 100, output));
    let tabs = tree.placements(output);
    assert_eq!(tabs[1].1.width, 700);
    assert_eq!(tabs[1].1, tabs[2].1);
    let fitted = tree
        .fitted(
            output,
            &HashMap::from([(browser, (850, 500)), (terminal, (750, 650))]),
        )
        .unwrap();
    let tabs = fitted.placements(output);
    assert_eq!(tabs[1].1.width, 850);
    assert_eq!(tabs[1].1, tabs[2].1);
    assert_eq!(fitted.tab_members(terminal), [browser, terminal]);
}

#[test]
fn invalid_tabbed_containers_are_rejected_before_restore() {
    let mut tree = LayoutTree::flat(Axis::Vertical, [SlotId(1), SlotId(2), SlotId(3)]);
    assert!(tree.create_implicit_split(SlotId(1), Direction::Left));
    let slots = [bound_slot(1), bound_slot(2), bound_slot(3)];
    tree.validate(&slots).unwrap();
    let mut saved = serde_json::to_value(tree).unwrap();
    saved["root"]["Split"]["tabbed"] = true.into();
    let tree: LayoutTree = serde_json::from_value(saved).unwrap();
    assert!(tree.validate(&slots).is_err());
}

#[test]
fn edge_insertion_splits_beside_the_whole_tab_group() {
    let [editor, browser, terminal, moved] = [SlotId(1), SlotId(2), SlotId(3), SlotId(4)];
    for direction in [
        Direction::Left,
        Direction::Right,
        Direction::Up,
        Direction::Down,
    ] {
        let mut tree = LayoutTree::flat(Axis::Vertical, [editor, browser, terminal, moved]);
        assert!(tree.create_implicit_split(editor, Direction::Left));
        assert!(tree.toggle_tabbed(browser));
        assert!(tree.move_relative(moved, browser, direction));
        assert_eq!(tree.tab_members(terminal), [browser, terminal]);
        assert!(tree.tab_members(moved).is_empty());
        let frames: HashMap<_, _> = tree
            .placements(Rect {
                width: 1200,
                height: 800,
                ..Rect::default()
            })
            .into_iter()
            .collect();
        let group = frames[&browser];
        assert_eq!(group, frames[&terminal]);
        let neighbor = frames[&moved];
        match direction {
            Direction::Left => assert_eq!(neighbor.x + neighbor.width, group.x),
            Direction::Right => assert_eq!(group.x + group.width, neighbor.x),
            Direction::Up => assert_eq!(neighbor.y + neighbor.height, group.y),
            Direction::Down => assert_eq!(group.y + group.height, neighbor.y),
        }
    }
}

#[test]
fn final_tab_keeps_the_manual_axis_for_the_next_dwindle_window() {
    let [editor, browser, terminal] = [SlotId(1), SlotId(2), SlotId(3)];
    let mut tree = LayoutTree::weighted_flat(
        Axis::Horizontal,
        [(editor, 500), (browser, 2060), (terminal, 2060)],
    );
    let output = Rect {
        width: 2560,
        height: 1410,
        ..Rect::default()
    };
    assert!(tree.move_relative(terminal, browser, Direction::Down));
    assert!(tree.toggle_tabbed(browser));
    let remaining = [bound_slot(1), bound_slot(2)];
    let dwindle = crate::config::LayoutMode::Dwindle;
    assert!(tree.sync_near(Axis::Horizontal, &remaining, None, dwindle, output));
    tree.validate(&remaining).unwrap();
    assert!(tree.tab_members(browser).is_empty());
    let slots = [bound_slot(1), bound_slot(2), bound_slot(4)];
    assert!(tree.sync_near(Axis::Horizontal, &slots, Some(browser), dwindle, output));
    let frames = tree.placements(output);
    assert_eq!(frames[1].1.width, 2060);
    assert_eq!(frames[2].1.width, 2060);
    assert_eq!(frames[1].1.y + frames[1].1.height, frames[2].1.y);
}

#[test]
fn joining_moves_only_one_member_between_groups_and_preserves_failed_edits() {
    let [a, b, c, d, e] = [1, 2, 3, 4, 5].map(SlotId);
    let mut tree = LayoutTree::flat(Axis::Vertical, [a, b, c, d, e]);
    assert!(tree.join_tab(a, b));
    assert!(tree.join_tab(c, d));
    assert!(tree.join_tab(e, a));
    assert_eq!(tree.tab_members(a), [b, a, e]);
    assert!(tree.join_tab(a, c));
    assert_eq!(tree.tab_members(b), [b, e]);
    assert_eq!(tree.tab_members(d), [d, c, a]);
    tree.validate(&[1, 2, 3, 4, 5].map(bound_slot)).unwrap();
    let saved = tree.clone();
    for (from, to) in [(a, c), (b, b), (SlotId(99), a), (a, SlotId(99))] {
        assert!(!tree.join_tab(from, to));
        assert_eq!(tree, saved);
    }
}
