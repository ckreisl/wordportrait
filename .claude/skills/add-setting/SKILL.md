---
name: add-setting
description: Add, rename or remove a render setting across the core, CLI, TOML file and GUI.
---

# Add a setting

A setting exists in several places, and the compiler finds only some of them.

1. **Core**, `crates/core/src/config.rs`: field with doc comment, default, and a range check in `validate`. Add a case to `invalid_settings_are_named`.
2. **Behaviour**: use the value where it takes effect, passing only the value. Test that it changes what it should and nothing else, as `brighten_keeps_the_layout` does.
3. **CLI and TOML**, `crates/cli/src/settings.rs`: one entry in `settings!` and one line in `into_config`. The help text ends with `[default: …]`.
4. **Example**, `examples/settings.toml`: the default with a short comment. A test compares the file with the real defaults.
5. **GUI**, the settings panel in `crates/gui/src`: a control in the main part if most users want it, otherwise under "Advanced".
6. **README**: a row in the table of goals, only for settings a new user looks for.

Done when `make check` passes and `grep -rn <name> crates examples` shows the setting in each of the places above that applies.
