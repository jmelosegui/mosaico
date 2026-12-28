# Keyboard Bindings

Mosaico registers global system hotkeys that work regardless of which
application has focus. Keybindings are configured in
`~/.config/mosaico/keybindings.toml`.

## Default Keybindings

The defaults use vim-style spatial navigation (H=left, J=down, K=up,
L=right). For a printable one-page reference, see the
[Cheatsheet](cheatsheet.md).

| Shortcut | Action |
|----------|--------|
| `Alt + H` | Focus left |
| `Alt + J` | Focus down |
| `Alt + K` | Focus up |
| `Alt + L` | Focus right |
| `Alt + Shift + H` | Move left |
| `Alt + Shift + J` | Move down |
| `Alt + Shift + K` | Move up |
| `Alt + Shift + L` | Move right |
| `Alt + Shift + R` | Retile |
| `Alt + T` | Toggle monocle |
| `Alt + N` | Cycle layout |
| `Alt + M` | Minimize focused window |
| `Alt + Q` | Close focused window |
| `Alt + 1` .. `Alt + 8` | Switch to workspace 1-8 |
| `Alt + Shift + 1` .. `Alt + Shift + 8` | Send window to workspace 1-8 |
| `Alt + Shift + P` | Toggle pause / resume |

## Configuration Format

Each binding is a `[[keybinding]]` entry with three fields:

```toml
[[keybinding]]
action = "focus-left"
key = "H"
modifiers = ["alt"]

[[keybinding]]
action = "move-left"
key = "H"
modifiers = ["alt", "shift"]
```

### Actions

| Action | Description |
|--------|-------------|
| `focus-left` | Focus the window to the left |
| `focus-right` | Focus the window to the right |
| `focus-up` | Focus the window above |
| `focus-down` | Focus the window below |
| `move-left` | Move window left (swap or cross-monitor) |
| `move-right` | Move window right |
| `move-up` | Move window up (swap on same monitor) |
| `move-down` | Move window down |
| `retile` | Re-apply the tiling layout, with the splits you moved back at the configured ratio, or an equal share in a stack, and the windows you floated tiled again |
| `toggle-monocle` | Toggle monocle (full-screen) mode |
| `toggle-float` | Float the focused window above the tiles, or tile it again |
| `cycle-float` | Focus the next floating window of the workspace on screen |
| `grow-width` / `shrink-width` | Widen or narrow the focused window by one step: a floating one around its center, a tiled one by moving the split beside it |
| `grow-height` / `shrink-height` | Heighten or shorten the focused window by one step: a floating one around its center, a tiled one by moving the split beside it |
| `cycle-layout` | Cycle to the next tiling layout (BSP -> VStack -> 3Col -> Cols -> Rows) |
| `cycle-layout-prev` | Cycle to the previous tiling layout (BSP -> Rows -> Cols -> 3Col -> VStack) |
| `reset-layouts` | Put every workspace back on its configured layout, in place of the ones picked with `cycle-layout` |
| `close-focused` | Close the focused window |
| `minimize-focused` | Minimize the focused window |
| `goto-workspace-N` | Switch to workspace N (1-8) |
| `goto-workspace-next` | Switch to the workspace after the one on screen |
| `goto-workspace-prev` | Switch to the workspace before the one on screen |
| `send-to-workspace-N` | Send focused window to workspace N (1-8) |
| `toggle-pause` | Toggle hotkey pause on/off |
| `media-play-pause` | Pause what the media widget shows while it plays, play it otherwise |
| `media-next` | Skip to what comes after what the media widget shows |
| `media-previous` | Go back to what came before what the media widget shows |

