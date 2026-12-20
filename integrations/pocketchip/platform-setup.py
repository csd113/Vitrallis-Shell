#!/usr/bin/python3
"""Privileged PocketCHIP platform setup. Desktop processes remain unprivileged.

Only the verified CHIP flash-kernel layout is supported. Never install a whole
reference DTB: merge the device-validated fixed-frequency OPP into the existing
board tree, and check that every pre-existing property survives unchanged.
"""
import tomllib
import argparse
import grp
import fcntl
import hashlib
import json
import os
from pathlib import Path
import pwd
import re
import select
import time
import zlib
import stat
import struct
import subprocess
import sys
import tempfile

GPU = '/soc/gpu@1c40000'
STATE = Path('/var/lib/vitrallis-pocketchip')
HELPER = Path('/usr/libexec/vitrallis-pocketchip-gpu.py')
TRACE = Path('/sys/kernel/tracing')
INSTANCE = TRACE / 'instances/vitrallis-gpu'
READER = Path('/run/vitrallis-gpu/trace_pipe')
TRACE_SERVICE = Path('/etc/systemd/system/vitrallis-gpu-trace.service')
STATUS_SERVICE = Path('/etc/systemd/system/vitrallis-gpu-status.service')
BLUETOOTH_SERVICE = Path('/etc/systemd/system/pocketchip-bluetooth-init.service')
HOOK = Path('/etc/kernel/postinst.d/zz-fd-vitrallis-gpu')
OVERLAY = b'''/dts-v1/;
/plugin/;
/ {
    fragment@0 {
        target-path = "/";
        __overlay__ {
            gpu_opp_table: opp-table-gpu {
                compatible = "operating-points-v2";
                opp-297000000 { opp-hz = /bits/ 64 <297000000>; };
            };
        };
    };
    fragment@1 {
        target-path = "/soc/gpu@1c40000";
        __overlay__ { operating-points-v2 = <&gpu_opp_table>; };
    };
};
'''
TRACE_UNIT = '''[Unit]
Description=Vitrallis dedicated GPU utilization trace
After=systemd-modules-load.service vitrallis-gpu-status.service
ConditionPathExists=/sys/firmware/devicetree/base

[Service]
Type=oneshot
ExecStart=/usr/bin/python3 -I /usr/libexec/vitrallis-pocketchip-gpu.py --boot
RemainAfterExit=yes
ExecStop=/usr/bin/python3 -I /usr/libexec/vitrallis-pocketchip-gpu.py --stop

[Install]
WantedBy=multi-user.target
'''.encode()
STATUS_UNIT = '''[Unit]
Description=Refresh Vitrallis PocketCHIP GPU setup status
After=systemd-modules-load.service
ConditionPathExists=/sys/firmware/devicetree/base

[Service]
Type=oneshot
ExecStart=/usr/bin/python3 -I /usr/libexec/vitrallis-pocketchip-gpu.py --refresh-status

[Install]
WantedBy=multi-user.target
'''.encode()
BLUETOOTH_UNIT = rb"""[Unit]
Description=Initialize PocketCHIP RTL8723BS Bluetooth if UART startup stalls
After=systemd-modules-load.service
ConditionPathExists=/sys/firmware/devicetree/base/soc/serial@1c28c00/bluetooth
ConditionPathExists=!/sys/firmware/devicetree/base/soc/serial@1c28c00/bluetooth/enable-gpios
ConditionPathExists=!/sys/firmware/devicetree/base/soc/serial@1c28c00/bluetooth/reset-gpios

[Service]
Type=exec
RemainAfterExit=yes
NoNewPrivileges=yes
ProtectHome=yes
ProtectSystem=strict
ExecCondition=/usr/bin/grep -azqx nextthing,pocketchip /proc/device-tree/compatible
# C.H.I.P. schematic sheets 3 and 6: PB4 is BT-RST-N with a pull-up.
# Never toggle PC19 (Wi-Fi) or the shared regulators.
ExecStart=:/bin/sh -ec ' \
    dev=/sys/bus/serial/devices/serial0-0; \
    ready() { for hci in "$dev"/bluetooth/hci*; do if test -d "$hci"; then return 0; fi; done; return 1; }; \
    for i in $(seq 1 60); do test -L "$dev/driver" && break; sleep 1; done; \
    test "$(readlink -f "$dev/driver")" = /sys/bus/serial/drivers/hci_uart_h5; \
    grep -qx "OF_FULLNAME=/soc/serial@1c28c00/bluetooth" "$dev/uevent"; \
    grep -qx "OF_COMPATIBLE_0=realtek,rtl8723bs-bt" "$dev/uevent"; \
    for i in 1 2 3 4 5; do ready && exit 0; sleep 1; done; \
    cd /sys/class/gpio; \
    test "$(cat gpiochip0/label)" = 1c20800.pinctrl; \
    test "$(cat gpiochip0/base)" = 0; \
    test ! -e gpio36; \
    ready && exit 0; \
    echo 36 > export; \
    trap "echo 36 > unexport" EXIT; \
    test "$(cat gpio36/direction)" = in; \
    test "$(cat gpio36/active_low)" = 0; \
    test "$(cat gpio36/value)" = 1; \
    ready && exit 0; \
    trap "echo in > gpio36/direction; echo 36 > unexport" EXIT; \
    echo low > gpio36/direction; \
    sleep 0.2; \
    echo in > gpio36/direction; \
    echo 36 > unexport; \
    trap - EXIT; \
    echo "Released Bluetooth reset on PB4"; \
    for i in $(seq 1 12); do ready && exit 0; sleep 1; done; \
    echo "Bluetooth controller did not register" >&2; exit 1'
[Install]
WantedBy=multi-user.target
"""
KERNEL_HOOK = b'''#!/bin/sh
# Runs before zz-flash-kernel; its copied DTB retains this kernel's board data.
set -eu
exec /usr/bin/python3 -I /usr/libexec/vitrallis-pocketchip-gpu.py --kernel "$1"
'''


