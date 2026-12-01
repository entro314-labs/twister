//! The networks Twister frames, and everything the rest of the app has to
//! know to tell one from another: where a tab may go, what a handle and an
//! id look like there, which of the six destinations exist, what the
//! composer allows, and which operations Twister is willing to run.
//!
//! Each network is treated on its own terms. X gets everything. Bluesky's
//! web app is a single-page React app with stable test ids, so it gets the
//! operations too, with lower caps. Threads and Instagram are Meta's web
//! stack — generated class names and aggressive automation detection — so
//! Twister only watches those: capture, scan and downloads, and refuses to
//! follow, delete or post on them. Adding a network is a variant here, its
//! site scripts under `site/<slug>/`, and its row in the renderer's table.

use serde::{Deserialize, Serialize};

use crate::error::{AppError, Result};
use crate::site::{Destination, Section};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default,
)]
#[serde(rename_all = "lowercase")]
pub enum Network {
    #[default]
    X,
    Bluesky,
    Threads,
    Instagram,
}

pub const ALL: &[Network] = &[
    Network::X,
    Network::Bluesky,
    Network::Threads,
    Network::Instagram,
];

/// What the store holds when a row predates networks.
pub const DEFAULT_SLUG: &str = "x";

impl Network {
    pub fn slug(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Bluesky => "bluesky",
            Self::Threads => "threads",
            Self::Instagram => "instagram",
        }
    }

    pub fn parse(slug: &str) -> Option<Self> {
        ALL.iter().copied().find(|n| n.slug() == slug)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::X => "X",
            Self::Bluesky => "Bluesky",
            Self::Threads => "Threads",
            Self::Instagram => "Instagram",
        }
    }

    /// The page origin, with no trailing slash. Paths are appended to it.
    pub fn origin(self) -> &'static str {
        match self {
            Self::X => "https://x.com",
            Self::Bluesky => "https://bsky.app",
            Self::Threads => "https://www.threads.com",
            Self::Instagram => "https://www.instagram.com",
        }
    }

    pub fn home(self) -> String {
        format!("{}{}", self.origin(), self.home_path())
    }

    fn home_path(self) -> &'static str {
        match self {
            Self::X => "/home",
            Self::Bluesky | Self::Threads | Self::Instagram => "/",
        }
    }

    /// Exact hosts a tab may open on. The first is the canonical one.
    pub fn tab_hosts(self) -> &'static [&'static str] {
        match self {
            Self::X => &["x.com", "twitter.com", "www.x.com"],
            Self::Bluesky => &["bsky.app"],
            Self::Threads => &[
                "www.threads.com",
                "threads.com",
                "www.threads.net",
                "threads.net",
            ],
            Self::Instagram => &["www.instagram.com", "instagram.com"],
        }
    }

    /// Hosts a navigation may go to inside one of this network's tabs, matched
    /// as suffixes. `on_navigation` fires for iframes as well as the main
    /// frame, so the sign-in providers each site embeds are here too —
    /// denying them would blank the buttons on the login page.
    fn allowed_hosts(self) -> &'static [&'static str] {
        match self {
            Self::X => &[
                "x.com",
                "twitter.com",
                "twimg.com",
                "t.co",
                "accounts.google.com",
                "appleid.apple.com",
            ],
            // A user's own PDS answers XHR, not navigations; the hosts that
            // a page load can land on are the app, Bluesky's own PDS
            // domains, and the CDNs.
            Self::Bluesky => &["bsky.app", "bsky.social", "bsky.network", "bsky.team"],
            // Threads signs in through Instagram, which signs in through
            // Facebook, and threads.net still redirects to threads.com.
            Self::Threads => &[
                "threads.com",
                "threads.net",
                "instagram.com",
                "facebook.com",
                "cdninstagram.com",
                "fbcdn.net",
            ],
            Self::Instagram => &[
                "instagram.com",
                "facebook.com",
                "cdninstagram.com",
                "fbcdn.net",
                "accounts.google.com",
            ],
        }
    }

    pub fn allows_host(self, host: &str) -> bool {
        self.allowed_hosts()
            .iter()
            .any(|allowed| host == *allowed || host.ends_with(&format!(".{allowed}")))
    }

    /// Where a photo or video may be fetched from: the network's own CDN.
    pub fn media_host_ok(self, host: &str) -> bool {
        let hosts: &[&str] = match self {
            Self::X => &["twimg.com"],
            Self::Bluesky => &["cdn.bsky.app", "video.bsky.app"],
            Self::Threads | Self::Instagram => &["cdninstagram.com", "fbcdn.net"],
        };
        hosts
            .iter()
            .any(|allowed| host == *allowed || host.ends_with(&format!(".{allowed}")))
    }

    /// What a handle looks like here. Anything else from the page is
    /// discarded — the page is not trusted.
    pub fn valid_handle(self, handle: &str) -> bool {
        match self {
            // 1–15 word characters.
            Self::X => {
                !handle.is_empty()
                    && handle.len() <= 15
                    && handle
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_')
            }
            // A domain name: labels of letters, digits and hyphens, at least
            // two of them, none empty, none starting or ending in a hyphen.
            // `handle.invalid` is what Bluesky shows for one that no longer
            // resolves: no profile lives there.
            Self::Bluesky => {
                handle != "handle.invalid"
                    && handle.len() <= 253
                    && handle.contains('.')
                    && handle.split('.').all(|label| {
                        !label.is_empty()
                            && label.len() <= 63
                            && !label.starts_with('-')
                            && !label.ends_with('-')
                            && label
                                .bytes()
                                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
                    })
            }
            // Instagram's rule, which Threads shares: up to 30 of letters,
            // digits, periods and underscores.
            Self::Threads | Self::Instagram => {
                !handle.is_empty()
                    && handle.len() <= 30
                    && handle
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.')
            }
        }
    }

    /// What a person's or a post's id looks like here.
    pub fn valid_id(self, id: &str) -> bool {
        match self {
            // Snowflakes and Meta's pks: digits.
            Self::X | Self::Threads | Self::Instagram => {
                !id.is_empty() && id.len() <= 25 && id.bytes().all(|b| b.is_ascii_digit())
            }
            // A DID (`did:plc:…`, `did:web:…`) for a person, an at-URI
            // (`at://did:…/app.bsky.feed.post/rkey`) for a post.
            Self::Bluesky => {
                id.len() <= 256
                    && (id.starts_with("did:") || id.starts_with("at://did:"))
                    && id.bytes().all(|b| {
                        b.is_ascii_alphanumeric() || matches!(b, b':' | b'.' | b'/' | b'_' | b'-')
                    })
            }
        }
    }

    /// The short id a URL carries when it is not the id itself: Meta's
    /// shortcode. X and Bluesky need none.
    pub fn valid_slug(self, slug: &str) -> bool {
        match self {
            Self::X | Self::Bluesky => slug.is_empty(),
            Self::Threads | Self::Instagram => {
                slug.len() <= 40
                    && slug
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
            }
        }
    }

    pub fn profile_url(self, handle: &str) -> String {
        format!("{}{}", self.origin(), self.profile_path(handle))
    }

    fn profile_path(self, handle: &str) -> String {
        match self {
            Self::X => format!("/{handle}"),
            Self::Bluesky => format!("/profile/{handle}"),
            Self::Threads => format!("/@{handle}"),
            Self::Instagram => format!("/{handle}/"),
        }
    }

    pub fn post_url(self, handle: &str, id: &str, slug: &str) -> String {
        match self {
            Self::X => format!("https://x.com/{handle}/status/{id}"),
            Self::Bluesky => {
                let rkey = id.rsplit('/').next().unwrap_or(id);
                format!("https://bsky.app/profile/{handle}/post/{rkey}")
            }
            Self::Threads => format!("https://www.threads.com/@{handle}/post/{slug}"),
            Self::Instagram => format!("https://www.instagram.com/p/{slug}/"),
        }
    }

    /// The composer's limit and how it counts, or `None` where Twister does
    /// not post: Meta's composers are modals in a stack Twister does not
    /// drive.
    pub fn compose_limit(self) -> Option<usize> {
        match self {
            Self::X => Some(280),
            Self::Bluesky => Some(300),
            Self::Threads | Self::Instagram => None,
        }
    }

    /// The byte ceiling a post has besides its count: Bluesky's record holds
    /// 3000 bytes of text, which 300 long emoji can pass.
    pub fn max_part_bytes(self) -> Option<usize> {
        match self {
            Self::Bluesky => Some(3000),
            Self::X | Self::Threads | Self::Instagram => None,
        }
    }

    /// How many posts one compose may carry, or `None` where Twister does not
    /// post. Bluesky's composer is driven one post at a time: a thread there
    /// needs its add-post control, which Twister does not click.
    pub fn max_parts(self) -> Option<usize> {
        match self {
            Self::X => Some(25),
            Self::Bluesky => Some(1),
            Self::Threads | Self::Instagram => None,
        }
    }

    /// Which operations run here. Scan is capture with scrolling and is
    /// always fine; the rest click the site's own buttons on the user's
    /// behalf, which Meta's detection treats as a reason to lock an
    /// account.
    pub fn supports(self, kind: &str) -> bool {
        match self {
            Self::X | Self::Bluesky => true,
            Self::Threads | Self::Instagram => kind == "scan",
        }
    }

    /// Why an operation is refused, for the message.
    pub fn refusal(self, kind: &str) -> String {
        format!(
            "Twister does not {} on {}: it only watches Meta's sites. Use {}'s own controls.",
            crate::ops::label(kind).to_lowercase(),
            self.name(),
            self.name()
        )
    }

    /// The decoration each site puts at the end of its page titles, longest
    /// first so the longer form is tried before its prefix.
    pub fn title_suffixes(self) -> &'static [&'static str] {
        match self {
            Self::X => &["/ X", "/ Twitter"],
            Self::Bluesky => &["— Bluesky"],
            Self::Threads => &["• Threads, Say more", "• Threads"],
            Self::Instagram => &["• Instagram photos and videos", "• Instagram"],
        }
    }

    /// The destinations this network has a page for.
    pub fn destinations(self) -> &'static [Destination] {
        match self {
            Self::X | Self::Bluesky => &[
                Destination::Home,
                Destination::Explore,
                Destination::Notifications,
                Destination::Messages,
                Destination::Bookmarks,
                Destination::Profile,
                Destination::Compose,
            ],
            Self::Threads => &[
                Destination::Home,
                Destination::Explore,
                Destination::Notifications,
                Destination::Bookmarks,
                Destination::Profile,
            ],
            Self::Instagram => &[
                Destination::Home,
                Destination::Explore,
                Destination::Messages,
                Destination::Bookmarks,
                Destination::Profile,
            ],
        }
    }

    /// The path a destination lives at, or why it cannot be reached.
    pub fn destination_path(
        self,
        destination: Destination,
        handle: Option<&str>,
    ) -> Result<String> {
        if !self.destinations().contains(&destination) {
            return Err(AppError::InvalidInput(format!(
                "{} has no {} page.",
                self.name(),
                destination.label().to_lowercase()
            )));
        }
        let profile = || {
            handle.map(|h| self.profile_path(h)).ok_or_else(|| {
                AppError::InvalidInput(format!(
                    "Twister has not seen your handle yet. Open {}'s home first.",
                    self.name()
                ))
            })
        };
        Ok(match (self, destination) {
            (_, Destination::Home) => self.home_path().into(),
            (Self::X, Destination::Explore) => "/explore".into(),
            (Self::X | Self::Bluesky, Destination::Notifications) => "/notifications".into(),
            // X moved its messages to /i/chat; /messages still redirects there.
            (Self::X, Destination::Messages) => "/i/chat".into(),
            (Self::X, Destination::Bookmarks) => "/i/bookmarks".into(),
            (Self::X, Destination::Compose) => "/compose/post".into(),
            (Self::Bluesky | Self::Threads, Destination::Explore) => "/search".into(),
            (Self::Bluesky, Destination::Messages) => "/messages".into(),
            (Self::Bluesky | Self::Threads, Destination::Bookmarks) => "/saved".into(),
            (Self::Bluesky, Destination::Compose) => "/intent/compose".into(),
            (Self::Threads, Destination::Notifications) => "/activity".into(),
            (Self::Instagram, Destination::Explore) => "/explore/".into(),
            (Self::Instagram, Destination::Messages) => "/direct/inbox/".into(),
            (Self::Instagram, Destination::Bookmarks) => format!("{}saved/", profile()?),
            (_, Destination::Profile) => profile()?,
            // Every remaining pair was refused above.
            (Self::Threads | Self::Instagram, _) => unreachable!("destination filtered"),
        })
    }

    /// Where on the site a path is. The handle, when known, is what tells
    /// the signed-in profile from anyone else's.
    pub fn section_for(self, path: &str, handle: Option<&str>) -> Section {
        let path = path.trim_end_matches('/');
        let first = path
            .strip_prefix('/')
            .and_then(|rest| rest.split('/').next());
        match self {
            Self::X => match path {
                "/home" | "" => Section::Home,
                "/explore" | "/search" => Section::Explore,
                "/notifications" => Section::Notifications,
                // X redirects /i/bookmarks to /i/history, which is the same page.
                "/i/bookmarks" | "/i/history" => Section::Bookmarks,
                "/compose/post" => Section::Compose,
                _ if path.starts_with("/explore/")
                    || path.starts_with("/search")
                    || path.starts_with("/i/trends") =>
                {
                    Section::Explore
                }
                _ if path.starts_with("/notifications/") => Section::Notifications,
                _ if path.starts_with("/messages") || path.starts_with("/i/chat") => {
                    Section::Messages
                }
                _ if handle.is_some() && first == handle => Section::Profile,
                _ => Section::Other,
            },
            Self::Bluesky => match path {
                "" => Section::Home,
                "/search" => Section::Explore,
                "/notifications" => Section::Notifications,
                "/saved" => Section::Bookmarks,
                "/intent/compose" => Section::Compose,
                _ if path.starts_with("/search") || path.starts_with("/hashtag/") => {
                    Section::Explore
                }
                _ if path.starts_with("/notifications/") => Section::Notifications,
                _ if path.starts_with("/messages") => Section::Messages,
                _ if handle.is_some()
                    && path
                        .strip_prefix("/profile/")
                        .and_then(|rest| rest.split('/').next())
                        == handle =>
                {
                    Section::Profile
                }
                _ => Section::Other,
            },
            Self::Threads => match path {
                "" => Section::Home,
                "/search" => Section::Explore,
                "/activity" => Section::Notifications,
                "/saved" => Section::Bookmarks,
                _ if path.starts_with("/search") => Section::Explore,
                _ if path.starts_with("/activity/") => Section::Notifications,
                _ if handle.is_some() && first.and_then(|f| f.strip_prefix('@')) == handle => {
                    Section::Profile
                }
                _ => Section::Other,
            },
            Self::Instagram => match path {
                "" => Section::Home,
                "/explore" => Section::Explore,
                _ if path.starts_with("/explore/") => Section::Explore,
                _ if path.starts_with("/direct") => Section::Messages,
                _ if handle.is_some() && first == handle => {
                    if path.ends_with("/saved") || path.contains("/saved/") {
                        Section::Bookmarks
                    } else {
                        Section::Profile
                    }
                }
                _ => Section::Other,
            },
        }
    }
}

/// The network whose page a URL is, by its host: what a tab opens as.
pub fn for_tab_url(url: &url::Url) -> Option<Network> {
    if url.scheme() != "https" {
        return None;
    }
    let host = url.host_str()?;
    ALL.iter()
        .copied()
        .find(|network| network.tab_hosts().contains(&host))
}
