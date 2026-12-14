use super::*;

#[test]
fn focus_navigation_follows_linear_tile_order() {
    let first = window(10);
    let second = window(20);
    let mut backend = FakeBackend {
        focused: Some(second.clone()),
        ..FakeBackend::default()
    };
    backend.frames.insert(first.clone(), frame(50));
    backend.frames.insert(second.clone(), frame(500));
    let mut runtime = runtime(backend);
    bind(&mut runtime, WorkspaceId::ONE, &first);
    bind(&mut runtime, WorkspaceId::ONE, &second);

    runtime
        .focus_relative(Direction::Left, outputs(), &AtomicBool::new(false))
        .unwrap();

    assert_eq!(runtime.backend.focused, Some(first.clone()));
    assert!(matches!(
        runtime.backend.calls.last(),
        Some(BackendCall::Focus(window)) if window == &first
    ));

    runtime
        .focus_relative(Direction::Right, outputs(), &AtomicBool::new(false))
        .unwrap();

    assert_eq!(runtime.backend.focused, Some(second));
}

#[test]
fn workspace_focus_cycle_wraps_through_tile_order_in_every_layout() {
    let first = window(10);
    let second = window(20);
    let third = window(30);
    let mut backend = FakeBackend {
        focused: Some(second.clone()),
        ..FakeBackend::default()
    };
    for (window, initial) in [(&first, 50), (&second, 500), (&third, 750)] {
        backend.frames.insert(window.clone(), frame(initial));
    }
    let mut runtime = runtime(backend);
    for window in [&first, &second, &third] {
        bind(&mut runtime, WorkspaceId::ONE, window);
    }
    let outputs = outputs();
    let cancelled = AtomicBool::new(false);

    runtime.cycle_focus(outputs.clone(), &cancelled).unwrap();
    assert_eq!(runtime.backend.focused, Some(third.clone()));
    assert_eq!(runtime.workspaces.preferred_focus(WorkspaceId::ONE), None);
    runtime
        .toggle_fullscreen_layout(outputs.clone(), &cancelled)
        .unwrap();

    runtime.cycle_focus(outputs.clone(), &cancelled).unwrap();
    assert_eq!(runtime.backend.focused, Some(first.clone()));
    runtime.cycle_focus(outputs, &cancelled).unwrap();
    assert_eq!(runtime.backend.focused, Some(second));
}

#[test]
fn layout_toggle_exits_fullscreen_and_applies_the_next_split_axis() {
    let first = window(10);
    let second = window(20);
    let mut backend = FakeBackend {
        focused: Some(first.clone()),
        ..FakeBackend::default()
    };
    backend.frames.insert(first.clone(), frame(50));
    backend.frames.insert(second.clone(), frame(500));
    let mut runtime = runtime(backend);
    bind(&mut runtime, WorkspaceId::ONE, &first);
    bind(&mut runtime, WorkspaceId::ONE, &second);
    let outputs = outputs();
    let cancelled = AtomicBool::new(false);
    runtime
        .toggle_fullscreen_layout(outputs.clone(), &cancelled)
        .unwrap();

    runtime.toggle_layout(outputs, &cancelled).unwrap();

    assert!(!runtime.workspaces.deck(WorkspaceId::ONE).is_monocle());
    assert_eq!(
        runtime.workspaces.engine(WorkspaceId::ONE).root_axis(),
        crate::Axis::Vertical
    );
    assert_eq!(runtime.backend.frames[&first].height, 400);
    assert_eq!(runtime.backend.frames[&second].y, 400);
}

#[test]
fn focus_navigation_crosses_to_the_adjacent_display() {
    let main = window(10);
    let secondary = window(20);
    let mut backend = FakeBackend {
        focused: Some(main.clone()),
        ..FakeBackend::default()
    };
    backend.frames.insert(main.clone(), frame(50));
    backend.frames.insert(secondary.clone(), frame(1050));
    let mut runtime = runtime(backend);
    bind(&mut runtime, WorkspaceId::ONE, &main);
    bind(&mut runtime, WorkspaceId::SIX, &secondary);

    runtime
        .focus_relative(Direction::Right, outputs(), &AtomicBool::new(false))
        .unwrap();

    assert_eq!(runtime.backend.focused, Some(secondary));

    runtime.backend.focused = Some(main.clone());
    runtime
        .focus_relative(Direction::Up, outputs(), &AtomicBool::new(false))
        .unwrap();

    assert_eq!(runtime.backend.focused, Some(main));
}

