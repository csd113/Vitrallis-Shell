import importlib.util
import fcntl
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('session', Path(__file__).resolve().parents[1] / 'integrations/pocketchip/vitrallis-session.py')
s = importlib.util.module_from_spec(spec)
spec.loader.exec_module(s)


class Session(unittest.TestCase):
    def test_session_drains_and_stops_only_its_compositor(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp).resolve()
            generation = root / 'generations' / ('a' * 64)
            generation.mkdir(parents=True)
            (root / 'current').symlink_to('generations/' + 'a' * 64)
            binary = generation / 'vitrallis'
            binary.write_text('#!/bin/sh\nsleep 0.2\necho shell-done\n')
            binary.chmod(0o755)
            compositor = generation / 'vitrallis-wayland'
            compositor.write_text('#!/bin/sh\ntest "$1" = --drm && test -z "$DISPLAY" && echo compositor-ready\n')
            compositor.chmod(0o755)
            self.assertEqual(s.supervise(root), 0)
            self.assertIn('compositor-ready', (root / 'session.log').read_text())

    def test_log_growth_bounded_and_symlinks_rejected(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp).resolve()
            log = root / 'session.log'
            for _ in range(50):
                s.log_chunk(log, b'x' * 8192)
            self.assertLessEqual(log.stat().st_size, s.LIMIT)
            self.assertLessEqual(log.with_suffix('.log.1').stat().st_size, s.LIMIT)
            log.unlink()
            log.symlink_to(root / 'outside')
            with self.assertRaises(ValueError):
                s.log_chunk(log, b'bad')
            self.assertFalse((root / 'outside').exists())

    def test_missing_binary_never_changes_home_routing(self):
        with tempfile.TemporaryDirectory() as temp, patch.object(s.subprocess, 'Popen') as spawn:
            with self.assertRaises(RuntimeError):
                s.supervise(Path(temp).resolve())
            spawn.assert_not_called()

    def test_hardlinked_log_and_dangling_marker_are_rejected(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp).resolve()
            outside = root / 'outside'
            outside.write_bytes(b'preserve')
            log = root / 'session.log'
            os.link(outside, log)
            with self.assertRaisesRegex(ValueError, 'hardlink'):
                s.log_chunk(log, b'bad')
            self.assertEqual(outside.read_bytes(), b'preserve')
            (root / '.installation-pending').symlink_to(root / 'missing')
            with patch.object(s.subprocess, 'Popen') as spawn:
                with self.assertRaisesRegex(ValueError, 'symlink'):
                    s.supervise(root)
                spawn.assert_not_called()

    def test_missing_compositor_and_escaped_pointer_are_rejected(self):
        with tempfile.TemporaryDirectory() as temp, patch.object(s.subprocess, 'Popen') as spawn:
            root = Path(temp).resolve()
            generation = root / 'generations' / ('a' * 64)
            generation.mkdir(parents=True)
            (root / 'current').symlink_to('generations/' + 'a' * 64)
            with self.assertRaisesRegex(RuntimeError, 'vitrallis-wayland'):
                s.supervise(root)
            (root / 'current').unlink()
            (root / 'current').symlink_to('../../outside')
            with self.assertRaisesRegex(RuntimeError, 'Invalid native build pointer'):
                s.supervise(root)
            spawn.assert_not_called()

    def test_run_resolves_binary_beside_the_session_script(self):
        with tempfile.TemporaryDirectory() as temp:
            script = Path(temp).resolve() / 'installed session with spaces/vitrallis-session.py'
            (script.parent / '.vitrallis-update').mkdir(parents=True)
            (script.parent / '.vitrallis-update/lock').touch()
            with patch.object(s, '__file__', str(script)), \
                    patch.object(s.sys, 'argv', [str(script)]), \
                    patch.object(s, 'supervise', return_value=17) as supervise:
                self.assertEqual(s.main(), 17)
                supervise.assert_called_once_with(script.parent)

    def test_launch_cannot_race_exclusive_update_or_removal(self):
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary).resolve()
            stage = base / '.vitrallis-update'
            stage.mkdir()
            with (stage / 'lock').open('w') as lock:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                with patch.object(s.subprocess, 'run') as run, self.assertRaises(BlockingIOError):
                    with patch.object(s, '__file__', str(base / 'vitrallis-session.py')), patch.object(s.sys, 'argv', ['launch']):
                        s.main()
                run.assert_not_called()
            (stage / 'removal').mkdir()
            with patch.object(s.subprocess, 'Popen') as spawn, self.assertRaisesRegex(RuntimeError, 'removal'):
                s.supervise(base)
            spawn.assert_not_called()

    def test_run_wrapper_preserves_environment_arguments_cwd_and_exit_status(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp).resolve()
            home = root / 'user home'
            launcher = home / '.local/share/vitrallis/launch'
            launcher.parent.mkdir(parents=True)
            launcher.write_text(
                '#!/bin/sh\n'
                'printf "%s\\n" "$HOME" "$PWD" "$DISPLAY" "$XAUTHORITY" "$@"\n'
                'exit 17\n'
            )
            launcher.chmod(0o755)
            package = root / 'package with spaces'
            package.mkdir()
            wrapper = package / 'run-session.sh'
            shutil.copyfile(Path(s.__file__).parent / 'run-session.sh', wrapper)
            cwd = root / 'unrelated directory'
            cwd.mkdir()
            args = ['argument with spaces', 'literal $HOME']
            result = subprocess.run(
                ['sh', str(wrapper), *args], cwd=cwd,
                env=dict(os.environ, HOME=str(home), DISPLAY=':91', XAUTHORITY='fixture auth'),
                capture_output=True, text=True, check=False,
            )
            self.assertEqual(result.returncode, 17, result.stderr)
            self.assertEqual(result.stdout.splitlines(), [str(home), str(cwd), ':91', 'fixture auth', *args])


if __name__ == '__main__':
    unittest.main()
