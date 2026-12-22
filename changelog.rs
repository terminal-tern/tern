//! What's new: the release notes of the versions a launch skipped.
//!
//! [`CHANGELOG`] is `app/tern/CHANGELOG.md`, baked into the binary: one
//! `## <version>` section per release, its bullets optionally grouped under
//! `### <kind>` headings. [`launched`] records the version each launch runs
//! (`last-version` in the state directory) and hands back the one before;
//! [`since`] turns the sections after it, up to this build's, into one
//! Markdown note, which `view::window` opens once the window is up. The
//! palette's What's new ([`releases`]) opens every release's notes again.
//!
//! ```ignore
//! if let Some(seen) = changelog::launched(VERSION) {
//!     let note = changelog::since(changelog::CHANGELOG, &seen, VERSION);
//! }
//! ```

use std::cmp::Ordering;

/// Tern's release notes ([module docs](self)).
pub const CHANGELOG: &str = include_str!("../CHANGELOG.md");

/// The file in the state directory naming the last version launched.
#[cfg(native)]
const LAST_VERSION: &str = "last-version";

/// Records `current` as the version launched last.
///
/// Returns the version launched before it when that was another one. `None` on
/// a first launch (nothing recorded yet), a relaunch of the same version, or
/// when the state directory can't be read; a failed write is ignored (the next
/// launch asks again).
#[cfg(native)]
pub fn launched(current: &str) -> Option<String> {
	let dir = crate::daemon::state_dir()?;
	let path = dir.join(LAST_VERSION);
	let seen = std::fs::read_to_string(&path)
		.ok()
		.map(|s| s.trim().to_owned());
	if seen.as_deref() == Some(current) {
		return None;
	}
	if let Err(error) = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&path, current)) {
		tracing::warn!(path = %path.display(), error = %error, "cannot save last launched version");
	}
	seen.filter(|s| !s.is_empty())
}

/// The notes of every release in `changelog` above `seen`, up to `current`.
///
/// One Markdown note: a `# Tern v<seen> – v<current>`
/// title, then each `### <kind>` group's bullets (newest release first)
/// under a `## <kind>` heading, and bullets outside any group first. A
/// kind's `#### <area>` subsections merge the same way, each under a
/// `### <area>` heading after the kind's bullets of no area.
/// `None` when no release falls in the range (a downgrade, an unparsable
/// version, a build newer than its notes).
pub fn since(changelog: &str, seen: &str, current: &str) -> Option<String> {
	let _span = tracing::debug_span!("changelog_range", bytes = changelog.len()).entered();
	let (from, to) = (Version::parse(seen)?, Version::parse(current)?);
	// Kinds in first-seen order, each with its areas in first-seen order;
	// `""` is no kind or no area.
	let mut kinds: Ordered<Ordered<Vec<&str>>> = Vec::new();
	let mut any = false;
	let mut take = false;
	let (mut kind, mut area) = ("", "");
	for line in changelog.lines() {
		if let Some(heading) = line.strip_prefix("## ") {
			take = Version::parse(heading.trim()).is_some_and(|v| v > from && v <= to);
			any |= take;
			(kind, area) = ("", "");
			continue;
		}
		if !take {
			continue;
		}
		if let Some(heading) = line.strip_prefix("### ") {
			(kind, area) = (heading.trim(), "");
			continue;
		}
		if let Some(heading) = line.strip_prefix("#### ") {
			area = heading.trim();
			continue;
		}
		if line.trim().is_empty() {
			continue;
		}
		entry(entry(&mut kinds, kind), area).push(line);
	}
	if !any {
		return None;
	}
	// Stable sorts: what has no heading leads, the rest keeps its order.
	kinds.sort_by_key(|(kind, _)| !kind.is_empty());
	let mut note = format!("# Tern v{seen} – v{current}\n");
	for (kind, areas) in &mut kinds {
		if !kind.is_empty() {
			note.push_str("\n## ");
			note.push_str(kind);
			note.push('\n');
		}
		areas.sort_by_key(|(area, _)| !area.is_empty());
		for (area, lines) in areas.iter() {
			note.push('\n');
			if !area.is_empty() {
				note.push_str("### ");
				note.push_str(area);
				note.push_str("\n\n");
			}
			for line in lines {
				note.push_str(line);
				note.push('\n');
			}
		}
	}
	Some(note)
}