def run(argv):
    return subprocess.run(argv, check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                          timeout=30).stdout


def read_file(path, limit=4 * 1024 * 1024):
    with path.open('rb') as stream:
        data = stream.read(limit + 1)
    if len(data) > limit: raise ValueError('Oversized platform input: ' + str(path))
    return data


def properties(data):
    """Read an FDT's structure for validation, never as executable DTS text."""
    if len(data) < 40 or len(data) > 4 * 1024 * 1024:
        raise ValueError('Invalid DTB length')
    magic, size, structure, strings, _, version, _, _, string_size, struct_size = struct.unpack_from('>10I', data)
    if (magic != 0xd00dfeed or size != len(data) or version < 17
            or structure < 40 or strings < 40 or structure + struct_size > size
            or strings + string_size > size):
        raise ValueError('Invalid DTB header')
    names, nodes, stack = data[strings:strings + string_size], {}, []
    pos, end = structure, structure + struct_size
    def word():
        nonlocal pos
        if pos + 4 > end: raise ValueError('Truncated DTB')
        result = struct.unpack_from('>I', data, pos)[0]
        pos += 4
        return result
    while pos < end:
        token = word()
        if token == 1:
            stop = data.find(b'\0', pos, end)
            if stop < 0: raise ValueError('Unterminated DT node')
            name = data[pos:stop].decode('ascii')
            if '/' in name or (not stack and name): raise ValueError('Invalid DT node name')
            stack.append(name)
            path = '/'.join(stack) or '/'
            if path in nodes: raise ValueError('Duplicate DT node')
            nodes[path] = {}
            pos = (stop + 4) & ~3
        elif token == 2:
            if not stack: raise ValueError('Unbalanced DTB')
            stack.pop()
        elif token == 3:
            length, offset = word(), word()
            stop = names.find(b'\0', offset)
            if not stack or stop < offset or pos + length > end:
                raise ValueError('Invalid DT property')
            name = names[offset:stop].decode('ascii')
            values = nodes['/'.join(stack) or '/']
            if name in values: raise ValueError('Duplicate DT property')
            values[name] = data[pos:pos + length]
            pos = (pos + length + 3) & ~3
        elif token == 4:
            continue
        elif token == 9 and not stack:
            return nodes
        else:
            raise ValueError('Invalid DT structure')
    raise ValueError('Incomplete DTB')


def has_opp(nodes):
    gpu = nodes.get(GPU, {})
    reference = gpu.get('operating-points-v2')
    if reference is None: return False
    if len(reference) != 4: raise ValueError('Invalid GPU OPP reference; refusing replacement')
    matches = [path for path, values in nodes.items() if values.get('phandle') == reference]
    if len(matches) != 1: raise ValueError('Unresolved GPU OPP reference; refusing replacement')
    table = matches[0]
    if nodes[table].get('compatible') != b'operating-points-v2\0':
        raise ValueError('Unknown GPU OPP binding; refusing replacement')
    for path, values in nodes.items():
        hz = values.get('opp-hz', b'')
        if path.rpartition('/')[0] == table and len(hz) == 8 and int.from_bytes(hz, 'big') > 0:
            if values.get('status', b'okay\0') in (b'okay\0', b'ok\0'):
                return True
    raise ValueError('GPU OPP table has no usable frequency; refusing replacement')


def validate_board(nodes):
    compatible = nodes.get('/', {}).get('compatible', b'').split(b'\0')
    if b'nextthing,chip' not in compatible or b'allwinner,sun5i-r8' not in compatible:
        raise ValueError('Not the supported CHIP board DTB')
    if b'arm,mali-400' not in nodes.get(GPU, {}).get('compatible', b'').split(b'\0'):
        raise ValueError('Expected Mali-400 GPU node is missing')


def reservations(data):
    position = int.from_bytes(data[16:20], 'big')
    if position < 40 or position % 8:
        raise ValueError('Invalid DTB reservation offset')
    values = []
    while position + 16 <= len(data):
        entry = data[position:position + 16]
        if entry == bytes(16): return values
        values.append(entry)
        position += 16
    raise ValueError('Unterminated DTB reservation map')


def patched(data):
    before = properties(data)
    validate_board(before)
    if has_opp(before): return data
    if '/opp-table-gpu' in before:
        raise ValueError('Unreferenced GPU OPP table exists; refusing to overwrite it')
    with tempfile.TemporaryDirectory(prefix='vitrallis-dtb-') as temporary:
        root = Path(temporary)
        (root / 'base.dtb').write_bytes(data)
        (root / 'gpu.dts').write_bytes(OVERLAY)
        run(['/usr/bin/dtc', '-@', '-I', 'dts', '-O', 'dtb', '-o', str(root / 'gpu.dtbo'), str(root / 'gpu.dts')])
        run(['/usr/bin/fdtoverlay', '-i', str(root / 'base.dtb'), '-o', str(root / 'new.dtb'), str(root / 'gpu.dtbo')])
        result = (root / 'new.dtb').read_bytes()
    after = properties(result)
    if reservations(data) != reservations(result) or data[28:32] != result[28:32]:
        raise ValueError('Overlay changed reserved memory or boot CPU')
    for path, values in before.items():
        for key, value in values.items():
            if after.get(path, {}).get(key) != value:
                raise ValueError('Overlay changed existing DT property: ' + path + '/' + key)
    if not has_opp(after): raise ValueError('Overlay did not create usable GPU OPP data')
    return result


