//! `--bind-shortcut`: bind Super + . to the picker in the user's COSMIC
//! custom shortcuts, keeping the shortcuts already there.

use cosmic::cosmic_config::{self, ConfigGet, ConfigSet};
use cosmic_ext_emoji_picker::emoji;
use cosmic_settings_config::shortcuts::{self, Action, Binding, Shortcuts};
use std::str::FromStr;

const KEY: &str = "Super+period";
/// The picker's binary name before it was renamed to cosmic-ext-emoji-picker.
const OLD_NAME: &str = "cosmic-emoji-picker";

/// The command that opens the picker. Inside a Flatpak the binary's own path
/// only exists in the sandbox, so the shortcut runs the Flatpak instead.
fn command() -> Result<String, String> {
    if let Ok(id) = std::env::var("FLATPAK_ID") {
        return Ok(format!("flatpak run {id}"));
    }
    let exe = std::env::current_exe().map_err(|e| format!("cannot find the picker binary: {e}"))?;
    Ok(exe.to_string_lossy().into_owned())
}

pub fn bind() -> Result<(), String> {
    let command = command()?;

    let context = shortcuts::context().map_err(|e| format!("cannot open the shortcuts config: {e}"))?;
    let mut custom = match context.get::<Shortcuts>("custom") {
        Ok(custom) => custom,
        Err(cosmic_config::Error::NotFound | cosmic_config::Error::NoConfigDirectory) => Shortcuts::default(),
        Err(cosmic_config::Error::GetKey(_, e)) if e.kind() == std::io::ErrorKind::NotFound => {
            Shortcuts::default()
        }
        // Never overwrite a file we could not read.
        Err(e) => return Err(format!("cannot read your custom shortcuts, left them as they are: {e}")),
    };

    // Shortcuts made before the rename (cosmic-emoji-picker) keep their key
    // and now open this binary.
    let mut moved = false;
    for (_, action) in custom.iter_mut() {
        if let Action::Spawn(c) = action {
            if c.rsplit('/').next() == Some(OLD_NAME) {
                *c = command.clone();
                moved = true;
            }
        }
    }
    if moved {
        context
            .set("custom", custom)
            .map_err(|e| format!("cannot save your custom shortcuts: {e}"))?;
        println!("Moved your picker shortcut to {command}");
        return Ok(());
    }

    // Already bound, perhaps to a key the user picked in Settings.
    if custom.iter().any(|(_, action)| matches!(action, Action::Spawn(c) if c == &command)) {
        println!("The picker already has a shortcut");
        return Ok(());
    }

    let binding = Binding::from_str(KEY)?;
    if let Some(other) = custom.0.get(&binding) {
        println!("Super + . is already your shortcut for {other:?}; left it alone.");
        println!("Bind {command} to another key in Settings > Keyboard > Keyboard shortcuts.");
        return Ok(());
    }

    custom.0.insert(binding, Action::Spawn(command));
    context
        .set("custom", custom)
        .map_err(|e| format!("cannot save your custom shortcuts: {e}"))?;
    println!("Super + . opens the picker");
    Ok(())
}

/// Installed as a Flatpak there is no install script to run --bind-shortcut,
/// so the first launch binds Super + . instead. It only tries once, so a
/// shortcut the user later removes or changes is not put back.
pub fn bind_on_first_flatpak_launch() {
    if std::env::var_os("FLATPAK_ID").is_none() {
        return;
    }
    let Some(marker) = emoji::state_home().map(|d| d.join("cosmic-ext-emoji-picker").join("shortcut-bound")) else {
        return;
    };
    if marker.exists() {
        return;
    }
    match bind() {
        Ok(()) => {
            if let Some(dir) = marker.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(&marker, "");
        }
        Err(err) => eprintln!("cosmic-ext-emoji-picker: {err}"),
    }
}
