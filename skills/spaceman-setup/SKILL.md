---
name: spaceman-setup
version: 0.3.11
description: Install, configure, verify, troubleshoot, or uninstall the Awesome Spaceman tiling window manager on macOS. Use when a user asks to set up Spaceman, configure window rules or workspaces, transition from another window manager, recover off-screen windows, or remove Spaceman.
---

# Awesome Spaceman Setup

Awesome Spaceman is an experimental Apple silicon window manager for macOS 14 or later.
The fork and Anomaly share the name Spaceman.app and bundle ID `anomaly.spaceman`.
Check the installed cask and signing team before replacing any copy. Confirm the user
wants the fork if the distribution is unclear. Preserve existing rules and configuration.

## Install or upgrade

Never run bare `brew install spaceman`. It installs an unrelated Spaces indicator
(`dev.jaysce.Spaceman`) at the same app path. The upstream `anomalyco/tap/spaceman`
cask also uses that path and lacks the fork’s tab groups.

Confirm the user wants to disable any competing window manager before doing so.
Never run two managers at once. For a fresh install with no existing Spaceman.app:

```sh
brew install --cask edequalsawesome/tap/awesome-spaceman
```

Check the installed copy first. Use `brew list --cask --versions awesome-spaceman`
and `codesign -dv --verbose=4 /Applications/Spaceman.app 2>&1 | grep -E '^(Identifier|TeamIdentifier)='`.
Expect `anomaly.spaceman` and team `7CNK4YPCQX` for the Awesome release.
If they differ, stop before replacing another distribution. Switching signing teams
may require granting Accessibility again. Homebrew links the CLI. For a manual install,
use `/Applications/Spaceman.app/Contents/MacOS/spaceman` in place of `spaceman`.

For an existing Awesome cask, run `spaceman ctl pause`. Wait for `spaceman ctl status`
to show `"mode":"paused"` and `"busy":false` and confirm all parked windows returned.
If restoration fails, stop and preserve the recovery files. Run `spaceman ctl quit`
and wait for the agent to exit. Then upgrade and compare the installed cask and app
versions with the intended Awesome release:

```sh
brew upgrade --cask edequalsawesome/tap/awesome-spaceman
brew list --cask --versions awesome-spaceman
plutil -extract CFBundleShortVersionString raw /Applications/Spaceman.app/Contents/Info.plist
```

Recheck the signing team. With competing managers disabled, run
`open /Applications/Spaceman.app` and check `spaceman ctl status`.
Use `spaceman ctl resume` if you want automatic tiling and it is still paused.

