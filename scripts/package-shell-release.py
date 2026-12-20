#!/usr/bin/env python3
"""Package the complete native Vitrallis build and a SHA-256 sidecar.

Every invocation validates the project license and third-party notice files
so a release payload can never silently omit them. The canonical x86_64
packaging run also stages them beside the bundles; release tooling uploads that
directory, so each published release carries exactly one copy of each notice
beside the architecture bundles."""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path
import struct
import shutil
import subprocess
import tempfile

TARGETS = {'x86_64-unknown-linux-gnu': (2, 62),
           'aarch64-unknown-linux-gnu': (2, 183),
           'armv7-unknown-linux-gnueabihf': (1, 40)}
BINARIES = ('vitrallis', 'vitrallis-terminal', 'vitrallis-notepad', 'vitrallis-files', 'arti')
ARM_BINARIES = BINARIES + ('vitrallis-wayland',)
MAGIC = b'VITRALLIS-BUNDLE'
ROOT = Path(__file__).resolve().parents[1]
SESSION_HELPERS = ('bootstrap.py', 'install-session.py', 'uninstall.py', 'vitrallis-session.py', 'platform-setup.py', 'media-setup.py')
# Required legal companions. Publishing duplicates of the same basename is
# impossible on GitHub releases, so exactly one architecture stages them.
NOTICES = ('LICENSE', 'THIRD_PARTY_NOTICES.md', 'THIRD_PARTY_LICENSES.txt')
NOTICE_LIMITS = {'LICENSE': 64 * 1024,
                 'THIRD_PARTY_NOTICES.md': 1024 * 1024,
                 'THIRD_PARTY_LICENSES.txt': 16 * 1024 * 1024}
NOTICE_TARGET = 'x86_64-unknown-linux-gnu'


