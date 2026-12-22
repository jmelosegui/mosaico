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
  the first other one that plays, and when none plays, the current one if
  it is paused, so a click can play it again. Otherwise nothing. An
  application that has neither a title nor an artist is passed over. Each
  session also has an id (`MediaSessionId`) and the commands it takes
  (`MediaControls`).
- Windows (`crates/mosaico-windows/src/media.rs`): `MediaWatch` starts a
  thread with the daemon. The thread
  requests the session manager, follows its `SessionsChanged` and
  `CurrentSessionChanged` events and each session's
  `MediaPropertiesChanged` and `PlaybackInfoChanged` events, reads the
  sessions again on each, and keeps what it found. `Win32SystemInfo` only
  reads what was kept, so a refresh never waits.
- Each change sends the daemon loop `DaemonMsg::MediaChanged`, run as
  `Task::MediaChanged`. Core decides whether the change alters what the
  widget shows (`BarManager::media_changed`), and the bars are redrawn at
  once, instead of at the next once-a-second refresh, only if it does.
- Controls: `MediaControl` is the contract a platform passes commands on
  through, apart from `SystemInfo` because its methods only read. `send`
  returns at once and never waits for the application, and a command for a
  session that is gone is dropped. The actions `media-play-pause`,
  `media-next` and `media-previous` (`Action::media()`) name the commands.
  `BarManager::media` sends one to the application the widget shows, if it
  takes the command, with or without a media widget on the bar. The daemon
  loop runs it from `run_action` before the tiler, so every path that runs
  an action reaches it.
- Session ids (`media_ids.rs`): the system gives a session no identity but
  its application's id, and an application can have several sessions, so a
  session is known by that id and how many sessions of the application come
  before it in the list. It keeps its number while it is listed, and a
  session that leaves and comes back gets a new one, never reused.
- Commands go down the watch thread's channel. The thread finds the session
  by id among those it last read and calls `TryTogglePlayPauseAsync`, or
  `TryPauseAsync` or `TryPlayAsync` when the toggle is not enabled,
  `TrySkipNextAsync` or `TrySkipPreviousAsync`, and drops the operation it
  gets back instead of waiting for it. What the application did arrives as
  a playback or properties event like any other change. The thread starts
  with the daemon so a hotkey works on its first press.
- Clicks: by default the left, right and middle buttons on the `media`
  widget run `media-play-pause`, `media-next` and `media-previous`.
- When the session manager cannot be had, `media_sessions` reports
  `Unsupported` and the widget stays hidden.
- The watch is started again, never on a timer, when a media action finds the
  applications out of reach (`MediaControl::recover`) or the config reloads, if
  its thread is gone. The action that finds media out of reach only asks for
  that, and the next one works.

## Reference Design

```
[1] 2 3 4 5 6 7 8  [icon]  BSP       [icon Artist - Track Title]  RAM: 24%  02:15:35
                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^
                                       media widget (right-aligned)
```

When nothing is playing, the widget is invisible (0 width), same
pattern as the Update widget. The current application stays on show
while it is paused and nothing else plays.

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

A click on the widget controls the application it shows, by default:

| Button | Action |
|--------|--------|
| left | `media-play-pause` |
| right | `media-next` |
| middle | `media-previous` |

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
- [x] Keep a paused current application on show
- [x] Give each media session an id and the commands it takes
- [x] Define `MediaControl` and the three media actions in core
- [x] Let core decide whether a change alters what the widget shows
- [x] Number the sessions so they keep their ids (`Ids`)
- [x] Pass commands to the watch thread, which never waits for the
      application
- [x] Start the watch with the daemon
- [x] Run the media actions from the daemon loop before the tiler
- [x] Redraw the bars on `Task::MediaChanged` only when core says so
- [x] Bind the widget's clicks by default
- [x] Manual test of the controls: click the widget with a browser and a
      media player reporting to Windows, play or pause, skip and go back, and
      run an action from the command line
- [x] Start the media watch again on a media action or a config reload after it
      failed
