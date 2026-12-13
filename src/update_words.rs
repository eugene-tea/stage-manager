//! The update alerts' words, in Stage Manager's own words. The crate `mac_app_updater` says
//! nothing to a person: what happened comes back as values (a [`Release`], a [`Refusal`], a
//! [`Failure`], a [`Note`]), and these pure functions turn them into the alerts' titles and
//! texts. Each text is the one the released 1.10.2 showed, byte for byte (the tests in
//! `self_update` hold them as literals): the offer of a new version, "up to date", why this
//! copy cannot replace itself, why a download or its proof failed, and the note the helper
//! left when an update did not go in. (The alert of a check that failed says nothing the
//! crate gave; its words stay in `ui::shell`.)
//!
//! What the crate gives for the log (a failure's `detail` and what it prints, a note's
//! `detail`) stays in the log, except where 1.10.2 showed the same words: the reason of a
//! failed download, and the reason in parentheses of a note.

use mac_app_updater::install::{Refusal, Rejection};
use mac_app_updater::release::{self, Release, Version};
use mac_app_updater::updater::{Cause, Failure, Left, Note};

/// What the offer says installing does, after "… you have X.", when this copy can replace
/// itself (Install and Relaunch).
pub const INSTALL_SENTENCE: &str = "Your windows come back first; then the new version opens in their place.";

/// The `detail` the crate (0.2) gives a disk image refused for its own signature. 1.10.2
/// said "the disk image is not signed by us: …" there, where a refused app says "its code
/// signature …"; the cause alone does not tell the two apart.
const DETAIL_DISK_IMAGE_SIGNATURE: &str = "the disk image's own signature";

/// The `detail` the crate (0.2) gives the copy put beside the installed app when it is
/// refused on its second check. 1.10.2 said "the copy did not verify: …" there.
const DETAIL_STAGED_COPY: &str = "the copy beside the installed app";

/// The offer of `release` to a person who has `current`: its title and text. `refusal` is
/// why this copy cannot replace itself (the offer is then Download), or `None` (Install and
/// Relaunch). The release notes' summary follows.
pub fn offer(release: &Release, current: &Version, refusal: Option<&Refusal>) -> (String, String) {
    let mut text = format!("Stage Manager {} is available — you have {current}.", release.version);
    let more = refusal.map_or_else(|| INSTALL_SENTENCE.to_string(), refusal_sentence);
    if !more.is_empty() {
        text.push(' ');
        text.push_str(&more);
    }
    let notes = release::notes_summary(&release.notes);
    if !notes.is_empty() {
        text.push_str("\n\n");
        text.push_str(&notes);
    }
    ("A new version of Stage Manager is available".to_string(), text)
}

/// The title and text when nothing is newer than `current`.
pub fn up_to_date(current: &Version) -> (String, String) {
    ("You’re up to date".to_string(), format!("Stage Manager {current} is the newest version available."))
}

/// Why this copy cannot replace itself, in one sentence: in the offer after "… you have X.",
/// and alone when a verified disk image opens for a manual install.
pub fn refusal_sentence(refusal: &Refusal) -> String {
    match refusal {
        Refusal::NotABundle | Refusal::NotDeveloperId | Refusal::NoOwnSignature(_) => {
            "This copy can't install updates itself; download the new version instead.".into()
        }
        Refusal::Translocated | Refusal::OnDiskImage => {
            "Move Stage Manager to your Applications folder so it can update itself; for now, download the new version.".into()
        }
        Refusal::NotWritable(dir) => format!(
            "Stage Manager can't replace itself in {} (no permission there), so the new version's disk image opens instead: drag Stage Manager to Applications.",
            dir.display()
        ),
    }
}

/// The alert's title when a verified disk image of `version` opens for a manual install
/// (its text is [`refusal_sentence`]).
pub fn manual_title(version: &Version) -> String {
    format!("Install Stage Manager {version} from the disk image")
}

/// What failed, as 1.10.2 said it before "Nothing was changed": a download, a disk image or
/// something on this Mac in the words the step gave (the `detail`), a refused update by
/// what it failed. Lower case, as 1.10.2's reasons were; [`failure_text`] makes it a
/// sentence.
pub fn failure_reason(failure: &Failure) -> String {
    match &failure.cause {
        Cause::Download | Cause::DiskImage | Cause::Local => failure.detail.clone(),
        Cause::Rejected(why) => match (why, failure.detail.as_str()) {
            (Rejection::Signature(e), DETAIL_DISK_IMAGE_SIGNATURE) => format!("the disk image is not signed by us: {e}"),
            (_, DETAIL_STAGED_COPY) => format!("the copy did not verify: {why}"),
            _ => why.to_string(),
        },
    }
}

/// The alert's title when the download or verification of `version` failed.
pub fn failure_title(version: &Version) -> String {
    format!("Stage Manager {version} couldn't be installed")
}

/// The alert's text when a download or verification failed: why, and that nothing changed
/// (`current` is still installed).
pub fn failure_text(failure: &Failure, current: &Version) -> String {
    let mut why = failure_reason(failure).trim().trim_end_matches('.').to_string();
    if let Some(first) = why.get(..1) {
        why = first.to_uppercase() + &why[1..];
    }
    format!("{why}. Nothing was changed: you still have Stage Manager {current}. You can download the new version from GitHub instead.")
}

