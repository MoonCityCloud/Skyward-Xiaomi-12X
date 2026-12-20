//! Letting a key into a filesystem, so the files it was used on can be
//! read. The kernel keeps the key for the filesystem, not for any one
//! file, and names it by a hash it works out itself.

use anyhow::{bail, Context, Result};
use std::path::Path;

/// How long the name the kernel gives a key is.
pub const NAME_BYTES: usize = 16;

/// Size of an `fscrypt_policy_v2` payload returned by `FS_IOC_GET_ENCRYPTION_POLICY_EX`.
const POLICY_BYTES: usize = 24;

/// Which flag slot in `fscrypt_add_key_arg` asks for hardware-wrapped key
/// derivation. Android/Qualcomm `vold` uses legacy `__flags` (offset 76) for
/// `wrappedkey_v0`, whereas upstream Linux uses `flags` (offset 48) and derives a
/// different key identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WrappedFlag {
    None,
    Compat,
    Upstream,
}

/// Build the `fscrypt_add_key_arg` buffer passed to `FS_IOC_ADD_ENCRYPTION_KEY`.
fn build_add_key_arg(raw: &[u8], wrapped: WrappedFlag) -> Vec<u8> {
    const HEADER_BYTES: usize = 80;
    const BY_IDENTIFIER: u32 = 2;
    const HARDWARE_WRAPPED: u32 = 1;

    let mut arg = vec![0u8; HEADER_BYTES + raw.len()];
    arg[0..4].copy_from_slice(&BY_IDENTIFIER.to_ne_bytes());
    arg[40..44].copy_from_slice(&(raw.len() as u32).to_ne_bytes());
    match wrapped {
        WrappedFlag::None => {}
        WrappedFlag::Compat => arg[76..80].copy_from_slice(&HARDWARE_WRAPPED.to_ne_bytes()),
        WrappedFlag::Upstream => arg[48..52].copy_from_slice(&HARDWARE_WRAPPED.to_ne_bytes()),
    }
    arg[HEADER_BYTES..].copy_from_slice(raw);
    arg
}

#[cfg(target_os = "android")]
fn add_key_with(mount: &Path, raw: &[u8], wrapped: WrappedFlag) -> Result<[u8; NAME_BYTES]> {
    use std::os::fd::AsRawFd;
    const ADD_KEY: u32 = 0xc050_6617;

    let mut arg = build_add_key_arg(raw, wrapped);
    let dir = std::fs::File::open(mount).with_context(|| format!("open {}", mount.display()))?;
    if unsafe { libc::ioctl(dir.as_raw_fd(), ADD_KEY as libc::Ioctl, arg.as_mut_ptr()) } != 0 {
        return Err(std::io::Error::last_os_error()).with_context(|| format!("let a key into {}", mount.display()));
    }
    let mut name = [0u8; NAME_BYTES];
    name.copy_from_slice(&arg[8..8 + NAME_BYTES]);
    Ok(name)
}

/// Remove the key named `name` from the filesystem mounted at `mount`.
#[cfg(target_os = "android")]
pub fn remove_key(mount: &Path, name: &[u8; NAME_BYTES]) -> Result<()> {
    use std::os::fd::AsRawFd;
    const REMOVE_KEY: u32 = 0xc040_6618;
    const BY_IDENTIFIER: u32 = 2;

    let mut arg = [0u8; 64];
    arg[..4].copy_from_slice(&BY_IDENTIFIER.to_ne_bytes());
    arg[8..8 + NAME_BYTES].copy_from_slice(name);
    let dir = std::fs::File::open(mount).with_context(|| format!("open {}", mount.display()))?;
    if unsafe { libc::ioctl(dir.as_raw_fd(), REMOVE_KEY as libc::Ioctl, arg.as_mut_ptr()) } != 0 {
        return Err(std::io::Error::last_os_error()).with_context(|| format!("remove a key from {}", mount.display()));
    }
    Ok(())
}

/// Let `raw` into the filesystem mounted at `mount`, and give the name the
/// kernel knows it by. Every file whose directory names that key can be
/// read from then on.
#[cfg(target_os = "android")]
pub fn add_key(mount: &Path, raw: &[u8], wrapped: bool) -> Result<[u8; NAME_BYTES]> {
    add_key_matching(mount, raw, wrapped, None)
}