The three `media-*` actions have no default shortcut; give them one in the
[settings app](settings.md#keybindings) or with an entry like the one below. They control any
application that reports to the system's media controls, the one the `media`
widget would show, and nothing else; with nothing playing and nothing paused
to resume, they do nothing. They work with or without a `media` widget on the
bar.

`goto-workspace-next` and `goto-workspace-prev` have no default shortcut; the
[settings app](settings.md#keybindings) can give them one.
Past the last workspace they stop, or go round to the first with
`[workspaces] wrap = true` in `config.toml`. For example:

```toml
[[keybinding]]
action = "goto-workspace-next"
key = "Right"
modifiers = ["alt", "ctrl"]
```

### Modifiers

| Modifier | Key |
|----------|-----|
| `alt` | Alt key |
| `shift` | Shift key |
| `ctrl` | Control key |
| `win` | Windows key |

### Supported Keys

| Key Type | Examples |
|----------|----------|
| Letters | `A` -- `Z` (case-insensitive) |
| Digits | `0` -- `9` |
| Function keys | `F1` -- `F24` |
| Named keys | `Enter`, `Tab`, `Escape`, `Space` |
| Arrow keys | `Left`, `Right`, `Up`, `Down` |
| Punctuation | `Minus`, `Plus`, `Comma`, `Period` |

Unknown key names are skipped with a log message.

## Pause / Unpause

If another application uses the same global shortcuts as mosaico, you can
temporarily release mosaico's hotkeys so that application can receive them:

```toml
[[keybinding]]
action = "toggle-pause"
key = "P"
modifiers = ["alt", "shift"]
```

Press `Alt+Shift+P` to pause — the status bar shows a red **PAUSED** indicator.
Press it again, or click the indicator, to resume. You can also use the CLI:

```sh
mosaico pause
mosaico unpause
```

The `toggle-pause` hotkey stays registered while paused so you can always
resume from the keyboard without opening a terminal.

## Launching Applications

A `[[launch]]` table binds a shortcut to a program instead of an action:

```toml
# Start a new terminal every time.
[[launch]]
command = "wt.exe"
key = "Enter"
modifiers = ["alt"]

# Bring an open Edge window into view, or start Edge when none is open.
[[launch]]
command = "msedge.exe"
args = ["--new-window"]
key = "B"
modifiers = ["alt", "shift"]
focus = true

# Windows Terminal's windows belong to WindowsTerminal.exe, not wt.exe, so say
# which windows count as already open.
[[launch]]
command = "wt.exe"
key = "T"
modifiers = ["alt", "shift"]
focus = true
match_path = "WindowsTerminal.exe"

# Run a script that does its work and exits, without a console flashing up.
[[launch]]
command = "pwsh.exe"
args = ["-File", '%USERPROFILE%\scripts\tidy.ps1']
key = "R"
modifiers = ["alt", "shift"]
hidden = true
```

| Field | Required | Meaning |
| --- | --- | --- |
| `command` | yes | The program to start, as you would type it in the Run box (`Win+R`): a name Windows finds on its own (on `PATH` or registered, like `msedge.exe`), a full path, or a URI such as `ms-settings:`. Environment variables like `%USERPROFILE%` are expanded. |
| `args` | no | Arguments, one string each. Paths with spaces need no extra quotes. |
| `key`, `modifiers` | yes | As in `[[keybinding]]`. |
| `focus` | no | `true` brings an open window of the program into view instead of starting it. Default `false`. |
| `hidden` | no | `true` starts the program without a window. A command-line program, such as a PowerShell script, then opens no console, not even for a moment. Default `false`. |
| `match_path`, `match_class`, `match_title` | no | Which windows count as the program's, with the same meaning as in [window rules](window-rules.md). Only read with `focus = true`. |

### A new instance, or the open window

By default, every press starts the program again, and mosaico never looks for
an open window. A program that allows only one instance decides itself what a
second start does; many simply bring their window forward.

With `focus = true`, a press brings an open window of the program into view and
focuses it: its monitor switches to the window's workspace when that is out of
view, as when you pick it from the taskbar, and monocle is left when another
window fills the screen in front of it. Pressing again cycles through the
program's windows. When none is open, the program starts. Only windows mosaico
manages count, so splash screens and tool windows are skipped.

Without any `match_*` field, a window counts when the name of its executable,
without extension, is the name of `command`, ignoring case: `msedge.exe` matches
the windows of `msedge.exe`. When the program you start is not the one that owns
the windows, as with `wt.exe` and `WindowsTerminal.exe`, say which windows to
look for with `match_path`.

The program starts in your home folder. A command Windows cannot find is
not turned into a web search: mosaico shows a notification beside its tray
icon naming the command and why it did not start, and logs the error. Without
the tray icon, the error is only logged. There are no default
launch bindings; the template has commented examples, and auto-merge leaves
`[[launch]]` tables alone. A launch binding sharing a shortcut with an action
or another launch binding is a conflict, reported by `mosaico doctor` and the
settings app.

You can also add, edit and remove launch bindings on the **Applications** tab
of the Keybindings page in the [settings app](settings.md#keybindings).

## Auto-merge

On each daemon start, any default keybinding actions not present in your
`keybindings.toml` are automatically appended to the file. This ensures you
pick up new shortcuts added in future versions without overwriting any of your
customizations. Actions you've already bound (even to different keys) are
never touched.

Because of this, deleting a binding does not unbind its action: the next
start puts it back on its default key. To leave an action on no key, keep
its entry and leave out `key` and `modifiers`:

```toml
# retile runs from a script instead, so it needs no key of its own
[[keybinding]]
action = "retile"
```

The daemon registers no hotkey for it, the merge leaves it alone, and
`mosaico doctor` lists it as having no key. In the settings app, press
Backspace or Delete while changing an action's shortcut to do the same.

## Reloading

Keybinding changes are hot-reloaded. When `keybindings.toml` changes, the
daemon gives back every hotkey and registers the ones the file now holds,
launch bindings included, so a shortcut saved in the settings app works at
once. While the hotkeys are paused they stay paused. A file that does not
load is reported beside the tray icon and the keys in use stay until it is
fixed. New default actions are appended to the file only when the daemon
starts.
