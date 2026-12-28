# Daemon & Event Loop

The daemon is the long-running background process that manages window tiling.
It orchestrates window events, hotkeys, the IPC listener,
the status bar, and the tiling manager, all on separate threads unified by a
single `mpsc` channel.

## Architecture

The daemon uses a multi-thread architecture:

1. **Main thread** -- runs `TilingManager` + `BarManager` logic, processes
   all messages
2. **Window event thread** -- owns the `SetWinEventHook` hooks and the hidden
   window for display and work-area broadcasts, and runs the `GetMessageW`
   pump that delivers them (`WindowsEventSource`)
3. **Hotkey thread** -- registers the keybindings with `RegisterHotKey` and
   dispatches `WM_HOTKEY` (`WindowsHotkeySource`)
4. **IPC thread** -- runs blocking named pipe server, accepts CLI commands
5. **Config watcher thread** -- waits for changes in the config directory and
   reloads the config files that changed
6. **Tick thread** -- sends a `DaemonMsg::Tick` every 1 second for bar
   widget refresh (clock, CPU, RAM)
7. **Frame pacer thread** -- sends a `DaemonMsg::Frame` about once per
   display refresh while the main loop wants frames, never with more than one
   waiting, and is parked otherwise (`FramePacer`)

Three additional bridge threads forward events, actions, and config reloads
from separate `mpsc` channels into the unified `DaemonMsg` channel. Two more
run once at startup and end: the version check and the download of the
community rules.

### Key Files

| File | Purpose |
|------|---------|
| `crates/mosaico-core/src/lifecycle.rs` | `run()`, `Startup` -- what the daemon does before and after its loop |
| `crates/mosaico-windows/src/daemon.rs` | `serve()` -- checks the instance and runs `daemon_loop()` |
| `crates/mosaico-windows/src/daemon_loop.rs` | `daemon_loop()` -- startup, the frame pacer and shutdown around the main loop |
| `crates/mosaico-windows/src/daemon_ipc.rs` | `ipc_loop()` -- the IPC listener |
| `crates/mosaico-windows/src/daemon_types.rs` | `DaemonMsg` |
| `crates/mosaico-windows/src/daemon_loop_run.rs` | The main loop: waits for messages and runs the scheduler's steps |
| `crates/mosaico-windows/src/daemon_loop_task.rs` | `Task` -- every `DaemonMsg` except a window event or a frame, as the main loop runs it, and `run()`, which runs one |
| `crates/mosaico-windows/src/daemon_loop_bar.rs` | `ChannelSink`, the `PointerSink` the bars report to; `handle_pointer()` -- what clicks and the wheel on the bars ask for |
| `crates/mosaico-windows/src/daemon_loop_pump.rs` | `pump_thread_messages()`, `PUMP_INTERVAL` -- keeps the bar and border windows responsive |
| `crates/mosaico-windows/src/daemon_loop_commands.rs` | `carry_out()`, `handle_command()` -- actions from hotkeys, the CLI and the bars, and CLI commands |
| `crates/mosaico-windows/src/daemon_loop_handlers.rs` | `handle_event()`, `handle_reload()`, `handle_tick()` -- window events, config reloads and the bar's tick |
| `crates/mosaico-windows/src/daemon_threads.rs` | Starts the bridge, IPC, config watcher, tick, version check and rules download threads |
| `crates/mosaico-windows/src/daemon_frames.rs` | `start()` -- starts the frame pacer, or logs why it cannot and turns transitions off |
| `crates/mosaico-core/src/daemon/` | `Scheduler` -- decides what the main loop runs, and when; `FrameClock` -- the contract for waking the loop on display frames; `FramePacer`, `FrameToken` -- a `FrameClock` on a thread of its own, paced through a `FrameWait` |
| `crates/mosaico-windows/src/frame_clock.rs` | `DisplayWait` -- the Win32 `FrameWait`: `DwmFlush` and a high-resolution timer |
| `crates/mosaico-windows/src/daemon_inputs.rs` | `Inputs` -- starts and stops window events, hotkeys and focus-follows-mouse |
| `crates/mosaico-windows/src/event_source.rs` | `WindowsEventSource` -- the WinEvent hooks and the broadcast window |
| `crates/mosaico-windows/src/hotkey_thread.rs` | `WindowsHotkeySource` -- registers and dispatches hotkeys on a thread of its own |
| `crates/mosaico-windows/src/message_thread.rs` | `MessageThread` -- a thread with a message queue, stopped with `WM_QUIT` |
| `crates/mosaico-core/src/config/reload/` | `ConfigReloader`, `ConfigReload`, `ConfigWatch` -- which config files reload and how, and the watch loop |
| `crates/mosaico-windows/src/directory_watcher.rs` | `WindowsDirectoryWatcher` -- change notifications on the config directory |
| `crates/mosaico-core/src/bar/manager.rs` | `BarManager` -- manages the status bars across monitors, see [status-bar.md](status-bar.md) |