def safe(path, regular=False):
    """Root-owned non-writable ancestors and single-link regular destinations."""
    for part in reversed((path,) + tuple(path.parents)):
        try: info = part.lstat()
        except FileNotFoundError: continue
        if stat.S_ISLNK(info.st_mode) or info.st_uid != 0 or info.st_mode & 0o022:
            raise ValueError('Unsafe platform path: ' + str(part))
        if part == path and regular and (not stat.S_ISREG(info.st_mode) or info.st_nlink != 1):
            raise ValueError('Expected a single-link regular file: ' + str(path))


def atomic(path, data, mode=0o644):
    safe(path, regular=True)
    path.parent.mkdir(parents=True, exist_ok=True, mode=0o755)
    fd, name = tempfile.mkstemp(prefix='.vitrallis-', dir=path.parent)
    try:
        with os.fdopen(fd, 'wb') as stream:
            stream.write(data)
            os.fchmod(stream.fileno(), mode)
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(name, path)
        directory = os.open(path.parent, os.O_RDONLY | os.O_DIRECTORY)
        try: os.fsync(directory)
        finally: os.close(directory)
    finally:
        if os.path.exists(name): os.unlink(name)


def public_directory(path):
    """Our status/reader directories must be traversable under any install umask."""
    safe(path)
    path.mkdir(mode=0o755, exist_ok=True)
    safe(path)
    fd = os.open(path, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        os.fchmod(fd, 0o755)
    finally:
        os.close(fd)


def dtb_path(version, boot=False):
    if not re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9.+_-]{0,127}', version):
        raise ValueError('Invalid kernel version')
    root = Path('/boot/dtbs') if boot else Path('/usr/lib')
    return root / (version if boot else 'linux-image-' + version) / 'sun5i-r8-chip.dtb'


def recover_dtbs():
    journal = STATE / 'dtb-transaction.json'
    safe(journal, regular=True)
    if not journal.exists(): return
    records = json.loads(read_file(journal, 4096))
    if not isinstance(records, list) or not 1 <= len(records) <= 2:
        raise ValueError('Invalid DTB recovery journal')
    restore = []
    for record in records:
        if not isinstance(record, dict) or set(record) != {'path', 'before', 'after'}:
            raise ValueError('Invalid DTB recovery entry')
        name = record['path']
        if not isinstance(name, str) or not re.fullmatch(
                r'/(?:boot/dtbs/|usr/lib/linux-image-)[A-Za-z0-9][A-Za-z0-9.+_-]{0,127}/sun5i-r8-chip\.dtb', name):
            raise ValueError('Unsafe DTB recovery path')
        if any(not isinstance(record[key], str) or not re.fullmatch(r'[0-9a-f]{64}', record[key])
               for key in ('before', 'after')):
            raise ValueError('Invalid DTB recovery digest')
        path = Path(name)
        safe(path, regular=True)
        current = hashlib.sha256(path.read_bytes()).hexdigest()
        if current == record['before']: continue
        if current != record['after']: raise ValueError('DTB edited during interrupted setup: ' + name)
        backup = STATE / 'dtb-backups' / (record['before'] + '.dtb')
        safe(backup, regular=True)
        data = backup.read_bytes()
        if hashlib.sha256(data).hexdigest() != record['before']:
            raise ValueError('Corrupt DTB recovery backup')
        restore.append((path, data))
    # If every publish finished, only journal cleanup was interrupted. Keep the
    # complete new generation (especially if it has already booted). Otherwise
    # roll back the partial set after validating all current bytes and backups.
    if len(restore) != len(records):
        for path, data in restore: atomic(path, data)
    journal.unlink()


def update_dtbs(paths):
    changes = {}
    for path in paths:
        safe(path, regular=True)
        data = read_file(path)
        result = patched(data)
        if result != data: changes[path] = (data, result)
    # Validate every tree before any write; durable original backups precede it.
    for path, (data, _) in changes.items():
        backup = STATE / 'dtb-backups' / (hashlib.sha256(data).hexdigest() + '.dtb')
        safe(backup, regular=True)
        if backup.exists():
            if backup.read_bytes() != data: raise ValueError('Conflicting DTB backup')
        else: atomic(backup, data)
    if not changes: return False
    journal = STATE / 'dtb-transaction.json'
    atomic(journal, json.dumps([{'path': str(path),
                                'before': hashlib.sha256(before).hexdigest(),
                                'after': hashlib.sha256(after).hexdigest()}
                               for path, (before, after) in changes.items()]).encode(), 0o600)
    changed = []
    try:
        for path, (before, after) in changes.items():
            if path.read_bytes() != before: raise ValueError('DTB changed during setup')
            changed.append(path)
            atomic(path, after)
    except BaseException:
        for path in reversed(changed):
            before, after = changes[path]
            if path.read_bytes() == after: atomic(path, before)
        # Leave the journal for interruption recovery (the normal rollback is
        # already byte-identical; it will be cleared after revalidation).
        raise
    journal.unlink()
    return True


