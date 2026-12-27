# Status Bar

Mosaico includes a configurable status bar that sits at the top of each
monitor. It is configured in `~/.config/mosaico/bar.toml`.

## Configuration

```toml
enabled = true
height = 28
monitor = "all"      # "all", "primary", or 0-based index

[colors]
background = "base"      # Named theme color or hex
foreground = "text"
accent = "blue"

[[left]]
type = "workspaces"

[[center]]
type = "clock"
format = "%H:%M"

[[right]]
type = "cpu"
```

## General Settings

| Setting | Type | Default | Description |
|---------|------|---------|-------------|
| `enabled` | bool | `true` | Show or hide the bar |
| `height` | int | `28` | Bar height in pixels |
| `monitor` | string | `"all"` | Which monitors show the bar |

The `monitor` field accepts:
- `"all"` -- show on every monitor
- `"primary"` -- show only on the primary monitor
- A number (e.g. `0`, `1`) -- show on a specific monitor by index

## Colors

Colors can be specified as hex values (`"#1e1e2e"`) or as named theme
colors (`"blue"`, `"green"`, `"mauve"`, etc.). The named-color palette
depends on the active theme family (Catppuccin, Rosé Pine, Tokyo Night);
see [Theming](theming.md) for the full list per family.

| Setting | Description |
|---------|-------------|
| `background` | Bar background color |
| `foreground` | Default text color |
| `accent` | Highlight color for active elements |

## Widgets

Widgets are placed in `[[left]]`, `[[center]]`, or `[[right]]` arrays.

| Widget | Description | Options |
|--------|-------------|---------|
| `workspaces` | Workspace indicator pills | -- |
| `active_window` | Icon of the focused window | -- |
| `layout` | Current layout mode | -- |
| `clock` | Current time | `format` (strftime) |
| `date` | Current date | `format` (strftime) |
| `ram` | RAM usage percentage | -- |
| `cpu` | CPU usage percentage | -- |
| `update` | Update indicator | -- |
| `media` | Currently playing track | `max_length` |
| `paused` | Shown (in red) when hotkeys are paused | `color` |

