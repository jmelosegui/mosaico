/// Generates the default `bar.toml` contents with explanatory comments.
///
/// This is used by `mosaico init` to create a starter bar configuration file.
pub fn generate_bar() -> String {
    "# Mosaico status bar\n\
# Location: ~/.config/mosaico/bar.toml\n\
\n\
# Whether the status bar is displayed.\n\
enabled = true\n\
# Bar height in pixels. Increase for high-DPI displays.\n\
height = 64\n\
# Font family name. A Nerd Font is required for widget icons.\n\
# See https://www.nerdfonts.com/ for installation instructions.\n\
font = \"CaskaydiaCove Nerd Font\"\n\
# Font size in pixels.\n\
font_size = 24\n\
# Render bar text in bold.\n\
font_bold = true\n\
# Render bar text in italic.\n\
font_italic = false\n\
# Render bar text with underline.\n\
font_underline = false\n\
# Horizontal padding at the bar edges in pixels.\n\
padding = 8\n\
# Horizontal padding inside each widget pill in pixels.\n\
pill_padding = 12\n\
# Corner radius for pill backgrounds (0 = square corners).\n\
pill_radius = 4\n\
# Border width for pill backgrounds in pixels. 0 = no border.\n\
pill_border_width = 2\n\
# Gap between pills in pixels.\n\
item_gap = 10\n\
# Gap between individual workspace number pills in pixels.\n\
workspace_gap = 4\n\
# Separator string between widget groups (empty string = no separator).\n\
separator = \"\"\n\
# Background opacity as a percentage (0 = fully transparent, 100 = opaque).\n\
background_opacity = 0\n\
# Which monitors to show the bar on (0-indexed). Empty = all monitors.\n\
# Example: monitors = [0] shows the bar only on the primary monitor.\n\
monitors = []\n\
\n\
# What the mouse does on the bar: a click on a workspace number goes to that\n\
# workspace, on the bar's own monitor (every monitor in global mode).\n\
[mouse]\n\
# Whether the bar takes clicks and the wheel. false lets the pointer\n\
# through to the windows under the bar.\n\
enabled = true\n\
# What scrolling over the bar does: \"widgets\" acts on the widget under the\n\
# pointer, as the [[mouse.wheel]] entries below say: the workspaces widget\n\
# steps through the workspaces, the media widget skips tracks and the layout\n\
# widget cycles the layout. \"workspaces\" steps through the workspaces of the\n\
# bar's monitor wherever the wheel turns over the bar, as bars did before\n\
# the wheel acted on widgets: a file written from an older template has it.\n\
# \"none\" does nothing.\n\
scroll = \"widgets\"\n\
\n\
# Each [[mouse.click]] entry, with double brackets, has a click with a button\n\
# (\"left\", \"right\" or \"middle\") on a widget, named by its type, run an action\n\
# named as in keybindings.toml: cycle-layout, toggle-monocle,\n\
# goto-workspace-N, goto-workspace-next and goto-workspace-prev act on the\n\
# bar's own monitor, retile and toggle-pause on the whole daemon, and\n\
# media-play-pause, media-next and media-previous on the media the media\n\
# widget shows. No other action can be bound. These are the defaults: deleting an entry keeps\n\
# its default, a later entry for the same widget and button wins, and\n\
# action = \"none\" removes the binding.\n\
[[mouse.click]]\n\
widget = \"layout\"\n\
button = \"left\"\n\
action = \"cycle-layout\"\n\
\n\
[[mouse.click]]\n\
widget = \"layout\"\n\
button = \"right\"\n\
action = \"toggle-monocle\"\n\
\n\
[[mouse.click]]\n\
widget = \"paused\"\n\
button = \"left\"\n\
action = \"toggle-pause\"\n\
\n\
[[mouse.click]]\n\
widget = \"media\"\n\
button = \"left\"\n\
action = \"media-play-pause\"\n\
\n\
[[mouse.click]]\n\
widget = \"media\"\n\
button = \"right\"\n\
action = \"media-next\"\n\
\n\
[[mouse.click]]\n\
widget = \"media\"\n\
button = \"middle\"\n\
action = \"media-previous\"\n\
\n\
# Each [[mouse.wheel]] entry has a turn of the wheel \"up\" (also left) or\n\
# \"down\" (also right) over a widget, named by its type, run an action, as for\n\
# a click. They only apply with scroll = \"widgets\". The defaults are: on\n\
# workspaces, goto-workspace-prev up and goto-workspace-next down; on media,\n\
# media-previous up and media-next down; on layout, cycle-layout-prev up and\n\
# cycle-layout down. A later entry for the same widget and direction wins,\n\
# and action = \"none\" removes the binding. For example, to retile with the\n\
# wheel over the clock:\n\
# [[mouse.wheel]]\n\
# widget = \"clock\"\n\
# direction = \"up\"\n\
# action = \"retile\"\n\
\n\
# Override individual theme colors (hex or named: blue, green, mauve, etc.).\n\
# [colors]\n\
# background = \"#1e1e2e\"\n\
# foreground = \"#89b4fa\"\n\
# active_workspace = \"#435375\"\n\
# active_workspace_text = \"#cdd6f4\"\n\
# inactive_workspace = \"#89b4fa\"\n\
# separator = \"#45475a\"\n\
# accent = \"#a6e3a1\"\n\
# widget_background = \"#313244\"\n\
# pill_border = \"#89b4fa\"\n\
\n\
# Left-side widgets (rendered left-to-right).\n\
# Set enabled = false to hide a widget without removing it.\n\
# Set icon = \"\" to hide the icon, or use any Nerd Font glyph.\n\
\n\
[[left]]\n\
type = \"workspaces\"\n\
# enabled = true\n\
\n\
[[left]]\n\
type = \"active_window\"\n\
# enabled = true\n\
\n\
[[left]]\n\
type = \"layout\"\n\
# enabled = true\n\
icon = \"\\uF009\"\n\
\n\
# Right-side widgets (rendered right-to-left).\n\
# Set enabled = false to hide a widget without removing it.\n\
\n\
[[right]]\n\
type = \"clock\"\n\
# enabled = true\n\
format = \"%H:%M:%S\"\n\
icon = \"\\uF017\"\n\
\n\
[[right]]\n\
type = \"date\"\n\
# enabled = true\n\
format = \"%A %d %B %Y\"\n\
icon = \"\\uF073\"\n\
\n\
[[right]]\n\
type = \"ram\"\n\
# enabled = true\n\
icon = \"\\uF2DB\"\n\
\n\
[[right]]\n\
type = \"cpu\"\n\
# enabled = true\n\
icon = \"\\uF085\"\n\
\n\
[[right]]\n\
type = \"update\"\n\
# enabled = true  # auto-hidden when no update is available\n\
icon = \"\\uF019\"\n\
color = \"green\"  # custom color for text and border (hex or named)\n\
\n\
[[right]]\n\
type = \"paused\"\n\
# enabled = true  # auto-hidden when hotkeys are not paused\n\
color = \"red\"  # shown in red while mosaico hotkeys are paused\n\
\n\
# Media widget -- shows currently playing track from Spotify, YouTube Music, etc.\n\
# Auto-hidden when nothing is playing.\n\
# [[right]]\n\
# type = \"media\"\n\
# icon = \"\\uF001\"\n\
# max_length = 40  # truncate long titles with \"...\"\n"
        .to_string()
}
