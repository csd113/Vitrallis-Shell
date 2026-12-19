"""Check the installed login command and recovery without changing a real VT."""
import importlib.util
import os
from pathlib import Path
import stat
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
        user = SimpleNamespace(pw_uid=1000, pw_gid=1000, pw_name='chip')
        patch.object(m.pwd, 'getpwnam', return_value=user).start()
        patch.object(m.pwd, 'getpwall', return_value=[user]).start()
        self.group = SimpleNamespace(gr_mem=[])
        patch.object(m.grp, 'getgrgid', return_value=self.group).start()
        patch.dict(os.environ, SUDO_UID='1000').start()
        self.rule = self.config.with_name('99-pocketchip-backlight.rules')
        self.rule.write_bytes(m.STOCK_RULE)
        self.rule.chmod(0o644)
        patch.object(m, 'RULE', self.rule).start()
        patch.object(m, 'PANEL', self.config.parent).start()
        patch.object(m, 'BACKLIGHT', self.config.parent.resolve()).start()
        self.controls = {m.BACKLIGHT / name: [0, 0o666] for name in ('brightness', 'bl_power')}
        lstat = Path.lstat

        def attributes(path):
            if path not in self.controls:
                return lstat(path)
            gid, mode = self.controls[path]
            return SimpleNamespace(st_mode=stat.S_IFREG | mode, st_uid=0, st_gid=gid, st_nlink=1)

        patch.object(Path, 'lstat', attributes).start()
        patch.object(m.os, 'chown', side_effect=self.chown).start()
        patch.object(m.os, 'chmod', side_effect=self.chmod).start()
        self.reload = patch.object(m, 'run').start()
        self.battery = patch.object(m, 'battery_session').start()

    def chown(self, path, uid, gid, *, follow_symlinks):
        self.assertFalse(follow_symlinks)
        self.assertEqual(uid, 0)
        self.controls[path][0] = gid

    def chmod(self, path, mode):
        self.controls[path][1] = mode

    def test_login_replaces_stock_command_once_and_restores_original(self):
        original = self.config.read_bytes()
        m.session_config('chip')
        self.assertEqual(self.config.read_bytes(), original)
        self.reload.assert_not_called()
        self.battery.assert_not_called()
        self.assertEqual(self.rule.read_bytes(), m.STOCK_RULE)
        m.session_config('chip', True)
        self.battery.assert_called_once_with(True)
        installed = self.config.read_bytes()
        parsed = tomllib.loads(installed.decode())
        # Check the complete shell command after greetd adds its own exec.
        command = 'exec ' + parsed['initial_session']['command']
        self.assertEqual(command, 'exec "$HOME/.local/share/vitrallis/launch"')
        self.assertEqual(parsed['default_session']['command'], '/usr/sbin/agreety -c /bin/sh')
        with patch.object(m, 'RUNTIME', self.config.parent), patch.object(m, 'stock_battery') as audit, \
                patch.object(m, 'pocket_home_running', return_value=True) as home, \
                patch.object(m, 'fresh_status') as status, patch.object(m, 'systemctl') as manager:
            m.battery_ready()
            manager.assert_not_called()
            home.return_value = False
            audit.side_effect = ValueError('Existing battery helper')
            with self.assertRaisesRegex(ValueError, 'Existing battery helper'):
                m.battery_ready()
            manager.assert_not_called()
            audit.side_effect = None
            active = '\n'.join(['active'] * 4)
            inactive = '\n\n'.join(['inactive'] * 4)
            manager.side_effect = [active, '', inactive, '', active]
            status.side_effect = [None, ValueError('Stale battery status')]
            with self.assertRaisesRegex(ValueError, 'Stale battery'):
                m.battery_ready()
            marker = m.RUNTIME / 'retired'
            self.assertFalse(marker.exists())
            manager.assert_any_call('--job-mode=fail', 'start', 'pocketchip-batt.service', *m.TIMERS)
            manager.side_effect = [active, '', inactive, '', active]
            status.side_effect = None
            m.battery_ready()
            manager.assert_any_call('stop', *m.TIMERS)
            self.assertTrue(marker.exists())
            m.restore_timers()
            self.assertFalse(marker.exists())
        m.session_config('chip', True)
        self.assertEqual(self.config.read_bytes(), installed)
        self.reload.assert_called_once_with(['/usr/bin/udevadm', 'control', '--reload'])
        rule = self.rule.read_text()
        self.assertIn('DEVPATH=="/devices/platform/backlight/backlight/backlight"', rule)
        self.assertIn('/usr/bin/chgrp +1000 ', rule)
        self.assertIn('/usr/bin/chmod 0664 ', rule)
        self.assertNotIn('666', rule)
        self.assertEqual(list(self.controls.values()), [[1000, 0o664]] * 2)
        m.session_config('chip', False)
        self.battery.assert_called_with(False)
        self.assertEqual(self.config.read_bytes(), original)
        self.assertEqual(self.rule.read_bytes(), m.STOCK_RULE)
        self.assertEqual(list(self.controls.values()), [[0, 0o666]] * 2)
        self.battery.side_effect = ValueError('Stale battery status')
        with self.assertRaisesRegex(ValueError, 'Stale battery'):
            m.session_config('chip', True)
        self.assertEqual(self.config.read_bytes(), original)
        self.assertEqual(self.rule.read_bytes(), m.STOCK_RULE)
        self.assertEqual(list(self.controls.values()), [[0, 0o666]] * 2)

    def test_custom_rule_shared_group_and_unexpected_controls_fail_before_writes(self):
        original = self.config.read_bytes()
        self.group.gr_mem.append('other')
        with self.assertRaisesRegex(ValueError, 'private primary'):
            m.session_config('chip', True)
        self.group.gr_mem.clear()
        self.rule.write_bytes(b'# local policy\n')
        for enable in (None, True, False):
            with self.assertRaisesRegex(ValueError, 'custom'):
                m.session_config('chip', enable)
        self.assertEqual(self.rule.read_bytes(), b'# local policy\n')
        self.rule.write_bytes(m.STOCK_RULE)
        self.controls[m.BACKLIGHT / 'bl_power'][0] = 42
        with self.assertRaisesRegex(ValueError, 'permissions'):
            m.session_config('chip', True)
        self.assertEqual(self.config.read_bytes(), original)
        self.reload.assert_not_called()

    def test_failed_reload_rolls_back_rule_and_both_attributes(self):
        original = self.config.read_bytes()
        self.reload.side_effect = [OSError('reload'), None]
        with self.assertRaisesRegex(OSError, 'reload'):
            m.session_config('chip', True)
        self.assertEqual(self.rule.read_bytes(), m.STOCK_RULE)
        self.assertEqual(list(self.controls.values()), [[0, 0o666]] * 2)
        self.assertEqual(self.config.read_bytes(), original)

    def test_login_failure_restores_previous_panel_access_during_removal(self):
        m.session_config('chip', True)
        installed = self.config.read_bytes()
        rule = self.rule.read_bytes()
        atomic = m.atomic

        def write(path, data, mode=0o644):
            if path == self.config:
                raise OSError('login write failed')
            atomic(path, data, mode)

        with patch.object(m, 'atomic', side_effect=write):
            with self.assertRaisesRegex(OSError, 'login write failed'):
                m.session_config('chip', False)
        self.assertEqual(self.config.read_bytes(), installed)
        self.assertEqual(self.rule.read_bytes(), rule)
        self.assertEqual(list(self.controls.values()), [[1000, 0o664]] * 2)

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