/// The notes of every release in `changelog` up to `current`, newest first.
///
/// One Markdown note, as the changelog lists them: a `# Tern release notes`
/// title, then each release's `## <version>` section with its `### <kind>`
/// groups. Unreleased notes and releases above `current` stay out. `None`
/// when no release is at or below `current`.
pub fn releases(changelog: &str, current: &str) -> Option<String> {
	let _span = tracing::debug_span!("changelog_releases", bytes = changelog.len()).entered();
	let to = Version::parse(current)?;
	let mut note = String::from("# Tern release notes\n");
	let mut any = false;
	let mut take = false;
	for line in changelog.lines() {
		if let Some(heading) = line.strip_prefix("## ") {
			take = Version::parse(heading.trim()).is_some_and(|v| v <= to);
			if take {
				any = true;
				let end = note.trim_end().len();
				note.truncate(end);
				note.push_str("\n\n");
			}
		}
		if take {
			note.push_str(line);
			note.push('\n');
		}
	}
	any.then(|| format!("{}\n", note.trim_end()))
}

/// [`since`]'s insertion-ordered map, for the few kinds and areas a range of
/// releases holds.
type Ordered<'a, T> = Vec<(&'a str, T)>;

/// The value of `key` in `entries`, appended as `T::default()` when missing.
fn entry<'m, 'a, T: Default>(entries: &'m mut Ordered<'a, T>, key: &'a str) -> &'m mut T {
	let at = entries
		.iter()
		.position(|(k, _)| *k == key)
		.unwrap_or_else(|| {
			entries.push((key, T::default()));
			entries.len() - 1
		});
	&mut entries[at].1
}

/// A release version, `MAJOR.MINOR.PATCH[-PRE][+BUILD]`, ordered as
/// semantic versioning orders them (the build suffix ignored).
#[derive(Debug, PartialEq, Eq)]
struct Version<'a> {
	/// Major, minor, patch.
	core: [u64; 3],
	/// The pre-release identifiers (`rc.1`); a pre-release sorts before
	/// its release.
	pre:  Option<&'a str>,
}

impl<'a> Version<'a> {
	/// `text` as a version, a leading `v` allowed.
	fn parse(text: &'a str) -> Option<Self> {
		let text = text.strip_prefix('v').unwrap_or(text);
		let text = text.split_once('+').map_or(text, |(v, _)| v);
		let (core, pre) = match text.split_once('-') {
			Some((_, "")) => return None,
			Some((core, pre)) => (core, Some(pre)),
			None => (text, None),
		};
		let mut parts = core.split('.').map(|p| p.parse::<u64>().ok());
		let core = [parts.next()??, parts.next()??, parts.next()??];
		parts.next().is_none().then_some(Self { core, pre })
	}
}

impl Ord for Version<'_> {
	fn cmp(&self, other: &Self) -> Ordering {
		self
			.core
			.cmp(&other.core)
			.then_with(|| match (self.pre, other.pre) {
				(None, None) => Ordering::Equal,
				(None, Some(_)) => Ordering::Greater,
				(Some(_), None) => Ordering::Less,
				(Some(a), Some(b)) => pre_cmp(a, b),
			})
	}
}

impl PartialOrd for Version<'_> {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		Some(self.cmp(other))
	}
}