### Key Types

- `DaemonMsg` -- unified message enum with these variants:
  - `Event(WindowEvent)` -- window state change from Win32
  - `Frame(FrameToken)` -- a display frame from the frame pacer, while
    windows move
  - `Action(Action)` -- user action from hotkey
  - `BarPointer(BarId, PointerEvent)` -- what the pointer did on a bar, from
    the bar's window procedure
  - `Command(Command, ResponseSender)` -- CLI command from IPC with reply channel
  - `Reload(Box<ConfigReload>)` -- validated config change from file watcher
  - `Tick` -- 1-second timer for bar widget refresh
  - `MediaChanged` -- what the media applications report changed; the bars
    redraw only when that changes what the media widget shows
  - `IpcFailed` -- the IPC listener died, so the daemon stops
- `Inputs` -- holds the `EventWatch` of the event source, the `HotkeyWatch`
  of the hotkey source and `FocusFollowsMouse`, and starts the sources
  through the `EventSource` and `HotkeySource` traits; `.stop()` stops all
  three and waits for their threads. It also holds the one `MediaWatch`, the
  media actions' `MediaControl`, which the bar reads its sessions from too

## Startup Sequence

The hidden `daemon` CLI subcommand runs `mosaico_core::lifecycle::run()` once
`main` has set the process up, as it does for every command
(`platform::init()`, which makes it per-monitor DPI aware). `platform.rs`
gives it a `Startup`: the instance, its single instance lock
(`SingleInstance`, a named mutex on Windows), the `Installer`, the running
executable, the process id, and the platform's loop, `daemon::serve()`. In
order, it:

1. Deletes what a self-update left beside the executable
   (`Installer::remove_leftovers()`), ignoring a failure
2. Takes the single instance lock, which is identified by the instance name;
   a second daemon of the same instance stops here with
   `Error::AlreadyRunning` ("Mosaico daemon is already running."), or with an
   `Error::Platform` when it may not open the other daemon's lock, such as
   another user's, leaving the running daemon's PID file alone
3. Writes the instance's PID file (`%LOCALAPPDATA%\mosaico\mosaico.pid` for
   the default instance)
4. Writes each config file the instance does not have yet with the default
   `mosaico init` writes, creating the config directory if needed
   (`ConfigStore::write_missing_defaults()`), so a daemon started before
   `mosaico init` ever ran still loads, and watches, every file. A file it
   cannot write is logged, and the daemon starts on the defaults
5. Logs that it started
6. Calls `serve()`, which checks that the instance is the one the process
   resolved (`Instance::require_current`), since the loop still finds the
   logs and the record of hidden windows through `Instance::current()`. It
   then builds the instance's `ConfigStore` (`ConfigStore::for_instance`),
   through which the loop reads, watches and updates the config files, and
   runs `daemon_loop()` for the main logic
7. Logs the error the loop returned, if any, since the daemon has no
   console. Errors from the steps before it, and an instance that `serve()`
   refuses in step 6, come before the logger is set up and are only printed
   by the `daemon` subcommand
8. Removes the PID file, then releases the lock, so a daemon that starts next
   never has its PID file removed by this one. This also happens when a panic
   in the loop unwinds; release builds abort on a panic and leave the PID file
   behind, as a crash does