#[test]
fn layout_toggle_repartitions_and_persists_the_focused_workspace() {
    let first = window(10);
    let second = window(20);
    let mut backend = FakeBackend {
        focused: Some(first.clone()),
        ..FakeBackend::default()
    };
    backend.frames.insert(first.clone(), frame(50));
    backend.frames.insert(second.clone(), frame(500));
    let mut runtime = runtime(backend);
    bind(&mut runtime, WorkspaceId::ONE, &first);
    bind(&mut runtime, WorkspaceId::ONE, &second);

    runtime
        .toggle_layout(outputs(), &AtomicBool::new(false))
        .unwrap();

    assert_eq!(
        runtime
            .workspaces
            .engine(WorkspaceId::ONE)
            .layout()
            .root_axis(),
        crate::Axis::Vertical
    );
    assert_eq!(runtime.backend.frames[&first].height, 400);
    assert_eq!(runtime.backend.frames[&second].y, 400);
    assert!(runtime.backend.workspace_state.is_some());
}

#[test]
fn resizing_a_tile_previews_its_sibling_and_saves_weights_on_release() {
    let first = window(10);
    let second = window(20);
    let mut backend = FakeBackend {
        focused: Some(first.clone()),
        ..FakeBackend::default()
    };
    backend.frames.insert(first.clone(), frame(50));
    backend.frames.insert(second.clone(), frame(500));
    let mut runtime = runtime(backend);
    bind(&mut runtime, WorkspaceId::ONE, &first);
    bind(&mut runtime, WorkspaceId::ONE, &second);

    runtime
        .resize_window(
            first.clone(),
            crate::Rect {
                x: 0,
                y: 0,
                width: 600,
                height: 800,
            },
            true,
            outputs(),
            &AtomicBool::new(false),
        )
        .unwrap();

    let weights = |runtime: &WorkspaceRuntime<FakeBackend>| {
        let engine = runtime.workspaces.engine(WorkspaceId::ONE);
        let slots = &engine.model().workspace.slots;
        (
            engine.layout().weight(slots[0].id),
            engine.layout().weight(slots[1].id),
        )
    };
    // The preview moves the sibling; the split itself waits for mouse-up.
    assert_eq!(weights(&runtime), (Some(1), Some(1)));
    assert_eq!(runtime.backend.frames[&second].x, 600);
    assert_eq!(runtime.backend.frames[&first], frame(50));
    assert!(runtime.backend.workspace_state.is_none());

    runtime
        .resize_window(
            first,
            crate::Rect {
                x: 0,
                y: 0,
                width: 600,
                height: 800,
            },
            false,
            outputs(),
            &AtomicBool::new(false),
        )
        .unwrap();

    assert_eq!(weights(&runtime), (Some(600), Some(400)));
    assert!(runtime.backend.workspace_state.is_some());
}

#[test]
fn keyboard_resize_applies_and_persists_the_focused_layout() {
    let first = window(10);
    let second = window(20);
    let mut backend = FakeBackend {
        focused: Some(first.clone()),
        ..FakeBackend::default()
    };
    backend.frames.insert(first.clone(), frame(50));
    backend.frames.insert(second.clone(), frame(500));
    let mut runtime = runtime(backend);
    bind(&mut runtime, WorkspaceId::ONE, &first);
    bind(&mut runtime, WorkspaceId::ONE, &second);

    runtime
        .resize_focused(ResizeDirection::Grow, outputs(), &AtomicBool::new(false))
        .unwrap();

    assert_eq!(runtime.backend.frames[&first].width, 550);
    assert_eq!(runtime.backend.frames[&second].x, 550);
    assert!(runtime.backend.workspace_state.is_some());
}

#[test]
fn balance_applies_and_persists_the_focused_parent_split() {
    let first = window(10);
    let second = window(20);
    let mut backend = FakeBackend {
        focused: Some(first.clone()),
        ..FakeBackend::default()
    };
    backend.frames.insert(first.clone(), frame(50));
    backend.frames.insert(second.clone(), frame(500));
    let mut runtime = runtime(backend);
    bind(&mut runtime, WorkspaceId::ONE, &first);
    bind(&mut runtime, WorkspaceId::ONE, &second);
    runtime
        .resize_focused(ResizeDirection::Grow, outputs(), &AtomicBool::new(false))
        .unwrap();
    runtime.backend.workspace_state = None;

    runtime
        .balance_focused(outputs(), &AtomicBool::new(false))
        .unwrap();

    assert_eq!(runtime.backend.frames[&first].width, 500);
    assert_eq!(runtime.backend.frames[&second].x, 500);
    assert!(runtime.backend.workspace_state.is_some());
}