def arti_contract():
    path = ROOT / 'integrations/pocketchip/install-session.py'
    spec = importlib.util.spec_from_file_location('release_arti_contract', path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def inventory(directory, target, version, runner):
    entries = []
    elf_class, machine = TARGETS[target]
    for name in (ARM_BINARIES if target == 'armv7-unknown-linux-gnueabihf' else BINARIES):
        binary = directory / name
        if binary.is_symlink() or not binary.is_file() or not 64 <= binary.stat().st_size <= 64 * 1024 * 1024:
            raise ValueError('Missing or invalid bundled executable: ' + name)
        with binary.open('rb') as stream:
            header = stream.read(64)
            if (header[:4] != b'\x7fELF' or header[4:7] != bytes([elf_class, 1, 1])
                    or int.from_bytes(header[16:18], 'little') not in (2, 3)
                    or int.from_bytes(header[18:20], 'little') != machine):
                raise ValueError('Executable does not match the release target: ' + name)
            if target == 'armv7-unknown-linux-gnueabihf':
                _, _, elf_version, _, phoff, _, flags, ehsize, phsize, phcount = struct.unpack_from('<HHIIIIIHHH', header, 16)
                if (elf_version != 1 or flags & 0xff000000 != 0x05000000 or flags & 0x600 != 0x400
                        or ehsize != 52 or phsize != 32 or not phcount or phoff < 52
                        or phoff + phsize * phcount > binary.stat().st_size):
                    raise ValueError('Executable does not have the ARM EABI5 hard-float ABI: ' + name)
            stream.seek(0)
            digest = hashlib.file_digest(stream, 'sha256').digest()
        command = ([str(runner)] if runner is not None else []) + [str(binary.resolve()), '--version']
        output = subprocess.check_output(command, timeout=5, text=True)
        if name == 'arti':
            checker = arti_contract()
            help_text = subprocess.check_output(
                [*command[:-1], 'proxy', '--help'], timeout=5, text=True)
            valid = checker.supported_arti(output) and checker.arti_proxy_help(help_text)
        else:
            valid = output.strip() == name + ' ' + version
        if not valid:
            raise ValueError('Executable version does not match Cargo metadata: ' + name)
        entries.append((binary, binary.stat().st_size, digest))
    return entries


def release_notices():
    """Validate and read the legal notices every release payload must carry."""
    notices = {}
    for name in NOTICES:
        source = ROOT / name
        if source.is_symlink() or not source.is_file():
            raise ValueError('Missing release legal notice: ' + name)
        size = source.stat().st_size
        if not 0 < size <= NOTICE_LIMITS[name]:
            raise ValueError('Invalid release legal notice: ' + name)
        data = source.read_bytes()
        if not data.strip():
            raise ValueError('Empty release legal notice: ' + name)
        notices[name] = data
    return notices


def write_release_installer(stage, tag):
    source = ROOT / 'integrations/pocketchip/bootstrap.sh'
    if source.is_symlink() or not source.is_file() or not 0 < source.stat().st_size <= 256 * 1024:
        raise ValueError('Missing or unsafe PocketCHIP bootstrap.sh')
    script = source.read_bytes()
    raw_url = b'https://raw.githubusercontent.com/csd113/Vitrallis-Shell/main/integrations/pocketchip/bootstrap.py'
    release_url = f'https://github.com/csd113/Vitrallis-Shell/releases/download/{tag}/bootstrap.py'.encode()
    execute = b'python3 -I "$vitrallis_tmp/bootstrap.py"'
    if script.count(raw_url) != 1 or script.count(execute) != 1:
        raise ValueError('PocketCHIP bootstrap.sh no longer matches the release installer template')
    digest = hashlib.sha256((stage / 'bootstrap.py').read_bytes()).hexdigest().encode()
    verify_and_execute = (
        b'(cd "$vitrallis_tmp" && printf \'%s  bootstrap.py\\n\' ' + digest +
        b' | sha256sum -c -) || fail \'Release bootstrap.py checksum mismatch.\'\n' +
        execute + f' --release {tag}'.encode()
    )
    script = script.replace(raw_url, release_url).replace(execute, verify_and_execute)
    (stage / 'bootstrap.sh').write_bytes(script)
    (stage / 'bootstrap.sh.sha256').write_text(hashlib.sha256(script).hexdigest() + '  bootstrap.sh\n')


def battery_helper(data, entries):
    """Pin the privileged copy and its warning renderer to the verified ARM pair."""
    unit = ROOT / 'integrations/pocketchip/vitrallis-battery.service'
    if unit.is_symlink() or not unit.is_file() or not 0 < unit.stat().st_size <= 8192:
        raise ValueError('Missing or unsafe battery service')
    hashes = {path.name: digest.hex() for path, _, digest in entries}
    for key, value in (('BATTERY_PAIR', (hashes['vitrallis'], hashes['vitrallis-wayland'])),
                       ('BATTERY_UNIT', unit.read_bytes())):
        marker = (key + ' = None\n').encode()
        if data.count(marker) != 1:
            raise ValueError('Battery platform helper template mismatch')
        data = data.replace(marker, (key + ' = ' + repr(value) + '\n').encode())
    return data


def package(directory, target, output, tag, runner=None):
    metadata = json.loads(subprocess.check_output(
        ['cargo', 'metadata', '--no-deps', '--locked', '--format-version', '1'], cwd=ROOT))
    version = next(p['version'] for p in metadata['packages'] if p['name'] == 'vitrallis-shell')
    if tag != 'v' + version:
        raise ValueError('Release tag must equal v plus the Cargo workspace version')
    if output.exists() or output.is_symlink():
        raise ValueError('Output directory already exists; refusing to overwrite release artifacts')
    notices = release_notices()
    entries = inventory(directory, target, version, runner)
    contract = handoff_contract()
    name = (contract.BUNDLE if target == 'armv7-unknown-linux-gnueabihf' else
            'vitrallis-' + target + '-' + contract.BUNDLE_ABI + '.vtrbundle')
    output = output.absolute()
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='.vitrallis-release-', dir=output.parent) as temporary:
        stage = Path(temporary) / 'artifacts'
        stage.mkdir()
        write_bundle(stage, name, entries)
        if target == 'armv7-unknown-linux-gnueabihf':
            for helper in SESSION_HELPERS:
                source = ROOT / 'integrations/pocketchip' / helper
                if source.is_symlink() or not source.is_file() or not 0 < source.stat().st_size <= 256 * 1024:
                    raise ValueError('Missing or unsafe ARMv7 Linux helper: ' + helper)
                data = source.read_bytes()
                if helper == 'platform-setup.py':
                    data = battery_helper(data, entries)
                compile(data, str(source), 'exec')
                (stage / helper).write_bytes(data)
                (stage / (helper + '.sha256')).write_text(hashlib.sha256(data).hexdigest() + '  ' + helper + '\n')
            write_release_installer(stage, tag)
        if target == NOTICE_TARGET:
            for filename, data in notices.items():
                notice = stage / filename
                notice.write_bytes(data)
                notice.chmod(0o644)
        stage.rename(output)


