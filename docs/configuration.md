# Configuration

The config file is TOML and contains one or more `[[app]]` entries.

The same file also works with [quartz-drop](https://github.com/SkeLLLa/quartz-drop), the macOS
sibling project. See its
[differences from plasma-drop](https://github.com/SkeLLLa/quartz-drop/blob/master/docs/configuration.md#differences-from-plasma-drop)
for options that behave differently or are ignored there.

## Top-Level Fields

- `log_level`: optional log level. One of `error`, `warn`, `info`, `debug`, `trace`, `off`. Defaults to `error`.
- `hotkey_debounce_ms`: optional window in milliseconds during which repeated presses of the same hotkey are ignored. Defaults to `400`; `0` disables debouncing; at most `5000`.

The effective log level is resolved with the following priority (highest first):

1. `RUST_LOG` environment variable
2. `--log-level <LEVEL>` CLI flag
3. `-v` / `-vv` CLI flags (`debug` / `trace`)
4. Config `log_level`
5. Default `error`

## Core Fields

- `name`: unique app identifier used internally
- `hotkey`: shortcut string such as `super+f9`, or a lone `super` or `alt`; see [Hotkeys](#hotkeys)
- `filename`: identity matcher for existing windows
- `command`: explicit spawn command array
- `process_name`: optional regex matcher against `KWin` identity fields
- `window_title`: optional regex matcher against the caption
- `attach_mode`: `find` or `find-or-start`
- `working_directory`: optional absolute working directory
- `hide_decorations`: optional boolean; hide the `KWin` title bar/border while plasma-drop manages the window
- `hide_behavior`: optional `offscreen` (default) or `minimize`; determines whether hiding parks the window outside the screens or uses `KWin`'s minimized state
- `hide_on_focus_lost`: optional boolean; hide the managed app when another window becomes active. Defaults to `false`.
- `follow_current_desktop`: optional boolean; when the app is shown, move its window onto the virtual desktop you are currently viewing. Defaults to `false`.

## Hotkeys

A hotkey is zero or more modifiers and one key, joined with `+`, such as `super+f9` or
`ctrl+shift+grave`. The modifiers are `ctrl` (or `control`), `shift`, `alt` and `super`
(or `meta`, `win`). Each hotkey must be unique across apps.

A hotkey can also be `super` or `alt` on its own, which fires when you tap that key without
pressing anything else in between. Combinations with that key keep working, both other apps'
and plasma-drop's, such as `super+f9`.

A modifier tap fires when the key is released, and only when no other key, mouse button or
scroll came between press and release. There is no time limit, so holding the key and letting
go without using it also fires it. `ctrl` and `shift` can't be used alone: they are often held
on their own, around clicks, drags and input method switches.

`KWin` doesn't tell left and right apart, so both sides of the key fire. Right `alt` doesn't
fire on layouts where it is `AltGr`. The focused window still sees the key: an `alt` tap can
also show its menu bar, and a `super` tap reaches a virtual machine or remote desktop that has
the focus.

Taps don't fire on the lock screen, while the `Alt+Tab` switcher is open, or while an app
inhibits shortcuts.

By default Plasma's application launcher opens on a `super` tap. When two shortcuts share a
key the older one wins, so a `super` hotkey doesn't fire until you take it from the launcher.
Open System Settings > Keyboard > Shortcuts, select Plasma Workspace > Activate Application
Launcher, and remove `Meta`; the launcher keeps `Alt+F1`. plasma-drop picks the change up
without a restart.

On start plasma-drop checks every hotkey. A hotkey that `KWin` didn't accept, or that another
shortcut also uses, is logged as an error and shown in a desktop notification.

## Matching Behavior

Existing windows are matched using `KWin` window metadata:

- `desktopFileName`
- `resourceClass`
- `resourceName`
- `caption`

`filename` is used as a simple case-insensitive identity matcher.
`process_name` and `window_title` allow narrower regex-based matching.

## Launch Behavior

If `command` is present, it is used exactly as the spawn command.
If `command` is omitted, spawning falls back to `filename` plus legacy `arguments`.

This split is important for wrapper-based apps such as Flatpak, where launch identity and window identity can differ.

The program must exist when the hotkey is pressed: a name without `/` is looked up on `PATH`, a path is used as given. A missing program fails the hotkey right away instead of waiting for a window that never appears.

With a systemd user session, each started app runs in its own transient scope, named `app-plasma_drop-<name>-<id>.scope`. Stopping or restarting the plasma-drop service then leaves the app, and anything it starts, running. If the scope cannot be created, the app starts anyway and the reason is logged. Without systemd the app is started detached from plasma-drop, which nothing stops along with the daemon.

A just-launched app can still move or resize its window while it restores its own state. plasma-drop applies the placement again when the show animation ends, or about 150 ms after an instant show.

## Window Decorations

Set `hide_decorations = true` in an `[[app]]` entry to remove the `KWin` title bar and border while plasma-drop controls that window.

plasma-drop records the window's original decoration state when it attaches and restores it on shutdown. Existing undecorated windows remain undecorated.

## Hiding

`hide_behavior = "offscreen"` is the default: the window remains running and is parked outside every screen. It is the behavior to use with slide-out animations. Hiding an app with its hotkey also gives keyboard focus back to the window you used before it on the current desktop (and screen, with separate screen focus), so typing does not go to the hidden window. `hide_behavior = "minimize"` gets the same from `KWin` itself.

`hide_behavior = "minimize"` uses `KWin` minimization instead. The window is restored before it is shown again, but minimizing hides immediately and skips every hide animation. A `fade` animation can still fade the restored window in. `slide` and `slide-fade` run only on show and may briefly display the restored window at its old position before moving it to the off-screen animation start. Use `offscreen` for symmetric, flicker-free slide animations.

### Maximized and fullscreen windows

`KWin` fixes the size of a maximized or fullscreen window, so plasma-drop takes a window out of either state before placing it, and waits up to a second for the app to confirm. That covers apps that restore a maximized window when they start. A window you maximize while it is shown is un-maximized when it is hidden, and shown at its placement again.

A window you made fullscreen yourself, for example with F11 in a browser, stays fullscreen while you hide and show it. It is minimized on hide whatever `hide_behavior` says, and it is shown without an animation on the target screen. A window that becomes fullscreen while it is hidden is treated as the app restoring its state and is placed normally.

On shutdown, plasma-drop restores each window's original geometry, then its maximized or fullscreen state. When an app never confirmed leaving that state, its normal geometry is unknown and only the state is restored.

Set `hide_on_focus_lost = true` for a drop-down-terminal-style window. plasma-drop listens to `KWin` activation events and hides the app when another window becomes active.

Off-screen sliding:

```toml
[[app]]
name = "terminal"
hotkey = "super+grave"
filename = "/usr/bin/kitty"
hide_behavior = "offscreen"

[app.animation]
style = "slide"
duration_ms = 180
```

Native minimize on focus loss:

```toml
[[app]]
name = "notes"
hotkey = "super+n"
filename = "/usr/bin/kate"
hide_behavior = "minimize"
hide_on_focus_lost = true
```

## Desktops

By default a managed window stays on whatever virtual desktop it was opened on, so triggering the
hotkey from another desktop reveals the window where it already lives. Set
`follow_current_desktop = true` to move the window onto the desktop you are currently viewing each
time it is shown, so the dropdown always appears in front of you:

```toml
[[app]]
name = "terminal"
hotkey = "super+grave"
filename = "/usr/bin/kitty"
follow_current_desktop = true
```

Only the virtual desktop assignment changes, and only at show time; placement, hiding, and animation
still apply as configured. Defaults to `false`.

## Placement

Each app may define:

```toml
[app.placement]
width = "50%"
height = "100%"
position = "left"
offset_x = "0px"
offset_y = "0px"
```

Supported metrics:

- percentages like `"50%"`
- pixel values like `"640px"`

Offsets are applied before final screen clipping, so a `100%` width with `offset_x = "20px"` resolves to the shifted visible area rather than keeping the full screen width.

Placement is resolved relative to the screen the app is shown on: the screen under the cursor, or the screen of the active window when the cursor position is unavailable.

To always show an app on one output, set `screen` to the output name, for example `eDP-1`, `HDMI-A-1`, or `DP-2`. `kscreen-doctor -o` lists the connected outputs. If that output is not connected, the app falls back to the screen under the cursor.

```toml
[app.placement]
screen = "eDP-1"
width = "95%"
height = "98%"
position = "top"
```

## Animation

Each app may also define an optional animation block:

```toml
[app.animation]
style = "slide-fade"
easing = "ease-out"
direction = "top"
duration_ms = 180
frame_delay_ms = 8
```

Supported values:

- `style`: `none`, `slide`, `fade`, or `slide-fade`
- `easing`: `linear`, `ease-out`, or `ease-in-out`
- `direction`: `top`, `bottom`, `left`, or `right` (slide entry/exit edge for `slide` and `slide-fade`)
- `duration_ms`: integer duration from `0` to `2000`
- `frame_delay_ms`: positive delay between frames in milliseconds; use a lower value for higher refresh rate screens

Defaults:

- `style = "none"`
- `easing = "ease-out"`
- `direction = "top"`
- `duration_ms = 150`
- `frame_delay_ms = 16`

Current status:

- `slide` animates window geometry between the hidden and visible rects
- `fade` animates window opacity using the `KWin` script bridge
- `slide-fade` combines both tracks
- `none` keeps the original instant behavior

With `hide_behavior = "minimize"`, the hide transition is always immediate. Only the show transition can animate; prefer `fade` or `none` for that mode.