`daemon_loop()` performs, with the instance's `ConfigStore`:

1. Add what a newer version introduced to `config.toml`
   (`merge_missing_config_sections()`, see
   [configuration.md](configuration.md#files-a-newer-version-updates)),
   then load it
2. Initialize the logger, which then writes what was logged before it,
   such as problems found in the config (see [logging.md](logging.md))
3. Load `keybindings.toml`, adding the default bindings it lacks, and the
   window rules
4. Resolve the current theme from `config.theme`
5. Create the unified daemon channel
6. Load `bar.toml`, adding the default widgets it lacks and a comment
   block about its `[mouse]` section, and create `BarManager` with
   `Win32BarRenderer`, `Win32SystemInfo`, a `ChannelSink` on the daemon
   channel, the monitor rects and the theme
7. Create the core `TilingManager` on `Win32Platform`, with the config, the
   rules and the instance's hidden-window record
8. Adjust work areas for bar height on monitors that display a bar, and draw
   the borders
9. Start the version check and the community rules download, each on a
   thread of its own
10. Perform initial bar render with
    `bar_mgr.update(&manager.bar_states(&get_update(), false))`
11. Create `mpsc` channels for events and actions, and start the inputs: the
    window event source and the hotkey source, and turn focus-follows-mouse
    on when `focus_follows_mouse` is, after putting back the user's setting a
    daemon that died with it on left changed. Then warn, in the log and beside
    the tray icon (`TrayNotice::manage_deprecated`), when `user-rules.toml`
    still has rules that use the deprecated `manage`
12. Start bridge threads to forward events and actions into `DaemonMsg`
13. Start the IPC thread
14. Start the config file watcher thread, and a reload bridge thread to
    forward `ConfigReload` into `DaemonMsg`
15. Start the tick thread (1-second interval for bar refresh)
16. Start the frame pacer, which sends `DaemonMsg::Frame` while the loop
    wants frames (`daemon_frames.rs`). A pacer that cannot start is logged as
    a warning that transitions are off for the session, and the daemon runs
    without it: `TilingManager::turn_off_transitions()` has every placement
    snap
17. Enter the main receive loop

## Main Loop

The main thread waits for messages in slices of at most 50 ms
(`PUMP_INTERVAL`) and drains its own Win32 message queue between them, so
the bar and border windows it owns never look hung. Draining the queue is
also when the bars' window procedures run and report what the pointer did on
them, as `DaemonMsg::BarPointer` messages on the daemon channel, so a click
can wait up to `PUMP_INTERVAL`, and can run after a key pressed just after
it. Each time it is about to wait, it asks
`mosaico_core::daemon::Scheduler` how long it may wait. When
the wait ends, it hands what ended it (the messages that were queued, or a
timeout) to the scheduler with the current time, and runs the steps it gets
back, in order:

1. **Flush** the focus changes and coalesced moves the tiling manager holds
   back, once the loop has waited 25 ms (`tiler::QUIET`) with no input
   arriving. The wait starts once everything before it has run, so a slow
   batch of input, a display rebuild or startup never counts as quiet. They
   are flushed at the latest 100 ms after the loop first waited with them
   held (`tiler::MAX_HOLD`), even while input keeps arriving: while a title
   keeps changing, no wait would ever last 25 ms. A slow batch or a slow
   startup does not count toward the cap, so it still gets the full 25 ms.
   A window's `LocationChanged` reports are not input, whoever moved the
   window, the tiler's own placements included: a wake that brought only
   those finds what is due by then, as a timeout does, and otherwise lets
   the wait go on, through the batch that handles them, so the time that
   batch takes counts as quiet. So a window that animates no longer pushes
   held moves back to the cap.
2. **Rebuild for the monitors** once a display change has settled. A
   `DisplayChanged` event only starts or extends a 750 ms settle window, see
   [monitor-management.md](monitor-management.md). As it arrives, ahead of
   the flush, it stops every window transition where it is
   (`TilingManager::display_changing()`), each window keeping its target,
   and every placement snaps until the rebuild, which places windows without
   transitions too (`TilingManager::handle_display_change`). After the
   rebuild, or when the monitors cannot be read and it is skipped
   (`TilingManager::display_change_skipped()`), each window stopped that
   nothing placed meanwhile is placed at its target. A change that comes as
   another is rebuilt for is noted again after the rebuild, as it is still
   settling. While effects are held, the loop waits for the flush first, so
   a change that settles meanwhile is rebuilt for right after it.
3. **Run each task**, that is every message other than a window event or a
   display frame, in arrival order and ahead of the window events that
   arrived with it, so hotkeys, commands and the pointer on the bars stay
   responsive while windows flood the queue. What the pointer does on a bar
   is input, like a key; hovering is not reported at all.
4. **Handle the batch's window events** in order, then refresh the bar once.
   Each window keeps only its last `LocationChanged` and its last
   `TitleChanged` of the batch, which can turn hundreds of events into a
   handful. The start and the end of a drag, `MoveStarted` and `Moved` of
   any window, are barriers: a change is only collapsed with those on the
   same side of both, so where a window is while it is dragged stays
   between the two. A `LocationChanged` alone refreshes the bar only when
   the tiler saw a window on screen go in or out of maximized or
   fullscreen (`TilingManager::take_bars_changed()`), which decides whether
   the bar lets the pointer through: maximizing and restoring report
   nothing else.
5. **Take the frame step** (`TilingManager::frame()`), which moves the windows
   of transitions on: once per wake that brought display frames, however many,
   and once the wait reaches the earliest end of a motion after the last frame
   step (`Scheduler::last_frame_step`), which `begin_wait` is given, so a
   transition ends on time even when no frame comes. An end at or before the
   last frame step has had its step and is let go, so one left in the past never makes the loop spin, nor keeps the wait from
   ending for the ends after it. Frames are not input either.
   They come from the platform's `FrameClock` (`mosaico_core::daemon`),
   which wakes the loop about once per display refresh while it wants
   frames, and never has more than one waiting in the queue. Before every
   wait the loop tells the clock whether it wants frames, while
   `TilingManager::wants_frames()` says windows are moving, and gives
   `begin_wait` what `TilingManager::frame_due()` says is due after the last
   frame step.

Input that ends a wait only finds the flush and the rebuild that were due
when the wait began: an input message that arrives during the quiet window
ends it without a flush, and the next wait starts the window over. The frame
step is found by the time the wait ended, so a wake for input after a
motion's end still takes it. The
scheduler never reads the clock itself, so its decisions are unit tested
with a fake one.

Tasks are dispatched like this:

- `DaemonMsg::Action(action)` -- carried out by `carry_out()` in
  `daemon_loop_commands.rs`: `retile` re-reads the work areas before
  retiling, and every other action goes to
  `TilingManager::handle_action_from()`, from `Origin::Focused`,
  `toggle-pause` included: the tiler decides what a pause means for the
  windows, and when `TilingManager::paused()` changed, the daemon pauses or
  resumes the hotkeys and the tray icon. Then the bar is updated, and a
  failure is logged
- `DaemonMsg::Launch(index)` -- a press of the launch binding at `index`,
  carried out by `launch()` in `daemon_loop_commands.rs` through
  `TilingManager::launch()`. `Tray::report_launch()` logs what it did and,
  when the program could not be started, shows a tray notice naming the
  command and why, since nobody waits for the answer of a hotkey
- `DaemonMsg::BarPointer(bar, event)` -- handed to `BarManager::pointer()`
  with the time; the action a click asks for, a label's or the one a
  widget's button is bound to, from `Origin::Bar(monitor)`, is carried out
  by `carry_out()` the same way, `toggle-pause` included, and so is the
  action a turn of the wheel completes, one after the other. The bars keep working
  while mosaico is paused
- `DaemonMsg::Command(cmd, reply)` -- handles `Stop` (breaks loop),
  `Status` (replies with window count), `Action` (carried out the same way,
  `toggle-pause` included; replies `failed` with the reason when the action
  failed, `ok` otherwise), `Inspect` (replies with the state as text and as a
  `DesktopSnapshot`, see [ipc.md](ipc.md)), and `PauseHotkeys` and
  `UnpauseHotkeys` (pause or resume mosaico through
  `TilingManager::set_paused()`, then the hotkeys, and update the bar; the
  names are kept for older clients)
- `DaemonMsg::Reload(ConfigReload::Config(cfg))` -- resolves the new theme,
  calls `TilingManager::reload_config()`, starts or stops focus-follows-mouse,
  asks the media watch to start again if it is gone (`MediaControl::recover`),
  re-resolves bar colors, updates bar
- `DaemonMsg::Reload(ConfigReload::Rules(rules))` -- calls
  `TilingManager::reload_rules()` to replace window rules
- `DaemonMsg::Reload(ConfigReload::Bar(bar_cfg))` -- reloads the bar with
  `bar_mgr.reload()`, re-resolves colors, resets and adjusts work areas for
  the new bar height, then retiles and updates
- `DaemonMsg::Tick` -- calls `bar_mgr.update()` to refresh time-based
  widgets (clock, CPU, RAM)
- `DaemonMsg::MediaChanged` -- asks `bar_mgr.media_changed()` whether the
  change alters what the media widget shows, and calls `bar_mgr.update()`
  only if it does
- `DaemonMsg::IpcFailed` -- stops the loop

Window events (`DaemonMsg::Event`) go to `TilingManager::handle_event()` in
step 4, except a work area change, which resets and adjusts the work areas
for the bar, and a display change, which the scheduler takes out of the
batch for step 2. Display frames (`DaemonMsg::Frame`) fold into the frame
step of step 5. The loop wakes as soon as any message arrives.

## Input Threads

Win32 delivers WinEvent callbacks, `WM_HOTKEY` and window messages to the
thread that set each of them up, and that thread must pump messages. The
window events and the hotkeys therefore each run on a `MessageThread`, which
creates the thread's message queue before it reports ready, so nothing
posted to it is lost, and stops it by posting `WM_QUIT` and joining it.

### Window Event Thread

`WindowsEventSource::start()` (the core `EventSource` contract, see
[window-events.md](window-events.md)):

1. Installs two `SetWinEventHook` hooks with a callback (`win_event_proc`),
   for `0x0003` to `0x0017` and `0x8000` to `0x800C`
2. Creates the hidden window that receives `WM_DISPLAYCHANGE` and
   `WM_SETTINGCHANGE`
3. Runs a `GetMessageW` loop until it is stopped, then destroys the window and
   removes the hooks

If the hooks cannot be installed, `start` fails, and the daemon stops with
that error in its log. If only the hidden window cannot be created, the
source runs without display and work area changes, and the daemon logs
why.

The callbacks are `extern "system"` functions that use thread-local storage
(`EVENTS`) to reach the `mpsc::Sender<WindowEvent>`, since Win32 callbacks
cannot capture Rust closures.

### Win32 Event Hook Configuration

- Ranges: `0x0003` to `0x0017` and `0x8000` to `0x800C`
- Flags: `WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS`
- `OUTOFCONTEXT` means the callback runs in Mosaico's process
- `SKIPOWNPROCESS` prevents Mosaico's own windows (borders) from triggering
  events

### Hotkey Thread

`WindowsHotkeySource` implements core's `HotkeySource`. Its `start()`
registers every keybinding through core's `Hotkeys` and `Win32Hotkeys`,
which calls `RegisterHotKey` with no window, so `WM_HOTKEY` lands in this
thread's queue, and runs a pump that dispatches `WM_HOTKEY` before anything
else. Bindings that cannot be registered are logged at warn. The
`HotkeyWatch` it returns posts pausing and unpausing to the thread as
`WM_HOTKEY_PAUSE` thread messages, and `Hotkeys` decides which hotkeys a
pause keeps. Nothing else is queued on this thread, so a flood of window
events cannot hold a shortcut back.

### Focus-Follows-Mouse

Focus-follows-mouse has no thread: `FocusFollowsMouse` (core) has the
platform focus the window the pointer rests on, and the platform reports it
as `Focused`. A config reload that turns the setting off puts back the
user's setting; one that turns it on records it and turns it on again. See
[window-events.md](window-events.md#focus-follows-mouse).

## IPC Thread

`daemon_ipc::ipc_loop()` runs `mosaico_core::ipc::serve()` on a dedicated
thread, with a `PipeServer` on the instance's pipe, `ipc::pipe_name(instance)`
(`\\.\pipe\mosaico`, or `\\.\pipe\mosaico-<name>` for a named instance):

1. Waits for a CLI connection and reads its request
2. Answers malformed, unknown or mismatched requests itself
3. Wraps any other command as `DaemonMsg::Command(cmd, reply_tx)` and sends it
   to the main thread
4. Waits for the reply on `reply_rx` and sends it back through the pipe

If the pipe can no longer accept connections, the thread sends
`DaemonMsg::IpcFailed` and the daemon shuts down cleanly. See [ipc.md](ipc.md).

## Config File Watcher

The config watcher runs on a dedicated thread. It sleeps until something in
the config directory may have changed, then reloads `config.toml`,
`user-rules.toml` and `bar.toml` if their modification time or content
changed. The files are not polled, and nothing waits for a burst of writes to
settle.

### Key Types

- `ConfigReloader` (`mosaico_core::config`) -- decides which files reload and
  loads them
- `ConfigWatch` (`mosaico_core::config`) -- `open()` records the files and
  only then opens the platform watcher, so a change made while the watch
  starts is not lost; `run()` is the watch loop
- `ConfigReload` (enum) -- `Config(Box<Config>)`, `Rules(Vec<WindowRule>)`, or
  `Bar(Box<BarConfig>)`
- `DirectoryWatcher` (`mosaico_core::watch`) -- the platform contract: block
  until something in a directory may have changed, or until a timeout.
  `WindowsDirectoryWatcher` implements it with `FindFirstChangeNotificationW`
  (file names and last writes in the directory, not its subdirectories)

### Behavior

1. Records the modification time and a hash of the content of each watched
   file, then starts watching the directory. A change made in between is
   reloaded with the first change the platform reports
2. Waits for a change for up to 5 seconds at a time, and checks between
   waits whether the daemon is stopping
3. When the platform reports a change, compares each file's modification time
   and content with the last ones seen, in the order `config.toml`,
   `user-rules.toml`, `bar.toml`, `keybindings.toml`. A report with nothing
   changed does nothing. Both count because a save can truncate a file and
   write it again with one modification time; seen in between, the time alone
   would mark the save as seen while the file held part of it. A file that
   changed to empty is skipped as one in the middle of such a save, so the
   defaults never replace what is in use for an instant. Reload config in the
   tray menu still loads an empty file, as the defaults
4. A changed `config.toml`, `bar.toml` or `keybindings.toml` is loaded with
   the daemon's `ConfigStore` (`try_load_config()`, `try_load_bar()`, or
   `try_load_keybindings()` and `try_load_launches()`). Only a file that
   loads is sent as a `ConfigReload`; one that does not is logged and
   skipped, and is not read again until it changes again
5. A changed `user-rules.toml` reloads the merged rules with
   `load_merged_rules()`
6. The reload is forwarded via a bridge thread to `DaemonMsg::Reload`

`rules.toml` is not watched: the daemon downloads the community rules at
startup and sends their reload itself. A keybindings reload goes to the
`HotkeyListener`, which stops the hotkey thread, giving back every hotkey,
and starts a new one with the new keybindings and launch bindings, paused
if the hotkeys were.

If the config directory cannot be watched, for instance because it does not
exist, the watcher logs `FindFirstChangeNotificationW failed, watcher
exiting: <reason>` and the daemon runs without hot-reload. If the directory
is deleted while it is watched, the watcher logs the warning
`config watcher stopped: <reason>` and ends; restart the daemon once the
directory is back. If the directory is moved or renamed instead, the
watcher follows it to its new location while the daemon keeps reading the
old path. Nothing is logged when it moves, and hot-reload stops working
until the daemon restarts: a later change in the moved directory finds no
files at the old path, and reloads as if they had been deleted.

## Frame Pacer

`FramePacer` (`mosaico_core::daemon`) implements core's `FrameClock`, which
wakes the main loop on display frames while windows move. It waits on the
display through a `FrameWait` of the platform's, `DisplayWait`
(`frame_clock.rs`) on Windows, and owns one thread, started with the pacer
and ended with it:

- While no frames are wanted, the thread is parked and costs nothing.
  `want_frames` only sets a flag, and unparks the thread to start it, so it
  never blocks.
- While frames are wanted, the thread waits for the display's next frame,
  which `DisplayWait` does with `DwmFlush`, and hands a frame to the sender it
  was started with. `DwmFlush` fails where nothing is composed, and returns
  at once while the display sleeps or the session is locked. A wait that
  ends sooner after the last frame than half a refresh, the refresh being
  what `DwmGetCompositionTimingInfo` reports, or than 1 ms when it reports
  none, is waited once more on the display, as one does after a frame the
  thread was woken for late. Only when that one ends too soon as well, or the
  display cannot be waited for, is the rest of a refresh, or of a frame at
  about 60 a second when none is reported, waited out on a high-resolution
  waitable timer. Without high-resolution timers (before Windows 10 1803),
  or when one cannot be set, the thread sleeps instead.
- Each frame comes with a `FrameToken`, and no other is sent until the token
  is dropped, which the loop does as it takes the frame out of its queue. So
  at most one frame waits in the queue, however busy the loop is.
- The sender says whether the frame reached the loop. When it did not, as
  once the loop is gone, the thread parks until frames are asked for again,
  instead of trying on every frame.
- Dropping the pacer stops the thread within a frame, and waits for it 100 ms
  at most, so a `DwmFlush` that does not come back never holds up a shutdown.

The pacer's logic is in core, tested against waits of the tests' own, so its
tests run without DWM. The daemon starts one pacer on `DisplayWait` with the
main loop, sending each frame as `DaemonMsg::Frame(token)` on the daemon's
channel. Turning a message into the scheduler's `Message::Frame` drops the
token, which lets the next frame go. The loop calls `want_frames` before
every wait, with `TilingManager::wants_frames()`, whether windows are moving,
and drops the pacer as soon as it returns, before it restores the windows.
Without a pacer, it asks a clock that never sends a frame, so the loop runs
the same.

## Shutdown

Shutdown is triggered by:

- A `Stop` command received via IPC, or the IPC listener failing
  (`DaemonMsg::IpcFailed`)
- The main loop breaks, which triggers cleanup:
  - The frame pacer is dropped, which stops its thread within a frame
  - `TilingManager::restore_all_windows()` -- places every window still in
    a transition, or stopped by a display change, at its target, behind any
    frame on its way to it, then shows all hidden workspace windows so they
    are not left invisible after exit
  - `BarManager::hide_all()` -- hides all status bar overlay windows
  - `Inputs::stop()` posts `WM_QUIT` to the window event thread, which
    destroys its hidden window and removes its hooks, then to the hotkey
    thread, where dropping `Hotkeys` unregisters the hotkeys still
    registered, and waits for both; it then turns focus-follows-mouse off,
    putting back the user's setting
  - The config watcher is told to stop and the loop's own sender is
    dropped. Then the event and action bridges are joined, then the config
    watcher thread, which while the directory is quiet checks for the stop
    every 5 seconds, so this can take that long, then the reload bridge,
    the tick thread and the IPC thread
  - Once the loop has returned, `lifecycle::run` removes the PID file and then
    releases the single instance lock

### Unclean exit

A daemon that is killed or crashes never reaches `restore_all_windows()`, so
the windows it hid with a workspace switch stay hidden, and the next daemon
would skip them as cloaked or invisible. To recover them, the tiling manager
keeps a record of every window hidden by switching
(`mosaico_core::tiler::HiddenWindows`), which `HiddenFile` writes to
`hidden-windows.json` in the instance's data directory, updated as hide and
show effects are applied and deleted once nothing is hidden. A window is
recorded before it is hidden, so a daemon that dies in between still leaves
it in the record (#298); a window is hidden even when the record cannot be
written, which is only logged. A window shown again stays in the record until
the platform has caught up with it and the desktop has it shown: a show held
back behind a hide posted to the window dies with the daemon while the hide
still lands, and one posted late may fail (#303). One that is not shown, or
still on its way when the daemon stops, stays recorded; showing it again is
harmless. On startup, before enumerating windows, `TilingManager::new` shows
each recorded window the way it was hidden, and keeps in the record only the
ones it could not show. Window handles can be reused, so an entry is only
restored if the window still has the recorded process id and class.

### Workspaces across a restart

However a daemon stops, cleanly, killed or crashed, the next one puts each
window back on the workspace it was on (#295). The tiling manager keeps a
record of the workspaces (`mosaico_core::tiler::Session`), which
`SessionFile` writes to `session.json` beside `hidden-windows.json`: per
monitor key, the workspace on screen, and per workspace its tiles in order,
the layout the user picked when it is not the configured one, with the
configured one it was picked over (so a change to `[workspaces.layouts]`
made while no daemon ran still applies: a pick over another configured
layout is not put back), and monocle with its
monocle window. It is written again after every step that changes any of
that (`SessionKeeper::record`), never at shutdown, since shutdown only shows
the windows again. A write that failed is tried again at the next step, and
one that left out a window whose owner could not be read is written again
once more owners can be.

On startup, after the hidden windows are shown, `TilingManager::new`
reads the record and starts the tiler with `Tiler::resume`. Monitors are
matched by key as in a display change (`match_monitors`). Each enumerated
window the record names, with the recorded process id and class, goes
back on its workspace in the recorded order, unless the system finds
it on another monitor than it did when the record was written, as when
it was moved while no daemon kept the record (#299): it is then tiled
where it is. The record notes that monitor for each window, as it may
not be its workspace's: a window wider than its slot reaches into the
next one, and one whose move to another had not landed is still on the
first. Monocle comes back with its monocle window, or with none when it
had none. Every other window, and those of a monitor no longer connected,
is tiled where it is, as without a record. The windows of the workspaces
out of view are then hidden, as a workspace switch hides them. In global
mode every monitor shows the first monitor's workspace. The other windows
of a workspace on screen in monocle are put behind its monocle window,
and focus goes to the window of the first monitor's workspace on screen,
its monocle window when it has one, or, when that workspace is empty and
the system focused a window about to be hidden, to the desktop. Window
ids are handed out again after the system restarts, so the record also
carries the boot it was written in (`Enumerator::boot`, which Windows
answers with the `BootId` registry value), and one from another boot is
left unused. Floating windows and split ratios are not recorded.

## Design Decisions

- Multi-thread architecture separates concerns: Win32 APIs require a message
  pump on the same thread, blocking pipe I/O needs its own thread, bar and
  tiling logic run on the main thread.
- Bridge threads exist because Win32 events and hotkeys produce different
  channel types that need to be unified into `DaemonMsg`.
- The main loop waits with `recv_timeout()` rather than a blocking `recv()`
  because its thread owns the bar and border windows and has to drain their
  messages regularly. An idle daemon still wakes only once per
  `PUMP_INTERVAL`.
- Every scheduling decision of the main loop lives in
  `mosaico_core::daemon` and takes the time as a parameter, so ordering,
  dedup, display settling and flushing are tested without a desktop or a
  real clock.
- The `BarManager` is updated after every action, whether from a hotkey or a
  command, after a reload of `config.toml` or `bar.toml`, and once per batch
  of window events, so that the workspace indicators, the layout and the
  focused window stay current. A reload of the rules leaves the bar alone,
  as do a batch of position reports and drag starts alone and a frame step,
  which change nothing on it.
- Theme tracking (`current_theme`) lives in the daemon loop so that both
  config reloads and bar reloads can re-resolve named colors.
- Thread-local `EVENTS` is the only way to pass data from a Win32
  callback to Rust code since the callback signature is fixed by the OS.
- Window events and hotkeys each have a thread of their
  own, so each is a separate contract a platform can implement on its own,
  and none of them waits behind another's messages.
