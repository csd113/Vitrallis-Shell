#![forbid(unsafe_code)]

// Both Python entry points must remain standalone on the device. Read only
// their single-quoted contract declarations at build time, without executing
// Python or introducing a second compatibility table.
fn declare(source: &str, name: &str) -> Result<(), String> {
    let prefix = format!("{name} = '");
    let mut values = source
        .lines()
        .filter_map(|line| line.strip_prefix(&prefix)?.strip_suffix('\''));
    let value = values.next().ok_or_else(|| format!("Missing {name}"))?;
    if values.next().is_some() || value.is_empty() || value.contains(['\'', '\\']) {
        return Err(format!("Invalid {name}"));
    }
    println!("cargo:rustc-env={name}={value}");
    Ok(())
}

fn main() -> Result<(), String> {
    let target = std::env::var("TARGET").map_err(|error| error.to_string())?;
    println!("cargo:rustc-env=VITRALLIS_BUILD_TARGET={target}");
    for key in ["BUNDLE_ABI", "WAYLAND_ABI"] {
        declare(include_str!("integrations/pocketchip/bootstrap.py"), key)?;
    }
    for key in ["ARTI_MINIMUM", "ARTI_USAGE", "ARTI_OPTION"] {
        declare(
            include_str!("integrations/pocketchip/install-session.py"),
            key,
        )?;
    }
    Ok(())
}