#[test]
fn resize_to_applies_and_persists_the_focused_window_width() {
    let first = window(10);
    let second = window(20);
    let mut backend = FakeBackend {
        focused: Some(second.clone()),
        ..FakeBackend::default()
    };
    backend.frames.insert(first.clone(), frame(50));
    backend.frames.insert(second.clone(), frame(500));
    let mut runtime = runtime(backend);
    bind(&mut runtime, WorkspaceId::ONE, &first);
    bind(&mut runtime, WorkspaceId::ONE, &second);

    runtime
        .resize_focused_to(
            crate::Axis::Horizontal,
            700,
            outputs(),
            &AtomicBool::new(false),
        )
        .unwrap();

    assert_eq!(runtime.backend.frames[&second].width, 700);
    assert_eq!(runtime.backend.frames[&second].x, 300);
    assert_eq!(runtime.backend.frames[&first].width, 300);
    assert!(runtime.backend.workspace_state.is_some());

    // The lone-axis case is a no-op, like `resize grow` with no sibling.
    runtime.backend.workspace_state = None;
    runtime
        .resize_focused_to(
            crate::Axis::Vertical,
            300,
            outputs(),
            &AtomicBool::new(false),
        )
        .unwrap();
    assert_eq!(runtime.backend.frames[&second].width, 700);
    assert!(runtime.backend.workspace_state.is_none());
}

#[test]
fn resize_to_requires_leaving_fullscreen_layout() {
    let (first, second) = (window(10), window(20));
    let mut backend = FakeBackend {
        focused: Some(first.clone()),
        ..FakeBackend::default()
    };
    backend.frames.insert(first.clone(), frame(50));
    backend.frames.insert(second.clone(), frame(500));
    let mut runtime = runtime(backend);
    bind(&mut runtime, WorkspaceId::ONE, &first);
    bind(&mut runtime, WorkspaceId::ONE, &second);
    let cancelled = AtomicBool::new(false);
    runtime
        .toggle_fullscreen_layout(outputs(), &cancelled)
        .unwrap();

    let Err(resize) =
        runtime.resize_focused_to(crate::Axis::Horizontal, 600, outputs(), &cancelled)
    else {
        panic!("resize width must not apply in Fullscreen Layout");
    };
    assert!(resize.contains("Exit Fullscreen Layout"), "{resize}");
}

#[test]
fn reorder_moves_to_the_adjacent_display_at_a_tile_boundary() {
    let moving = window(10);
    let secondary = window(20);
    let mut backend = FakeBackend {
        focused: Some(moving.clone()),
        ..FakeBackend::default()
    };
    backend.frames.insert(moving.clone(), frame(50));
    backend.frames.insert(secondary.clone(), frame(1050));
    let mut runtime = runtime(backend);
    bind(&mut runtime, WorkspaceId::ONE, &moving);
    bind(&mut runtime, WorkspaceId::SIX, &secondary);

    runtime
        .reorder_focused(Direction::Right, outputs(), &AtomicBool::new(false))
        .unwrap();

    assert_eq!(
        runtime.workspaces.workspace_of(&moving),
        Some(WorkspaceId::SIX)
    );
    assert_eq!(runtime.backend.focused, Some(moving));
}

#[test]
fn perpendicular_reorder_reorients_a_two_window_workspace_before_crossing_displays() {
    let top = window(10);
    let bottom = window(20);
    let other_display = window(30);
    let mut backend = FakeBackend {
        focused: Some(bottom.clone()),
        ..FakeBackend::default()
    };
    backend.frames.insert(top.clone(), frame(50));
    backend.frames.insert(bottom.clone(), frame(500));
    backend.frames.insert(other_display.clone(), frame(1050));
    let mut runtime = runtime(backend);
    bind(&mut runtime, WorkspaceId::ONE, &top);
    bind(&mut runtime, WorkspaceId::ONE, &bottom);
    bind(&mut runtime, WorkspaceId::SIX, &other_display);
    runtime
        .workspaces
        .engine_mut(WorkspaceId::ONE)
        .toggle_axis();

    runtime
        .reorder_focused(Direction::Right, outputs(), &AtomicBool::new(false))
        .unwrap();

    assert_eq!(
        runtime
            .workspaces
            .engine(WorkspaceId::ONE)
            .layout()
            .root_axis(),
        crate::Axis::Horizontal
    );
    assert_eq!(
        runtime.workspaces.workspace_of(&bottom),
        Some(WorkspaceId::ONE)
    );
    assert_eq!(
        runtime.workspaces.engine(WorkspaceId::ONE).bound_windows(),
        vec![top, bottom]
    );
}

