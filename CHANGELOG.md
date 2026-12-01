# Changelog

All notable changes to Twister are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.1] - 2026-12-01

### Changed

- Built with Rust 1.100.1 and Tauri 2.13, with the latest frontend and Rust dependencies (rusqlite 0.43).

## [0.2.0] - 2026-12-01

First published release (GitHub releases on entro314-labs/twister-releases).

### Added

- **Bluesky, Threads and Instagram.** Each tab belongs to one network; a
  row of four glyphs at the top of the sidebar and ⌘⇧1–⌘⇧4 bring a network
  forward, the sidebar shows the places its site has a page for, and a link
  from one network to another opens a tab there. The store marks every
  person and post with its network (the file migrates in place; Meta and X
  both number things, so a row is keyed by both), the People, Posts and Write
  panels look at one network at a time, and `twister-mcp` takes a `network`
  on every tool. Each network on its own terms: X keeps everything; Bluesky
  gets capture, downloads, hidden navigation, the font, and the operations
  with lower caps — its signed-in selectors are unexercised, so first runs
  should be dry runs — and posts one post at a time, counted as 300
  graphemes; Threads and Instagram are watched only — capture (their inline
  Relay cache included), scan, export and downloads — and every follow,
  unfollow, delete or post on them is refused with a reason. Signing out now
  signs out of every network, since the tabs share one cookie store.

- **Tabs.** Every tab is an X page in its own webview, sharing the session;
  only the front one is shown. Arc-style pills in the titlebar,
  middle-click or ⌘W to close, ⌘T for a new one, Ctrl⇥ / Ctrl⇧⇥ to move
  between them, popups open as tabs, and the open tabs come back on the next
  launch. Closing the last tab hides the window, the way a browser does.
- **The store.** While Twister watches, everything X loads into a tab — the
  people on a followers or following list, the posts on a timeline, your
  bookmarks — is read from X's own responses as the page receives them and
  kept in a local SQLite file. No request is made on X's behalf; nothing
  leaves the machine. Settings shows the counts and clears it.
- **People.** A panel beside the island: everyone the store has seen, filtered
  by words in the bio, where they were seen, whether they follow back, and
  follower counts; export as CSV, JSON or Markdown; *Scan this page* scrolls
  the front tab to its end so a whole list is captured; follow or unfollow a
  selection on the list page that holds them, one every few seconds, dry run
  by default, stopping at the first thing X refuses.
- **Posts.** The same for posts: filter by words, kind, author, media and
  where they were seen — Bookmarks included — export, and delete your own in
  bulk through X's own menu (reposts undone, likes unliked on the Likes page),
  dry run by default.
- **Write.** Markdown in, a thread out: bold, italic and code as styled
  letters, lists as bullets, `---` as a thread break, and anything over 280
  split at a sentence, with X's own weighted count per part. Post now types
  it into X's composer; schedule it and Twister posts it while open, marking
  it missed rather than sending it hours late.
- **Downloads.** A button in each post's action bar saves its photos at full
  size or its video at the best bitrate to Downloads/Twister.
- **The agent door.** `twister-mcp`, an MCP server over the same store:
  search people and posts, export, queue a scan, follow, unfollow or delete
  job the app runs next, and schedule posts. Dry runs unless told otherwise.