def live_nodes():
    """Read only board identity and the properties needed to resolve GPU OPPs."""
    root = Path('/sys/firmware/devicetree/base')
    result = {}
    for folder, _, files in os.walk(root):
        path = Path(folder)
        key = '/' + str(path.relative_to(root)) if path != root else '/'
        names = {'phandle', 'opp-hz'}
        if key in ('/', GPU) or 'phandle' in files: names.add('compatible')
        if key == GPU: names.add('operating-points-v2')
        if 'opp-hz' in files: names.add('status')
        result[key] = {name: (path / name).read_bytes() for name in names.intersection(files)}
    return result


def active_boot_version():
    # This is the observed flash-kernel/U-Boot path, not an assumed /boot/dtb link.
    safe(Path('/boot/boot.scr'), regular=True)
    data = read_file(Path('/boot/boot.scr'))
    if len(data) < 72 or data[:4] != b'\x27\x05\x19\x56':
        raise ValueError('Unsupported boot script; expected CHIP U-Boot image')
    header = bytearray(data[:64])
    expected_header = int.from_bytes(header[4:8], 'big')
    header[4:8] = b'\0' * 4
    if (zlib.crc32(header) != expected_header
            or int.from_bytes(data[12:16], 'big') != len(data) - 64
            or zlib.crc32(data[64:]) != int.from_bytes(data[24:28], 'big')):
        raise ValueError('Boot script checksum/length mismatch')
    text = data[72:].decode('ascii')
    matches = re.findall(r'^ubifsload 0x43000000 /boot/dtbs/([A-Za-z0-9.+_-]+)/sun5i-r8-chip.dtb\s*$', text, re.M)
    if len(matches) != 1 or 'bootz 0x42000000 - 0x43000000' not in text:
        raise ValueError('Unsupported boot DTB selection; refusing to guess')
    return matches[0]


def private_group(user):
    group = grp.getgrgid(user.pw_gid)
    if any(member != user.pw_name for member in group.gr_mem) or any(
            account.pw_gid == user.pw_gid and account.pw_uid != user.pw_uid
            for account in pwd.getpwall()):
        raise ValueError('Platform access requires a private primary desktop group')
    return user.pw_gid


def grant_read(path, gid):
    """Grant the private desktop group read access to the dedicated pipe only."""
    info = path.lstat()
    if stat.S_ISLNK(info.st_mode) or info.st_uid != 0 or info.st_gid not in (0, gid):
        raise ValueError('Unmanaged tracefs permissions: ' + str(path))
    os.chown(path, 0, gid)
    os.chmod(path, 0o440)


def mount_info(path):
    for line in read_file(Path('/proc/self/mountinfo')).decode('ascii').splitlines():
        fields = line.split()
        if len(fields) > 9 and fields[4] == str(path):
            separator = fields.index('-')
            return fields[3], fields[separator + 1], fields[5].split(',')
    return None


def reader_mounted():
    mounted = mount_info(READER)
    if mounted is None: return False
    if mounted[:2] != ('/instances/vitrallis-gpu/trace_pipe', 'tracefs'):
        raise ValueError('Unmanaged mount at GPU reader path')
    return True


def stop_trace():
    # Also unwind a partially configured bind mount if the read-only remount failed.
    try:
        if INSTANCE.exists():
            (INSTANCE / 'tracing_on').write_text('0')
            (INSTANCE / 'events/enable').write_text('0')
    finally:
        if reader_mounted(): run(['/usr/bin/umount', '--lazy', str(READER)])


def configure_trace(gid):
    mounted = mount_info(TRACE)
    if mounted is None:
        run(['/usr/bin/mount', '-t', 'tracefs', '-o', 'nosuid,nodev,noexec', 'tracefs', str(TRACE)])
        mounted = mount_info(TRACE)
    if mounted is None or mounted[:2] != ('/', 'tracefs'):
        raise ValueError('Expected the canonical tracefs mount')
    # Root owns every control. We never write the global tracing_on/events files.
    INSTANCE.mkdir(exist_ok=True)
    (INSTANCE / 'tracing_on').write_text('0')
    try:
        (INSTANCE / 'events/enable').write_text('0')
        (INSTANCE / 'current_tracer').write_text('nop')
        (INSTANCE / 'buffer_size_kb').write_text('16')
        (INSTANCE / 'buffer_percent').write_text('0')
        (INSTANCE / 'trace_clock').write_text('mono')
        event = INSTANCE / 'events/devfreq/devfreq_monitor'
        (event / 'filter').write_text('dev_name == "1c40000.gpu"')
        (event / 'enable').write_text('1')
        grant_read(INSTANCE / 'trace_pipe', gid)
        # Expose only the dedicated pipe through a read-only bind mount. Giving
        # traversal to the tracefs root also exposes its world-readable global
        # files, so the normal session never gets access to that directory.
        public_directory(READER.parent)
        if not reader_mounted():
            safe(READER, regular=True)
            if not READER.exists(): atomic(READER, b'', 0o600)
            run(['/usr/bin/mount', '--bind', str(INSTANCE / 'trace_pipe'), str(READER)])
        run(['/usr/bin/mount', '-o', 'remount,bind,ro,nosuid,nodev,noexec', str(READER)])
        (INSTANCE / 'tracing_on').write_text('1')
    except BaseException:
        stop_trace()
        raise


def status():
    nodes = live_nodes()
    configured = has_opp(nodes)
    device = Path('/sys/bus/platform/devices/1c40000.gpu')
    bound = (device / 'driver').resolve().name == 'lima'
    devfreq = device / 'devfreq/1c40000.gpu'
    try:
        frequency = int(read_file(devfreq / 'cur_freq', 64).strip())
        if not 0 < frequency < 2**64: frequency = None
    except (OSError, ValueError): frequency = None
    return {'reboot_required': not configured, 'lima_bound': bound,
            'devfreq': devfreq.is_dir(), 'frequency_hz': frequency}


