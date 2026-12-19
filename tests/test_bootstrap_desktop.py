"""Check the installed login command and recovery without changing a real VT."""
import importlib.util
import os
from pathlib import Path
import tempfile
import tomllib
from types import SimpleNamespace
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('desktop_installer', ROOT / 'integrations/pocketchip/platform-setup.py')
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)


class DesktopReadiness(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix='vitrallis-default-desktop-')
        self.addCleanup(temp.cleanup)
        self.config = Path(temp.name) / 'config.toml'
        self.config.write_text(
            '# stock login\n[terminal]\nvt = 7\n[default_session]\n'
            'command = "/usr/sbin/agreety -c startx"\nuser = "_greetd"\n'
            '[initial_session]\ncommand = "startx"\nuser = "chip"\n')
        self.addCleanup(patch.stopall)
        patch.object(m, 'GREETD', self.config).start()
        patch.object(m, 'safe').start()
        patch.object(m.pwd, 'getpwnam', return_value=SimpleNamespace(pw_uid=1000)).start()
        patch.dict(os.environ, SUDO_UID='1000').start()

    def test_login_replaces_stock_command_once_and_restores_original(self):
        original = self.config.read_bytes()
        m.session_config('chip')
        self.assertEqual(self.config.read_bytes(), original)
        m.session_config('chip', True)
        installed = self.config.read_bytes()
        parsed = tomllib.loads(installed.decode())
        # Check the complete shell command after greetd adds its own exec.
        command = 'exec ' + parsed['initial_session']['command']
        self.assertEqual(command, 'exec "$HOME/.local/share/vitrallis/launch"')
        self.assertEqual(parsed['default_session']['command'], '/usr/sbin/agreety -c /bin/sh')
        m.session_config('chip', True)
        self.assertEqual(self.config.read_bytes(), installed)
        m.session_config('chip', False)
        self.assertEqual(self.config.read_bytes(), original)

    def test_login_identity_and_commands_are_verified_before_writing(self):
        with self.assertRaises(ValueError):
            m.session_config('other', True)
        self.config.write_text(self.config.read_text().replace('startx', 'custom'))
        original = self.config.read_bytes()
        for enable in (True, False):
            with self.assertRaises(ValueError):
                m.session_config('chip', enable)
            self.assertEqual(self.config.read_bytes(), original)


if __name__ == '__main__':
    unittest.main()
