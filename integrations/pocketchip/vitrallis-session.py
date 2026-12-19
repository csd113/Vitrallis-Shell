#!/usr/bin/python3
"""Run the native compositor in the active local login session."""
import fcntl
import os
from pathlib import Path
import selectors
import signal
import stat
import subprocess
import sys
import time

LIMIT = 128 * 1024


def regular(path):
    if any(p.is_symlink() for p in (path,) + tuple(path.parents)):
        raise ValueError('Refusing symlink: ' + str(path))
    if path.exists() and path.stat().st_nlink != 1:
        raise ValueError('Refusing hardlink: ' + str(path))
    if path.exists() and not path.is_file():
        raise ValueError('Expected regular file: ' + str(path))


def log_chunk(path, data):
    if len(data) > LIMIT:
        raise ValueError('Log chunk exceeds limit')
    regular(path)
    previous = path.with_suffix('.log.1')
    regular(previous)
    if path.exists() and path.stat().st_size + len(data) > LIMIT:
        os.replace(path, previous)
    fd = os.open(path, os.O_WRONLY | os.O_APPEND | os.O_CREAT | os.O_NOFOLLOW | os.O_NONBLOCK, 0o600)
    with os.fdopen(fd, 'ab') as stream:
        info = os.fstat(stream.fileno())
        if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
            raise ValueError('Expected a regular log file with one link')
        stream.write(data)


def session_lock(base):
    path = base / '.vitrallis-update/session'
    regular(path)
    fd = os.open(path, os.O_CREAT | os.O_RDWR | os.O_NOFOLLOW | os.O_NONBLOCK, 0o600)
    return os.fdopen(fd, 'r+')


def stop_owned(script, dry_run=False):
    path = script.parent / '.vitrallis-update/session'
    regular(path)
    if not path.exists():
        return False
    with path.open('r') as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            return False
        except BlockingIOError:
            pass
        pid = int(lock.read(16))
        if pid <= 1:
            raise ValueError('Invalid session owner')
        fd = os.pidfd_open(pid)
        try:
            command = (Path('/proc') / str(pid) / 'cmdline').read_bytes().split(b'\0')
            if command != [b'/usr/bin/python3', b'-I', os.fsencode(script), b'']:
                raise ValueError('Refusing to stop an unrelated process')
            if dry_run:
                return True
            signal.pidfd_send_signal(fd, signal.SIGTERM)
        finally:
            os.close(fd)
        for _ in range(60):
            try:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                return True
            except BlockingIOError:
                time.sleep(0.1)
        raise RuntimeError('Wayland session did not stop')


def supervise(base):
    marker = base / '.installation-pending'
    regular(marker)
    if marker.exists():
        raise RuntimeError('Vitrallis installation incomplete; rerun installer')
    removal = base / '.vitrallis-update/removal'
    if removal.exists() or removal.is_symlink():
        raise RuntimeError('Vitrallis removal is pending; rerun the local uninstaller')
    current = base / 'current'
    if not current.is_symlink():
        raise RuntimeError('Missing native build pointer: ' + str(current))
    relative = Path(os.readlink(current))
    if (len(relative.parts) != 2 or relative.parts[0] != 'generations'
            or len(relative.parts[1]) != 64
            or any(c not in '0123456789abcdef' for c in relative.parts[1])):
        raise RuntimeError('Invalid native build pointer')
    binary = base / relative / 'vitrallis-wayland'
    for path in (binary, binary.with_name('vitrallis')):
        regular(path)
        if not path.is_file() or not os.access(path, os.X_OK):
            raise RuntimeError('Missing executable: ' + str(path))
    log = base / 'session.log'
    regular(log)
    regular(log.with_suffix('.log.1'))
    env = dict(os.environ, XDG_SESSION_TYPE='wayland', LIBSEAT_BACKEND='logind')
    for key in ('DISPLAY', 'XAUTHORITY', 'WAYLAND_SOCKET', 'WAYLAND_DISPLAY'):
        env.pop(key, None)
    child = subprocess.Popen([str(binary), '--drm'], env=env, process_group=0,
                             stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                             stderr=subprocess.STDOUT)
    def stopping(signum, frame):
        if child.poll() is None:
            os.killpg(child.pid, signal.SIGTERM)
    signal.signal(signal.SIGTERM, stopping)
    signal.signal(signal.SIGINT, stopping)
    try:
        with selectors.DefaultSelector() as selector:
            selector.register(child.stdout, selectors.EVENT_READ)
            while True:
                if selector.select(timeout=0.5):
                    data = os.read(child.stdout.fileno(), 8192)
                    if not data:
                        break
                    log_chunk(log, data)
                elif child.poll() is not None:
                    break
        status = child.wait(timeout=3)
        if status not in (0, -signal.SIGTERM):
            raise RuntimeError(f'Wayland failed ({status}). Check {log} from the text console or SSH.')
        return 0
    finally:
        if child.poll() is None:
            child.kill()
            child.wait()
        child.stdout.close()
        runtime = os.environ.get('XDG_RUNTIME_DIR')
        if runtime and Path(runtime).is_absolute():
            endpoint = Path(runtime) / f'vitrallis-focus-{child.pid}'
            if endpoint.is_socket() and not endpoint.is_symlink():
                endpoint.unlink()
        # A terminated compositor cannot run its display wake guard.
        power = Path('/sys/class/backlight/backlight/bl_power')
        if power.exists() and power.read_text().strip() != '0':
            power.write_text('0')


def main():
    script = Path(__file__).resolve()
    if sys.argv[1:] == ['stop']:
        stop_owned(script)
        return 0
    if sys.argv[1:]:
        raise ValueError('Usage: launch [stop]')
    base = script.parent
    with session_lock(base) as owner:
        update = base / '.vitrallis-update/lock'
        regular(update)
        with update.open('r') as lock:
            fcntl.flock(lock, fcntl.LOCK_SH | fcntl.LOCK_NB)
            fcntl.flock(owner, fcntl.LOCK_EX | fcntl.LOCK_NB)
            owner.truncate(0)
            owner.write(str(os.getpid()))
            owner.flush()
        return supervise(base)


if __name__ == '__main__':
    try:
        sys.exit(main())
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as error:
        print('Vitrallis session: ' + str(error), file=sys.stderr)
        sys.exit(1)
