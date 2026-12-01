# Twister

A desktop client for X (Twitter), Bluesky, Threads and Instagram with
niceties injected. Tauri 2 + Rust + React 19, based on the
[Windbag](https://github.com/entro314-labs/yapper) shell: a native frame —
sidebar, titlebar, status bar, vibrancy, menu and shortcuts — around each
site itself, running in its own webview with a bridge script that quietly
fixes the things X gets wrong and watches what every site loads.

## The networks

Each network is treated on its own terms, and the terms are in one file,
`src-tauri/src/network.rs`, with that network's page scripts under
`src-tauri/site/<network>/`. Adding one is a variant there, its scripts, and
a row in the shell's table.

|                           | X            | Bluesky                                                | Threads                | Instagram              |
| ------------------------- | ------------ | ------------------------------------------------------ | ---------------------- | ---------------------- |
| Tabs, sidebar, shortcuts  | yes          | yes                                                    | yes                    | yes                    |
| The store (people, posts) | yes          | yes                                                    | yes                    | yes                    |
| Scan a page to its end    | yes          | yes                                                    | yes                    | yes                    |
| Download button           | yes          | photos, and the HLS playlist for video                 | yes                    | yes                    |
| Follow, unfollow, delete  | yes          | yes, lower caps, unverified live                       | refused                | refused                |
| Write: post now, schedule | yes, threads | one post at a time                                     | refused                | refused                |
| The niceties and the look | all of them  | navigation, font, text size, avatars, smooth scrolling | font, smooth scrolling | font, smooth scrolling |

Threads and Instagram are Meta's web stack — generated class names, no test
ids, and automation detection that treats a clicked-for-you follow as a reason
to lock an account — so Twister only _watches_ them: it records what the page
loads, scans, exports and downloads, and refuses to follow, delete or post.
Their composers are modals Twister cannot open by URL, so the Write panel and
⌘N say so. Bluesky's web app is a single-page React app with stable test ids,
so it gets the operations, with caps below X's; the signed-in parts (a follows
list's buttons, the delete menu, the composer) were written from the app's
own test ids and have not been exercised live, so keep a first run a dry run.

## Why a wrapper and not an API client

X retired its tiered API plans in February 2026 and bills every call against
purchased credits; there is no free tier, and reading a home timeline is not an
"owned read". A client that fetched timelines through the official API would
cost its user money on every scroll. So Twister does not touch the API at all.
The page in the island is X's own site, signed in with X's own session, and
Twister frames it. Nothing you read or write passes through Twister.

What that saves, from X's own card (read off docs.x.com on 2026-09-10; it has
moved twice this year):

| What a classic client did           | X's card                         | Price             |
| ----------------------------------- | -------------------------------- | ----------------- |
| Refresh the home timeline           | Posts: Read                      | $0.005 a post     |
| Open a post and its replies         | Posts: Read                      | $0.005 a post     |
| Open a profile                      | User: Read                       | $0.010 a profile  |
| Someone else's followers/following  | Following/Followers: Read        | $0.010 a person   |
| Search                              | Posts: Read                      | $0.005 a post     |
| Mentions, your own posts, bookmarks | Owned read                       | $0.001 a resource |
| Read direct messages                | DM Event: Read                   | $0.010 a message  |
| Send a direct message               | DM Interaction: Create           | $0.015 a message  |
| Post or reply                       | Post: Create                     | $0.015 a post     |
| Post with a link in it              | Post: Create (with URL)          | $0.200 a post     |
| Bookmark                            | Bookmark                         | $0.005 a request  |
| Like, quote, follow, unfollow       | Enterprise only since 2026-04-20 | —                 |
| Repost, delete                      | Not named on the card            | —                 |

Reads are billed per resource returned and deduplicated within one UTC day; a
month is capped at three million post reads. An ordinary day of reading — a
few hundred distinct timeline posts, a handful of profiles and threads, some
search, the mentions, a few messages and posts — comes to about $3.50, or a
little over $100 a month, before the likes and follows the API no longer
sells to individuals.
Settings shows the same table with the day's arithmetic; the Write panel says
what each thread would have cost. The numbers live in `src/lib/api-costs.ts`.