/// Semantic versioning's pre-release order: identifier by identifier,
/// numbers below words and by value, a prefix before what extends it.
fn pre_cmp(a: &str, b: &str) -> Ordering {
	let (mut a, mut b) = (a.split('.'), b.split('.'));
	loop {
		match (a.next(), b.next()) {
			(None, None) => return Ordering::Equal,
			(None, Some(_)) => return Ordering::Less,
			(Some(_), None) => return Ordering::Greater,
			(Some(x), Some(y)) => {
				let order = match (x.parse::<u64>(), y.parse::<u64>()) {
					(Ok(x), Ok(y)) => x.cmp(&y),
					(Ok(_), Err(_)) => Ordering::Less,
					(Err(_), Ok(_)) => Ordering::Greater,
					(Err(_), Err(_)) => x.cmp(y),
				};
				if order != Ordering::Equal {
					return order;
				}
			},
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{releases, since};

	const LOG: &str = "# Tern changelog\n\nIntro.\n\n## 0.3.0\n\n### Features\n\n- C \
	                   feature.\n\n### Fixes\n\n- C fix.\n\n## 0.3.0-rc.1\n\n- RC note.\n\n## \
	                   0.2.1\n\n- B note\n  continued.\n\n## 0.2.0\n\n- A note.\n";

	#[test]
	fn takes_releases_above_seen_up_to_current_newest_first() {
		assert_eq!(
			since(LOG, "0.2.0", "0.3.0").as_deref(),
			Some(
				"# Tern v0.2.0 – v0.3.0\n\n- RC note.\n- B note\n  continued.\n\n## Features\n\n- C \
				 feature.\n\n## Fixes\n\n- C fix.\n"
			)
		);
	}

	#[test]
	fn areas_merge_across_releases_after_their_kinds_bullets() {
		let log = "## 0.3.0\n\n### Added\n\n#### omp\n\n- New omp.\n\n## 0.2.0\n\n### Added\n\n- \
		           Old.\n\n#### omp\n\n- Old omp.\n\n#### Windows\n\n- Old win.\n";
		assert_eq!(
			since(log, "0.1.0", "0.3.0").as_deref(),
			Some(
				"# Tern v0.1.0 – v0.3.0\n\n## Added\n\n- Old.\n\n### omp\n\n- New omp.\n- Old \
				 omp.\n\n### Windows\n\n- Old win.\n"
			)
		);
	}

	#[test]
	fn a_pre_release_sits_below_its_release() {
		let note = since(LOG, "0.3.0-rc.1", "0.3.0").expect("0.3.0 is above its rc");
		assert!(!note.contains("RC note") && note.contains("C fix"), "{note}");
		let note = since(LOG, "0.2.1", "0.3.0-rc.1").expect("the rc is above 0.2.1");
		assert!(note.contains("RC note") && !note.contains("C fix"), "{note}");
	}

	#[test]
	fn release_notes_list_every_release_up_to_current_newest_first() {
		let log = format!("# Tern changelog\n\nIntro.\n\n## Unreleased\n\n- Next.\n\n{LOG}");
		let older =
			"# Tern release notes\n\n## 0.2.1\n\n- B note\n  continued.\n\n## 0.2.0\n\n- A note.\n";
		assert_eq!(releases(&log, "0.2.1").as_deref(), Some(older));
		let all = releases(&log, "0.3.0").expect("every release");
		assert!(all.starts_with("# Tern release notes\n\n## 0.3.0\n\n### Features\n"), "{all}");
		assert!(!all.contains("Next.") && !all.contains("Intro."), "{all}");
		assert_eq!(releases(&log, "0.1.0"), None, "older than every release");
		assert_eq!(releases(&log, "dev"), None, "an unparsable version");
	}

	#[test]
	fn nothing_for_downgrades_unknown_ranges_or_garbage() {
		assert_eq!(since(LOG, "0.3.0", "0.2.0"), None, "a downgrade");
		assert_eq!(since(LOG, "0.3.0", "0.4.0"), None, "a build newer than its notes");
		assert_eq!(since(LOG, "dev", "0.3.0"), None, "an unparsable last version");
	}
}
