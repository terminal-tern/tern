//! File watches for the repositories git views show on this machine: a
//! change in one refreshes it, so a watched repository is not polled.
//!
//! The Files engine already watches the repository it lends its status runs
//! to ([`crate::filetree::lend`]); every other repository a git view shows on
//! this machine gets a [`RepoWatch`] of its own here while it shows: one OS
//! watch of the tree on macOS and Windows, an inotify watch per directory
//! git does not ignore on Linux. The watch's thread notes the repository
//! and wakes the window; the git view refreshes it once its last refresh
//! rested ([`Watches::due`]).
//!
//! A watch stands in for polling ([`Watches::covers`]) only while it sees
//! every change: not for a linked worktree or a submodule (their git
//! directory is elsewhere), on a volume whose changes the OS does not
//! report, nor for a repository with more directories than inotify should
//! spend on it; those keep being polled.

use std::{
	sync::{
		Arc, OnceLock,
		atomic::{AtomicBool, Ordering},
	},
	time::Duration,
};

use stencil_files::watch::RepoWatch;
use stencil_git::repos::{Place, Repos};
use stencil_thread::{Qos, Wake, blocking};
use web_time::Instant;

/// How long the OS gathers a burst of changes into one report.
const LATENCY: Duration = Duration::from_millis(150);

/// The watches of the repositories git views show on this machine
/// ([`crate::session::Session::gitwatch`]).
#[derive(Default)]
pub struct Watches {
	watches: Vec<Arc<Watch>>,
}

/// One attachment, including its own change bit: a late result for a
/// retired watch cannot dirty a new attachment at the same path.
struct Watch {
	place:     Place,
	/// Empty until all initial directories are watched, or on failure.
	installed: OnceLock<RepoWatch>,
	changed:   AtomicBool,
	wake:      Wake,
}

impl Watch {
	fn start(place: &Place, wake: &Wake) -> Arc<Self> {
		let watch = Arc::new(Self {
			place:     place.clone(),
			installed: OnceLock::new(),
			changed:   AtomicBool::new(false),
			wake:      wake.clone(),
		});
		let target = Arc::downgrade(&watch);
		let root = place.root.clone();
		let start = move || {
			if target.strong_count() == 0 {
				return;
			}
			let events = target.clone();
			let result = RepoWatch::start(&root, LATENCY, move || {
				if let Some(watch) = events.upgrade() {
					watch.notify();
				}
			});
			let Some(watch) = target.upgrade() else {
				return;
			};
			match result {
				Ok(installed) => {
					let _ = watch.installed.set(installed);
					tracing::debug!(root = %root.display(), "repository watch started");
					// Close the gap between the last status read and attachment,
					// including edits deep in a tree still being listed on Linux.
					watch.notify();
				},
				Err(error) => {
					tracing::debug!(root = %root.display(), %error, "repository polled");
				},
			}
		};
		if let Err(error) = blocking::run(Qos::Utility, start) {
			tracing::warn!(root = %place.root.display(), %error, "cannot start repository watch");
		}
		watch
	}

	fn notify(&self) {
		if !self.changed.swap(true, Ordering::Release) {
			self.wake.wake();
		}
	}
}

impl Drop for Watch {
	fn drop(&mut self) {
		// Stopping an OS watch joins the event and delivery threads. A
		// delivery thread may still be listing a newly added subtree.
		if let Some(watch) = self.installed.take()
			&& let Err(error) = blocking::run(Qos::Utility, move || drop(watch))
		{
			tracing::warn!(%error, "cannot queue repository watch shutdown");
		}
	}
}

impl Watches {
	/// Watches each of `roots` (shown in git views, on this machine, not lent
	/// to the Files engine) and stops watching the others; `wake` wakes the
	/// window when one changes.
	pub fn sync(&mut self, roots: &[Place], wake: &Wake) {
		self.watches.retain(|watch| roots.contains(&watch.place));
		for place in roots {
			if !self.watches.iter().any(|watch| &watch.place == place) {
				self.watches.push(Watch::start(place, wake));
			}
		}
	}

	/// Whether `root`'s watch sees every change of it, so neither the git
	/// view nor the pane headers need to poll it.
	pub fn covers(&self, root: &Place) -> bool {
		self
			.watches
			.iter()
			.any(|watch| &watch.place == root && watch.installed.get().is_some_and(RepoWatch::live))
	}

	/// The changed roots to refresh now: those whose last refresh rested
	/// ([`stencil_git::repo::RepoSession::poll_due`]); the rest wait
	/// ([`Self::waiting`]).
	pub fn due(&mut self, repos: &Repos, now: Instant) -> Vec<Place> {
		let mut due = Vec::new();
		for watch in &self.watches {
			if !watch.changed.swap(false, Ordering::Acquire) {
				continue;
			}
			if let Some(repo) = repos.get(&watch.place) {
				if repo.poll_due(now) {
					due.push(watch.place.clone());
				} else {
					watch.changed.store(true, Ordering::Release);
				}
			}
		}
		due
	}

	/// Whether changed roots wait for their last refresh to rest.
	pub fn waiting(&self) -> bool {
		self
			.watches
			.iter()
			.any(|watch| watch.changed.load(Ordering::Acquire))
	}
}

#[cfg(all(test, any(target_os = "macos", target_os = "linux", windows)))]
mod tests {
	use super::*;

	#[test]
	fn attaching_requests_a_catch_up_and_detaching_retires_it() {
		let home = tempfile::tempdir().unwrap();
		std::fs::create_dir(home.path().join(".git")).unwrap();
		let root = Place::local(home.path().to_owned());
		let mut watches = Watches::default();
		let (tx, rx) = flume::bounded(1);
		let wake = Wake::Channel(tx);
		watches.sync(std::slice::from_ref(&root), &wake);
		rx.recv_timeout(Duration::from_secs(5))
			.expect("catch up with edits during attachment");
		assert!(watches.waiting());
		watches.sync(&[], &wake);
		assert!(!watches.waiting());
		assert!(!watches.covers(&root));
	}
}