A widget's `icon` is shown before its text. The usual icons (grid, window,
clock, calendar, memory, processor, download, pause, music and columns, which
are `\uF009`, `\uF2D0`, `\uF017`, `\uF073`, `\uF2DB`, `\uF085`, `\uF019`,
`\uF04C`, `\uF001` and `\uF0DB`) are drawn by mosaico in lines, in the pill's
text color, so they look the same with any font and match the preview in the
[settings window](settings.md#bar). Any other icon is drawn as text in the bar
font, so it needs a font that has it, such as a Nerd Font.

The `active_window` widget displays the application icon of the currently
focused window. It extracts the icon from the running process and renders
it as a bitmap in the bar. When no window is focused or the icon cannot be
determined, the widget is hidden automatically.

The `media` widget shows what is playing ("Artist - Title") in any
application that reports it to Windows, such as Spotify, a browser tab or
a media player, with long titles truncated to `max_length` characters
(default 40) and an ellipsis. When several play, it shows the one the
media keys control. It hides itself while nothing plays, but stays on show
while the application the media keys control is paused, so you can play it
again, and changes as soon as the track does.

Click it to control that application: the left button plays or pauses, the
right button skips to the next track and the middle button goes back to the
previous one. The widget controls any application that reports to the media
controls of Windows, the ones the media keys and the volume flyout use, and
nothing else. A command the application does not take, such as skipping a
live stream, does nothing. The three clicks are
`media-play-pause`, `media-next` and `media-previous`, which you can bind to
another button or widget with `[[mouse.click]]` (see below), or to a key in
`keybindings.toml`, where they work with or without a `media` widget on the
bar.

```toml
[[right]]
type = "media"
icon = "\uF001"       # music note icon
max_length = 40       # truncate long titles
```

### Example: Full Bar

```toml
[[left]]
type = "workspaces"

[[left]]
type = "active_window"

[[left]]
type = "layout"

[[center]]
type = "clock"
format = "%H:%M"

[[right]]
type = "media"
icon = "\uF001"
max_length = 40

[[right]]
type = "cpu"

[[right]]
type = "ram"

[[right]]
type = "date"
format = "%a %d %b"
```

The `paused` widget is auto-hidden when hotkeys are active and shown in red
when they are paused. It is included in the default config and is added
automatically to existing `bar.toml` files on daemon startup (along with any
other new default widgets from future versions).

## The Mouse

The bar takes clicks and the wheel. Workspaces, the layout and monocle change
on the bar's own monitor:

| Where | What | Result |
|-------|------|--------|
| A workspace number | left click | Go to that workspace (every monitor in global mode) |
| The workspaces widget | wheel | The workspace before (up, left) or after (down, right) |
| The media widget | wheel | The previous track (up, left) or the next one (down, right) |
| The layout widget | wheel | Cycle the layout backwards (up, left) or forwards (down, right) |
| The layout widget | left click | Cycle the layout |
| The layout widget | right click | Toggle monocle |
| The **PAUSED** mark | left click | Resume the hotkeys |
| The media widget | left click | Play or pause |
| The media widget | right click | Skip to the next track |
| The media widget | middle click | Go back to the previous track |
| Anything you can click | hover | The pointer shows a hand |

A click on another monitor's bar that changes its workspace, layout or
monocle moves focus to that monitor, as if you had gone there. One that runs
`retile`, `toggle-pause` or a media action, such as a click on **PAUSED** or on
the media widget, leaves focus where it is. Either way the pointer stays
where you left it. The turns of a burst of the wheel, or of a touchpad's
swipe, add up: each whole notch does its action as it comes, and a slow
high-resolution wheel gets there too, a fraction at a time, over the same
widget. Stepping past the last workspace stops there, or goes round to the
first with `[workspaces] wrap = true` in `config.toml`. Clicks keep working
while the hotkeys are paused, which is how the **PAUSED** mark resumes them.

The bar never takes focus. Over a maximized or fullscreen window, managed or
not, it lets the pointer through, so the window's own title bar and tabs
work as before. Elsewhere it takes clicks and the wheel only over what you can
click or scroll, each over its whole column of the bar, and where it draws
something: with the
default transparent background, a window that reaches under the bar, such as
a Snap half, still gets its clicks there between the bar's labels and pills.
With any `background_opacity` above 0, the bar takes clicks over all of its
strip.

```toml
[mouse]
enabled = true           # false keeps the bar click-through
scroll = "widgets"       # "widgets", "workspaces" or "none"
```

What a click on a widget does is up to you. Each `[[mouse.click]]` entry
binds a button, `left`, `right` or `middle`, on a widget, named by its type,
to an action, named as in `keybindings.toml`, in place of what that button
does there now, and a later entry for the same widget and button wins. It
works on every widget of that type:

```toml
[[mouse.click]]
widget = "clock"
button = "middle"
action = "retile"

[[mouse.click]]
widget = "layout"
button = "left"
action = "goto-workspace-next"   # instead of cycling the layout

[[mouse.click]]
widget = "layout"
button = "right"
action = "none"                  # a right click does nothing
```

`action = "none"` turns a click off, a default included, and a widget with
no click left takes none. Deleting an entry brings back the default for that
widget and button.

Only actions on the bar's own monitor or on the whole daemon can be bound:
`cycle-layout`, `toggle-monocle`, `goto-workspace-N`, `goto-workspace-next`
and `goto-workspace-prev` act on the monitor of the bar you click, and
`retile`, `toggle-pause`, `media-play-pause`, `media-next` and
`media-previous` on the whole daemon. An entry for another action,
such as `close-focused`, which would close a window on another monitor, or
one with a typo or a key left out, is ignored, and `mosaico doctor` says
which and why; the rest of `bar.toml` still applies. The right-click of a
workspace number runs what you bind on the `workspaces` widget, and its left
click always goes to that workspace.

## The Wheel

`scroll` says what the wheel does over the bar:

- `"widgets"`, the default, acts on the widget under the pointer.
- `"workspaces"` steps through the workspaces of the bar's monitor wherever
  the wheel turns over the bar, as bars did before the wheel acted on
  widgets. A `bar.toml` written by an older version has this value, so it
  keeps that behaviour until you set `scroll = "widgets"`.
- `"none"` turns the wheel off.

With `scroll = "widgets"`, each `[[mouse.wheel]]` entry binds a direction,
`up` (also left) or `down` (also right), over a widget, named by its type, to
an action, named as in `keybindings.toml`. A later entry for the same widget
and direction wins, and `action = "none"` removes a binding. These are the
defaults:

| Widget | Up | Down |
|--------|----|------|
| `workspaces` | `goto-workspace-prev` | `goto-workspace-next` |
| `media` | `media-previous` | `media-next` |
| `layout` | `cycle-layout-prev` | `cycle-layout` |

```toml
[[mouse.wheel]]
widget = "clock"
direction = "up"
action = "retile"

[[mouse.wheel]]
widget = "layout"
direction = "down"
action = "none"                  # the wheel no longer cycles forwards
```

Over a widget with no binding for the direction, or over the empty bar, the
wheel does nothing. The same actions as for a click can be bound, with the
same rules, and `mosaico doctor` lists the entries the bar ignores. The
workspaces widget takes the wheel on either side of the bar, a workspace
number included. A flick of several notches runs the action once for each
notch, except `goto-workspace-next` and `goto-workspace-prev`, which go that
many workspaces on in one switch.

The wheel needs "Scroll inactive windows when I hover over them" on in the
Windows mouse settings, as it is by default: with it off, Windows sends the
wheel to the window that has focus, and the bar never does.

## Work Area

The bar reserves space at the top of the monitor. The tiling layout
automatically accounts for the bar height so windows do not overlap it.

## Hot-Reload

Changes to `bar.toml` are automatically applied while the daemon is running.
The bar is recreated with the new settings and all monitors are retiled.