#[test]
fn perpendicular_reorder_creates_a_mixed_split_for_three_windows() {
    let first = window(10);
    let moving = window(20);
    let third = window(30);
    let mut backend = FakeBackend {
        focused: Some(moving.clone()),
        ..FakeBackend::default()
    };
    backend.frames.insert(first.clone(), frame(50));
    backend.frames.insert(moving.clone(), frame(400));
    backend.frames.insert(third.clone(), frame(750));
    let mut runtime = runtime(backend);
    bind(&mut runtime, WorkspaceId::ONE, &first);
    bind(&mut runtime, WorkspaceId::ONE, &moving);
    bind(&mut runtime, WorkspaceId::ONE, &third);

    runtime
        .reorder_focused(Direction::Up, outputs(), &AtomicBool::new(false))
        .unwrap();

    let placements = runtime
        .workspaces
        .engine(WorkspaceId::ONE)
        .placements(&Settings::for_output(outputs().main().frame));
    assert_eq!(placements[0].window.as_ref(), Some(&moving));
    assert_eq!(
        placements[0].frame,
        crate::Rect {
            x: 0,
            y: 0,
            width: 1000,
            height: 400
        }
    );
    assert_eq!(
        placements[1].frame,
        crate::Rect {
            x: 0,
            y: 400,
            width: 500,
            height: 400
        }
    );
    assert_eq!(
        placements[2].frame,
        crate::Rect {
            x: 500,
            y: 400,
            width: 500,
            height: 400
        }
    );
    assert!(runtime.backend.workspace_state.is_some());
}

/// #119: an empty workspace on the adjacent display still takes the tile.
#[test]
fn reorder_moves_to_an_empty_workspace_on_the_adjacent_display() {
    let moving = window(10);
    let mut backend = FakeBackend {
        focused: Some(moving.clone()),
        ..FakeBackend::default()
    };
    backend.frames.insert(moving.clone(), frame(50));
    let mut runtime = runtime(backend);
    bind(&mut runtime, WorkspaceId::ONE, &moving);
    assert!(runtime.workspaces.windows(WorkspaceId::SIX).is_empty());

    runtime
        .reorder_focused(Direction::Right, outputs(), &AtomicBool::new(false))
        .unwrap();

    assert_eq!(
        runtime.workspaces.workspace_of(&moving),
        Some(WorkspaceId::SIX)
    );
    assert!(runtime.is_visible(WorkspaceId::SIX, &outputs()));
    assert_eq!(runtime.backend.focused, Some(moving.clone()));

    // Nothing lies further right: the key does nothing.
    runtime
        .reorder_focused(Direction::Right, outputs(), &AtomicBool::new(false))
        .unwrap();
    assert_eq!(
        runtime.workspaces.workspace_of(&moving),
        Some(WorkspaceId::SIX)
    );
}