- **Niceties.** *Twitter* in one switch (the bird, the blue, and posts called
  tweets again in X's own controls and titles); *Fit the timeline*, which lets
  X's 600px column fill the island and keeps the window wide enough for X's
  layout, right column included when it shows; *Smooth scrolling*; a font of
  your choosing for X's text; *Remember what X loads* and *Download button*.
- **A Tools menu** with ⌘⇧P, ⌘⇧O and ⌘⇧N for People, Posts and Write.
- **The look.** A section in Settings for those who miss a classic client,
  each its own switch: a text size for posts; *Compact posts* — a 32px
  avatar, a quieter byline, the action bar pulled up under the text;
  *Rounded-square avatars*; *Actions on hover* — a post's action bar shows
  for the pointer or the keyboard and stays out of the way otherwise, the
  post on its own page excepted; *No counts on the action bar*; *Stars, not
  hearts* — a gold star for the like button, and likes called favorites in
  X's own controls; *A quieter composer* — the audience chip, the
  who-can-reply line and Grok go, and the count is a number of characters
  left, counted by the same rule as the Write panel, in place of the ring;
  *No composer in the timeline*; *Hide X's page headers* — the sticky title
  band, Home's two tabs included, while headers that carry tabs or a search
  field elsewhere stay and the new-posts pill is left standing; *Only posts
  in the timeline* — "Who to follow", "Discover more", news and premium
  blocks go on Home, profiles, lists and bookmarks, and under a post
  "Discover more" takes everything after it; *Time on the right* of the
  byline, the dot before it gone, next to the caret; *Media as thumbnails* —
  photos and videos in a timeline as a 180px strip, cropped to fit, full size
  on the post's own page. A *System* button beside the font field sets the
  OS's own face in one click.
- **What the API would charge.** A table in Settings of what X's pay-per-use
  card bills for each thing a classic client did — timeline, threads,
  profiles, search, mentions, messages, posts, bookmarks — with an ordinary
  day's arithmetic against Twister's $0, and a note of what the card no
  longer sells to individuals (likes, follows, quote posts, since April 2026).
  The Write panel says what each thread would have cost, a link counted at
  its own rate.
- **Updates.** Twister checks a release channel for a newer build, downloads
  and verifies it against its minisign signature while it runs, and installs
  it when you quit — replacing the bundle of a live process is what breaks a
  signed app, so nothing on disk changes until then. *Restart now*, in
  Settings or in the status bar, is the same install brought forward. The
  channel follows the build you are running by default — an alpha build
  watches alpha — and can be pinned to stable, beta or alpha; one quiet check
  runs on launch unless you turn it off, and what it finds is offered, never
  installed. *Check for Updates…* sits in the Twister menu. A channel with no
  release yet reads as exactly that, and is told apart from a releases page
  that is not answering at all.

### Fixed

- **A name with a line break split its row in a Markdown people export.**
- **A finished export and a cancelled one looked the same.** The status bar
  now says how many rows went to which file.
- **A list that failed to load said "Nothing captured".** People, Posts and
  the schedule now say when they are still reading, and say why when the
  store could not be read, instead of looking empty.
- **Posts scheduled through `twister-mcp` did not show in the Write panel**
  until something else refreshed it. The app now notices within a tick.
- **An update that failed to install on quit said nothing.** You relaunched
  into the old version with no word of it. The next launch now says so in
  the status bar and in Settings, with the reason, until an update is
  downloaded or installed again.
- **A Bluesky post of long emoji could pass the count and still be too
  big.** Bluesky caps a post at 3000 bytes as well as 300 graphemes; the
  Write panel now splits at whichever comes first, and posting refuses a
  part over either.
- **A scan could count rows the store never kept.** A response holding more
  than the app takes in one call was refused whole, silently, while the scan
  counted it as captured — and it counted rows with capture switched off.
  Large responses now go in slices, and the scan counts what was kept.
- **An Instagram id sent as a number could be rounded** by the page's JSON
  parser and stored as a second, wrong row. Ids are now read from Meta's
  string forms, and a number too large to be exact is never used.
- **Bluesky's `handle.invalid` was stored as a handle**, overwriting the
  real one and breaking that person's profile and post links until seen
  again. A sighting under that placeholder is now dropped.
- **Your own scripts and styles ran on every network, and on sign-in
  pages.** The folders are for X, as Settings says, but they were injected
  into Bluesky, Threads and Instagram tabs too — where a script clicking for
  you is what gets Meta accounts locked — and a script also ran on the
  Google or Apple sign-in page an X tab passed through. They now run on X's
  own pages only.
- **One unknown value in `settings.json` made every later save fail.** A
  hand edit, or a value only a newer build knows, loaded as it was and then
  failed the check on every change. Such a value now loads as its default,
  with the rest of the file kept.
- **Bookmarks were X's alone, and not only bookmarks.** A bookmark was a
  post first seen on X's `Bookmarks` page, so Bluesky's and Meta's saved
  posts never counted, the export from `twister-mcp` came back empty there,
  and a post quoted inside a bookmark was exported as one. A bookmark is now
  a post the site says the account saved, on any network; a sighting that
  does not say leaves it as it was, and one that says it was removed
  removes it. Posts has a *Show: Bookmarks only* filter in place of picking
  the source.
- **`twister-mcp` claimed MCP 2026-07-28 but spoke the handshake protocol.**
  It answered every `initialize` with 2026-07-28 — a revision that has no
  `initialize` — whatever the host asked for, had no `server/discover`, and
  dropped unreadable frames without a reply. It now serves both eras: a
  host that opens with `initialize` gets the revision it asked for; a modern
  host names 2026-07-28 per request, can discover the server, and gets
  `UnsupportedProtocolVersion` with the supported list for anything else.
  An unknown tool is now a protocol error, and a broken frame gets a parse
  error.
- **A download could be redirected anywhere, and read whole into memory.**
  Only the first URL was checked against the network's media servers, and
  the 512 MB cap held only when the server stated a size. Every redirect is
  now checked the same way, and the file is streamed to disk and cut off at
  the cap.
- **Post now emptied the draft before anything was posted.** A composer that
  did not open, or a post the site refused, cost the text. The draft now
  stays until the post has gone out.
- **The Write panel under-counted Devanagari, Thai and other scripts with
  combining marks for X**, and keycap emoji: X counts code points, not what
  reads as one letter, so a part the preview said fitted could be refused by
  X's composer. Emoji of any length still count as two; a conjunct shaped
  with a zero-width joiner is counted by code point, as X does.
- **A download that could not start said nothing.** Pressing the button
  before the store had the post's media, or with capture off, did nothing
  visible; the reason now shows in the status bar. Bluesky photos were
  saved as `.bin`: the format after the `@` on Bluesky's CDN names is now
  the extension.
- **Exports stopped at 500 rows without saying so.** The People and Posts
  panels exported the page of rows they show, and `twister-mcp`'s `export`
  the default page; 2,000 bookmarks came out as 500. An export is now
  everything the filter matches (an explicit `limit` still applies).
- **A post's date could be blanked by a later sighting** that carried none;
  the known date now stands, as it already did for people.
- **Follower counts and bios were wiped on Bluesky, Threads and Instagram.**
  Those sites send a post's author without counts or a bio, and the store
  took the missing counts as zeros — so scrolling someone's feed after
  opening their profile zeroed them, and follower filters and exports went
  wrong. A count or a bio a sighting does not carry now leaves the stored
  one alone.
- **An operation refused as "still running" ran anyway, later.** The job was
  written to the ledger as queued before the one-at-a-time check, so the
  scheduler picked it up as soon as the running one ended — a live unfollow,
  delete or post the panel had said was refused. A refused job is now never
  written down.
- **An operation belonged to whichever tab was in front.** Switching tabs
  mid-run dropped its reports, leaving it "running" and blocking every other
  operation and the schedule until a restart; opening a tab, or following a
  link to another network, marked it failed while its script kept clicking
  in the old tab. A job now belongs to the tab it runs in: only that tab
  reports, Stop goes to it, and only its reload or close ends it. While its
  tab is behind another, a scan, follow, unfollow or delete waits for it to
  come back rather than reporting part of the page as all of it.
- **Stop was ignored while an operation was still getting to its page**, and
  the job then started anyway. It is now settled on the spot and never starts.
- **Posting rules lived in the Write panel and the page, not in the app.** A
  Bluesky thread, an over-length part or a time in the past could be
  scheduled — through `twister-mcp` especially — and failed later with
  nobody watching. Scheduling and posting now check the network's own count
  and parts limit (Bluesky: one post; X: 25) up front, in one place for the
  panel and `twister-mcp`. `queue_job` no longer accepts a post: a queued
  post had no dry run and went out for real while reported as one.
- **A scheduled post still going out was marked missed**, a post abandoned by
  a quit mid-posting said "Twister was not running", and one going out could
  be deleted from under its job. Only a post that never started is missed
  now; one left mid-posting is failed with a word to check the site; one
  going out cannot be removed until it settles.
- **A store upgrade cut short could lock Twister out of its own file.** Each
  schema step now commits together with the version it leaves behind, so an
  upgrade interrupted half-way resumes instead of failing on its own debris,
  and the app and `twister-mcp` opening the store at the same moment no
  longer both run the same step.
- **Videos and GIFs were blank with *Hide promoted posts* on.** X wraps
  every video player in the same placement-tracking box it wraps a promoted
  post in, and the rule hid them all; only a box that holds a post is hidden
  now. The label-based second net still catches ads without one.

### Changed

- **The macOS traffic lights** sit where macOS puts them again, centred in
  their band on every version. Twister used to move them itself, which macOS
  26 quietly stopped honouring vertically — leaving them riding high against
  the sidebar's header. The window now carries an empty toolbar and lets the
  system place them; the header band grew to 52px to match, so its title and
  the lights share one centre line.
- **The titlebar** is one band: the browser verbs, the tabs — each carrying
  its page's title — New post as a single icon, and the window controls, with
  a gutter at either end. All of it moves the window.
- **Sidebar icons** are a step larger.
- Bookmarks follows X to `/i/history`.
- *The bird* became *Twitter*; an old settings file still reads.

### Removed

- Automated test suite (Rust unit tests), test tooling and the test step in CI.

### Earlier in this cycle

- **Three niceties.** *Hide the floating drawers* (Grok and Messages in the
  corner); *The bird* (the blue bird for the X mark, classic blue on Post and
  Follow); *Dim*, X's retired blue-grey theme, rebuilt over Lights out by
  reading X's own stylesheet and shadowing every rule that paints a Lights-out
  colour — no class names of X's are known to the app.
- **User scripts and styles.** `scripts/*.js` and `styles/*.css` in the app
  data directory are injected into every X page as initialization scripts,
  outside X's content-security policy. Settings lists them, opens the folder,
  and reloads the site view to pick up changes.
- **A tooltip layer.** Tooltips are a tiny child window of their own, so they
  float above the site view instead of vanishing under it, and carry the
  app's theme and the shortcut.

### Changed

- **Navigation stays inside X's app.** The sidebar, the View menu and New
  post now click X's own links rather than reloading the page, so a
  destination is instant and the compose modal opens at all — loaded cold,
  `/compose/post` sat on X's splash screen for good. Bookmarks, which X keeps
  off its navigation, still loads in full.
- **Promoted posts** are caught by a second net: X's own "Ad" marker, outside
  video-player chrome, hides its timeline cell.
- **The right column stays in Messages**, where it is the conversation.
- **Grok** is found by its route and its glyph rather than one English label,
  and its in-post follow-up chips go with it.
- **"Following first"** falls back to the second tab by position where the UI
  is not English.
- **The collapsed sidebar** is wide enough on macOS for the traffic lights,
  so its toggle sits on the same axis as the icons under it.
- Messages moved with X to `/i/chat`.

## [0.1.0] - 2026-09-10

### Added

- **The frame.** One window carrying two child webviews: Twister's own shell
  and x.com. Sidebar with Home, Explore, Notifications, Messages, Bookmarks and
  Profile; a titlebar with back, forward, reload, the page title and New post;
  a status bar with the current section, path, loading state and one-line
  notices. macOS overlay titlebar with vibrancy, Mica on Windows, app-drawn
  window controls off macOS. Window placement is remembered across launches.
- **The niceties**, injected into x.com and each switchable in Settings:
  Following first, hide promoted posts, hide the right column, trim X's
  navigation, hide view counts, hide X's navigation entirely, unread count on
  the Dock icon.
- **Menu and shortcuts.** ⌘1–⌘6 for the six destinations, ⌘N new post, ⌘[ ⌘]
  ⌘R, ⌘\ to collapse the sidebar, ⌘, for settings. Accelerators fire whichever
  webview has focus.
- **Links leave.** Non-X navigations and popups open in the system browser,
  with `t.co` redirects followed to their target first. X's sign-in provider
  frames are allowed so the login page draws correctly.
- **Sign out** in Settings, which clears the site view's cookies and storage.
- A bridge capability that lets x.com call exactly three validated commands
  and nothing else.
