# Trindle Welcome

The Welcome is the short tour [Trindle](https://trindle.org) shows at the first login on a computer, and again from All apps. It asks how much the person knows, steps through the pages that fit, and lets them pick apps to install from Flathub.

It is a program and a repository of its own, split out of Trindle on 10 November 2026 so its pages can be worked on apart. The pages and pictures are in `src/welcome/`, the screenshots in `share/pictures/`; the words are in `share/lang/` (all 15 languages).

## What it needs from Trindle

- `trindle-plugin offers` (in the main package) lists the plugins the catalogue offers for the Plugins page. With it missing the page says where plugins are.
- The look comes from Trindle's one style sheet (`--trindle-welcome-*` lines), read through the toolkit.
- `welcome-shared.ftl` holds Welcome's own copies of a few words Trindle also has, under `welcome-` keys so the two packages never clash in the shared folder.
- The session starts `trindle-welcome --first` while `~/.config/trindle/welcome-done` is missing.

## Building it

```
cargo build --release
cargo test --release
packaging/build-deb.sh target/deb
```

Cargo fetches the Trindle Toolkit and Help from their repositories at the commits `Cargo.toml` names. To work on them together, point a `[patch]` in `.cargo/config.toml` (not committed) at the folders beside this one.

Comments are stripped from the published code to keep it lean.