#[test]
fn nested_tab_commands_cycle_only_the_stack_and_restore_the_split() {
    let [editor, browser, terminal] = [window(10), window(20), window(30)];
    let mut rt = runtime(FakeBackend {
        focused: Some(browser.clone()),
        ..FakeBackend::default()
    });
    let ws = WorkspaceId::ONE;
    for window in [&editor, &browser, &terminal] {
        rt.backend.frames.insert(window.clone(), frame(50));
        bind(&mut rt, ws, window);
    }
    assert!(rt.workspaces.engine_mut(ws).move_window_relative(
        &terminal,
        &browser,
        Direction::Down
    ));
    let cancelled = AtomicBool::new(false);
    rt.layout_workspace(ws, outputs().main().frame, &cancelled);
    let original = rt.backend.frames.clone();

    let grouped = rt.toggle_tabbed(outputs(), &cancelled).unwrap();
    assert_eq!(
        grouped.tab_announcement.as_deref(),
        Some("Windows grouped. Tab 1 of 2")
    );
    assert!(rt.status(0, &outputs()).tab_announcement.is_none());
    assert_eq!(rt.backend.frames[&editor], original[&editor]);
    assert_eq!(rt.backend.frames[&browser], rt.backend.frames[&terminal]);
    assert_eq!(
        rt.backend.workspace_state.as_ref(),
        Some(&rt.workspaces.state())
    );

    let mut restored = Workspaces::default();
    let saved = serde_json::to_vec(rt.backend.workspace_state.as_ref().unwrap()).unwrap();
    let saved: crate::workspace::WorkspaceState = serde_json::from_slice(&saved).unwrap();
    saved.validate().unwrap();
    restored.restore(saved);
    assert_eq!(
        restored.engine(ws).tab_windows(&browser),
        vec![browser.clone(), terminal.clone()]
    );

    for (backward, expected, index) in [
        (false, &terminal, 1),
        (false, &browser, 0),
        (true, &terminal, 1),
    ] {
        rt.cycle_tab(outputs(), &cancelled, backward).unwrap();
        assert_eq!(rt.backend.focused.as_ref(), Some(expected));
        let strip = rt.debug_state(&outputs()).tab_strip.unwrap();
        assert_eq!(
            strip,
            (
                rt.backend.frames[expected],
                vec![browser.app.pid, terminal.app.pid],
                index,
                expected.window_id
            )
        );
    }
    for (from, direction, expected) in [
        (&browser, Direction::Right, Some(terminal.clone())),
        (&terminal, Direction::Left, Some(browser.clone())),
        (&browser, Direction::Left, Some(editor.clone())),
        (&terminal, Direction::Right, None),
        (&browser, Direction::Down, None),
    ] {
        assert_eq!(rt.focus_target(Some(from), direction, &outputs()), expected);
    }
    // Returning from the editor selects the last-used tab, even with recent_focus off.
    assert_eq!(
        rt.focus_target(Some(&editor), Direction::Right, &outputs()),
        Some(terminal.clone())
    );
    let split = rt.toggle_tabbed(outputs(), &cancelled).unwrap();
    assert_eq!(split.tab_announcement.as_deref(), Some("Split restored"));
    assert_eq!(rt.backend.frames, original);
    assert!(rt.debug_state(&outputs()).tab_strip.is_none());
    assert!(rt.cycle_tab(outputs(), &cancelled, false).is_err());
}

#[test]
fn reorder_and_center_drop_swap_with_the_visible_tab() {
    for drag in [false, true] {
        let [editor, browser, terminal] = [window(10), window(20), window(30)];
        let mut rt = runtime(FakeBackend {
            focused: Some(browser.clone()),
            ..FakeBackend::default()
        });
        let ws = WorkspaceId::ONE;
        for window in [&editor, &browser, &terminal] {
            rt.backend.frames.insert(window.clone(), frame(50));
            bind(&mut rt, ws, window);
        }
        assert!(rt.workspaces.engine_mut(ws).move_window_relative(
            &terminal,
            &browser,
            Direction::Down
        ));
        let cancelled = AtomicBool::new(false);
        rt.toggle_tabbed(outputs(), &cancelled).unwrap();
        rt.cycle_tab(outputs(), &cancelled, false).unwrap();
        // Focus the neighboring editor while the terminal remains the visible tab.
        assert!(rt.request_focus(&editor, [Some(terminal.clone())]));
        assert_eq!(rt.backend.focused.as_ref(), Some(&editor));
        let editor_frame = rt.backend.frames[&editor];
        let group_frame = rt.backend.frames[&terminal];

        if drag {
            rt.drop_window(
                editor.clone(),
                commands::rect_center(group_frame),
                false,
                outputs(),
                &cancelled,
            )
            .unwrap();
        } else {
            rt.reorder_focused(Direction::Right, outputs(), &cancelled)
                .unwrap();
        }

        assert_eq!(rt.backend.frames[&terminal], editor_frame);
        assert_eq!(rt.backend.frames[&editor], group_frame);
        assert_eq!(rt.backend.frames[&browser], group_frame);
    }
}

