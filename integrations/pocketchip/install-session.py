#!/usr/bin/python3
"""Install a verified PocketCHIP bundle as the desktop in place of PocketHome."""
import fcntl
import argparse
import ctypes
import hashlib
import json
import os
import platform
import pwd
import re
import resource
import signal
import subprocess
from pathlib import Path
import stat
import struct
import sys
import tempfile
import time

if sys.version_info < (3, 11):
    raise SystemExit("Vitrallis installer requires Python 3.11 or newer")


# The self-contained remover owns the shared filesystem guards so it remains
# runnable after the installer helper has been removed during final cleanup.
sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
try:
    from uninstall import BINARIES, HELPERS, MAGIC, atomic, file_digest, make_directories, pointer, read_file, safe, configure_session, validate_receipt
except ImportError as error:
    raise SystemExit('Keep uninstall.py beside install-session.py: ' + str(error)) from error


def preflight():
    if os.getuid() < 1000 or os.geteuid() != os.getuid():
        raise ValueError('Run as your normal desktop user, without sudo')
    if platform.system() != 'Linux' or platform.machine() not in ('armv7l', 'armv8l'):
        raise ValueError('This bundle requires 32-bit ARMv7 Linux (armhf)')
    if b'nextthing,pocketchip' not in Path('/sys/firmware/devicetree/base/compatible').read_bytes().split(b'\0'):
        raise ValueError('Requires a PocketCHIP; other ARM boards are unsupported')
    if Path.home().resolve() != Path(pwd.getpwuid(os.getuid()).pw_dir).resolve():
        raise ValueError('HOME must be your normal desktop account home directory')
    release = Path('/etc/os-release').read_text()
    fields = {}
    for line in release.splitlines():
        key, separator, value = line.partition('=')
        if separator and key in ('ID', 'VERSION_ID'):
            if key in fields:
                raise ValueError('Ambiguous Debian identity in /etc/os-release')
            match = re.fullmatch(r'"([A-Za-z0-9]+)"|([A-Za-z0-9]+)', value)
            if match is None:
                raise ValueError('Malformed Debian identity in /etc/os-release')
            fields[key] = match.group(1) or match.group(2)
    if fields.get('ID') != 'debian' or fields.get('VERSION_ID') not in ('12', '13'):
        raise ValueError('Requires Debian 12 or 13; original Jessie and unvalidated releases are unsupported')
    if subprocess.check_output(['/usr/bin/dpkg', '--print-architecture'], timeout=5, text=True).strip() != 'armhf':
        raise ValueError('Requires the Debian ARM hard-float ABI (armhf)')
    libc = subprocess.check_output(['/usr/bin/getconf', 'GNU_LIBC_VERSION'], timeout=5, text=True)
    match = re.fullmatch(r'glibc ([0-9]+)\.([0-9]+)\s*', libc)
    if match is None or tuple(map(int, match.groups())) < (2, 36):
        raise ValueError('Requires glibc 2.36 or newer')
    class Version(ctypes.Structure):
        _fields_ = [('major', ctypes.c_uint8), ('minor', ctypes.c_uint8), ('patch', ctypes.c_uint8)]
    sdl = ctypes.CDLL('libSDL2-2.0.so.0')
    sdl.SDL_GetVersion.argtypes = [ctypes.POINTER(Version)]
    sdl.SDL_GetVersion.restype = None
    version = Version()
    sdl.SDL_GetVersion(ctypes.byref(version))
    if (version.major, version.minor, version.patch) < (2, 26, 5):
        raise ValueError('Requires SDL2 2.26.5 or newer')
    for name in ('python3', 'curl', 'systemctl', 'loginctl', 'bwrap'):
        if not os.access('/usr/bin/' + name, os.X_OK):
            raise ValueError('Missing runtime prerequisite: /usr/bin/' + name)
    sdl.SDL_GetVideoDriver.argtypes = [ctypes.c_int]
    sdl.SDL_GetVideoDriver.restype = ctypes.c_char_p
    if b'wayland' not in {sdl.SDL_GetVideoDriver(i) for i in range(sdl.SDL_GetNumVideoDrivers())}:
        raise ValueError('SDL2 lacks the native Wayland video driver')
    for library in ('libEGL.so.1', 'libGLESv2.so.2', 'libdrm.so.2', 'libgbm.so.1',
                    'libseat.so.1', 'libinput.so.10', 'libxkbcommon.so.0',
                    'libwayland-client.so.0', 'libwayland-egl.so.1', 'libwayland-cursor.so.0'):
        ctypes.CDLL(library)
    if not Path('/usr/share/X11/xkb/symbols/pocketchip').is_file():
        raise ValueError('Missing the PocketCHIP keyboard layout')
    require_stopped_session()


