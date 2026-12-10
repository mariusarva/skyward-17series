//! Picking which blob the phone keeps a user's secret behind, and the handle
//! of its sibling.
//!
//! A phone writes one blob per token some part of it was given to reach a
//! user's secret with, so a user may have more than one: Android keeps a pair
//! whose handles differ by one, one bound to the weaver and one bound to plain
//! bytes; HyperOS keeps a second one for a while after the owner changes the
//! screen lock with a fingerprint enrolled. Which of them the user's current
//! credential opens is the phone's own business and it writes that down; this
//! reads it rather than guesses.

use anyhow::{bail, Context, Result};
use std::path::Path;

/// How many hex digits the phone writes a handle with.
const HANDLE_DIGITS: usize = 16;

/// The handle next to `id` by `step`, in the form the phone names blobs with.
///
/// Handles are `u64` written as hex, so a handle with its top bit set carries
/// no negative reading: `from_str_radix` into `i64` would overflow and the
/// sibling would never be found (2026-12-01, a six-digit PIN drew such a
/// handle).
pub fn sibling(id: &str, step: i64) -> Option<String> {
    let number = u64::from_str_radix(id, 16).ok()?;
    Some(format!("{:0width$x}", number.wrapping_add_signed(step), width = HANDLE_DIGITS))
}

/// Whether a blob bound to plain bytes has both of what it needs beside it:
/// the bytes the secret is bound to, and what the phone recorded about the
/// screen lock.
fn keeps_bytes(dir: &Path, id: &str) -> bool {
    dir.join(format!("{id}.secdis")).is_file() && dir.join(format!("{id}.pwd")).is_file()
}

/// Whether a blob is bound to a weaver slot, which the recovery reaches only
/// through the phone's own weaver.
fn keeps_a_slot(dir: &Path, id: &str) -> bool {
    dir.join(format!("{id}.weaver")).is_file()
}

/// Which blob a user's credential opens, out of `ids` in `dir`: the one the
/// phone records, else the only one there, else the one bound to plain bytes
/// (with `weaver_first` saying whether a weaver-bound blob is preferred when
/// the phone has a weaver the recovery can drive).
///
/// A recorded blob that is not among the ones in `dir` is an error rather than
/// a guess: the phone would name a blob that is not there.
pub fn choose(dir: &Path, ids: &[String], recorded: Option<&str>, weaver_first: bool) -> Result<String> {
    if let Some(recorded) = recorded {
        if !ids.iter().any(|id| id == recorded) {
            bail!(
                "{} holds {} of the user's blobs, and the phone records the one their credential opens as {recorded}, which is not among them",
                dir.display(),
                ids.len()
            );
        }
        return Ok(recorded.to_string());
    }
    match ids {
        [only] => return Ok(only.clone()),
        [] => bail!("{} holds none of the user's blobs", dir.display()),
        _ => {}
    }
    // No record: the phone keeps a pair whose handles differ by one, and only
    // the one bound to plain bytes is beyond doubt the user's when the weaver
    // cannot be driven. Look at the recorded one's neighbours either way.
    let by_bytes = |id: &String| keeps_bytes(dir, id);
    let by_slot = |id: &String| keeps_a_slot(dir, id);
    let picked = match weaver_first {
        true => ids.iter().find(|id| by_slot(id)).or_else(|| ids.iter().find(|id| by_bytes(id))),
        false => ids.iter().find(|id| by_bytes(id)).or_else(|| ids.iter().find(|id| by_slot(id))),
    };
    match picked {
        Some(id) => Ok(id.clone()),
        None => Err(anyhow::anyhow!(
            "{} holds {} of the user's blobs and none of them is bound to bytes the recovery can reach",
            dir.display(),
            ids.len()
        ))
        .with_context(|| format!("pick a blob for the user in {}", dir.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_handle_steps_the_way_the_phone_names_them() {
        assert_eq!(sibling("60d89a53c11d1db6", 1).as_deref(), Some("60d89a53c11d1db7"));
        assert_eq!(sibling("60d89a53c11d1db7", -1).as_deref(), Some("60d89a53c11d1db6"));
        // A handle with its top bit set still steps: `i64` would overflow here.
        assert_eq!(sibling("de66358d00000001", 1).as_deref(), Some("de66358d00000002"));
        assert_eq!(sibling("de66358d00000000", -1).as_deref(), Some("de66358cffffffff"));
        assert_eq!(sibling("not hex at all", 1), None);
    }

    #[test]
    fn the_recorded_blob_is_the_one_taken() {
        let dir = std::env::temp_dir().join(format!("skyward-blobs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ids = vec!["aa".to_string(), "ab".to_string()];
        assert_eq!(choose(&dir, &ids, Some("ab"), false).unwrap(), "ab");
        assert!(choose(&dir, &ids, Some("ac"), false).is_err(), "a recorded blob that is not there is an error");
        assert_eq!(choose(&dir, &["only".to_string()], None, false).unwrap(), "only");
        assert!(choose(&dir, &[], None, false).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