/// Let `raw` into `mount`, falling back from the Android compat wrapped-key
/// flag (`__flags`) to the upstream Linux flag (`flags`) when `expected` is
/// known and the derived key identifier differs (or if compat fails).
#[cfg(target_os = "android")]
pub fn add_key_matching(
    mount: &Path,
    raw: &[u8],
    wrapped: bool,
    expected: Option<&[u8; NAME_BYTES]>,
) -> Result<[u8; NAME_BYTES]> {
    if !wrapped {
        return add_key_with(mount, raw, WrappedFlag::None);
    }
    match add_key_with(mount, raw, WrappedFlag::Compat) {
        Ok(name) => {
            if expected.is_some_and(|wanted| wanted != &name) {
                let _ = remove_key(mount, &name);
                return add_key_with(mount, raw, WrappedFlag::Upstream);
            }
            Ok(name)
        }
        Err(first_err) => add_key_with(mount, raw, WrappedFlag::Upstream).map_err(|_| first_err),
    }
}

/// Extract the v2 key identifier from an `fscrypt_get_policy_ex_arg` buffer,
/// or `Ok(None)` when the folder uses a v1 descriptor policy.
fn parse_policy_v2_identifier(policy: &[u8], dir: &Path) -> Result<Option<[u8; NAME_BYTES]>> {
    match policy[8] {
        0 => Ok(None),
        2 => {
            let mut id = [0u8; NAME_BYTES];
            id.copy_from_slice(&policy[16..16 + NAME_BYTES]);
            Ok(Some(id))
        }
        other => bail!("{} is encrypted under a policy of version {other}, which is not known here", dir.display()),
    }
}

/// Read raw `fscrypt_get_policy_ex_arg` bytes for `dir`, or `Ok(None)` if `dir`
/// does not exist or has no encryption policy.
#[cfg(target_os = "android")]
fn read_policy(dir: &Path) -> Result<Option<[u8; 8 + POLICY_BYTES]>> {
    use std::io::ErrorKind;
    use std::os::fd::AsRawFd;
    const GET_POLICY: u32 = 0xc009_6616;

    let folder = match std::fs::File::open(dir) {
        Ok(f) => f,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).with_context(|| format!("open {}", dir.display())),
    };
    let mut policy = [0u8; 8 + POLICY_BYTES];
    policy[..8].copy_from_slice(&(POLICY_BYTES as u64).to_ne_bytes());
    if unsafe { libc::ioctl(folder.as_raw_fd(), GET_POLICY as libc::Ioctl, policy.as_mut_ptr()) } != 0 {
        let e = std::io::Error::last_os_error();
        if matches!(e.raw_os_error(), Some(libc::ENODATA | libc::EOPNOTSUPP)) {
            return Ok(None);
        }
        return Err(e).with_context(|| format!("read how {} is encrypted", dir.display()));
    }
    Ok(Some(policy))
}

/// Return the v2 key identifier recorded on `dir`'s fscrypt policy, if any.
#[cfg(target_os = "android")]
pub fn policy_identifier(dir: &Path) -> Result<Option<[u8; NAME_BYTES]>> {
    let Some(policy) = read_policy(dir)? else {
        return Ok(None);
    };
    parse_policy_v2_identifier(&policy, dir)
}