def save_status(extra=None):
    result = status()
    if extra: result.update(extra)
    atomic(STATE / 'gpu-status.json', (json.dumps(result) + '\n').encode())
    print(json.dumps(result), flush=True)
    if result['reboot_required']:
        print('REBOOT REQUIRED: GPU OPP configuration is installed; restart PocketCHIP to activate it.', flush=True)
    return result


GREETD = Path('/etc/greetd/config.toml')
STOCK = ('/usr/sbin/agreety -c startx', 'startx')
# greetd prefixes the configured command with exec before passing it to /bin/sh.
NATIVE = ('/usr/sbin/agreety -c /bin/sh', '"$HOME/.local/share/vitrallis/launch"')
PANEL_DEVICE = '/devices/platform/backlight/backlight/backlight'
BACKLIGHT = Path('/sys' + PANEL_DEVICE)
PANEL = Path('/sys/class/backlight/backlight')
RULE = Path('/etc/udev/rules.d/99-pocketchip-backlight.rules')
STOCK_RULE = (b'SUBSYSTEM=="backlight",RUN+="/bin/chmod 666 '
              b'/sys/class/backlight/%k/brightness /sys/class/backlight/%k/bl_power"\n')


def panel_rule(gid):
    # sysfs attributes are not device nodes. udev GROUP/MODE would not apply.
    paths = f'/sys{PANEL_DEVICE}/brightness /sys{PANEL_DEVICE}/bl_power'
    return (f'ACTION=="add", SUBSYSTEM=="backlight", KERNEL=="backlight", '
            f'DEVPATH=="{PANEL_DEVICE}", '
            f'RUN+="/usr/bin/chgrp +{gid} {paths}", '
            f'RUN+="/usr/bin/chmod 0664 {paths}"\n').encode()


def panel_state(gid):
    safe(RULE, regular=True)
    if gid < 1000 or PANEL.resolve(strict=True) != BACKLIGHT:
        raise ValueError('Expected the PocketCHIP panel and a private desktop group')
    rule = read_file(RULE, 4096)
    if rule not in (STOCK_RULE, panel_rule(gid)) or stat.S_IMODE(RULE.stat().st_mode) != 0o644:
        raise ValueError('Refusing custom PocketCHIP backlight rule')
    safe(BACKLIGHT)
    controls = {}
    for name in ('brightness', 'bl_power'):
        path = BACKLIGHT / name
        info = path.lstat()
        mode = stat.S_IMODE(info.st_mode)
        if (not stat.S_ISREG(info.st_mode) or info.st_nlink != 1 or info.st_uid != 0
                or info.st_gid not in (0, gid) or mode not in (0o644, 0o664, 0o666)):
            raise ValueError('Unexpected backlight permissions: ' + str(path))
        controls[path] = (info.st_gid, mode)
    return rule, controls


def apply_panel(expected, rule, controls):
    safe(RULE, regular=True)
    if read_file(RULE, 4096) != expected:
        raise ValueError('Backlight rule changed during setup')
    if expected != rule:
        atomic(RULE, rule)
    # Apply immediately without triggering other add handlers or changing brightness.
    for path, (gid, mode) in controls.items():
        os.chown(path, 0, gid, follow_symlinks=False)
        os.chmod(path, mode)
    run(['/usr/bin/udevadm', 'control', '--reload'])


# Filled by package-shell-release.py from the exact binaries in the ARM
# bundle. No digest supplied by the desktop authorizes privileged execution.
BATTERY_PAIR = None
BATTERY_UNIT = None
BATTERY = Path('/usr/libexec/vitrallis-battery')
SERVICE = Path('/etc/systemd/system/vitrallis-battery.service')
RUNTIME = Path('/run/vitrallis-battery')
TIMERS = tuple('pocketchip-' + name + '.timer' for name in ('batt', 'warn15', 'warn05', 'off00'))
STOCK_HASH = 'e372b17e2ecdd438698e2337940926685cacfcfe587712f3fa104fe68fcdb245'


def systemctl(*args):
    return run(['/usr/bin/systemctl', *args]).decode().strip()


def stock_battery():
    """Only take over the audited Debian writer and its three inert consumers."""
    digest = hashlib.sha256()
    units = []
    for timer in TIMERS:
        base = timer.removesuffix('.timer')
        pair = [SERVICE.parent / timer, SERVICE.parent / (base + '.service')]
        units.extend(p.name for p in pair)
        for path in [*pair, Path('/usr/sbin') / base]:
            safe(path, regular=True)
            digest.update(read_file(path, 16384))
    if (digest.hexdigest() != STOCK_HASH
            or systemctl('show', '--property=DropInPaths', '--value', *units)
            or systemctl('show', '--property=FragmentPath', '--value', *units).split()
            != [str(SERVICE.parent / unit) for unit in units]):
        raise ValueError('Custom stock battery units or scripts. Leave existing protection in place')
    for name in ('pocket-exit-15', 'pocket-exit-5', 'pocket-off'):
        for directory in ('/usr/local/sbin', '/usr/local/bin', '/usr/sbin', '/usr/bin', '/sbin', '/bin'):
            if os.access(Path(directory) / name, os.X_OK):
                raise ValueError('Existing battery helper ' + name + ' requires a qualified migration. '
                                 'Keeping the stock timers and writer')
    if systemctl('is-enabled', *TIMERS).splitlines() != ['enabled'] * len(TIMERS):
        raise ValueError('Unexpected stock battery timer enablement')


