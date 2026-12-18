//! `--bind-shortcut`: bind Super + . to the picker in the user's COSMIC
//! custom shortcuts, keeping the shortcuts already there.

use cosmic::cosmic_config::{self, ConfigGet, ConfigSet};
use cosmic_settings_config::shortcuts::{self, Action, Binding, Shortcuts};
use std::str::FromStr;

const KEY: &str = "Super+period";

pub fn bind() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("cannot find the picker binary: {e}"))?;
    let command = exe.to_string_lossy().into_owned();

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
