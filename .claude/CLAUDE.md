# Roblox trade notifier conventions

A Rust program that sends Discord alerts for Roblox deals, trades and Rolimon's trade ads.

Each feature has its own folder in `src/`. Files used by more than one feature sit directly in `src/`.

| Path | What |
| --- | --- |
| `src/main.rs` | Startup and the check loop |
| `src/deals/` | Deal alerts: rules, live feed, picture, message, and memory of sent deals |
| `src/bot.rs`, `src/database.rs`, `src/discord.rs`, `src/roblox.rs` | Shared by every feature |
| `assets/` | Card design and fonts |
| `notifier.db` | SQLite database with sent deals and settings (ignored by git) |
| `index.html` | Mockup of the alerts and commands |

- A new feature gets its own folder, such as `src/trades/` or `src/ads/`, with a `mod.rs`. Create it only when the feature is built.
- Move code out of a feature folder only when a second feature needs it.

## Working together

- The user is new to Rust. Do only the current step, show the result, keep explanations short, and wait for "next".
- If something doesn't work the way the user described, say so and ask.

## Safety

- Notifications only: never accept, decline, send or buy. The one exception is `src/my_ads/`, which posts your own trade ads on Rolimon's when you ask or turn on auto.
- Secrets live in `.env`. Never print, log or commit them. The Roblox cookie is only sent to `roblox.com`, and the Rolimon's cookie only to `rolimons.com`.

## Comments

- Every file in `src/` starts with a short `//!` comment that says what it does in simple words, for someone new to Rust.
- Below that, write no comments that say what the code does. Names do that, so rename unclear code instead.
- The one exception is a short `//` comment for why something is done, when the code can't show the reason. Example: `// Discord wants an answer within 3 seconds, so say "thinking" first.`
- No `ponytail:` comments. Mention a shortcut in the reply as one line instead.

## Naming

- Every variable, function, parameter, constant and type gets a descriptive name: `deal_percent`, not `pct`.
- No single letters or abbreviations, including closure parameters (`|listing|`, not `|l|`), generic types and lifetimes. Well-known acronyms like `id`, `url`, `api` and `rap` are fine.
- Name magic numbers as constants. Use `Duration` for times, and put the unit in other names (`budget_robux`, `deal_percent`).
- Limits start with `MAX_` or `MIN_` and end with what they measure.
- Booleans read as questions: `is_projected`, `has_value`. Settings may read as switches: `skip_projected`.
- One word per idea, and one idea per word. Search the code for the existing name before adding one.

## Keep it simple

- Write the plainest code that works. Prefer the standard library, then a crate already in `Cargo.toml`, before adding a new crate.
- Don't handle cases the app doesn't have yet. Mention the edge case in one line instead.
- Avoid macros, custom traits and explicit lifetimes unless simpler code can't do the job.
- Return errors with `Result` and `?`. No `unwrap()` or `expect()` outside tests.

## Code layout

- One blank line between the steps of a function: input and validation, lookups, checks, writes, return.
- `cargo fmt` decides the rest.
- Imports have no blank lines between them, in this order: `std`, other crates, then `super` and `crate`.
- Create only the files a feature needs.

## Tests and checks

- Tests cover real logic only, such as deal rules and formatting. They live in the feature's `tests/` folder, in a file named after the one they test, and never use the network.
- After every change run `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test`.
- When you fix a bug, search for the same pattern elsewhere and fix or report it.
