//! This device's own SSH key.
//!
//! How a client without `ssh-agent` or `~/.ssh`
//! (iOS) proves who it is to `tern remote serve`. The key is Ed25519,
//! generated on first use and kept in the app's secure store (the Keychain)
//! as OpenSSH PEM; its public half goes into the host's `authorized_keys`
//! (the Add remote host dialog shows it, and [`publish`] writes it next to
//! the settings).

use std::{io, path::Path};

use stencil_secrets::Secrets;
use stencil_sshkey::{self as sshkey, PrivateKey};

/// The secure-store account holding the key.
pub const ACCOUNT: &str = "device-key";

/// The public key's file name in the settings directory ([`publish`]).
pub const PUBLIC_FILE: &str = "device.pub";

/// This device's key in `secrets`, generated and stored on first use.
///
/// # Errors
/// When the store cannot be read or written, or holds a key that does not
/// parse.
pub fn key(secrets: &Secrets) -> io::Result<PrivateKey> {
	let _span = tracing::debug_span!("device_key").entered();
	if let Some(key) = stored(secrets)? {
		return Ok(key);
	}
	let key = PrivateKey::ed25519(&format!("tern@{}", crate::daemon::identity::hostname()))?;
	store(secrets, &key)?;
	Ok(key)
}

/// This device's key in `secrets` if one was made; nothing is generated.
///
/// # Errors
/// When the store cannot be read or holds a key that does not parse.
pub fn stored(secrets: &Secrets) -> io::Result<Option<PrivateKey>> {
	secrets
		.get(ACCOUNT)
		.map_err(io::Error::other)?
		.map(|pem| Ok(PrivateKey::from_openssh(&String::from_utf8_lossy(pem.as_ref()))?))
		.transpose()
}

/// What a failed [`key`] tells the user.
///
/// The store's error, and where to run instead when the store holds the key
/// but is locked here (a Mac's login keychain stays locked to an SSH
/// session, which cannot unlock it).
pub fn unavailable(error: &io::Error) -> String {
	let locked = error
		.get_ref()
		.and_then(|e| e.downcast_ref::<stencil_window::HostError>())
		.is_some_and(|e| matches!(e, stencil_window::HostError::Locked(_)));
	if locked {
		stencil_i18n::tr!(
			"cli.device.this_device_s_key_is_in_a",
			error = stencil_i18n::Arg::display(&error),
		)
	} else {
		stencil_i18n::tr!(
			"cli.device.this_device_s_key_is_unavailable",
			error = stencil_i18n::Arg::display(&error),
		)
	}
}

/// Makes the unencrypted OpenSSH private key at `path` this device's key
/// (automation: a key whose public half a test host already trusts).
///
/// # Errors
/// When the file cannot be read, is encrypted, or the store refuses it.
pub fn import(secrets: &Secrets, path: &Path) -> io::Result<PrivateKey> {
	let _span = tracing::debug_span!("device_key_import", path = %path.display()).entered();
	let failed =
		|what: &dyn std::fmt::Display| io::Error::other(format!("{}: {what}", path.display()));
	let text = std::fs::read_to_string(path).map_err(|e| failed(&e))?;
	let key = PrivateKey::from_openssh(&text).map_err(|e| match e {
		sshkey::Error::Encrypted => io::Error::other(stencil_i18n::tr!(
			"cli.device.is_encrypted",
			value_1 = stencil_i18n::Arg::display(&(path.display())),
		)),
		e => failed(&e),
	})?;
	store(secrets, &key)?;
	Ok(key)
}

/// `key`'s public half as an `authorized_keys` line.
pub fn public_line(key: &PrivateKey) -> String {
	key.public().to_openssh()
}

/// Writes `key`'s public half to [`PUBLIC_FILE`] in `dir`.
///
/// # Errors
/// When the file cannot be written.
pub fn publish(key: &PrivateKey, dir: &Path) -> io::Result<()> {
	std::fs::create_dir_all(dir)?;
	std::fs::write(dir.join(PUBLIC_FILE), format!("{}\n", public_line(key)))
}

/// Stores `key` as this device's key.
fn store(secrets: &Secrets, key: &PrivateKey) -> io::Result<()> {
	secrets
		.set(ACCOUNT, key.to_openssh().as_bytes())
		.map_err(io::Error::other)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_key_is_made_once_and_an_imported_one_replaces_it() {
		let secrets = stencil_secrets::secrets();
		let first = key(&secrets).expect("generate");
		assert_eq!(public_line(&key(&secrets).expect("reload")), public_line(&first));
		let dir = std::env::temp_dir().join(format!("tern-device-{}", std::process::id()));
		std::fs::create_dir_all(&dir).expect("dir");
		let file = dir.join("id_ed25519");
		let other = PrivateKey::ed25519("other").expect("key");
		std::fs::write(&file, other.to_openssh()).expect("write");
		import(&secrets, &file).expect("import");
		assert_eq!(public_line(&key(&secrets).expect("reload")), public_line(&other));
		publish(&other, &dir).expect("publish");
		let published = std::fs::read_to_string(dir.join(PUBLIC_FILE)).expect("read");
		assert_eq!(published.trim(), public_line(&other));
		let _ = std::fs::remove_dir_all(&dir);
	}
}
