use std::sync::Arc;
use std::sync::mpsc::Sender;

use mosaico_core::bar::MediaControl;
use mosaico_core::config::{ConfigReload, ConfigReloader, ConfigStore, Keybinding, LaunchBinding};
use mosaico_core::event::{EventSource, EventWatch, FocusFollowsMouse, PointerFocusFile};
use mosaico_core::hotkey::{HotkeyListener, Target};
use mosaico_core::tiler::Launched;
use mosaico_core::tray::{Shortcuts, Tray, TrayCommand, TrayNotice, TrayPaths};
use mosaico_core::{Config, Error, Instance, Result, WindowEvent};

use crate::event_source::WindowsEventSource;
use crate::files::WindowsFiles;
use crate::hotkey_thread::WindowsHotkeySource;
use crate::launcher::ShellLauncher;
use crate::media::MediaWatch;
use crate::opener::ShellOpener;
use crate::pointer_focus::WindowsPointerFocus;
use crate::process::WindowsProcesses;
use crate::tray::WindowsTraySource;

/// Where the inputs send what they hear.
pub(super) struct Senders {
    /// Window events.
    pub(super) events: Sender<WindowEvent>,
    /// What the presses of hotkeys ask for.
    pub(super) presses: Sender<Target>,
    /// What the user picks on the tray icon.
    pub(super) tray: Sender<TrayCommand>,
}

/// What the daemon listens to besides IPC: window events, hotkeys, the
/// pointer and the tray icon, each on a thread of its own.
pub(super) struct Inputs {
    events: EventWatch,
    /// The hotkeys, with the launch bindings a [`Target::Launch`] counts
    /// in.
    hotkeys: HotkeyListener<WindowsHotkeySource>,
    focus_follows_mouse: FocusFollowsMouse,
    tray: Tray,
    tray_paths: TrayPaths,
    reloader: ConfigReloader,
    launcher: ShellLauncher,
    /// The media applications, which the media actions control.
    media: Arc<MediaWatch>,
}

impl Inputs {
    /// Starts sending window events, the presses of `keybindings` and
    /// `launches` and what the user picks on the tray icon to `senders`,
    /// with focus-follows-mouse and the icon as `config` says. The icon's
    /// menu opens what `tray_paths` names and reloads the files of
    /// `store`. The media actions control `media`.
    pub(super) fn start(
        senders: Senders,
        keybindings: Vec<Keybinding>,
        launches: Vec<LaunchBinding>,
        config: &Config,
        store: ConfigStore,
        tray_paths: TrayPaths,
        media: Arc<MediaWatch>,
    ) -> Result<Self> {
        let watch = WindowsEventSource.start(senders.events.clone())?;
        let hotkeys =
            HotkeyListener::start(WindowsHotkeySource, keybindings, launches, senders.presses)?;
        let version = env!("CARGO_PKG_VERSION");
        let mut inputs = Self {
            events: watch,
            hotkeys,
            focus_follows_mouse: FocusFollowsMouse::new(
                WindowsPointerFocus,
                Instance::current().map(PointerFocusFile::for_instance),
            ),
            tray: Tray::new(WindowsTraySource, senders.tray, version),
            tray_paths,
            reloader: ConfigReloader::new(store),
            launcher: ShellLauncher::current(),
            media,
        };
        inputs.set_focus_follows_mouse(config.mouse.focus_follows_mouse);
        inputs.set_tray_enabled(config.tray.enabled);
        Ok(inputs)
    }

    /// Where the media actions send their commands.
    pub(super) fn media(&self) -> &dyn MediaControl {
        &*self.media
    }

    /// The launch binding a [`Target::Launch`] with `index` names, and
    /// what starts its program.
    pub(super) fn launch(&self, index: usize) -> Option<(&LaunchBinding, &ShellLauncher)> {
        self.hotkeys
            .launch(index)
            .map(|binding| (binding, &self.launcher))
    }

    /// Registers `keybindings` and `launches` in place of the hotkeys in
    /// use, as `keybindings.toml` now says. A pause carries over.
    pub(super) fn reload_hotkeys(
        &mut self,
        keybindings: Vec<Keybinding>,
        launches: Vec<LaunchBinding>,
    ) {
        let counts = (keybindings.len(), launches.len());
        match self.hotkeys.restart(keybindings, launches) {
            Ok(()) => mosaico_core::log_info!(
                "Hotkeys reloaded: {} keybindings, {} launch bindings",
                counts.0,
                counts.1
            ),
            Err(e) => {
                mosaico_core::log_error!("Could not reload the hotkeys: {e}");
                let notice = TrayNotice::new("Hotkeys not reloaded", e.to_string());
                self.tray.notify(&notice);
            }
        }
    }

    /// Why display and work area changes will not be noticed, when the
    /// window that reports them could not be created.
    pub(super) fn sink_error(&self) -> Option<&Error> {
        self.events.display_error()
    }

    /// Unregisters every hotkey except toggle-pause, and shows the tray
    /// icon paused.
    pub(super) fn pause_hotkeys(&mut self) {
        if let Err(e) = self.hotkeys.pause() {
            mosaico_core::log_warn!("Could not pause the hotkeys: {e}");
        }
        self.tray.set_paused(true);
    }

    /// Registers the paused hotkeys again, and shows the tray icon
    /// running.
    pub(super) fn unpause_hotkeys(&mut self) {
        if let Err(e) = self.hotkeys.unpause() {
            mosaico_core::log_warn!("Could not unpause the hotkeys: {e}");
        }
        self.tray.set_paused(false);
    }

    /// Turns focus-follows-mouse on or off, as the config asks. When it
    /// cannot be turned on, the daemon goes on without it.
    pub(super) fn set_focus_follows_mouse(&mut self, enabled: bool) {
        if let Err(e) = self.focus_follows_mouse.set_enabled(enabled) {
            let turn = if enabled { "on" } else { "off" };
            mosaico_core::log_warn!("Could not turn {turn} focus-follows-mouse: {e}");
        }
    }

    /// Shows the tray icon or removes it, as the config asks.
    pub(super) fn set_tray_enabled(&mut self, enabled: bool) {
        self.tray.set_enabled(enabled);
    }

    /// Shows `notice` beside the tray icon, when it is shown.
    pub(super) fn notify(&self, notice: &TrayNotice) {
        self.tray.notify(notice);
    }

    /// Tells what a press of `binding` did, as [`Tray::report_launch`]
    /// does.
    pub(super) fn report_launch(&self, binding: &LaunchBinding, outcome: &Result<Launched>) {
        self.tray.report_launch(binding, outcome);
    }

    /// What the tray icon's menu opens, and how.
    pub(super) fn shortcuts(&self) -> Shortcuts<'_> {
        Shortcuts {
            paths: &self.tray_paths,
            files: &WindowsFiles,
            processes: &WindowsProcesses,
            opener: &ShellOpener,
        }
    }

    /// Loads every config file again, for the tray's reload entry.
    pub(super) fn reload_all(&mut self) -> Vec<ConfigReload> {
        self.reloader.load_all()
    }

    /// Stops everything and waits for each thread to finish.
    pub(super) fn stop(self) {
        self.events.stop();
        self.hotkeys.stop();
        drop(self.focus_follows_mouse);
        self.tray.stop();
    }
}