/// The title of the alert for the helper's note.
pub const NOTE_TITLE: &str = "The update wasn't installed";

/// The helper's note as a person reads it at the next launch: the sentence 1.10.2's helper
/// wrote for the same outcome, the reason in parentheses. A note an earlier version's
/// helper wrote is its own sentence, shown whole.
pub fn note_text(note: &Note) -> String {
    let v = &note.version;
    let why = match note.detail.trim() {
        "" => String::new(),
        d => format!(" ({d})"),
    };
    match &note.left {
        Left::DidNotQuit { current } | Left::PutBack { current } => {
            format!("Stage Manager {v} could not be installed{why}, so you still have {current}.")
        }
        Left::NotAnswering { old } => format!(
            "Stage Manager {v} did not answer after it was installed{why} and would not quit, so it was left in place. The previous version is kept at {}. If something is wrong, quit it and download it again from GitHub.",
            old.display()
        ),
        Left::Unsure { old } => format!(
            "Stage Manager {v} may not have installed cleanly{why}. The previous version is kept at {}. If something is wrong, download it again from GitHub.",
            old.display()
        ),
        Left::Stranded { old, target } => format!(
            "Stage Manager {v} could not be installed{why}, and the previous version could not be put back: it is at {}. Move it to {}, or download Stage Manager again from GitHub.",
            old.display(),
            target.display()
        ),
        Left::Earlier(text) => text.clone(),
    }
}

/// How the helper left things, in a word for the log.
pub fn left_name(left: &Left) -> &'static str {
    match left {
        Left::DidNotQuit { .. } => "did-not-quit",
        Left::PutBack { .. } => "put-back",
        Left::NotAnswering { .. } => "not-answering",
        Left::Unsure { .. } => "unsure",
        Left::Stranded { .. } => "stranded",
        Left::Earlier(_) => "earlier",
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s).expect("version")
    }

    fn failure(cause: Cause, detail: &str) -> Failure {
        Failure { cause, detail: detail.into() }
    }

    /// A release without notes: the offer is the sentence alone.
    #[test]
    fn an_offer_without_notes_ends_with_its_sentence() {
        let r = release::parse_release(r#"{"tag_name":"v1.1.0"}"#).expect("parses");
        let (_, text) = offer(&r, &v("1.0.0"), None);
        assert_eq!(text, "Stage Manager 1.1.0 is available — you have 1.0.0. Your windows come back first; then the new version opens in their place.");
    }

    /// Every cause of a failed preparation and the reason 1.10.2 gave for it.
    #[test]
    fn each_failure_says_what_1_10_2_said() {
        let said = |cause: Cause, detail: &str| failure_reason(&failure(cause, detail));
        // What 1.10.2 passed on as it came: a download, a disk image, this Mac.
        assert_eq!(said(Cause::Download, "GitHub answered HTTP 503"), "GitHub answered HTTP 503");
        assert_eq!(said(Cause::DiskImage, "the disk image has no Stage Manager.app"), "the disk image has no Stage Manager.app");
        assert_eq!(said(Cause::Local, "no folder for the copy"), "no folder for the copy");
        // The app on the disk image, refused: what it failed.
        assert_eq!(said(Cause::Rejected(Rejection::NotNewer("1.0.0".into())), ""), "its version 1.0.0 is not newer than this one");
        assert_eq!(said(Cause::Rejected(Rejection::Signature("invalid".into())), ""), "its code signature is not valid or not ours: invalid");
        // The disk image's own signature, and the copy beside the app checked again.
        assert_eq!(
            said(Cause::Rejected(Rejection::Signature("code object is not signed at all".into())), DETAIL_DISK_IMAGE_SIGNATURE),
            "the disk image is not signed by us: code object is not signed at all"
        );
        assert_eq!(
            said(Cause::Rejected(Rejection::NotNotarized(Some("Notarized Developer ID".into()))), DETAIL_STAGED_COPY),
            "the copy did not verify: Gatekeeper did not accept it as notarized (Some(\"Notarized Developer ID\"))"
        );
        // A detail not known here: what the update failed, as for the app on the disk image.
        assert_eq!(said(Cause::Rejected(Rejection::NoVersion), "something new"), "it has no version");
    }

    #[test]
    fn a_note_without_a_detail_has_no_empty_parentheses() {
        let note = Note { version: "1.2.0".into(), left: Left::PutBack { current: "1.1.0".into() }, detail: " ".into() };
        assert_eq!(note_text(&note), "Stage Manager 1.2.0 could not be installed, so you still have 1.1.0.");
    }

    #[test]
    fn each_way_the_helper_left_things_has_its_word_for_the_log() {
        let old = PathBuf::from("/a");
        let names: Vec<&str> = [
            Left::DidNotQuit { current: String::new() },
            Left::PutBack { current: String::new() },
            Left::NotAnswering { old: old.clone() },
            Left::Unsure { old: old.clone() },
            Left::Stranded { old: old.clone(), target: old },
            Left::Earlier(String::new()),
        ]
        .iter()
        .map(left_name)
        .collect();
        assert_eq!(names, ["did-not-quit", "put-back", "not-answering", "unsure", "stranded", "earlier"]);
    }
}
