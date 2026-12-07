// Exercise real window ordering as well as the command's model of focus.
import Foundation

extension Gauntlet {
    func tabs() throws {
        let before = Native.windows()
        guard let a = windows.first(where: { $0.label == "A" }), let neighbor = before[a.id]?.bounds,
            let b = windows.first(where: { $0.label == "B" }), let first = before[b.id]?.bounds,
            let c = windows.first(where: { $0.label == "C" }), let second = before[c.id]?.bounds
        else { throw Problem("the three boot windows must be on screen") }

        // C opens into focused B's Dwindle tile. Its parent is the union of B and C,
        // whether that split runs horizontally or vertically on this display.
        let x = min(first.x, second.x)
        let y = min(first.y, second.y)
        let shared = Rect(x: x, y: y, width: max(first.maxX, second.maxX) - x,
                          height: max(first.maxY, second.maxY) - y)
        func groupProblem() -> String? {
            let now = Native.windows()
            guard now[a.id]?.bounds.close(to: neighbor, tolerance: options.tolerance) == true else {
                return "A moved out of its original tile"
            }
            for member in [b, c] where now[member.id]?.bounds.close(to: shared, tolerance: options.tolerance) != true {
                return "\(member.label) does not fill \(shared)"
            }
            return nil
        }

        try step("tab toggle groups B and C while A stays in its tile") {
            try focusTile(b)
            try ctl("tab", "toggle")
            try require(wait { groupProblem() }.problem, expected: "B and C share their parent tile", measured: frames(windows))
            return Outcome(expected: "A unchanged, B and C share \(shared)", measured: frames(windows))
        }
        try step("next and previous tab raise the selected window") {
            for (command, target) in [("next", c), ("prev", b)] {
                try ctl("tab", command)
                let settled = wait { focusProblem(target) ?? groupProblem() }
                try require(settled.problem, expected: "\(target.label) focused with A unchanged", measured: frames(windows))
            }
            return Outcome(expected: "focus cycles B → C → B", measured: label(agent.debug()?.focused))
        }
        try step("ungrouping restores all three window frames") {
            try ctl("tab", "toggle")
            let settled = wait {
                let now = Native.windows()
                for window in [a, b, c] {
                    guard let original = before[window.id]?.bounds,
                        now[window.id]?.bounds.close(to: original, tolerance: options.tolerance) == true
                    else { return "\(window.label)'s frame differs from the original split" }
                }
                return nil
            }
            try require(settled.problem, expected: "original split", measured: frames(windows))
            return Outcome(expected: "original split", measured: frames(windows))
        }

        let horizontal = abs(first.x - second.x) > abs(first.y - second.y)
        let towardC = horizontal ? (first.x < second.x ? "right" : "left") :
            (first.y < second.y ? "down" : "up")
        try step("joining a neighboring tile keeps B focused in the new group") {
            try focusTile(b)
            try ctl("tab", "join", towardC)
            try require(wait { focusProblem(b) ?? groupProblem() }.problem,
                        expected: "B focused with B and C sharing their tile", measured: frames(windows))
            return Outcome(expected: "B focused in a shared tile", measured: frames(windows))
        }
        try step("left and right focus step between joined tabs") {
            try ctl("focus", "left")
            try require(wait { focusProblem(c) ?? groupProblem() }.problem,
                        expected: "C focused", measured: label(agent.debug()?.focused))
            try ctl("focus", "right")
            try require(wait { focusProblem(b) ?? groupProblem() }.problem,
                        expected: "B focused", measured: label(agent.debug()?.focused))
            return Outcome(expected: "focus steps B → C → B", measured: label(agent.debug()?.focused))
        }
        try step("flatten restores separate tiles and keeps focus") {
            try ctl("flatten")
            try require(wait { focusProblem(b) ?? tilingProblem(windows) }.problem,
                        expected: "three disjoint tiles with B focused", measured: frames(windows))
            return Outcome(expected: "three disjoint tiles", measured: frames(windows))
        }
    }
}
