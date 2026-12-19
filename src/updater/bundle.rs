//! Fixed inventory streaming bundle: no archive paths, compression, or arbitrary entries.
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::Path,
};
pub const MAGIC: &[u8; 16] = b"VITRALLIS-BUNDLE";
const POCKETCHIP: bool = cfg!(all(target_os = "linux", target_arch = "arm"));
const COUNT: usize = if POCKETCHIP { 6 } else { 5 };
pub const BINARIES: [&str; COUNT] = [
    "vitrallis",
    "vitrallis-terminal",
    "vitrallis-notepad",
    "vitrallis-files",
    "arti",
    #[cfg(all(target_os = "linux", target_arch = "arm"))]
    "vitrallis-wayland",
];
pub const MAX_BINARY: u64 = 64 * 1024 * 1024;
pub const MAX_BUNDLE: u64 = 16 + (if POCKETCHIP { 6 } else { 5 }) * (40 + MAX_BINARY);

pub fn unpack(
    input: &mut impl Read,
    directory: &Path,
    verify: impl Fn(&[u8]) -> Result<(), String>,
) -> Result<[u8; 32], String> {
    let mut magic = [0; 16];
    input.read_exact(&mut magic).map_err(|e| e.to_string())?;
    if &magic != MAGIC {
        return Err("Invalid Vitrallis bundle header".into());
    }
    let mut shell_digest = [0; 32];
    for (index, name) in BINARIES.iter().enumerate() {
        let digest = extract(input, &directory.join(name), &verify)?;
        if index == 0 {
            shell_digest = digest;
        }
    }
    let mut extra = [0; 1];
    if input.read(&mut extra).map_err(|e| e.to_string())? != 0 {
        return Err("Unexpected trailing bundle content".into());
    }
    File::open(directory)
        .and_then(|dir| dir.sync_all())
        .map_err(|e| e.to_string())?;
    Ok(shell_digest)
}
fn extract(
    input: &mut impl Read,
    path: &Path,
    verify: &impl Fn(&[u8]) -> Result<(), String>,
) -> Result<[u8; 32], String> {
    let mut size = [0; 8];
    let mut expected = [0; 32];
    input
        .read_exact(&mut size)
        .and_then(|()| input.read_exact(&mut expected))
        .map_err(|e| e.to_string())?;
    let binary_size = u64::from_le_bytes(size);
    if !(64..=MAX_BINARY).contains(&binary_size) {
        return Err("Bundle executable has an invalid size".into());
    }
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .map_err(|e| e.to_string())?;
    let mut buffer = [0; 16384];
    let mut hash = Sha256::new();
    let mut remaining = binary_size;
    let mut header = [0; 64];
    input.read_exact(&mut header).map_err(|e| e.to_string())?;
    verify(&header)?;
    output.write_all(&header).map_err(|e| e.to_string())?;
    hash.update(header);
    remaining = remaining
        .checked_sub(64)
        .ok_or("Bundle header exceeds executable size")?;
    let buffer_size = u64::try_from(buffer.len()).map_err(|error| error.to_string())?;
    while remaining > 0 {
        let count = usize::try_from(remaining.min(buffer_size))
            .map_err(|error| format!("Bundle size: {error}"))?;
        let chunk = buffer
            .get_mut(..count)
            .ok_or("Bundle read exceeds buffer")?;
        input
            .read_exact(chunk)
            .and_then(|()| output.write_all(chunk))
            .map_err(|e| e.to_string())?;
        hash.update(chunk);
        remaining = remaining
            .checked_sub(u64::try_from(count).map_err(|error| error.to_string())?)
            .ok_or("Bundle read exceeds remaining executable size")?;
    }
    let digest: [u8; 32] = hash.finalize().into();
    if digest != expected {
        return Err(format!("Bundle checksum failed: {}", path.display()));
    }
    output
        .set_permissions(std::fs::Permissions::from_mode(0o755))
        .and_then(|()| output.sync_all())
        .map_err(|e| e.to_string())?;
    Ok(digest)
}

#[cfg(test)]
pub fn fixture(payloads: &[Vec<u8>; COUNT]) -> Vec<u8> {
    let mut bytes = MAGIC.to_vec();
    for payload in payloads {
        bytes.extend_from_slice(
            &u64::try_from(payload.len())
                .unwrap_or(u64::MAX)
                .to_le_bytes(),
        );
        bytes.extend_from_slice(&Sha256::digest(payload));
        bytes.extend_from_slice(payload);
    }
    bytes
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_inventory_hashes_and_truncation() -> Result<(), Box<dyn std::error::Error>> {
        let data = fixture(&[
            vec![0; 64],
            vec![1; 64],
            vec![2; 64],
            vec![3; 64],
            vec![4; 64],
            #[cfg(all(target_os = "linux", target_arch = "arm"))]
            vec![5; 64],
        ]);
        let scratch = crate::test_support::Scratch::new()?;
        let target = scratch.0.join("valid");
        std::fs::create_dir(&target)?;
        let _package_digest = unpack(&mut data.as_slice(), &target, |_| Ok(()))?;
        for (i, name) in BINARIES.iter().enumerate() {
            assert_eq!(
                std::fs::read(target.join(name))?,
                vec![u8::try_from(i)?; 64]
            );
        }
        for (i, bad) in [
            (*data
                .get(..data.len().checked_sub(1).ok_or("Empty package fixture")?)
                .ok_or("Missing fixture element")?)
            .to_vec(),
            {
                let mut d = data.clone();
                d.push(1);
                d
            },
            {
                let mut d = data.clone();
                *d.get_mut(56).ok_or("Missing checksum fixture")? ^= 1;
                d
            },
        ]
        .iter()
        .enumerate()
        {
            let dir = scratch.0.join(format!("bad-{i}"));
            std::fs::create_dir(&dir)?;
            assert!(unpack(&mut bad.as_slice(), &dir, |_| Ok(())).is_err());
        }
        Ok(())
    }
}
