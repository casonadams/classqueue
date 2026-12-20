# ClassQueue repository instructions

## Boundaries

- `src/model.rs` owns assignment and board rules. Keep it deterministic and independent of nsh, browser APIs, and storage.
- Rust/nsh components render the model and dispatch user actions. Keep browser calls at the boundary, not in the board rules.
- `extension/collect.mjs` reads the open Alpine report; `worker.mjs` owns import and snapshot storage; `board.mjs` bridges local state into the app. Do not duplicate parsing or state transitions across Rust and JavaScript.
- Prefer simple types and composition over speculative abstractions. Keep responsibilities cohesive, reuse existing helpers, and remove dead branches. Never hide failures or invent missing grades, deadlines, or submission status.
- All student data stays on-device. Never copy login cookies or passwords, upload reports, log student records, or use live student data as fixtures. A local Turned In move never writes to Skyward.

## Tests

- Put deterministic Rust behavior tests in `tests/<module>.rs`; when a module outgrows one file, add `tests/<module>/<case>.rs` and declare it from the root. Test public domain behavior, not private component structure. Use synthetic data and no network or disk I/O for model tests.
- `tests/model.rs` covers assignment points, class focus, lane transitions, and the Start Here recommendation. `tests/planner.rs` covers points-based and weighted grade estimates, unattainable targets, and unknown inputs. Run `cargo test --test model --test planner` for those boundaries.
- Run `mise run check` for formatting, Clippy, and Rust tests. Run `mise run extension` after changes to the app, extension, or packaging.
- Verify UI changes in a disposable Chromium profile running the unpacked build. Check actual controls, persistence after reload, empty reports, and that clear removes both the snapshot and progress. Never use a personal or school Chrome profile for automated tests.