## What it does

- **A native frame.** A row of the four networks, then a sidebar with the
  places the front tab's site has a page for, a titlebar with back / forward /
  reload and the tabs, a status bar that says which site and where on it you
  are and whether it is still loading. macOS overlay titlebar and vibrancy,
  Windows Mica, app-drawn window controls off macOS.
- **Tabs.** Each tab is one network's page in its own webview; tabs on the
  same network share its session, and every tab shares one cookie store.
  ⌘T opens one beside the front tab, ⌘⇧1–⌘⇧4 bring a network forward (its
  last-used tab, or a new one on its home), ⌘W or a middle-click closes,
  Ctrl⇥ moves along; popups open as tabs, a link from one network to
  another opens a tab there; the open tabs come back on the next launch.
- **Shortcuts that work whichever view has focus.** ⌘1–⌘6 for Home, Explore,
  Notifications, Messages, Bookmarks and Profile; ⌘N new post; ⌘[ ⌘] ⌘R;
  ⌘\ for the sidebar; ⌘⇧P ⌘⇧O ⌘⇧N for the tools; ⌘, for settings. They are
  menu accelerators, which is also why ⌘C and ⌘V work at all on macOS.
- **The store, and the tools over it.** While Twister watches, everything a
  site loads into a tab — the people on a list, the posts on a timeline, your
  bookmarks — is read from the site's own responses as the page receives
  them (X's GraphQL, Bluesky's XRPC, Meta's GraphQL and the Relay cache it
  ships inline) and kept in a local SQLite file, every row marked with its
  network. Nothing is fetched on a site's behalf; nothing leaves the
  machine. Three panels open beside the island, each looking at one network
  at a time:
  - _People_ — filter by bio, source, follow-back status and follower counts;
    export CSV, JSON or Markdown; scan a list page to its end; follow or
    unfollow a selection on the page that holds them, one every few seconds,
    dry run by default, stopping at the first thing X refuses.
  - _Posts_ — the same for posts, bookmarks included; delete your own in
    bulk through X's own menu, dry run by default.
  - _Write_ — Markdown in, a thread out, counted the network's way (X's
    weighted 280, Bluesky's 300 graphemes); post now through the site's own
    composer, or schedule it for while the app is open and signed in there.
- **Downloads.** A button in each post's action bar saves its photos at full
  size or its video at the best bitrate to Downloads/Twister.
- **The agent door.** `twister-mcp` is an MCP server over the same store:
  `claude mcp add twister -- /path/to/twister-mcp`. Search, export, queue a
  scan or a follow run the app performs next, schedule posts — each on a
  named network, X when none is given. It speaks MCP 2026-07-28 (no
  handshake; `server/discover`) and the handshake revisions back to
  2024-11-05, whichever the host opens with.
- **The niceties**, each a switch in Settings:
  - _Following first_ — opens the home timeline on Following, once per visit.
  - _Hide promoted posts._
  - _Hide the right column_ — trends, who to follow, premium upsells.
  - _Trim X's navigation_ — Grok, Premium, Jobs and the other non-timeline
    entries.
  - _Hide view counts._
  - _Hide X's navigation entirely_ — Twister's sidebar carries the same
    destinations.
  - _Hide the floating drawers_ — the Grok and Messages panels in the corner.
  - _Twitter_ — one switch: the blue bird in place of the X mark, the classic
    blue on Post and Follow, and posts called tweets again in X's own
    controls and titles (English only).
  - _Fit the timeline_ — X's 600px column grows to fill the island, and the
    window is kept wide enough for X's layout, right column included when it
    shows.
  - _Smooth scrolling_, and a font of your choosing for X's text.
