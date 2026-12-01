---
id: task-107
title: "task-107: T moves the palette, S the style"
project: plev
type: task
status: in-progress
date: 2026-12-01
date_basis: editorial
recorded: 2026-12-01
topics: [interface, accessibility]
relations: [task-76, task-77, adr-0028, adr-0057]
source: "https://github.com/brennercruvinel/plev/issues/211"
source_revision: 7a7cae5a
revised: 2026-12-01
review: pending
---

# task-107: T moves the palette, S the style

The gallery's T moved the theme and the style together: from `core` to `hoff` the colors changed and so did the radii, the type and the spacing, and the five names were really three design languages and two palettes. This task separates the two axes. T cycles the 14 palettes and keeps the style; S cycles the three styles and keeps the palette. The keys, the native menu, the command palette, the shell's semantics and an agent ask the same two capabilities.

[POCS] In the gallery, press S twice (core, hoff, plev) and then T: the radii and the type stay those of the last style while the colors go through all 14 palettes, and `cargo run -p uigallery -- --theme hoff` still draws what it drew.

## The two axes

A **style** is the design language: shape, type, spacing, motion, controls and the front recipes. Three: `core` (the kit), `hoff` (the dark glass) and `plev` (the gallery's base). A **palette** is the colors and the glass: the 14 names the Theme page and the command palette already had.

`Theme::recolor(name)` lays a palette over a style. `Theme::palette(name)` returns the colors and the glass a name carries — a design language's own, or a flat palette's derived from the dark base — and `recolor` keeps everything else, derives the buttons and the front slots from the new colors. `Theme::named(name)` now knows `dark`, `light` and `plev` as whole themes, which it did not before.

`compose(style, palette)` in the gallery puts the two together. A style in one of its own palettes is the theme it was drawn as — `Theme::hoff_core`, `Theme::hoff`, `Theme::hoff_light`, `Theme::dark`, `Theme::light` — because the core kit writes its own buttons and the light theme holds its fields' edges, and deriving either again would lose it.

## Where it is asked

- `t`/`T` and `s`/`S` in `text_input/input.rs`, through `shell.theme` and `shell.style`.
- The shell projects `shell.style` beside `shell.theme`: a select with the three names, any actor, the same shape as the palette's.
- The native menu has a "style" submenu beside "theme", and the tray carries it.
- The command palette has a "Styles" group after the themes.
- `--theme <name>` keeps the look of each old name: a style's own name brings that style as drawn, any other name the plev base wearing it. The `core` and `hoff` regression baselines are unchanged.

## Validation

- `cargo test -p engine --lib styling::theme`: 108 passed. New: a recolor keeps the style and takes the palette, a flat palette over the dark base is the named theme, and `named` knows the styles and their palettes.
- `cargo test -p uigallery --tests`: 613 unit (606 passed, 7 ignored), 203 suite (6 ignored), 12 in `main` and 1 `edit_literal`; none failed. New: T cycles the palettes and S the styles, each leaves the other axis alone, and a style in its own palette is the theme it was drawn as.
- `cargo fmt --all -- --check` and `cargo clippy -p engine -p uigallery --all-targets`: clean.
- `cargo run -p regress -- check`: 172 of 185 baselines unchanged. The 13 that changed are all the Silences review states, and the same 13 change at the branch point (`7a7cae5a`), before this task: their baselines are from 2026-10-16, before the page's layout changed in task-104j and 104p. No theme or shell control moved.
- The dev mode's gear test (`shell::window::pace`) is flaky under the parallel suite and passes alone; it is not this task's.

## Open

- The Theme page's "Palettes" group applies a palette to the style in use, so its `core` and `hoff` cards are palettes there, not styles. The style is the S key, the menu's "style" submenu and the command palette's "Styles" group.
- The regression baselines still cover only `core` and `hoff`; the other twelve palettes have no captures.
- The task-77 note and [the determinism experiment](../../Research/Exploring/visual-determinism-captures.md) say "the four themes that the T key cycles". They record the T of their time and were not rewritten.

<!-- related: written by tool/tasks/docbase.py index from the relations in the headers; edit the headers, not this list -->
## Related

- [ADR 0028: core theme: the tailwind class lists as button recipes](../../adr/Rendering/0028-core-theme-tailwind-classes-as-recipes/0028-core-theme-tailwind-classes-as-recipes.md)
- [ADR 0057: a native menu is another view of the app's capabilities](../../adr/Interface/0057-native-menus-are-another-view-of-capabilities/0057-native-menus-are-another-view-of-capabilities.md)
- [task-76: platform integration](../task-76-platform-integration/task-76-platform-integration.md)
- [task-77: visual determinism](../task-77-visual-determinism/task-77-visual-determinism.md)
<!-- /related -->