def pocket_home_running():
    for comm in Path('/proc').glob('[0-9]*/comm'):
        try:
            if comm.read_bytes().strip() == b'pocket-home':
                return True
        except (FileNotFoundError, ProcessLookupError):
            continue
    return False


def fresh_status():
    path = RUNTIME / 'status'
    safe(path, regular=True)
    fields = read_file(path, 64).split()
    if (len(fields) != 5 or fields[2] not in (b'0', b'1') or fields[3] not in (b'0', b'1', b'-')
            or fields[4] not in (b'-', b'low', b'critical')
            or (fields[1] != b'-' and not 0 <= int(fields[1]) <= 100)):
        raise ValueError('Missing battery status')
    now = float(Path('/proc/uptime').read_text().split()[0])
    if not 0 <= now - int(fields[0]) / 1000 < 4:
        raise ValueError('Stale battery status')


def restore_timers():
    marker = RUNTIME / 'retired'
    safe(marker, regular=True)
    if marker.exists():
        # Keep the enabled boot configuration. Never replace a shutdown job.
        systemctl('--job-mode=fail', 'start', 'pocketchip-batt.service', *TIMERS)
        if systemctl('is-active', *TIMERS).splitlines() != ['active'] * len(TIMERS):
            raise ValueError('Stock battery timers did not resume')
        marker.unlink()
        print('Stock indicators restored. Stock warning and poweroff commands are absent.', flush=True)


def battery_ready():
    # Called after READY=1, outside the installer lock. PocketHome may still
    # be using its files on the first install until the next login/boot.
    safe(GREETD, regular=True)
    login = tomllib.loads(read_file(GREETD, 65536).decode())
    if login['initial_session']['command'] != NATIVE[1] or pocket_home_running():
        return
    stock_battery()
    if systemctl('is-active', *TIMERS).splitlines() != ['active'] * len(TIMERS):
        raise ValueError('Unexpected stock timer state')
    fresh_status()
    atomic(RUNTIME / 'retired', b'1\n', 0o600)
    try:
        systemctl('stop', *TIMERS)
        if systemctl('show', '--property=ActiveState', '--value', *TIMERS).split() != ['inactive'] * len(TIMERS):
            raise ValueError('Stock timers still running')
        fresh_status()
    except BaseException:
        restore_timers()
        raise


def battery_session(enable):
    if not enable:
        # The original hooks cannot power off this image. Preserve the system
        # supervisor on return to PocketHome and resume its indicator files.
        restore_timers()
        return
    payload = sys.stdin.buffer.read(64 * 1024 * 1024 + 33)
    binary = payload[32:]
    if (not BATTERY_UNIT or len(binary) > 64 * 1024 * 1024 or not binary.startswith(b'\x7fELF')
            or (hashlib.sha256(binary).hexdigest(), payload[:32].hex()) != BATTERY_PAIR):
        raise ValueError('Battery supervisor or Wayland renderer differs from the packaged build')
    stock_battery()
    receipt = STATE / 'battery.sha256'
    paths = (BATTERY, SERVICE, receipt)
    for path in paths:
        safe(path, regular=True)
    previous = [read_file(p, limit) if p.exists() else None
                for p, limit in zip(paths, (64 * 1024 * 1024, 8192, 64))]
    def fingerprint(program, unit):
        return hashlib.sha256(hashlib.sha256(program).digest() + unit).hexdigest().encode()
    new = (binary, BATTERY_UNIT, fingerprint(binary, BATTERY_UNIT))
    if systemctl('show', '--property=DropInPaths', '--value', SERVICE.name):
        raise ValueError('Refusing overridden battery service')
    if any(v is not None for v in previous):
        if None in previous or previous[2] != fingerprint(*previous[:2]):
            raise ValueError('Refusing to overwrite unmanaged battery protection')
        if (systemctl('is-enabled', SERVICE.name) != 'enabled'
                or systemctl('show', '--property=FragmentPath', '--value', SERVICE.name) != str(SERVICE)):
            raise ValueError('Unexpected native battery service state')
        if (tuple(previous) == new and (RUNTIME / 'retired').exists()
                and systemctl('show', '--property=ActiveState', '--value', SERVICE.name) == 'active'):
            fresh_status()
            return
    elif systemctl('show', '--property=LoadState', '--value', SERVICE.name) != 'not-found':
        raise ValueError('Unmanaged native battery service')
    modes = (0o755, 0o644, 0o600)
    activating = False
    try:
        for path, data, mode, old in zip(paths, new, modes, previous):
            if data != old:
                atomic(path, data, mode)
        systemctl('daemon-reload')
        if (systemctl('show', '--property=FragmentPath', '--value', SERVICE.name) != str(SERVICE)
                or systemctl('show', '--property=DropInPaths', '--value', SERVICE.name)):
            raise ValueError('Refusing overridden battery service')
        activating = True
        systemctl('enable', SERVICE.name)
        systemctl('restart', SERVICE.name)
        fresh_status()
        if systemctl('is-active', SERVICE.name) != 'active':
            raise ValueError('Battery protection failed to start')
        if not (RUNTIME / 'retired').exists() and not pocket_home_running():
            raise ValueError('Battery timer handoff did not complete')
    except BaseException:
        if previous[0] is None and activating:
            systemctl('disable', '--now', SERVICE.name)
            print('Native protection unavailable. Stock indicators alone cannot power off.', file=sys.stderr)
        for path, data, mode in zip(paths, previous, modes):
            if data is None:
                path.unlink(missing_ok=True)
            else:
                atomic(path, data, mode)
        systemctl('daemon-reload')
        if previous[0] is not None and activating:
            systemctl('restart', SERVICE.name)
            fresh_status()
        raise


