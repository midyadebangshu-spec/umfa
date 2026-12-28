//! Where an app comes from. Only Flathub is built; the rest are listed, in the
//! order they will arrive, so that screens and rows already carry the source.
//! The table in docs/STORE.md is the plan.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Source {
    #[default]
    Flathub,
    Debian,
    File,
    GitHub,
    Repository,
    Snap,
}

impl Source {
    /// The name shown on an app's page
    pub fn name(self) -> &'static str {
        match self {
            Source::Flathub => "Flathub",
            Source::Debian => "Debian",
            Source::File => "A file on this computer",
            Source::GitHub => "GitHub",
            Source::Repository => "Added repository",
            Source::Snap => "Snap Store",
        }
    }

    /// The one quiet line by the Install button. Empty when there is nothing to say.
    pub fn note(self) -> &'static str {
        match self {
            Source::Flathub => "",
            Source::Debian => "From Debian's own collection.",
            Source::Snap => "From the Snap Store, run by Canonical.",
            Source::File => "This file didn't come from a store, so nobody here has checked it. Install it if you trust where you got it.",
            Source::GitHub => "Comes straight from the project's GitHub page. Install it if you know the project.",
            Source::Repository => "This source will be able to install software and updates on this computer. Add it if you trust who runs it.",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Source::{self, *};

    #[test]
    fn only_flathub_needs_no_note() {
        assert_eq!(Source::default(), Flathub);
        assert!(Flathub.note().is_empty());
        for other in [Debian, File, GitHub, Repository, Snap] {
            assert!(!other.note().is_empty() && !other.name().is_empty(), "{other:?}");
        }
    }
}