#[test]
fn join_and_flatten_preserve_focus_and_stay_on_the_focused_workspace() {
    let [editor, browser, other] = [window(10), window(20), window(30)];
    let mut rt = runtime(FakeBackend {
        focused: Some(editor.clone()),
        ..FakeBackend::default()
    });
    let local = WorkspaceId::ONE;
    let remote = WorkspaceId::SIX;
    for (ws, w) in [(local, &editor), (local, &browser), (remote, &other)] {
        rt.backend.frames.insert(w.clone(), frame(50));
        bind(&mut rt, ws, w);
    }
    let cancelled = AtomicBool::new(false);
    rt.join_tab(Direction::Right, outputs(), &cancelled)
        .unwrap();
    assert_eq!(rt.backend.focused.as_ref(), Some(&editor));
    assert_eq!(rt.backend.frames[&editor], rt.backend.frames[&browser]);
    let grouped = rt.workspaces.state();
    assert_eq!(rt.backend.workspace_state.as_ref(), Some(&grouped));
    let edge = rt
        .join_tab(Direction::Right, outputs(), &cancelled)
        .unwrap();
    assert_eq!(
        edge.tab_announcement.as_deref(),
        Some("No neighboring tile right on this workspace")
    );
    assert_eq!(rt.workspaces.state(), grouped);

    rt.toggle_fullscreen_layout(outputs(), &cancelled).unwrap();
    assert!(
        rt.reset_layout(crate::config::LayoutMode::Columns, outputs(), &cancelled)
            .is_err()
    );
    assert!(
        rt.reset_layout(crate::config::LayoutMode::Dwindle, outputs(), &cancelled)
            .is_err()
    );
    assert!(rt.join_tab(Direction::Left, outputs(), &cancelled).is_err());
    rt.toggle_fullscreen_layout(outputs(), &cancelled).unwrap();
    rt.reset_layout(crate::config::LayoutMode::Columns, outputs(), &cancelled)
        .unwrap();
    assert!(rt.workspaces.engine(local).tab_windows(&editor).is_empty());
    assert_ne!(rt.backend.frames[&editor], rt.backend.frames[&browser]);
    assert_eq!(rt.backend.focused.as_ref(), Some(&editor));
    assert_eq!(
        rt.backend.workspace_state.as_ref(),
        Some(&rt.workspaces.state())
    );
    assert_eq!(rt.workspaces.workspace_of(&other), Some(remote));

    rt.toggle_tabbed(outputs(), &cancelled).unwrap();
    assert!(!rt.workspaces.engine(local).tab_windows(&editor).is_empty());
    rt.reset_layout(crate::config::LayoutMode::Dwindle, outputs(), &cancelled)
        .unwrap();
    assert!(rt.workspaces.engine(local).tab_windows(&editor).is_empty());
    assert_ne!(rt.backend.frames[&editor], rt.backend.frames[&browser]);
}

#[test]
fn dwindle_large_workspace_survives_saved_state_reload() {
    let mut rt = runtime(FakeBackend::default());
    for id in 1..=40 {
        bind(&mut rt, WorkspaceId::ONE, &window(id));
    }
    let engine = rt.workspaces.engine_mut(WorkspaceId::ONE);
    let order = engine.layout().slots();
    assert!(engine.dwindle_layout(frame(0)));
    assert_eq!(engine.layout().slots(), order);
    let saved = rt.workspaces.state();
    let json = serde_json::to_vec(&saved).unwrap();
    let loaded: crate::workspace::WorkspaceState = serde_json::from_slice(&json).unwrap();
    loaded.validate().unwrap();
    assert_eq!(loaded, saved);
}

#[test]
fn dwindle_preserves_a_single_tiles_manual_split_direction() {
    let a = window(10);
    let mut rt = runtime(FakeBackend {
        focused: Some(a.clone()),
        ..Default::default()
    });
    bind(&mut rt, WorkspaceId::ONE, &a);
    rt.workspaces.engine_mut(WorkspaceId::ONE).toggle_axis();
    let before = rt.workspaces.state();
    let status = rt
        .reset_layout(
            crate::config::LayoutMode::Dwindle,
            outputs(),
            &AtomicBool::new(false),
        )
        .unwrap();
    assert!(status.tab_announcement.is_none());
    assert_eq!(rt.workspaces.state(), before);
}

