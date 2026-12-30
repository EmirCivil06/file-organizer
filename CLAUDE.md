# CLAUDE.md

Desktop app that sorts files into target folders by file extension. Tauri 2 (Rust) backend, React 19 + Vite + Tailwind CSS 4 frontend, plain JavaScript (no TypeScript).

## Commands

Run from the repository root.

- `npm install`: install frontend dependencies
- `npm run tauri dev`: run the desktop app (starts Vite on port 1420, which must be free)
- `npm run tauri build`: build the installers
- `npm run build`: build only the frontend, a quick check that it compiles
- `cargo test --manifest-path src-tauri/Cargo.toml`: run the Rust tests; append a test name to run just one

There is no linter and no frontend test setup.

## Code layout

- `src-tauri/src/ops.rs`: file operations and the Tauri commands that expose them
- `src-tauri/src/lib.rs`: app setup. New commands must be added to `generate_handler!` here
- `src-tauri/src/main.rs`: only calls `file_organizer_lib::run()`
- `src-tauri/tests/tests.rs`: integration tests. They use the library from outside, so anything tested must be `pub`
- `src-tauri/data/default-categories.json`: the default categories
- `src-tauri/capabilities/default.json`: permissions for the `main` window. Plugin APIs called from the frontend need an entry here, and so does any additional window
- `src/`: React frontend, mostly still the starter template

## Conventions

- Keep file system work in Rust. The frontend calls it with `invoke`.
- Split each operation into a plain function that returns a typed error and a thin `#[tauri::command]` wrapper that turns the error into a readable `String`. `move_item` and `move_path` in `ops.rs` show the pattern. Test the plain function.
- Tests that touch files work in their own temporary folder (see `temp_dir` in `tests.rs`), never in real user folders.
- Use Tailwind for styling. `src/App.css` is left over from the template.

## File safety

The app moves people's real files, so losing data is the worst possible bug.

- Move files through `move_item` rather than calling `fs::rename` directly: on some platforms a rename silently replaces an existing file.
- Never overwrite an existing destination.
- `move_item` falls back to copy-then-delete when source and destination are on different drives. The source is deleted only after the copy succeeds.
- When handling many files, one failure should not stop the rest. Collect the failures and report them.

## Categories

Each entry in `default-categories.json` has a `name` and a `file-types` list. Names are lowercase identifiers. Extensions are lowercase and start with a dot.

- Match extensions case-insensitively (`.JPG` is `.jpg`).
- Some extensions have two parts (`.tar.gz`), so the longest match wins. `Path::extension()` returns only the last part and is not enough.
- An extension should belong to only one category.
- `other` has an empty list: it is meant for files that match nothing else.
- `cat_ignored` holds temporary files and partial downloads, which should be left where they are.

## Planned features

This list is a direction, not a specification, and it will change. The code is the authority on what exists today. When a feature is finished, changed or dropped, update this section in the same change. Ask before building a planned feature that wasn't requested.

Currently, only moving a single item (`move_path`) is implemented. Nothing reads the categories file yet.

1. **Organizing**: a "Run" button scans the selected folders and moves each file to the target folder of its category. For example, `.png` and `.jpg` belong to `images`, whose target might be the Pictures folder.
2. **Custom mapping**: users can freely change categories and which folder each one goes to.
3. **Saved settings**: the mapping and other preferences are stored in a user settings file. Its name (`user-settings.json` or `data.json`) and format are undecided. It should live in the app's config or data folder, not in the install folder, and `default-categories.json` should stay as the untouched defaults.
4. **Background mode**, turned on in the settings:
   - The app keeps running after its window is closed, and the window or a smaller version of it can be opened from the system tray (on Windows 11, under "Show hidden icons"). The `tray-icon` feature is already enabled in `Cargo.toml`.
   - Selected folders are scanned and organized at set intervals.