def write_bundle(stage, name, entries):
    artifact = stage / name
    with artifact.open('xb') as bundle:
        bundle.write(MAGIC)
        for binary, size, expected in entries:
            bundle.write(struct.pack('<Q', size) + expected)
            digest = hashlib.sha256()
            remaining = size
            with binary.open('rb') as stream:
                while remaining:
                    chunk = stream.read(min(65536, remaining))
                    if not chunk:
                        raise ValueError('Executable changed during packaging: ' + binary.name)
                    digest.update(chunk)
                    bundle.write(chunk)
                    remaining -= len(chunk)
                if stream.read(1) or digest.digest() != expected:
                    raise ValueError('Executable changed during packaging: ' + binary.name)
    with artifact.open('rb') as stream:
        digest = hashlib.file_digest(stream, 'sha256').hexdigest()
    (stage / (name + '.sha256')).write_text(digest + '  ' + name + '\n')


def handoff_contract():
    path = ROOT / 'integrations/pocketchip/bootstrap.py'
    spec = importlib.util.spec_from_file_location('bootstrap', path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def package_handoff(directory, target, output, tag, runner, wayland):
    """Finish the matched release only after both builds pass their probes."""
    contract = handoff_contract()
    if target != 'armv7-unknown-linux-gnueabihf' or output.exists() or output.is_symlink():
        raise ValueError('Expected ARMv7 and a new release directory')
    entries = inventory(directory, target, tag.removeprefix('v'), runner)
    probe = ([str(runner)] if runner else []) + [str(directory / 'vitrallis'), '--handoff-pin']
    pin = subprocess.check_output(probe, timeout=5, text=True).strip()
    if pin != contract.handoff_pin(wayland):
        raise ValueError('X11 upgrade does not match this Wayland package')
    with tempfile.TemporaryDirectory(dir=output.parent) as temporary:
        stage = Path(temporary) / 'release'
        shutil.copytree(wayland, stage)
        name = contract.HANDOFF_BUNDLE
        write_bundle(stage, name, entries[:-1])
        generation = 'generations/' + (stage / (name + '.sha256')).read_text().split()[0]
        installer = stage / 'install-session.py'
        data = installer.read_bytes()
        marker = b'BRIDGE_GENERATION = None\n'
        if data.count(marker) != 1:
            raise ValueError('Missing X11 upgrade marker')
        data = data.replace(marker, ('BRIDGE_GENERATION = ' + repr(generation) + '\n').encode())
        compile(data, str(installer), 'exec')
        installer.write_bytes(data)
        (stage / 'install-session.py.sha256').write_text(
            hashlib.sha256(data).hexdigest() + '  install-session.py\n')
        if contract.handoff_pin(stage, generation) != pin:
            raise ValueError('Upgrade payload changed during packaging')
        stage.rename(output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--bin-dir', required=True, type=Path)
    parser.add_argument('--target', required=True, choices=TARGETS)
    parser.add_argument('--output', required=True, type=Path)
    parser.add_argument('--tag', required=True)
    parser.add_argument('--runner', type=Path, help='Local emulator for cross-built executables')
    parser.add_argument('--wayland', type=Path, help='Finish an ARM release with its X11 handoff')
    parser.add_argument('--print-pin', action='store_true')
    args = parser.parse_args()
    try:
        if args.print_pin:
            print(handoff_contract().handoff_pin(args.output))
            return
        if args.wayland:
            package_handoff(args.bin_dir, args.target, args.output, args.tag, args.runner, args.wayland)
            return
        package(args.bin_dir, args.target, args.output, args.tag, args.runner)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        parser.exit(1, f'Vitrallis release packaging failed: {error}\n')


if __name__ == '__main__':
    main()