def session_config(username, enable=None):
    """Switch the panel permissions and the two login commands together."""
    user = pwd.getpwnam(username)
    if user.pw_uid < 1000 or (enable is not None and os.getenv('SUDO_UID') != str(user.pw_uid)):
        raise ValueError('Run setup as the normal PocketCHIP login user')
    safe(GREETD, regular=True)
    original = read_file(GREETD, 65536).decode()
    parsed = tomllib.loads(original)
    def expected(commands):
        return {'terminal': {'vt': 7},
                'default_session': {'user': '_greetd', 'command': commands[0]},
                'initial_session': {'user': username, 'command': commands[1]}}
    before = NATIVE if parsed == expected(NATIVE) else STOCK
    if parsed != expected(before):
        raise ValueError('Expected stock or Vitrallis greetd configuration on VT7; refusing custom login settings')
    after = STOCK if enable is False else NATIVE
    candidate = original
    for old, new in zip(before, after):
        line = 'command = ' + json.dumps(old)
        if candidate.splitlines().count(line) != 1:
            raise ValueError('Unexpected greetd command syntax; no login settings changed')
        candidate = candidate.replace('\n' + line + '\n', '\ncommand = ' + json.dumps(new) + '\n', 1)
    if tomllib.loads(candidate) != expected(after):
        raise ValueError('Invalid greetd login command')
    gid = private_group(user)
    old_rule, old_controls = panel_state(gid)
    if enable is None:
        return
    rule = panel_rule(gid) if enable else STOCK_RULE
    permissions = (gid, 0o664) if enable else (0, 0o666)
    controls = dict.fromkeys(old_controls, permissions)
    change_panel = old_rule != rule or old_controls != controls
    mode = stat.S_IMODE(GREETD.stat().st_mode)
    try:
        if change_panel:
            apply_panel(old_rule, rule, controls)
            if panel_state(gid) != (rule, controls):
                raise ValueError('Backlight permission verification failed')
        if candidate != original:
            if read_file(GREETD, 65536).decode() != original:
                raise ValueError('Login settings changed during setup')
            atomic(GREETD, candidate.encode(), mode)
        battery_session(enable)
    except BaseException:
        if candidate != original and read_file(GREETD, 65536) == candidate.encode():
            atomic(GREETD, original.encode(), mode)
        if change_panel and read_file(RULE, 4096) == rule:
            apply_panel(rule, old_rule, old_controls)
        raise


def check_bluetooth():
    """Leave custom units, masks and administrator overrides intact."""
    unit = BLUETOOTH_SERVICE
    safe(unit, regular=True)
    if systemctl('show', '--property=DropInPaths', '--value', unit.name):
        raise ValueError('Review Bluetooth initialization service overrides before setup')
    if unit.exists():
        if (read_file(unit) != BLUETOOTH_UNIT
                or systemctl('show', '--property=FragmentPath', '--value', unit.name) != str(unit)):
            raise ValueError('Refusing to replace custom Bluetooth initialization service')
    elif systemctl('show', '--property=LoadState', '--value', unit.name) != 'not-found':
        raise ValueError('Conflicting Bluetooth initialization service')
    link = unit.parent / 'multi-user.target.wants' / unit.name
    safe(link.parent)
    if link.is_symlink():
        if not unit.exists() or link.resolve(strict=True) != unit:
            raise ValueError('Unexpected Bluetooth initialization service link')
    elif link.exists():
        raise ValueError('Bluetooth initialization service link is occupied')
    return link


def install_bluetooth():
    # Enable for the next boot only. Never reset a radio during installation.
    unit = BLUETOOTH_SERVICE
    link = check_bluetooth()
    if link.is_symlink():
        return
    created = not unit.exists()
    linked = False
    try:
        if created:
            atomic(unit, BLUETOOTH_UNIT)
        link.parent.mkdir(mode=0o755, exist_ok=True)
        link.symlink_to(unit)
        linked = True
        systemctl('daemon-reload')
        check_bluetooth()
        if systemctl('is-enabled', unit.name) != 'enabled':
            raise ValueError('Bluetooth initialization service was not enabled')
    except (OSError, ValueError, subprocess.SubprocessError):
        if linked:
            link.unlink()
        if created and unit.exists() and read_file(unit) == BLUETOOTH_UNIT:
            unit.unlink()
        systemctl('daemon-reload')
        raise


def preflight(username):
    """Validate the supported board and boot trees without changing the device."""
    user = pwd.getpwnam(username)
    if user.pw_uid == 0: raise ValueError('Choose the normal desktop user')
    nodes = live_nodes()
    validate_board(nodes)
    if b'nextthing,pocketchip' not in nodes['/'].get('compatible', b'').split(b'\0'):
        raise ValueError('Platform setup requires PocketCHIP')
    version = active_boot_version()
    if any(Path('/etc/flash-kernel/dtbs').rglob('sun5i-r8-chip.dtb')):
        raise ValueError('Custom flash-kernel DTB override needs review before automatic GPU setup')
    # Preflight tools/permissions before installing boot changes.
    for path in ('/usr/bin/dtc', '/usr/bin/fdtoverlay', '/usr/bin/systemctl',
                 '/usr/bin/udevadm', '/usr/bin/chgrp', '/usr/bin/chmod'):
        if not os.access(path, os.X_OK): raise ValueError('Missing prerequisite: ' + path)
    private_group(user)
    check_bluetooth()
    for path in (HELPER, TRACE_SERVICE, STATUS_SERVICE, HOOK, STATE / 'user.json'):
        safe(path, regular=True)
    paths = [dtb_path(version), dtb_path(version, boot=True)]
    for path in paths:
        safe(path, regular=True)
        patched(read_file(path))
    return user, paths


