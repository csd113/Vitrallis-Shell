"""Device-tree overlay and platform setup regressions; no privileged host writes."""
import importlib.util
import os
from pathlib import Path
import shutil
import stat
import subprocess
import tempfile
import unittest
from unittest.mock import patch
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('gpu_setup', ROOT / 'integrations/pocketchip/platform-setup.py')
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
DTS = b'''/dts-v1/;
/memreserve/ 0x10000000 0x1000;
/ {
 compatible = "nextthing,chip", "allwinner,sun5i-r8";
 display { brightness = <7>; calibration = "keep-touch-data"; };
 soc { gpu@1c40000 { compatible = "allwinner,sun4i-a10-mali", "arm,mali-400";
 clocks = <2 49 2 98>; assigned-clock-rates = <320000000>; }; };
};
'''


class Trees(unittest.TestCase):
    def test_private_install_umask_keeps_public_status_readable_and_private_files_private(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            state, reader = root / 'state', root / 'reader'
            previous = os.umask(0o077)
            try:
                with patch.object(m, 'safe'):
                    m.public_directory(state)
                    m.public_directory(reader)
                    m.atomic(state / 'gpu-status.json', b'{"reboot_required":true}\n')
                    m.atomic(state / 'user.json', b'{"uid":1000}', 0o600)
                    m.atomic(reader / 'trace_pipe', b'', 0o600)
                    # Reprovisioning corrects only these dedicated owned paths.
                    state.chmod(0o700)
                    m.public_directory(state)
            finally:
                os.umask(previous)
            self.assertEqual(stat.S_IMODE(state.stat().st_mode), 0o755)
            self.assertEqual(stat.S_IMODE(reader.stat().st_mode), 0o755)
            self.assertEqual(stat.S_IMODE((state / 'gpu-status.json').stat().st_mode), 0o644)
            self.assertEqual(stat.S_IMODE((state / 'user.json').stat().st_mode), 0o600)
            self.assertEqual(stat.S_IMODE((reader / 'trace_pipe').stat().st_mode), 0o600)

    def test_public_directory_refuses_unsafe_paths_before_changing_permissions(self):
        with tempfile.TemporaryDirectory() as temp:
            target = Path(temp) / 'existing'
            target.mkdir(mode=0o700)
            with patch.object(m, 'safe', side_effect=ValueError('unsafe root path')):
                with self.assertRaisesRegex(ValueError, 'unsafe'):
                    m.public_directory(target)
            self.assertEqual(stat.S_IMODE(target.stat().st_mode), 0o700)
            self.assertEqual(list(target.iterdir()), [])

    def test_malformed_tree_fails_closed(self):
        for data in (b'', b'\0' * 100, b'\xd0\x0d\xfe\xed' + b'\xff' * 96):
            with self.assertRaises(ValueError): m.properties(data)

    @unittest.skipUnless(shutil.which('dtc') and shutil.which('fdtoverlay'), 'requires device-tree-compiler')
    def test_overlay_preserves_board_and_is_byte_idempotent(self):
        def run(args):
            return subprocess.run([shutil.which(Path(args[0]).name)] + args[1:], check=True,
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout
        base = subprocess.run([shutil.which('dtc'), '-I', 'dts', '-O', 'dtb'], input=DTS,
                              check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout
        with patch.object(m, 'run', run):
            result = m.patched(base)
            self.assertEqual(m.patched(result), result)
        before, after = m.properties(base), m.properties(result)
        self.assertTrue(m.has_opp(after))
        for path, values in before.items():
            for key, value in values.items(): self.assertEqual(after[path][key], value)
        self.assertEqual(after['/opp-table-gpu/opp-297000000']['opp-hz'], (297000000).to_bytes(8, 'big'))
        self.assertNotEqual(base, result)
        self.assertEqual(m.reservations(base), m.reservations(result))

    def test_existing_invalid_opp_is_not_silently_replaced(self):
        for reference in (b'', b'abc', b'\0\0\0\x01'):
            with self.assertRaises(ValueError): m.has_opp({m.GPU: {'operating-points-v2': reference}})

    def test_kernel_path_cannot_escape_expected_tree(self):
        for version in ('../other', '/etc/passwd', '', 'bad version', 'x\ny', 'x' * 200):
            with self.assertRaises(ValueError): m.dtb_path(version)
        self.assertEqual(str(m.dtb_path('6.12.107+deb13-chip', boot=True)),
                         '/boot/dtbs/6.12.107+deb13-chip/sun5i-r8-chip.dtb')

    def test_validation_precedes_all_mutation(self):
        with tempfile.TemporaryDirectory() as temp:
            first, second = Path(temp) / 'first', Path(temp) / 'second'
            first.write_bytes(b'good'); second.write_bytes(b'bad')
            def transform(value):
                if value == b'bad': raise ValueError('bad tree')
                return b'changed'
            with patch.object(m, 'safe'), patch.object(m, 'patched', transform), patch.object(m, 'atomic') as write:
                with self.assertRaises(ValueError): m.update_dtbs([first, second])
                write.assert_not_called()

    def test_write_failure_restores_prior_dtb(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            first, second = root / 'first', root / 'second'
            first.write_bytes(b'one'); second.write_bytes(b'two')
            def write(path, data, mode=0o644):
                if path == second and data == b'new-two': raise OSError('disk full')
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(data)
            with patch.object(m, 'safe'), patch.object(m, 'patched', lambda data: b'new-' + data), \
                    patch.object(m, 'atomic', write), patch.object(m, 'STATE', root / 'state'):
                with self.assertRaises(OSError): m.update_dtbs([first, second])
            self.assertEqual(first.read_bytes(), b'one')
            self.assertEqual(second.read_bytes(), b'two')

    def test_configure_trace_never_exposes_global_trace_or_writable_controls(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            trace = root / 'tracing'
            instance = trace / 'instances/vitrallis-gpu'
            event = instance / 'events/devfreq/devfreq_monitor'
            event.mkdir(parents=True)
            calls = []
            with patch.object(m, 'TRACE', trace), patch.object(m, 'INSTANCE', instance), \
                    patch.object(m, 'READER', root / 'run/trace_pipe'), patch.object(m, 'safe'), \
                    patch.object(m, 'mount_info', lambda p: ('/', 'tracefs', ['rw']) if p == trace else None), \
                    patch.object(m, 'atomic', lambda p,d,mode: p.write_bytes(d)), \
                    patch.object(m, 'grant_read', lambda *a, **kw: calls.append((a, kw))), patch.object(m, 'run'):
                m.configure_trace(1000)
                m.configure_trace(1000)
                self.assertEqual((instance / 'tracing_on').read_text(), '1')
                m.stop_trace()
                self.assertEqual((instance / 'tracing_on').read_text(), '0')
                self.assertEqual((instance / 'events/enable').read_text(), '0')
            self.assertEqual(calls, [((instance / 'trace_pipe', 1000), {}),
                                     ((instance / 'trace_pipe', 1000), {})])
            self.assertEqual((event / 'filter').read_text(), 'dev_name == "1c40000.gpu"')
            self.assertFalse((trace / 'tracing_on').exists())
            self.assertEqual((instance / 'trace_clock').read_text(), 'mono')


class BluetoothSetup(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.unit = Path(directory.name) / m.BLUETOOTH_SERVICE.name
        self.link = self.unit.parent / 'multi-user.target.wants' / self.unit.name
        self.addCleanup(patch.stopall)
        patch.object(m, 'BLUETOOTH_SERVICE', self.unit).start()
        patch.object(m, 'safe').start()
        self.commands = patch.object(m, 'systemctl', side_effect=self.systemctl).start()

    def systemctl(self, *args):
        if args == ('daemon-reload',):
            return ''
        if args == ('is-enabled', self.unit.name):
            return 'enabled' if self.link.is_symlink() else 'disabled'
        self.assertEqual(args, ('show', args[1], '--value', self.unit.name))
        return {'--property=DropInPaths': '', '--property=LoadState': 'not-found',
                '--property=FragmentPath': str(self.unit)}[args[1]]

    def test_enable_once_without_starting_or_overwriting_customizations(self):
        m.install_bluetooth()
        self.assertEqual(self.link.resolve(strict=True), self.unit)
        self.assertEqual(self.unit.read_bytes(), m.BLUETOOTH_UNIT)
        self.commands.reset_mock()
        m.install_bluetooth()
        self.assertTrue(all(call.args[0] == 'show' for call in self.commands.call_args_list))
        self.unit.write_bytes(b'custom')
        with self.assertRaisesRegex(ValueError, 'custom'):
            m.install_bluetooth()
        self.assertEqual(self.link.read_bytes(), b'custom')

    def test_failed_reload_removes_only_new_files(self):
        for existing in (False, True):
            if existing:
                self.unit.write_bytes(m.BLUETOOTH_UNIT)
            with patch.object(m, 'systemctl', side_effect=[
                    '', str(self.unit) if existing else 'not-found', OSError('reload'), '']):
                with self.assertRaisesRegex(OSError, 'reload'):
                    m.install_bluetooth()
            self.assertFalse(self.link.is_symlink())
            self.assertEqual(self.unit.exists(), existing)


class PlatformPreflight(unittest.TestCase):
    def setUp(self):
        self.addCleanup(patch.stopall)
        self.nodes = {'/': {'compatible': b'nextthing,pocketchip\0nextthing,chip\0allwinner,sun5i-r8\0'},
                      m.GPU: {'compatible': b'arm,mali-400\0'}}
        patch.object(m, 'live_nodes', return_value=self.nodes).start()
        patch.object(m.pwd, 'getpwnam', return_value=SimpleNamespace(pw_uid=1000)).start()
        patch.object(m, 'active_boot_version', return_value='supported-kernel').start()
        patch.object(m.Path, 'rglob', return_value=[]).start()
        patch.object(m.os, 'access', return_value=True).start()
        patch.object(m, 'private_group').start()
        self.bluetooth = patch.object(m, 'check_bluetooth').start()
        patch.object(m, 'safe').start()
        patch.object(m, 'read_file', return_value=b'fixture-tree').start()
        self.transform = patch.object(m, 'patched', return_value=b'checked-tree').start()

    def test_read_only_check_validates_both_trees_without_root_or_persistent_writes(self):
        with patch.object(m.os, 'geteuid', return_value=1000), \
                patch.object(m, 'BATTERY_PAIR'), patch.object(m, 'BATTERY_UNIT'), \
                patch.object(m, 'stock_battery') as battery, \
                patch.object(m, 'session_config') as session, \
                patch.object(m.sys, 'argv', ['platform-setup.py', '--check-user', 'chip']), \
                patch.object(m, 'atomic') as write, patch.object(m, 'update_dtbs') as update, \
                patch.object(m.Path, 'mkdir') as mkdir:
            m.main()
        session.assert_called_once_with('chip')
        battery.assert_called_once_with()
        self.bluetooth.assert_called_once_with()
        self.assertEqual(self.transform.call_count, 2)
        write.assert_not_called()
        update.assert_not_called()
        mkdir.assert_not_called()

    def test_foreign_board_custom_boot_override_or_invalid_tree_prevents_install(self):
        cases = [patch.object(m, 'live_nodes', return_value={'/': {'compatible': b'other-board\0'}}),
                 patch.object(m, 'active_boot_version', side_effect=ValueError('unsupported boot script')),
                 patch.object(m.Path, 'rglob', return_value=[Path('/custom.dtb')]),
                 patch.object(m, 'patched', side_effect=[b'valid', ValueError('invalid second tree')])]
        for case in cases:
            with case, patch.object(m, 'atomic') as write, patch.object(m, 'update_dtbs') as update:
                with self.assertRaises(ValueError): m.install('chip')
            write.assert_not_called()
            update.assert_not_called()


class Recovery(unittest.TestCase):
    def test_interrupted_dtb_recovers_only_if_new_digest_still_matches(self):
        import hashlib
        import json
        with tempfile.TemporaryDirectory() as temp:
            state = Path(temp)
            original, updated = b'original-tree', b'updated-tree'
            before, after = (hashlib.sha256(value).hexdigest() for value in (original, updated))
            backup = state / 'dtb-backups' / (before + '.dtb')
            backup.parent.mkdir()
            backup.write_bytes(original)
            journal = state / 'dtb-transaction.json'
            destination = m.dtb_path('6.12.107+deb13-chip', boot=True)
            source = m.dtb_path('6.12.107+deb13-chip')
            record = [{'path': str(destination), 'before': before, 'after': after},
                      {'path': str(source), 'before': before, 'after': after}]
            read_bytes = Path.read_bytes
            for current, succeeds in ((b'user-edit', False), (updated, True)):
                journal.write_text(json.dumps(record))
                def read(path):
                    if path == destination: return current
                    if path == source: return original
                    return read_bytes(path)
                with patch.object(m, 'STATE', state), patch.object(m, 'safe'), \
                        patch.object(Path, 'read_bytes', read), patch.object(m, 'atomic') as write:
                    if succeeds:
                        m.recover_dtbs()
                        write.assert_called_once_with(destination, original)
                        self.assertFalse(journal.exists())
                    else:
                        with self.assertRaisesRegex(ValueError, 'edited'): m.recover_dtbs()
                        write.assert_not_called()
                        self.assertTrue(journal.exists())

    def test_boot_selection_requires_valid_crc_and_exact_supported_path(self):
        import struct
        import zlib
        script = b'ubifsload 0x43000000 /boot/dtbs/6.12.107+deb13-chip/sun5i-r8-chip.dtb\nbootz 0x42000000 - 0x43000000\n'
        body = struct.pack('>II', len(script), 0) + script
        header = bytearray(64)
        struct.pack_into('>I', header, 0, 0x27051956)
        struct.pack_into('>I', header, 12, len(body))
        struct.pack_into('>I', header, 24, zlib.crc32(body))
        struct.pack_into('>I', header, 4, zlib.crc32(header))
        with patch.object(m, 'safe'), patch.object(m, 'read_file', return_value=bytes(header) + body):
            self.assertEqual(m.active_boot_version(), '6.12.107+deb13-chip')
        with patch.object(m, 'safe'), patch.object(m, 'read_file', return_value=bytes(header) + body + b'changed'):
            with self.assertRaisesRegex(ValueError, 'checksum/length'): m.active_boot_version()

    def test_unrelated_mount_at_reader_path_is_not_modified(self):
        with patch.object(m, 'mount_info', return_value=('/', 'tmpfs', ['rw'])):
            with self.assertRaisesRegex(ValueError, 'Unmanaged mount'): m.reader_mounted()
