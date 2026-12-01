# Zahualli Web Studio

A modern, cross-platform visual web editor written in **Rust** (egui). It follows the feature set
of a classic visual web editor: code view with colours, hints and auto-closing tags, a live view
you can click to select elements, split view, Files / Assets / Snippets / Insert / CSS Designer /
DOM / History panels, a Properties inspector, find & replace (in files too), site setup,
templates with editable regions, validation, link checking and HTML clean-up.

## Why Rust
- One codebase builds native programs for Windows, macOS and Linux.
- Fast start-up and low memory use (no bundled browser engine), no runtime to install.
- Memory-safe: whole classes of crashes can't happen.
- A single self-contained program file, which makes a portable version trivial.

## Build
| Platform | Command (from the `app` folder) | Output |
|---|---|---|
| Windows (installer + portable) | `powershell -ExecutionPolicy Bypass -File packaging\build-windows.ps1` | `dist\windows\*-setup.exe` (needs Inno Setup 6), `dist\windows\*-portable.zip` |
| macOS (Apple silicon + Intel) | `bash packaging/build-macos.sh` (on a Mac) | `dist/macos/*.dmg` |
| Linux | `bash packaging/build-linux.sh` (on Linux) | `dist/linux/*.tar.gz`, `*.AppImage` |
| All three at once | push a `v*` tag to GitHub; `.github/workflows/release.yml` builds everything | workflow artifacts |

Development: `cd app && cargo run`. Screenshot test: `cargo run -- --screenshot shots/now.png`.

## Portable mode
Put an empty `portable.txt` next to the program (the portable zip already has one) and settings,
sites and snippets are kept in a `data` folder beside it instead of the user profile.

## Languages
The interface comes in English and Spanish (View > Language / Idioma, or Preferences > Interface).
"Automatic" follows the computer's language. To add another language choose **Add a language...**:
a file listing every text of the program is created in the `languages` folder of the settings
folder and opened in the editor; translate the right-hand side of each line, save, and pick the
new language from the menu (use **Reload languages** after editing it).

## License
MIT — see [LICENSE](LICENSE).
