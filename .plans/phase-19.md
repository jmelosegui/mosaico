# Phase 19: Media Widget

**Status:** Complete

**Goal:** Add a bar widget that displays the currently playing media
(track title, artist) from system media sources (Spotify, browsers,
etc.) using the Windows media transport controls API.

## What Was Wrong

The first attempt called
`GlobalSystemMediaTransportControlsSessionManager::RequestAsync().get()`
and `TryGetMediaPropertiesAsync().get()` from the bar refresh, on the
daemon's main thread, every second. It was put down to the API needing
a GUI process, and the widget was left reporting that it cannot tell.

That conclusion does not hold (#314). A console program reads the
current session in a few milliseconds on a plain thread, in an MTA and
in an STA alike, and so does the daemon's own thread today. The design
was the problem: `SystemInfo` says every reading must return at once and
never wait on another process, and the first attempt waited, on every
refresh, for asynchronous requests answered by other processes.

## Design

- Core (`crates/mosaico-core/src/bar/`): platforms report every
  application that reports media (`SystemInfo::media_sessions`, a list of
  `MediaSession` with artist, title, whether it plays and whether the
  system takes it as the current one). `NowPlaying::choose` picks what
  the widget shows: the current application while it plays, otherwise
  the first other one that plays, nothing while none plays. Paused media
  hides the widget, and an application that plays without a title or an
  artist is passed over.
- Windows (`crates/mosaico-windows/src/media.rs`): `MediaWatch` starts a
  thread the first time a media widget asks for the sessions. The thread
  requests the session manager, follows its `SessionsChanged` and
  `CurrentSessionChanged` events and each session's
  `MediaPropertiesChanged` and `PlaybackInfoChanged` events, reads the
  sessions again on each, and keeps what it found. `Win32SystemInfo` only
  reads what was kept, so a refresh never waits.
- Each change sends the daemon loop `DaemonMsg::MediaChanged`, which
  redraws the bars at once instead of at the next once-a-second refresh.
- When the session manager cannot be had, `media_sessions` reports
  `Unsupported` and the widget stays hidden.

## Reference Design

```
[1] 2 3 4 5 6 7 8  [icon]  BSP       [icon Artist - Track Title]  RAM: 24%  02:15:35
                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^
                                       media widget (right-aligned)
```

When nothing is playing, the widget is invisible (0 width), same
pattern as the Update widget.

## Configuration

```toml
[[right]]
type = "media"
icon = "\uF001"  # music note
# max_length = 40  # truncate long titles
```

| Field | Default | Description |
|-------|---------|-------------|
| `enabled` | `true` | Show/hide the widget |
| `icon` | `"\uF001"` | Nerd Font icon |
| `max_length` | `40` | Truncate text beyond this length with "..." |

The `format` template once planned here was not added: the widget shows
"Artist - Title", or the title alone when there is no artist.

## Tasks

- [x] Add `Media_Control` and `Foundation` WinRT features to
      `mosaico-windows/Cargo.toml`
- [x] Add `WidgetConfig::Media` variant to `bar.rs`
- [x] Add what is playing to the bar's readings
- [x] Hide the widget while nothing plays
- [x] Have platforms report the media sessions, and pick in core what the
      widget shows (`NowPlaying::choose`)
- [x] Watch the media sessions on a thread of their own, from the
      system's change events (`MediaWatch`)
- [x] Redraw the bars as soon as what plays changes
- [x] Build, clippy, fmt, test all pass
- [x] Manual test with a browser and a media player reporting to Windows