Awesome builds do not
check Anomaly for updates. For manual installs use the [fork releases](https://github.com/edequalsawesome/spaceman/releases),
verify the matching SHA-256 file, and replace the stopped app only after recovery.
Open `/Applications/Spaceman.app` once other window managers are disabled.

Spaceman opens a four-step setup tour: `Welcome`, `Give Spaceman window access`,
`Your workspaces`, then `Try it`. Choose `Get started` and grant Accessibility access in
**System Settings > Privacy & Security**. `Your workspaces` shows the windows open now as miniature
workspaces and suggests where each app would tile; click or drag an icon to move it, or `Skip`.
Tiling stays paused while the tour is open, so granting permission never rearranges windows behind
it; pressing `Arrange & start` moves them, `Skip` starts tiling without moving windows across workspaces, and `Undo & restore` on `Try it` puts them back.
`Try it` teaches the shortcuts on a miniature desktop - `Option+2` and `Option+1` to switch
workspaces, `Option+Shift+Space` to float, `Option+Shift+F` to fill the screen - and
`Launch at login` lives there. None of your real windows move while it has the keyboard.

The permission list is named **Accessibility** through macOS 26, **Device Control and Data Access**
on macOS 27.0 through 27.2, and **System & App Protection Override** on macOS 27.3 and later. On 27.3
and later System Settings refuses dragged app tiles: click the Privacy & Security notification, or
use the list's `+` button to add Spaceman. Never tell someone to drag Spaceman into that list, and
never float a drag guide over System Settings there.

Source, issues and releases: <https://github.com/edequalsawesome/spaceman>.

## Verify

The CLI ships inside the bundle:

```sh
/Applications/Spaceman.app/Contents/MacOS/spaceman ctl status   # healthy: "mode":"automatic" and "busy":false
```

## Controls

The fork adds `spaceman ctl tab toggle`, `tab join right` (or another direction),
`tab next`, `tab prev` and `flatten`. See [tabbed containers](../../docs/controls.md).

| Keys | Action |
| --- | --- |
| `Option+1` … `Option+0` | Switch to workspace 1 … 10 |
| `Option+Shift+1` … `Option+Shift+0` | Move focused window to workspace 1 … 10 |
| `Option+A` … `Option+Z` | Switch to a configured named workspace |
| `Option+Shift+A` … `Option+Shift+Z` | Move focused window to a configured named workspace |
| `Option+Tab` | Focus the workspace focused before this one, on any display |
| `Option+backtick` | Focus the next window in the workspace (tiles in stable order, then floating windows) |
| `Option+Shift+backtick` | Focus the previous window in that same order |
| `Option+H/J/K/L` | Focus left/down/up/right |
| `Option+Shift+H/J/K/L` | Move the focused tile |
| `Option+/` | Toggle the root split axis |
| `Option+-`, `Option+=` | Shrink/grow the focused tile |
| `Option+Shift+F` | Toggle workspace-wide Fullscreen Layout |

CLI: `spaceman ctl switch 2`, `spaceman ctl move 7`, `spaceman ctl back-and-forth`,
`spaceman ctl layout`, `spaceman ctl balance`, `spaceman ctl pause`, `spaceman ctl resume`.

## Configure

Back up any existing configuration before editing. Merge only the requested changes.
For a managed file (such as a symlink into a dotfiles repository), change its source with permission or stop and ask the owner.

Config lives at `~/Library/Application Support/Spaceman/config.toml`, loaded at startup and
reloaded automatically when the file changes (`SPACEMAN_CONFIG` overrides the path; newly enabled
named-workspace letters `A`–`Z` register their built-in shortcuts on the next app start).
Workspaces 1–5 prefer the main display, 6–10 the secondary; assignments accept `main`, `secondary`,
a display UUID, or a display name. Schema version is `1`; rules are ordered and first-match. A rule
accepts ASCII case-insensitive `bundle_id`, exact `title`, and/or case-insensitive `title_contains`
matching, with an `action` of `float`, `pin`, `tile`, `route`, or `ignore`; `route` also requires
`workspace` and accepts `windows = "first"` (default) or `"all"`.
Use `spaceman config show|get|set|reset` for settings. The optional `float_new_windows`
key is under `[settings]` and has no Settings window control. Enable it with
`spaceman config set float_new_windows true`. A `tile` rule overrides the default.
A `route` rule chooses the workspace and allows a new window to float there.
Saved placements still take priority over the default.

```sh
spaceman config-check "$HOME/Library/Application Support/Spaceman/config.toml"
spaceman displays
```

## Troubleshoot

- **Tiling never starts**: the setup tour is still open and waiting for `Arrange & start` or `Skip`, or
  Accessibility permission is missing. Open Settings, run the tour again, and check the menu bar item.
- **Hotkeys do nothing**: another app owns the `Option` shortcuts, or Accessibility permission is
  missing — the menu bar item reports which.
- **Windows off-screen after a crash**: reopen the same app, relaunch Spaceman, and let it restore.
  Keep `parked-windows.json` — it records where those windows return. Do not remove recovery state
  until pause or quit has restored every window.
- **Windows keep moving on their own**: check for a competing window manager. With permission, quit it, then
  `spaceman ctl resume`.
- **Updates**: Follow the upgrade procedure above. Awesome builds show “Built from source”.

## Uninstall

Turn off `Launch at login` in Spaceman Settings first, then restore and quit:

```sh
spaceman ctl pause   # wait for "mode":"paused" and "busy":false
spaceman ctl quit    # wait for spaceman-agent to exit
```

Confirm all windows returned. For Homebrew, run
`brew uninstall --cask edequalsawesome/tap/awesome-spaceman`. For manual installs,
move only the verified Awesome app and any CLI link pointing to it to the Trash.
Keep the configuration, workspace state and recovery files unless the user explicitly
requests removal after restoration.
