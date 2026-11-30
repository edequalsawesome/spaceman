//! #592: window cycling from a focused pin whose home is hidden walks the workspace shown on
//! the pin's display and leaves the home hidden. Reported by @coygeek.

use super::super::*;

fn ws(n: u8) -> WorkspaceId {
    WorkspaceId::new(n).unwrap()
}

fn win(n: u32) -> crate::PhysicalWindowId {
    let mut window = window(n);
    window.app.pid = n as i32;
    window
}

fn rect(x: i32, y: i32, width: i32, height: i32) -> crate::Rect {
    crate::Rect {
        x,
        y,
        width,
        height,
    }
}

fn side_by_side() -> macos::DisplayOutputs {
    let frames = [
        rect(0, 30, 2560, 1410),
        rect(-1440, -583, 1440, 2530),
        rect(2560, -539, 1440, 2530),
    ];
    let mut displays = three_outputs().displays().to_vec();
    for (display, frame) in displays.iter_mut().zip(frames) {
        display.frame = frame;
    }
    let bounds = frames.map(|frame| rect(frame.x, frame.y - 30, frame.width, frame.height + 30));
    macos::DisplayOutputs::with_bounds(displays, bounds.to_vec()).unwrap()
}

fn execute(
    rt: &mut WorkspaceRuntime<FakeBackend>,
    displays: &macos::DisplayOutputs,
    action: WorkerAction,
) {
    let Some(WorkerResult::Status { result, .. }) = rt.execute(
        WorkerCommand::Action(action, displays.clone()),
        &AtomicBool::new(false),
    ) else {
        panic!("missing worker status");
    };
    assert_eq!(result.unwrap().failed, 0);
}

fn report(rt: &mut WorkspaceRuntime<FakeBackend>, id: u32) {
    rt.backend.focused = Some(win(id));
    rt.backend.frontmost = Some(win(id).app);
}

fn visible(rt: &WorkspaceRuntime<FakeBackend>, displays: &macos::DisplayOutputs) -> Vec<u8> {
    let mut shown: Vec<u8> = rt
        .visible_workspaces(displays)
        .iter()
        .filter_map(|resolved| resolved.workspace.number())
        .collect();
    shown.sort_unstable();
    shown
}

/// Tiles 10 on 1, 60 and 61 on 6, 90 on 9; pin 70 lives on 7, which shares the left display
/// with 6. Leaves 6 showing on the left with the pin focused there at `pin_display`.
fn pinned_away_from_home(
    pin_display: usize,
) -> (WorkspaceRuntime<FakeBackend>, macos::DisplayOutputs) {
    let displays = side_by_side();
    let config = Config::parse(
        "version = 1\n[settings]\nlayout = 'columns'\n[[workspaces]]\nworkspace = 9\nmonitor = 'third-id'\n",
    )
    .unwrap();
    let mut rt = runtime_with_config(FakeBackend::default(), config);
    let mut applications = Vec::new();
    for (id, workspace) in [(10, 1), (60, 6), (61, 6), (90, 9), (70, 7)] {
        let window = win(id);
        let display = match (id, workspace) {
            (70, _) => pin_display,
            (_, 6 | 7) => 1,
            (_, 9) => 2,
            _ => 0,
        };
        let output = displays.displays()[display].frame;
        let frame = rect(output.x + 200, output.y + 800, 500, 340);
        rt.backend.frames.insert(window.clone(), frame);
        if id == 70 {
            rt.workspaces
                .float(window.clone(), ws(7), crate::workspace::FloatCause::Manual);
            assert!(rt.workspaces.pin(window.clone()));
        } else {
            bind(&mut rt, ws(workspace), &window);
        }
        applications
            .extend(observation_for(&format!("com.example.Test{id}"), &window, frame).applications);
    }
    rt.backend.observation = Some(crate::NativeObservation {
        cycle: 0,
        mouse_down: false,
        applications,
    });
    report(&mut rt, 10);
    execute(&mut rt, &displays, WorkerAction::Retile);
    for workspace in [7, 1, 6] {
        execute(
            &mut rt,
            &displays,
            WorkerAction::SwitchWorkspace(ws(workspace)),
        );
    }
    report(&mut rt, 70);
    execute(&mut rt, &displays, WorkerAction::Retile);
    assert_eq!(visible(&rt, &displays), [1, 6, 9]);
    (rt, displays)
}

#[test]
fn cycling_from_a_pin_enters_the_shown_workspaces_ring() {
    let (mut rt, displays) = pinned_away_from_home(1);
    execute(&mut rt, &displays, WorkerAction::CycleFocus);
    assert_eq!(
        rt.backend.focused,
        Some(win(60)),
        "forward enters at the first tile"
    );
    assert_eq!(visible(&rt, &displays), [1, 6, 9], "7 stays hidden");
    assert!(!rt.parked.contains_key(&win(70)), "the pin stays on screen");
}

#[test]
fn reverse_cycling_from_a_pin_enters_at_the_last_tile() {
    let (mut rt, displays) = pinned_away_from_home(1);
    execute(&mut rt, &displays, WorkerAction::CycleFocusPrevious);
    assert_eq!(
        rt.backend.focused,
        Some(win(61)),
        "backward enters at the last tile"
    );
    assert_eq!(visible(&rt, &displays), [1, 6, 9], "7 stays hidden");
}

#[test]
fn cycling_from_a_dragged_pin_follows_the_display_it_is_on() {
    // The pin sits on the main display while its home stays assigned to the left one.
    let (mut rt, displays) = pinned_away_from_home(0);
    execute(&mut rt, &displays, WorkerAction::CycleFocus);
    assert_eq!(rt.backend.focused, Some(win(10)));
    assert_eq!(visible(&rt, &displays), [1, 6, 9]);
}

#[test]
fn flatten_from_a_pin_uses_the_workspace_on_its_display() {
    let (mut rt, displays) = pinned_away_from_home(1);
    assert!(rt.workspaces.engine_mut(ws(6)).toggle_tabbed(&win(60)));
    execute(&mut rt, &displays, WorkerAction::Flatten);
    assert!(rt.workspaces.engine(ws(6)).tab_windows(&win(60)).is_empty());
    assert_eq!(rt.backend.focused, Some(win(70)));
    assert!(!visible(&rt, &displays).contains(&7));
}

#[test]
fn flatten_from_a_dragged_pin_leaves_its_visible_home_alone() {
    let (mut rt, displays) = pinned_away_from_home(1);
    let pin = win(80);
    let frame = rt.backend.frames[&win(70)];
    rt.backend.frames.insert(pin.clone(), frame);
    rt.workspaces
        .float(pin.clone(), ws(1), crate::workspace::FloatCause::Manual);
    assert!(rt.workspaces.pin(pin));
    report(&mut rt, 80);
    assert!(rt.workspaces.engine_mut(ws(6)).toggle_tabbed(&win(60)));
    let home = rt.workspaces.engine(ws(1)).layout().clone();
    execute(&mut rt, &displays, WorkerAction::Flatten);
    assert!(rt.workspaces.engine(ws(6)).tab_windows(&win(60)).is_empty());
    assert_eq!(rt.workspaces.engine(ws(1)).layout(), &home);
}
