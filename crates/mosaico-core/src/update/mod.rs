//! Finding newer releases of mosaico and installing them.
//!
//! Releases are published on GitHub. The newest version is the one the
//! platform's package catalog has, when it has one, and the latest
//! GitHub release otherwise. Looking versions up and downloading
//! releases goes through an [`HttpClient`](crate::http::HttpClient), so
//! it is tested without a network. How a release is packaged, installed
//! and upgraded by a package manager differs per platform, which says so
//! through an [`Installer`](crate::update::Installer).

mod download;
mod install;
mod package;
mod release;
mod restart;

pub use download::{Binaries, download_binaries, download_package};
pub use install::Installer;
pub use package::is_packaged;
pub use release::{available_tag, is_newer_tag, latest_tag, newer_available, newer_release};
pub use restart::RestartMarker;