def install(username):
    user, paths = preflight(username)
    update_dtbs(paths)
    atomic(HELPER, Path(__file__).read_bytes())
    atomic(HOOK, KERNEL_HOOK, 0o755)
    atomic(TRACE_SERVICE, TRACE_UNIT)
    atomic(STATUS_SERVICE, STATUS_UNIT)
    atomic(STATE / 'user.json', json.dumps({'uid': user.pw_uid, 'name': username}).encode(), 0o600)
    run(['/usr/bin/systemctl', 'daemon-reload'])
    run(['/usr/bin/systemctl', 'enable', STATUS_SERVICE.name])
    save_status()
    install_bluetooth()


def verify():
    result = status()
    print(json.dumps(result), flush=True)
    if result['reboot_required']:
        raise ValueError('Reboot is required before runtime verification')
    if not result['lima_bound'] or not result['devfreq'] or not result['frequency_hz']:
        raise ValueError('Lima/devfreq/frequency check failed')
    if not reader_mounted():
        raise ValueError('GPU tracing is inactive. Run sudo systemctl start vitrallis-gpu-trace.service to opt in.')
    fd = os.open(READER, os.O_RDONLY | os.O_NONBLOCK | os.O_NOFOLLOW)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        deadline = time.monotonic() + 3
        pending = b''
        while time.monotonic() < deadline:
            if not select.select([fd], [], [], max(0, deadline - time.monotonic()))[0]: break
            try: data = os.read(fd, 16384)
            except BlockingIOError: continue
            if not data: break
            lines = (pending + data).split(b'\n')
            pending = lines.pop()[-4096:]
            for line in lines:
                match = re.search(rb' ([0-9]+\.[0-9]+): devfreq_monitor:\s+dev_name=1c40000\.gpu\s+freq=([0-9]+)\s+polling_ms=([0-9]+)\s+load=([0-9]+)\s*$', line)
                if (match and 0 <= time.monotonic() - float(match[1]) <= 2
                        and 0 < int(match[2]) < 2**64 and 0 < int(match[3]) <= 60000
                        and 0 <= int(match[4]) <= 100):
                    print('Verified real GPU sample: ' + line.decode('ascii', 'replace').strip())
                    return
        raise ValueError('No fresh GPU sample. Run a GPU workload and retry; idle Lima can runtime-suspend.')
    finally: os.close(fd)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument('--install-user')
    group.add_argument('--check-user')
    group.add_argument('--enable-session')
    group.add_argument('--disable-session')
    group.add_argument('--battery-ready', action='store_true')
    group.add_argument('--battery-restore', action='store_true')
    group.add_argument('--kernel')
    group.add_argument('--boot', action='store_true')
    group.add_argument('--refresh-status', action='store_true')
    group.add_argument('--stop', action='store_true')
    group.add_argument('--verify', action='store_true')
    args = parser.parse_args()
    if args.check_user:
        if not BATTERY_PAIR or not BATTERY_UNIT:
            raise ValueError('Use the packaged ARM helper with its matching battery supervisor')
        stock_battery()
        session_config(args.check_user)
        preflight(args.check_user)
        return
    if os.geteuid() != 0: raise ValueError('Platform setup needs root; run through the installer')
    if args.battery_ready or args.battery_restore:
        if args.battery_ready:
            battery_ready()
        else:
            restore_timers()
        return
    public_directory(STATE)
    lock = STATE / 'lock'
    safe(lock, regular=True)
    with os.fdopen(os.open(lock, os.O_CREAT | os.O_RDWR | os.O_NOFOLLOW, 0o600), 'a+') as stream:
        fcntl.flock(stream, fcntl.LOCK_EX)
        if args.enable_session or args.disable_session:
            session_config(args.enable_session or args.disable_session, bool(args.enable_session))
            return
        if args.refresh_status:
            save_status()
            return
        if args.stop:
            stop_trace()
            save_status()
            return
        recover_dtbs()
        if args.install_user: install(args.install_user)
        elif args.kernel: update_dtbs([dtb_path(args.kernel)])
        elif args.verify: verify()
        else:
            try:
                user = json.loads(read_file(STATE / 'user.json', 4096))
                if pwd.getpwnam(user['name']).pw_uid != user['uid']: raise ValueError('Desktop account changed')
                configure_trace(private_group(pwd.getpwnam(user['name'])))
                save_status({'trace_configured': True})
            except (OSError, ValueError, subprocess.SubprocessError) as error:
                save_status({'trace_configured': False, 'trace_error': str(error)})
                print('GPU telemetry unavailable: ' + str(error), file=sys.stderr)

    if args.install_user:
        # Preserve existing enablement and refresh only an already active trace.
        # ExecStop and ExecStart acquire the same lock.
        try:
            run(['/usr/bin/systemctl', 'try-restart', TRACE_SERVICE.name])
        except (OSError, subprocess.SubprocessError) as error:
            print('Could not refresh optional GPU tracing: ' + str(error), file=sys.stderr)


if __name__ == '__main__':
    try: main()
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        print('PocketCHIP platform setup failed: ' + str(error), file=sys.stderr)
        sys.exit(1)