- **The look**, for those who miss a classic client, each its own switch:
  a text size; _Compact posts_ (a 32px avatar, a quieter byline, the action
  bar pulled up under the text); _Rounded-square avatars_; _Actions on hover_ (the action bar shows
  for the pointer or the keyboard and stays out of the way otherwise);
  _No counts on the action bar_; _Stars, not hearts_ (a gold star for the
  like button, and likes called favorites in X's controls); _A quieter
  composer_ (no audience chip, no who-can-reply line, no Grok, and a number
  of characters left — from X's own count — in place of the ring); _No
  composer in the timeline_; _Hide X's page headers_ (the sticky title band —
  Home and its two tabs, the back arrow on a post — while headers that carry
  tabs or a search field elsewhere stay, and so does the new-posts pill);
  _Only posts in the timeline_ (no "Who to follow", "Discover more", news or
  premium blocks on Home, profiles, lists and bookmarks; under a post,
  "Discover more" and all after it); _Time on the right_ of the byline;
  _Media as thumbnails_ (a 180px cropped strip in timelines, full size on
  the post's page). A _System_ button beside the font field sets the OS's
  own face.
  - _Remember what X loads_ and _Download button on posts_.
  - _Dim_ — X's retired blue-grey dark theme, painted over Lights out. Built
    by reading X's own stylesheet for every rule that paints a Lights-out
    colour and shadowing it, so it needs no class names of X's.
  - _Unread count on the Dock icon_, mirrored from the page title.
- **Your own scripts and styles.** Two folders in the app data directory,
  `scripts/` and `styles/`. Every `*.js` runs on every X page — X's alone,
  not the other networks' tabs or a sign-in provider's page — once the DOM is
  ready, the way a Tampermonkey script does (minus the `GM_*` API); every
  `*.css` is applied at document start. Injected as initialization scripts,
  which X's content-security policy cannot block. Settings lists what is in
  the folders, opens them, and reloads.
- **Tooltips that float.** The site view sits above the frame, so a tooltip
  drawn by the frame would vanish under it. Tooltips are a tiny child window
  of their own, styled with the app's theme and drawn by the OS above
  everything.
- **Links leave.** Anything that is not X opens in your browser, and the status
  bar says so. `t.co` redirects are followed to their real target first.
- **Closing hides.** The session stays warm and the badge keeps counting;
  reopen from the Dock, quit with ⌘Q. Window placement is remembered.

## Where the ideas came from

The niceties borrow from the extension world, adapted rather than copied:
zen-view-for-x's two-net promoted-post detection and its Messages exemption
for the right column; TwitterBirdIsBack's bird path, blue buttons, drawer
selectors and locale-independent Grok detection by route and glyph; the
positional "Following" tab fallback from hummingbird. Nothing here calls X's
private API.

## The one honest caveat

Every nicety is a selector on a site's own DOM, which the site changes without
notice. When one stops matching, that nicety silently does nothing — never
breaks the page — and can be switched off in Settings until the next release.
Each network's selectors live in its own folder under `src-tauri/site/`, so a
fix is a one-file change. "Following first" finds X's tab by its English
label.

Sign-in works with each site's own form. X's "Continue with Google" and
"Continue with Apple" open as popups on the web, which a single-view client
cannot host; they are loaded in place instead and may not complete. Use the
password form. Whether Meta's sign-in completes inside an embedded webview at
all is unverified; Instagram is known to challenge unfamiliar browsers.
Signing out clears the one cookie store the tabs share, so it signs out of
every network at once.

## How it is built

One window, child webviews. The **shell** is this app's React page and owns
the frame. Each **tab** is one network's site in a webview of its own, added
after the shell so it sits above it, positioned by Rust from insets the shell
measures — so it follows the sidebar collapsing, a tool panel opening and
every window resize with no round trip. Only the front tab is shown. Anything
the shell needs to show over the island (Settings) hides the site first.

Four scripts run at document start in every tab: the shared plumbing
(`common.js`: the fetch/XHR hook, the batcher, the download button, the
operations runner), then the network's own bridge (niceties, navigation, the
handle), capture hook (the site's own API responses, read as they arrive,
batched to the store) and operations (scan, and where the network allows
them follow, unfollow, delete, compose — all clicking what the site drew and
reporting progress). Together they may call seven commands, granted by a
capability scoped to the four sites' origins and nothing else, and each
validates its input against the calling tab's network, because anything on
that page could call it too. Operations run one at a time, in a tab of the
job's network, and every destructive one is a dry run unless told otherwise.

```
src/                    React 19 + TanStack Router + Tailwind 4
  components/shell/     sidebar, titlebar, tab strip, status bar, window controls
  components/tools/     what the three tool panels share
  components/ui/        Base UI primitives with the house chrome
  lib/tauri/            the IPC contract: command registry, client, types
  lib/query/            TanStack Query hooks and the Rust event bridge
  lib/site-island.ts    keeps the site webview glued to the island
  lib/networks.ts       what the shell knows about each network
  routes/               the island, settings, tools/{people,posts,compose}
src-tauri/src/
  lib.rs                the window, the webviews, window events
  network.rs            the networks: hosts, handles, ids, destinations, limits,
                        what each one allows
  site.rs               the tabs: allowlist, title parsing, sections, layout,
                        the bridge's commands
  db.rs                 the store: people, posts, jobs, scheduled posts (SQLite)
  capture.rs            what the page sends the store, and its checks
  ops.rs                operations: one at a time, in a tab of the job's network
  compose.rs            Markdown to post-shaped text, each network's count, the split
  scheduler.rs          due posts and queued jobs, every twenty seconds
  download.rs           media to Downloads/Twister
  export.rs             CSV, JSON and Markdown writers
  mcp.rs, bin/mcp.rs    the agent door
  menu.rs               the application menu and its accelerators
  settings.rs           preferences, window placement and open tabs as JSON
  commands.rs           every Tauri command
src-tauri/site/
  common.js             the fetch/XHR hook, the batcher, the download button,
                        the operations runner
  x/                    bridge.js (niceties, navigation, the handle, layout),
                        capture.js, ops.js, niceties.css
  bluesky/              the same four for bsky.app
  threads/, instagram/  bridge.js, ops.js (scan only), niceties.css
  meta/capture.js       the capture hook Threads and Instagram share
src-tauri/capabilities/ what each webview may call
```

## Development

```sh
pnpm install
pnpm tauri:dev          # the app, with the Vite dev server
pnpm check              # lint, format, types, build, clippy, rustfmt
```

Requires Node 24+, Rust 1.98 and pnpm 12 — `mise install` picks all three up
from `mise.toml` and `rust-toolchain.toml`.

### Releases

`pnpm release` cuts one: release-kit writes the version across `package.json`,
`tauri.conf.json`, `Cargo.toml` and `Cargo.lock` (`release.config.json`), rolls
the changelog, tags and pushes; the tag runs `.github/workflows/release.yml`,
which gates on `pnpm check` and then hands the build to
[tauri-release-kit](https://github.com/entro314-labs/tauri-release-kit).
`pnpm version:set X.Y.Z` and `pnpm version:bump` write the same four files
without cutting anything.

Because the bundle now carries updater artifacts, a local `pnpm tauri:build`
needs the minisign key in the environment:

```sh
export TAURI_SIGNING_PRIVATE_KEY="$(cat ~/.tauri/twister.key)"
export TAURI_SIGNING_PRIVATE_KEY_PASSWORD=""
```

`pnpm check` does not build the bundle, so it is unaffected.

## Privacy

Twister stores three small JSON files in your app data directory — preferences,
window placement, open tabs — and one SQLite file, the store: the people and
posts the sites loaded into your tabs, kept only when _Remember what X loads_
is on and cleared from Settings. Your sessions are cookies in the site views' own store,
which Twister never reads. Sign out in Settings clears that store. The shell's
content-security policy allows no outbound connections; the only thing that
talks to X is X. The one call Twister itself makes is the update check — to
github.com, once on launch unless you turn _Check on launch_ off, and whenever
you ask. It sends nothing but the request.