/// Whether the names and contents under `dir` read as they are: it is not
/// encrypted, or the key it is encrypted with is in the kernel. A user's
/// own files read only once that user's key is let in.
#[cfg(target_os = "android")]
pub fn unlocked(dir: &Path) -> Result<bool> {
    use std::os::fd::AsRawFd;
    const GET_KEY_STATUS: u32 = 0xc080_661a;
    /// How the first kind of policy names its key, and how the second does.
    const BY_DESCRIPTOR: u32 = 1;
    const BY_IDENTIFIER: u32 = 2;
    const PRESENT: u32 = 2;

    let Some(policy) = read_policy(dir)? else {
        // Not encrypted, missing, or filesystem does not support fscrypt.
        return Ok(true);
    };
    let mut status = [0u8; 128];
    match parse_policy_v2_identifier(&policy, dir)? {
        None => {
            status[..4].copy_from_slice(&BY_DESCRIPTOR.to_ne_bytes());
            status[8..16].copy_from_slice(&policy[12..20]);
        }
        Some(id) => {
            status[..4].copy_from_slice(&BY_IDENTIFIER.to_ne_bytes());
            status[8..8 + NAME_BYTES].copy_from_slice(&id);
        }
    }
    let folder = std::fs::File::open(dir).with_context(|| format!("open {}", dir.display()))?;
    if unsafe { libc::ioctl(folder.as_raw_fd(), GET_KEY_STATUS as libc::Ioctl, status.as_mut_ptr()) } != 0 {
        return Err(std::io::Error::last_os_error()).with_context(|| format!("ask whether the key for {} is in", dir.display()));
    }
    Ok(u32::from_ne_bytes(status[64..68].try_into().expect("four bytes")) == PRESENT)
}

/// Whether what a phone says about how it encrypts its files means the
/// keys are ones only the storage hardware can unwrap.
pub fn hardware_wrapped(mode: &str) -> bool {
    mode.split(['+', ':']).any(|part| part == "wrappedkey_v0")
}

/// Read the name the phone recorded for a key it let in, to check against
/// the name the kernel works out now.
pub fn recorded_name(path: &Path) -> Result<[u8; NAME_BYTES]> {
    let raw = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    match <[u8; NAME_BYTES]>::try_from(&raw[..]) {
        Ok(name) => Ok(name),
        Err(_) => bail!("{} holds {} bytes, and a key's name is {NAME_BYTES}", path.display(), raw.len()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_phone_says_whether_the_hardware_holds_the_keys() {
        assert!(hardware_wrapped("aes-256-xts:aes-256-cts:v2+inlinecrypt_optimized+wrappedkey_v0"));
        assert!(!hardware_wrapped("aes-256-xts:aes-256-cts:v2"));
        assert!(!hardware_wrapped("aes-256-xts:aes-256-cts:v2+wrappedkey_v1"));
    }

    #[test]
    fn a_name_is_read_back_only_at_its_own_length() {
        let dir = std::env::temp_dir().join(format!("skyward-fscrypt-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let good = dir.join("ref");
        std::fs::write(&good, [7u8; NAME_BYTES]).unwrap();
        assert_eq!(recorded_name(&good).unwrap(), [7u8; NAME_BYTES]);
        let short = dir.join("short");
        std::fs::write(&short, [7u8; 8]).unwrap();
        assert!(recorded_name(&short).is_err());
    }

    #[test]
    fn add_key_arg_places_wrapped_flag_at_expected_offset() {
        let raw = [0x5Au8; 32];
        let plain = build_add_key_arg(&raw, WrappedFlag::None);
        assert_eq!(&plain[48..52], &[0, 0, 0, 0]);
        assert_eq!(&plain[76..80], &[0, 0, 0, 0]);
        assert_eq!(&plain[80..], &raw);

        let compat = build_add_key_arg(&raw, WrappedFlag::Compat);
        assert_eq!(&compat[48..52], &[0, 0, 0, 0]);
        assert_eq!(u32::from_ne_bytes(compat[76..80].try_into().unwrap()), 1);

        let upstream = build_add_key_arg(&raw, WrappedFlag::Upstream);
        assert_eq!(u32::from_ne_bytes(upstream[48..52].try_into().unwrap()), 1);
        assert_eq!(&upstream[76..80], &[0, 0, 0, 0]);
    }

    #[test]
    fn policy_identifier_reads_v2_and_skips_v1() {
        let mut policy = [0u8; 8 + POLICY_BYTES];
        policy[8] = 0;
        assert_eq!(parse_policy_v2_identifier(&policy, Path::new("/data")).unwrap(), None);

        policy[8] = 2;
        policy[16..32].copy_from_slice(&[0x3Cu8; NAME_BYTES]);
        assert_eq!(parse_policy_v2_identifier(&policy, Path::new("/data")).unwrap(), Some([0x3Cu8; NAME_BYTES]));

        policy[8] = 9;
        assert!(parse_policy_v2_identifier(&policy, Path::new("/data")).is_err());
    }
}