#[test]
fn dwindle_rebuilds_columns_once_on_the_focused_workspace() {
    let [a, b, c] = [window(10), window(20), window(30)];
    let mut rt = runtime(FakeBackend {
        focused: Some(b.clone()),
        ..Default::default()
    });
    for (x, w) in [(0, &a), (333, &b), (666, &c)] {
        bind(&mut rt, WorkspaceId::ONE, w);
        rt.backend.frames.insert(
            w.clone(),
            crate::Rect {
                x,
                y: 0,
                width: 333,
                height: 800,
            },
        );
    }
    for id in [40, 50, 60] {
        bind(&mut rt, WorkspaceId::SIX, &window(id));
    }
    let remote = rt.workspaces.engine(WorkspaceId::SIX).layout().clone();
    let run = |rt: &mut WorkspaceRuntime<FakeBackend>| {
        let Some(WorkerResult::Status { result, .. }) = rt.execute(
            WorkerCommand::Action(WorkerAction::Dwindle, outputs()),
            &AtomicBool::new(false),
        ) else {
            panic!("missing status")
        };
        result.unwrap()
    };
    let status = run(&mut rt);
    assert_eq!(status.failed, 0);
    assert_eq!(
        status.tab_announcement.as_deref(),
        Some("Workspace rebuilt as Dwindle")
    );
    let frames = &rt.backend.frames;
    assert!(frames[&a].x < frames[&b].x);
    assert_eq!(frames[&b].x, frames[&c].x);
    assert!(frames[&b].y < frames[&c].y);
    assert!(frames[&a].height > frames[&b].height);
    assert_eq!(rt.backend.focused.as_ref(), Some(&b));
    for w in [&a, &b, &c] {
        assert_eq!(rt.workspaces.workspace_of(w), Some(WorkspaceId::ONE));
    }
    assert_eq!(rt.workspaces.engine(WorkspaceId::SIX).layout(), &remote);
    let saved = rt.workspaces.state();
    assert_eq!(rt.backend.workspace_state.as_ref(), Some(&saved));
    let calls = rt.backend.calls.len();
    assert!(run(&mut rt).tab_announcement.is_none());
    assert_eq!(rt.backend.calls.len(), calls);
    assert_eq!(rt.workspaces.state(), saved);
}

#[test]
fn failed_layout_edits_restore_the_tree_before_any_native_write() {
    let [a, b, c] = [window(10), window(20), window(30)];
    let mut rt = runtime(FakeBackend {
        focused: Some(a.clone()),
        ..Default::default()
    });
    let ws = WorkspaceId::ONE;
    for window in [&a, &b, &c] {
        bind(&mut rt, ws, window);
    }
    let cancelled = AtomicBool::new(false);
    let original = rt.workspaces.state();
    let calls = rt.backend.calls.len();
    rt.backend.fail_persist_workspace = true;
    assert!(
        rt.join_tab(Direction::Right, outputs(), &cancelled)
            .is_err()
    );
    assert_eq!(rt.workspaces.state(), original);
    assert_eq!(rt.backend.calls.len(), calls);
    rt.backend.fail_persist_workspace = false;
    rt.join_tab(Direction::Right, outputs(), &cancelled)
        .unwrap();
    let group = rt.workspaces.engine(ws).tab_windows(&a);
    assert!(group.contains(&b) && !group.contains(&c));
    let grouped = rt.workspaces.state();
    let calls = rt.backend.calls.len();
    rt.backend.fail_persist_workspace = true;
    assert!(rt.toggle_tabbed(outputs(), &cancelled).is_err());
    assert_eq!(rt.workspaces.state(), grouped);
    assert!(
        rt.reset_layout(crate::config::LayoutMode::Dwindle, outputs(), &cancelled)
            .is_err()
    );
    assert_eq!(rt.workspaces.state(), grouped);
    assert_eq!(rt.backend.calls.len(), calls);
    assert!(
        rt.reset_layout(crate::config::LayoutMode::Columns, outputs(), &cancelled)
            .is_err()
    );
    assert_eq!(rt.workspaces.state(), grouped);
    assert_eq!(rt.backend.calls.len(), calls);
    rt.backend.fail_persist_workspace = false;
    let status = rt
        .reset_layout(
            crate::config::LayoutMode::Columns,
            outputs(),
            &AtomicBool::new(true),
        )
        .unwrap();
    assert!(status.tab_announcement.is_none());
    rt.backend.managed_outcome = Some(macos::ApplyOutcome::Deferred);
    let status = rt
        .join_tab(Direction::Right, outputs(), &cancelled)
        .unwrap();
    assert!(status.tab_announcement.is_none());
}