def require_stopped_session(*, x11=False):
    if x11:
        state = subprocess.check_output(
            ['/usr/bin/systemctl', '--user', 'show', 'vitrallis-session.service',
             '--property=ActiveState', '--value'], timeout=8, text=True)
        if state.strip() != 'inactive':
            raise ValueError('Stop the Vitrallis 1.0.6 desktop before upgrading')
    stage = Path.home() / '.local/share/vitrallis/.vitrallis-update'
    path = stage / 'session'
    safe(path)
    if path.exists():
        with path.open('r') as session:
            try:
                fcntl.flock(session, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError as error:
                raise ValueError('Exit Vitrallis before installing') from error


def atomic_pointer(path, target):
    temporary = path.with_name('.' + path.name + '-next')
    if temporary.exists() or temporary.is_symlink():
        raise ValueError('Unexpected build pointer staging file: ' + str(temporary))
    os.symlink(target, temporary)
    try:
        os.replace(temporary, path)
        directory = os.open(path.parent, os.O_RDONLY | os.O_DIRECTORY)
        try:
            os.fsync(directory)
        finally:
            os.close(directory)
    finally:
        temporary.unlink(missing_ok=True)


def limit_probe_output():
    # Installer is single-threaded. Bound the child's regular stdout/stderr file
    # before exec, so a broken --version cannot fill memory or the staging disk.
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    resource.setrlimit(resource.RLIMIT_FSIZE, (4096, 4096))


def bounded_probe(executable, *args):
    with tempfile.TemporaryFile() as output:
        subprocess.run([str(executable), *args], stdin=subprocess.DEVNULL,
                       stdout=output, stderr=output, timeout=5, check=True,
                       preexec_fn=limit_probe_output)
        output.seek(0)
        return output.read(4097).decode('ascii')


# Runtime compatibility is independent of the publisher archive pin.
# The packager imports these checks. build.rs consumes the same literals.
ARTI_MINIMUM = '2.7.0'
ARTI_USAGE = 'Usage: arti proxy'
ARTI_OPTION = '--config'


def supported_arti(text):
    line = text.split('\n', 1)[0].rstrip('\r')
    if len(line) > 85:
        return False
    match = re.fullmatch(r'Arti (0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?', line)
    if not match:
        return False
    version = tuple(map(int, match.groups()))
    minimum = tuple(map(int, ARTI_MINIMUM.split('.')))
    return max(version) < 2**64 and version[0] == minimum[0] and version >= minimum


def arti_proxy_help(text):
    return (any(line.startswith(ARTI_USAGE + ' ') for line in text.splitlines())
            and ARTI_OPTION in text.split())


def verify_versions(generation, expected=None):
    for name in BINARIES:
        executable = generation / name
        text = bounded_probe(executable, '--version')
        if name == 'arti':
            if not supported_arti(text):
                raise ValueError('Bundled executable version mismatch: arti')
            if not arti_proxy_help(bounded_probe(executable, 'proxy', '--help')):
                raise ValueError('Bundled Arti does not support the required proxy configuration')
            continue
        text = text.strip()
        match = re.fullmatch(re.escape(name) + r' ([0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?)', text)
        if match is None or (expected is not None and expected != match.group(1)):
            raise ValueError('Bundled executable version mismatch: ' + name)
        expected = match.group(1)


def extract_bundle(bundle, stage):
    safe(bundle)
    fd = os.open(bundle, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    whole = hashlib.sha256()
    with os.fdopen(fd, 'rb') as stream:
        if not stat.S_ISREG(os.fstat(stream.fileno()).st_mode):
            raise ValueError('Expected a regular native bundle')
        def read_exact(count):
            data = stream.read(count)
            if len(data) != count:
                raise ValueError('Incomplete native bundle')
            whole.update(data)
            return data
        if read_exact(16) != MAGIC:
            raise ValueError('Expected a complete Vitrallis native bundle')
        for name in BINARIES:
            size = struct.unpack('<Q', read_exact(8))[0]
            expected = read_exact(32)
            if not 64 <= size <= 64 * 1024 * 1024:
                raise ValueError('Invalid bundled executable size: ' + name)
            header = read_exact(64)
            validate_arm(header, size)
            digest = hashlib.sha256(header)
            with (stage / name).open('xb') as output:
                output.write(header)
                remaining = size - 64
                while remaining:
                    data = read_exact(min(65536, remaining))
                    output.write(data)
                    digest.update(data)
                    remaining -= len(data)
                output.flush()
                os.fsync(output.fileno())
            if digest.digest() != expected:
                raise ValueError('Bundled executable checksum failed: ' + name)
            (stage / name).chmod(0o755)
        if stream.read(1):
            raise ValueError('Unexpected trailing bundle content')
    directory = os.open(stage, os.O_RDONLY | os.O_DIRECTORY)
    try:
        os.fsync(directory)
    finally:
        os.close(directory)
    return whole.hexdigest()


def validate_arm(header, size):
    if len(header) < 52 or header[:7] != b'\x7fELF\x01\x01\x01':
        raise ValueError('Expected a little-endian 32-bit ARM ELF binary')
    kind, machine, version, _, phoff, _, flags, ehsize, phsize, phcount = struct.unpack_from('<HHIIIIIHHH', header, 16)
    if (kind not in (2, 3) or machine != 40 or version != 1 or ehsize != 52
            or phsize != 32 or not phcount or phoff < 52
            or phoff + phsize * phcount > size
            or flags & 0xff000000 != 0x05000000 or flags & 0x600 != 0x400):
        raise ValueError('Expected a complete ARM EABI5 hard-float executable')


def load_inputs(source, home):
    if any(c in str(home) for c in '\r\n\0"\\%'):
        raise ValueError('Unsupported home directory characters')
    helpers = {}
    for name in HELPERS:
        path = source / name
        helpers[name] = read_file(path)
        compile(helpers[name], str(path), 'exec')
    return helpers


def install(bundle, source, home, expected_version=None, *, platform_payload=None):
    preflight()
    inputs = load_inputs(source, home)
    target = home / '.local/share/vitrallis'
    safe(home / '.local/share/vitrallis-backups/.preflight')
    make_directories(target)
    stage = target / '.vitrallis-update'
    make_directories(stage, 0o700)
    if stage.stat().st_uid != os.getuid() or stage.stat().st_mode & 0o077:
        raise ValueError('Native update staging must be private to this user')
    lock_path = stage / 'lock'
    safe(lock_path)
    fd = os.open(lock_path, os.O_CREAT | os.O_RDWR | os.O_NOFOLLOW, 0o600)
    with os.fdopen(fd, 'a+') as lock:
        if os.fstat(lock.fileno()).st_nlink != 1:
            raise ValueError('Refusing hardlinked install lock')
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        require_stopped_session()
        if (stage / 'removal').exists() or (stage / 'removal').is_symlink():
            raise ValueError('Uninstall recovery is pending; rerun the local uninstaller first')
        for name in ('.current-next', '.previous-next'):
            stale = target / name
            if stale.exists() or stale.is_symlink():
                pointer(stale)  # Validate only our fixed relative generation format.
                stale.unlink()
        with tempfile.TemporaryDirectory(prefix='install-', dir=stage) as temporary:
            generation = Path(temporary) / 'generation'
            generation.mkdir(mode=0o755)
            digest = extract_bundle(bundle, generation)
            verify_versions(generation, expected_version)
            install_locked(generation, digest, home, inputs, source, platform_payload)


# The admin process never opens a path in the user's home or download
# directory. Only the in-memory platform helper authenticated by the bridge
# crosses this boundary. Its battery pair is pinned by the packager.
PROVISION = """
import hashlib, os, pathlib, pwd, subprocess, sys, tempfile
data = sys.stdin.buffer.read(262145)
if len(data) > 262144 or hashlib.sha256(data).hexdigest() != sys.argv[1]:
    sys.exit('Platform helper verification failed')
user = pwd.getpwuid(int(os.environ['SUDO_UID'])).pw_name
with tempfile.TemporaryDirectory(dir='/run') as private:
    helper = pathlib.Path(private) / 'platform-setup.py'
    helper.write_bytes(data)
    subprocess.run(['/usr/bin/python3', '-I', str(helper), '--install-user', user], check=True)
"""


def provision_verified(payload):
    print('Setting up system services, including Bluetooth recovery at boot. Keep power connected.')
    subprocess.run(['/usr/bin/sudo', '-n', '--', '/usr/bin/python3', '-I', '-c',
                    PROVISION, hashlib.sha256(payload).hexdigest()], input=payload, check=True)


def handoff(bundle, source, version, prepare, payload):
    home = Path.home()
    target = home / '.local/share/vitrallis'
    current = pointer(target / 'current')
    if not BRIDGE_GENERATION or current != BRIDGE_GENERATION:
        raise ValueError('Start setup from the X11 upgrade assistant')
    receipt = json.loads(read_file(target / 'installed.json'))
    desktop_transition(home, receipt, {}, current, {}, {}, running=True)
    for name in HELPERS + ('launch',):
        if hashlib.sha256(read_file(target / name)).hexdigest() != receipt[name]:
            raise ValueError('Edited desktop helper: ' + name)
    for marker in (target / '.installation-pending', target / '.vitrallis-update/removal'):
        if marker.exists() or marker.is_symlink():
            raise ValueError('Finish pending installation recovery first')
    tor_defaults(home, {})
    username = pwd.getpwuid(os.getuid()).pw_name
    subprocess.run([sys.executable, '-I', str(source / 'platform-setup.py'),
                    '--check-user', username], check=True, timeout=90)
    print('Approve desktop setup with your device password. Ctrl+C cancels.')
    stopped = False
    try:
        # Invalidate before validation. Combining -k with -v can suppress
        # timestamp creation, leaving the subsequent noninteractive calls unusable.
        subprocess.run(['/usr/bin/sudo', '-k'], timeout=5, check=True)
        try:
            subprocess.run(['/usr/bin/sudo', '-v'], timeout=90, check=True)
        except subprocess.SubprocessError as error:
            raise ValueError('Administrator approval failed. X11 is still active.') from error
        if subprocess.run(['/bin/sh', '-c', prepare], check=False).returncode:
            raise ValueError('Debian setup failed. Check the message above before retrying.')
        preflight()
        subprocess.run(['/usr/bin/sudo', '-n', '-v'], timeout=5, check=True)
        print('Closing the X11 desktop. Keep power connected.')
        for sig in (signal.SIGINT, signal.SIGHUP):
            signal.signal(sig, signal.SIG_IGN)
        stopped = True
        subprocess.run([sys.executable, '-I', str(target / 'vitrallis-session.py'), 'stop'],
                       check=True, timeout=30)
        require_stopped_session(x11=True)
        print('Installing Wayland and checking the new login...')
        install(bundle, source, home, version, platform_payload=payload)
    except BaseException:
        if stopped and pointer(target / 'current') == current:
            print('Setup failed. Returning to the X11 desktop.')
            subprocess.run([str(target / 'launch')], check=False, timeout=20)
        raise
    finally:
        subprocess.run(['/usr/bin/sudo', '-k'], check=False, timeout=5)


def setup_platform(source):
    """Privilege is confined to explicit platform provisioning, never the shell."""
    username = pwd.getpwuid(os.getuid()).pw_name
    # Check the real boot selection and both trees without privilege or writes.
    # The privileged helper repeats these checks under its lock before mutation.
    subprocess.run([sys.executable, '-I', str(source / 'platform-setup.py'),
                    '--check-user', username], check=True, timeout=90)
    print('Configuring PocketCHIP GPU support, Bluetooth recovery at boot, scoped backlight access and '
          'system battery warnings and emergency poweroff. '
          'The system may request your administrator password.', flush=True)
    subprocess.run(['/usr/bin/sudo', '--', '/usr/bin/python3', '-I',
                    str(source / 'platform-setup.py'), '--install-user', username],
                   check=True)
    print('Enabling the fixed FFmpeg installation action for Media Carousel. '
          'No multimedia packages are installed until requested in the app.', flush=True)
    subprocess.run(['/usr/bin/sudo', '--', '/usr/bin/python3', '-I',
                    str(source / 'media-setup.py'), '--user', pwd.getpwuid(os.getuid()).pw_name],
                   check=True)
    state = Path('/var/lib/vitrallis-pocketchip/gpu-status.json')
    status = json.loads(state.read_bytes())
    if status.get('reboot_required') is True:
        print('REBOOT REQUIRED: restart PocketCHIP to activate GPU OPP support.', flush=True)
    elif status.get('trace_configured') is False:
        print('GPU utilization is unavailable: ' + status.get('trace_error', 'inspect platform setup status'), flush=True)


def tor_defaults(home, writes):
    """Validate all owned service paths before the installation transaction."""
    root = home / '.local/share/vitrallis/tor'
    directories = [root, root / 'cache', root / 'state']
    for path in directories:
        safe(path / ".permission-check")
        if path.exists() and (not path.is_dir() or path.stat().st_uid != os.getuid()
                              or stat.S_IMODE(path.stat().st_mode) != 0o700):
            raise ValueError('Tor directories must be private (0700): ' + str(path))
    config = home / '.config/vitrallis/tor.json'
    safe(config)
    if config.exists():
        def unique(pairs):
            result = {}
            for key, value in pairs:
                if key in result: raise ValueError('Duplicate Tor setting')
                result[key] = value
            return result
        value = json.loads(read_file(config, 4096), object_pairs_hook=unique)
        if (not isinstance(value, dict) or set(value) != {'startup'}
                or value['startup'] not in ('on-demand', 'always-on', 'disabled')):
            raise ValueError('Malformed Tor startup configuration')
        if stat.S_IMODE(config.stat().st_mode) != 0o600:
            raise ValueError('Tor startup configuration must be private (0600)')
    else:
        writes[config] = (b'{"startup":"on-demand"}\n', 0o600)
    return directories


# Filled only after packaging the five-record build. Never trust a receipt,
# version string or directory name to identify the handoff executable.
BRIDGE_GENERATION = None
X11_GENERATION = 'generations/845153458f324f67dd54616d5296ff8f2593d1c5bf87e9af0457c32316ef00be'
X11_SHELL = 'eb72bbd5ad9a0ab318a0b032db87f6c63b06d9f913f847e986b8f245810b3d97'
X11_STARTUP = re.compile(
    rb'(?m)^[ \t]*(?P<block>-- BEGIN Vitrallis startup\n-- Replaces: '
    rb"""(?P<command>awful\.spawn(?:\.with_shell)?\((?P<q>['"])pocket-home(?P=q)(?:,[ \t]*false)?\))"""
    rb"\nrequire\('awful'\)\.spawn\(\{os\.getenv\('HOME'\) \.\. '/\.local/share/vitrallis/launch'\}, false\)"
    rb'\n-- END Vitrallis startup)[ \t]*\r?$')


def verify_bridge(target, current):
    if (not BRIDGE_GENERATION or current != BRIDGE_GENERATION
            or pointer(target / 'previous') != X11_GENERATION
            or file_digest(target / X11_GENERATION / 'vitrallis').hex() != X11_SHELL):
        raise ValueError('Expected the official X11 upgrade from 1.0.6')
    generation = target / current
    if {p.name for p in generation.iterdir()} != set(BINARIES[:-1]):
        raise ValueError('Unexpected X11 upgrade inventory')
    whole = hashlib.sha256(MAGIC)
    for name in BINARIES[:-1]:
        path = generation / name
        digest = file_digest(path)
        whole.update(struct.pack('<Q', path.stat().st_size) + digest)
        with path.open('rb') as stream:
            for chunk in iter(lambda: stream.read(65536), b''):
                whole.update(chunk)
    if 'generations/' + whole.hexdigest() != BRIDGE_GENERATION:
        raise ValueError('Modified X11 upgrade')


def desktop_transition(home, receipt, recovery, old_pointer, writes, previous, *, running=False):
    """Retire only the two managed desktop hooks from the published 1.0.6 build."""
    target = home / '.local/share/vitrallis'
    restored = recovery.get('restored_startup')
    if old_pointer != X11_GENERATION:
        verify_bridge(target, old_pointer)
    if (set(receipt) != set(HELPERS) | {'schema', 'launch', 'desktop_sha256'}
            or receipt['schema'] != 1 or (recovery and not restored)):
        raise ValueError('Unrecognized desktop installation. Use its original uninstaller first')
    if not running:
        require_stopped_session(x11=True)
    for name in HELPERS + ('launch',):
        if not re.fullmatch('[0-9a-f]{64}', receipt[name]) or not (target / name).is_file():
            raise ValueError('Invalid 1.0.6 helper: ' + name)
    # An in-app upgrade may have retained helpers from an earlier installer.
    # Check those against the receipt and identify the release by its active shell.
    if old_pointer == X11_GENERATION and file_digest(target / old_pointer / 'vitrallis').hex() != X11_SHELL:
        raise ValueError('Modified 1.0.6 shell')
    desktop = home / '.local/share/applications/vitrallis.desktop'
    safe(desktop)
    if desktop.exists():
        shortcut = read_file(desktop)
        expected = ('[Desktop Entry]\nType=Application\nName=Vitrallis\nExec="' +
                    str(target / 'launch') + '"\nTerminal=false\nCategories=System;\n').encode()
        if shortcut != expected or hashlib.sha256(shortcut).hexdigest() != receipt['desktop_sha256']:
            raise ValueError('Edited 1.0.6 desktop shortcut')
        writes[desktop] = (None, 0)
        previous[desktop] = (shortcut, stat.S_IMODE(desktop.stat().st_mode))
    awesome = home / '.config/awesome/rc.lua'
    original = read_file(awesome)
    if restored and b'Vitrallis startup' not in original and hashlib.sha256(original).hexdigest() == restored:
        return restored
    match = X11_STARTUP.search(original)
    if match is None or original.count(b'Vitrallis startup') != 2:
        raise ValueError('Edited or duplicate 1.0.6 startup block')
    content = original[:match.start('block')] + match['command'] + original[match.end('block'):]
    mode = stat.S_IMODE(awesome.stat().st_mode)
    writes[awesome] = (content, mode)
    previous[awesome] = (original, mode)
    return hashlib.sha256(content).hexdigest()


def install_locked(generation, digest, home, inputs, source, platform_payload=None):
    target = home / '.local/share/vitrallis'
    helpers = inputs
    generations = target / 'generations'
    make_directories(generations)
    destination = generations / digest
    if destination.exists() or destination.is_symlink():
        for name in BINARIES:
            if file_digest(destination / name) != file_digest(generation / name):
                raise ValueError('Existing generation has been modified')
    current_link = target / 'current'
    old_pointer = pointer(current_link)
    old_previous = pointer(target / 'previous')
    new_pointer = 'generations/' + digest
    launch = target / 'launch'
    writes = {
        **{target / name: (data, 0o644) for name, data in helpers.items()},
        launch: (b'#!/bin/sh\nexec /usr/bin/python3 -I "$HOME/.local/share/vitrallis/vitrallis-session.py" "$@"\n', 0o755),
    }
    tor_directories = tor_defaults(home, writes)
    receipt_path = target / 'installed.json'
    safe(receipt_path)
    receipt_bytes = read_file(receipt_path) if receipt_path.exists() else None
    receipt = json.loads(receipt_bytes) if receipt_bytes is not None else {}
    if not isinstance(receipt, dict):
        raise ValueError('Malformed installation receipt')
    x11 = receipt_bytes is not None and 'session' not in receipt
    if receipt_bytes is not None and not x11:
        validate_receipt(receipt)
    marker = target / '.installation-pending'
    safe(marker)
    recovery = json.loads(read_file(marker)) if marker.exists() else {}
    if not isinstance(recovery, dict) or (recovery and recovery.get('schema') != 1):
        raise ValueError('Malformed installation recovery marker')
    recovery_receipt = recovery.get('receipt', {})
    if not isinstance(recovery_receipt, dict):
        raise ValueError('Malformed installation recovery receipt')
    if recovery_receipt:
        validate_receipt(recovery_receipt)
    pending = recovery.get('hashes', {})
    if not isinstance(pending, dict) or any(
            not isinstance(values, list) or any(v is not None and not isinstance(v, str) for v in values)
            for values in pending.values()):
        raise ValueError('Malformed installation recovery marker')
    previous = {}
    transition = {}
    if receipt_bytes is not None:
        previous[receipt_path] = (receipt_bytes, stat.S_IMODE(receipt_path.stat().st_mode))
    if platform_payload is not None and (not x11 or old_pointer != BRIDGE_GENERATION):
        raise ValueError('X11 installation changed during upgrade')
    if old_pointer and old_pointer in (X11_GENERATION, BRIDGE_GENERATION) and not x11:
        if not receipt or not recovery.get('restored_startup'):
            raise ValueError('Missing 1.0.6 installation or migration receipt')
        transition['restored_startup'] = recovery['restored_startup']
    if x11:
        transition['restored_startup'] = desktop_transition(
            home, receipt, recovery, old_pointer, writes, previous)
        print('Upgrading 1.0.6 to native Wayland. Setup will change the next login '
              'and retire the managed Awesome startup and desktop shortcut.', flush=True)
    hashes = {p.name: hashlib.sha256(v[0]).hexdigest()
              for p, v in writes.items() if p.parent == target}
    hashes['session'] = 'wayland'
    hashes['schema'] = 1
    writes[receipt_path] = (json.dumps(hashes).encode(), 0o600)
    for path in writes:
        safe(path)
        if path not in previous:
            previous[path] = (read_file(path, 64 * 1024 * 1024), stat.S_IMODE(path.stat().st_mode)) if path.exists() else None
        if path.parent == target and path != receipt_path and previous[path] is not None:
            expected = [receipt.get(path.name)] + pending.get(path.name, [])
            if hashlib.sha256(previous[path][0]).hexdigest() not in expected:
                raise ValueError('Unmanaged or edited installed file: ' + str(path))
    if platform_payload is None:
        setup_platform(source)
    else:
        provision_verified(platform_payload)
    backup = home / '.local/share/vitrallis-backups' / str(time.time_ns())
    safe(backup / 'paths.json')
    make_directories(backup.parent)
    backup.mkdir(mode=0o700)
    for index, path in enumerate(writes):
        old = previous[path]
        if old is not None:
            atomic(backup / str(index), old[0], 0o600)
    atomic(backup / 'paths.json', json.dumps([str(p) for p in writes]).encode(), 0o600)
    atomic(marker, json.dumps({'schema': 1, 'receipt': hashes, **transition, 'hashes': {
        p.name: [hashlib.sha256(old[0]).hexdigest() if old else None,
                 hashlib.sha256(writes[p][0]).hexdigest()]
        for p, old in previous.items() if p.parent == target}}).encode(), 0o600)
    changed = []
    created_tor = []
    try:
        for directory in tor_directories:
            if not directory.exists():
                make_directories(directory, 0o700)
                created_tor.append(directory)
        if not destination.exists():
            generation.rename(destination)
            directory = os.open(generations, os.O_RDONLY | os.O_DIRECTORY)
            try:
                os.fsync(directory)
            finally:
                os.close(directory)
        for path, (content, mode) in writes.items():
            safe(path)
            current = read_file(path, 64 * 1024 * 1024) if path.exists() else None
            old = previous[path]
            if current != (old[0] if old else None):
                raise ValueError('Installation file changed; retry: ' + str(path))
            changed.append(path)
            if content is None:
                path.unlink()
            else:
                atomic(path, content, mode)
        if pointer(current_link) != old_pointer:
            raise ValueError('Active build changed during installation')
        # Reinstalling the active bundle must retain the existing rollback choice.
        if transition:
            # Never expose an X11 generation as a Wayland rollback choice.
            (target / 'previous').unlink(missing_ok=True)
        elif old_pointer is not None and old_pointer != new_pointer:
            atomic_pointer(target / 'previous', old_pointer)
        atomic_pointer(current_link, new_pointer)
        if platform_payload is None:
            configure_session(True)
        else:
            configure_session(True, interactive=False)
    except BaseException:
        if pointer(current_link) == new_pointer and new_pointer != old_pointer:
            if old_pointer is None:
                current_link.unlink()
            else:
                atomic_pointer(current_link, old_pointer)
        if pointer(target / 'previous') != old_previous:
            if old_previous is None:
                (target / 'previous').unlink(missing_ok=True)
            else:
                atomic_pointer(target / 'previous', old_previous)
        rolled_back = True
        for path in reversed(changed):
            safe(path)
            current = read_file(path, 64 * 1024 * 1024) if path.exists() else None
            old = previous[path]
            if current == (old[0] if old else None):
                continue
            if current != writes[path][0]:
                # Preserve concurrent user edits; leave the repair marker intact.
                rolled_back = False
                continue
            if old is None:
                path.unlink(missing_ok=True)
            else:
                atomic(path, *old)
        for directory in reversed(created_tor):
            try: directory.rmdir()
            except OSError: pass  # Preserve any concurrent service data.
        if x11 and rolled_back and not recovery:
            marker.unlink()
        raise
    marker.unlink()
    if platform_payload is not None:
        print('Wayland is ready for the next login.')
        return
    print('Installed:', target)
    print('Backups:', backup)
    print('Launch:', launch)
    print('Next boot starts native Wayland. Exit or startup failure returns to a text login.')
    print('Native bundle SHA256:', digest)
    print('Offline uninstall: python3 "' + str(target / 'uninstall.py') + '"')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('bundle', type=Path)
    parser.add_argument('--expected-version')
    try:
        args = parser.parse_args()
        install(args.bundle, Path(__file__).resolve().parent, Path.home(), args.expected_version)
    except KeyboardInterrupt:
        print('Vitrallis setup cancelled. Run setup again to check or finish installation.', file=sys.stderr)
        sys.exit(130)
    except (OSError, ValueError, TypeError, SyntaxError, subprocess.SubprocessError) as error:
        print('Install failed: ' + str(error), file=sys.stderr)
        sys.exit(1)
