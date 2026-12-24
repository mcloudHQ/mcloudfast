//! What makes this build mcloudfast rather than Spotifast.
//!
//! mcloudfast is Spotifast with mcloud's look, and both may be installed on
//! one computer. Everything that would make the two meet (their folders, the
//! single-instance slot, the login item, the tray and media controls) takes
//! its name from here, so the rest of the code can stay as upstream has it.

use std::borrow::Cow;

/// The name people see.
pub const NAME: &str = "mcloudfast";

/// The name the system files the app under.
pub const SLUG: &str = "mcloudfast";

/// Where the source and the releases are.
pub const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

/// The name the translations say, which stay as upstream writes them.
const UPSTREAM: &str = "Spotifast";

/// `text` with this app's name where it says Spotifast's.
pub fn named(text: Cow<'static, str>) -> Cow<'static, str> {
    if text.contains(UPSTREAM) {
        Cow::Owned(text.replace(UPSTREAM, NAME))
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Locale, gettext, ngettext};

    #[test]
    fn translations_say_this_apps_name() {
        assert_eq!(
            gettext(Locale::English, "Spotifast is up to date"),
            "mcloudfast is up to date"
        );
        let turkish = gettext(Locale::Turkish, "Spotifast is up to date");
        assert!(turkish.contains(NAME), "{turkish}");
        assert!(!turkish.contains(UPSTREAM), "{turkish}");
    }

    #[test]
    fn other_text_is_left_alone() {
        assert!(matches!(
            gettext(Locale::English, "Liked Songs"),
            Cow::Borrowed("Liked Songs")
        ));
        assert_eq!(gettext(Locale::English, "Open Spotify"), "Open Spotify");
        assert_eq!(
            ngettext(Locale::English, "{} song", "{} songs", 2),
            "{} songs"
        );
    }
}
