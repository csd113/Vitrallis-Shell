"""Complete native release inventory, version, target, checksum and failure guards."""
import hashlib
import importlib.util
import json
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location('shell_release', ROOT / 'scripts/package-shell-release.py')
RELEASE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(RELEASE)


class ShellRelease(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.binaries = self.root / 'native binaries'
        self.binaries.mkdir()
        self.data = bytearray(64)
        self.data[:7] = b'\x7fELF\x02\x01\x01'
        self.data[16:20] = b'\x03\x00\x3e\x00'
        self.write_binaries()
        self.output = self.root / 'release'
        self.check = mock.patch.object(RELEASE.subprocess, 'check_output').start()
        self.addCleanup(mock.patch.stopall)
        self.version('1.2.3')

    def write_binaries(self):
        for name in RELEASE.ARM_BINARIES:
            (self.binaries / name).write_bytes(self.data)

    def version(self, version, arti='2.7.0', proxy_help='Usage: arti proxy [OPTIONS]\n-c, --config <FILE>'):
        self.check.side_effect = [json.dumps({'packages': [{'name': 'vitrallis-shell', 'version': version}]}).encode()] + [('Arti ' + arti if name == 'arti' else name + ' ' + version) + '\n' for name in RELEASE.BINARIES] + [proxy_help, 'vitrallis-wayland ' + version + '\n']

    def package(self, target='x86_64-unknown-linux-gnu', tag='v1.2.3', runner=None):
        RELEASE.package(self.binaries, target, self.output, tag, runner)

    def contents(self, name):
        payload = (self.output / name).read_bytes()
        self.assertTrue(payload.startswith(RELEASE.MAGIC))
        offset = len(RELEASE.MAGIC)
        for binary in (RELEASE.ARM_BINARIES if 'armv7' in name else RELEASE.BINARIES):
            size = struct.unpack_from('<Q', payload, offset)[0]
            digest = payload[offset + 8:offset + 40]
            content = payload[offset + 40:offset + 40 + size]
            self.assertEqual(content, (self.binaries / binary).read_bytes())
            self.assertEqual(digest, hashlib.sha256(content).digest())
            offset += 40 + size
        self.assertEqual(offset, len(payload))
        self.assertEqual((self.output / (name + '.sha256')).read_text(), hashlib.sha256(payload).hexdigest() + '  ' + name + '\n')

    def test_packages_exactly_five_native_binaries_and_checksum(self):
        apps = self.root / 'apps'
        apps.mkdir()
        (apps / 'sentinel').write_text('untouched')
        self.package()
        name = 'vitrallis-x86_64-unknown-linux-gnu-glibc2.36-v2.vtrbundle'
        expected = [name, name + '.sha256', *RELEASE.NOTICES]
        self.assertEqual(sorted(p.name for p in self.output.iterdir()), sorted(expected))
        self.contents(name)
        for notice in RELEASE.NOTICES:
            self.assertEqual((self.output / notice).read_bytes(), (ROOT / notice).read_bytes())
            self.assertEqual((self.output / notice).stat().st_mode & 0o777, 0o644)
        self.assertEqual((apps / 'sentinel').read_text(), 'untouched')
        self.assertEqual(self.check.call_count, 7)
        for i, binary in enumerate(RELEASE.BINARIES, 1):
            self.assertEqual(self.check.call_args_list[i].args[0], [str((self.binaries / binary).resolve()), '--version'])

    def test_compatible_arti_later_version_is_accepted(self):
        self.version('1.2.3', arti='2.8.0')
        self.package()
        self.assertTrue(self.output.exists())

    def test_arti_missing_proxy_config_is_refused(self):
        self.version('1.2.3', proxy_help='Usage: arti proxy [OPTIONS]\n--config-dir <DIR>')
        with self.assertRaisesRegex(ValueError, 'arti'):
            self.package()
        self.assertFalse(self.output.exists())

    def test_every_payload_validates_notices_but_only_the_canonical_one_stages_them(self):
        self.data = bytearray(84)
        self.data[:7] = b'\x7fELF\x01\x01\x01'
        struct.pack_into('<HHIIIIIHHH', self.data, 16, 2, 40, 1, 0, 52, 0, 0x05000400, 52, 32, 1)
        self.write_binaries()
        arm = self.root / 'arm'
        RELEASE.package(self.binaries, 'armv7-unknown-linux-gnueabihf', arm, 'v1.2.3')
        self.assertEqual(sorted(p.name for p in arm.iterdir()),
                         sorted([*RELEASE.SESSION_HELPERS, *[h + '.sha256' for h in RELEASE.SESSION_HELPERS],
                                 'bootstrap.sh', 'bootstrap.sh.sha256',
                                 'vitrallis-armv7-unknown-linux-gnueabihf-glibc2.36-wayland-v2.vtrbundle',
                                 'vitrallis-armv7-unknown-linux-gnueabihf-glibc2.36-wayland-v2.vtrbundle.sha256']))
        for notice in RELEASE.NOTICES:
            self.assertFalse((arm / notice).exists())

    def test_cross_architecture_asset_basenames_never_collide(self):
        self.data = bytearray(84)
        self.data[:7] = b'\x7fELF\x01\x01\x01'
        struct.pack_into('<HHIIIIIHHH', self.data, 16, 2, 40, 1, 0, 52, 0, 0x05000400, 52, 32, 1)
        self.write_binaries()

        def check(command, **kwargs):
            if command[0] == 'cargo':
                return json.dumps({'packages': [{'name': 'vitrallis-shell', 'version': '1.2.3'}]}).encode()
            if command[-2:] == ['proxy', '--help']:
                return 'Usage: arti proxy [OPTIONS]\n-c, --config <FILE>'
            binary = Path(command[-2]).name
            return ('Arti 2.8.0' if binary == 'arti' else binary + ' 1.2.3') + '\n'

        self.check.side_effect = check
        arm = self.root / 'arm'
        RELEASE.package(self.binaries, 'armv7-unknown-linux-gnueabihf', arm, 'v1.2.3')
        self.data = bytearray(64)
        self.data[:7] = b'\x7fELF\x02\x01\x01'
        self.data[16:20] = b'\x03\x00\x3e\x00'
        self.write_binaries()
        self.package(target='x86_64-unknown-linux-gnu')
        x86_names = {p.name for p in self.output.iterdir()}
        arm_names = {p.name for p in arm.iterdir()}
        self.assertEqual(x86_names & arm_names, set())

    def test_release_refuses_missing_empty_or_symlinked_legal_notices(self):
        notices = self.root / 'notices'
        notices.mkdir()
        with mock.patch.object(RELEASE, 'ROOT', notices):
            with self.assertRaisesRegex(ValueError, 'LICENSE'):
                self.package()
            for name in RELEASE.NOTICES:
                (notices / name).write_text('notice ' + name)
            (notices / 'LICENSE').write_text('')
            self.version('1.2.3')
            with self.assertRaisesRegex(ValueError, 'LICENSE'):
                self.package()
            (notices / 'LICENSE').unlink()
            (notices / 'LICENSE').symlink_to(notices / 'THIRD_PARTY_NOTICES.md')
            self.version('1.2.3')
            with self.assertRaisesRegex(ValueError, 'LICENSE'):
                self.package()
        self.assertFalse(self.output.exists())

    def test_retired_transition_option_is_refused_before_packaging(self):
        result = subprocess.run(
            [sys.executable, str(ROOT / 'scripts/package-shell-release.py'),
             '--bin-dir', str(self.binaries), '--target', 'x86_64-unknown-linux-gnu',
             '--output', str(self.output), '--tag', 'v1.2.3', '--transition-bundle'],
            capture_output=True, text=True, timeout=10)
        self.assertEqual(result.returncode, 2, result.stderr)
        self.assertIn('unrecognized arguments: --transition-bundle', result.stderr)
        self.assertFalse(self.output.exists())

    def test_missing_companion_prevents_artifact_publication(self):
        (self.binaries / 'vitrallis-files').unlink()
        with self.assertRaisesRegex(ValueError, 'vitrallis-files'):
            self.package()
        self.assertFalse(self.output.exists())

    def test_wrong_companion_version_prevents_mixed_builds(self):
        self.check.side_effect = [json.dumps({'packages': [{'name': 'vitrallis-shell', 'version': '1.2.3'}]}).encode(), 'vitrallis 1.2.3\n', 'vitrallis-terminal 1.2.2\n']
        with self.assertRaisesRegex(ValueError, 'version'):
            self.package()
        self.assertFalse(self.output.exists())

    def test_tag_mismatch_is_rejected_before_probing(self):
        with self.assertRaisesRegex(ValueError, 'tag'):
            self.package(tag='v9.0.0')
        self.assertEqual(self.check.call_count, 1)
        self.assertFalse(self.output.exists())

    def test_foreign_architecture_and_symlink_are_rejected(self):
        with self.assertRaisesRegex(ValueError, 'target'):
            self.package(target='aarch64-unknown-linux-gnu')
        self.assertEqual(self.check.call_count, 1)
        self.version('1.2.3')
        binary = self.binaries / 'vitrallis'
        binary.unlink()
        binary.symlink_to(self.binaries / 'vitrallis-files')
        with self.assertRaisesRegex(ValueError, 'invalid'):
            self.package()
        self.assertFalse(self.output.exists())

    def test_arm_beta_uses_explicit_emulator_for_every_executable(self):
        self.data = bytearray(84)
        self.data[:7] = b'\x7fELF\x01\x01\x01'
        struct.pack_into('<HHIIIIIHHH', self.data, 16, 2, 40, 1, 0, 52, 0, 0x05000400, 52, 32, 1)
        self.write_binaries()
        self.version('0.1.0-beta.2')
        runner = Path('/local emulator/qemu-arm')
        self.package('armv7-unknown-linux-gnueabihf', 'v0.1.0-beta.2', runner)
        self.contents('vitrallis-armv7-unknown-linux-gnueabihf-glibc2.36-wayland-v2.vtrbundle')
        for i, binary in enumerate(RELEASE.ARM_BINARIES, 1):
            if binary == 'vitrallis-wayland':
                i += 1  # Arti proxy help probe
            self.assertEqual(self.check.call_args_list[i].args[0], [str(runner), str((self.binaries / binary).resolve()), '--version'])

    def test_arm_release_contains_matching_helpers_and_sidecars(self):
        self.data = bytearray(84)
        self.data[:7] = b'\x7fELF\x01\x01\x01'
        struct.pack_into('<HHIIIIIHHH', self.data, 16, 2, 40, 1, 0, 52, 0, 0x05000400, 52, 32, 1)
        self.write_binaries()
        self.package('armv7-unknown-linux-gnueabihf')
        for name in RELEASE.SESSION_HELPERS:
            data = (self.output / name).read_bytes()
            if name == 'platform-setup.py':
                spec = importlib.util.spec_from_file_location('packaged_platform', self.output / name)
                platform = importlib.util.module_from_spec(spec)
                with mock.patch.object(sys, 'dont_write_bytecode', True):
                    spec.loader.exec_module(platform)
                self.assertEqual(platform.BATTERY_PAIR, tuple(
                    hashlib.sha256((self.binaries / binary).read_bytes()).hexdigest()
                    for binary in ('vitrallis', 'vitrallis-wayland')))
                self.assertEqual(platform.BATTERY_UNIT,
                                 (ROOT / 'integrations/pocketchip/vitrallis-battery.service').read_bytes())
                # Exercise the packaged code in this same private release
                # directory. Only the system manager and sensors are mocked.
                platform.STATE = platform.RUNTIME = self.root
                platform.BATTERY = self.root / 'vitrallis-battery'
                platform.SERVICE = self.root / 'vitrallis-battery.service'
                payload = bytes.fromhex(platform.BATTERY_PAIR[1]) + self.data
                with mock.patch.object(platform, 'safe'), mock.patch.object(platform, 'stock_battery'), \
                        mock.patch.object(platform.sys, 'stdin') as stdin, \
                        mock.patch.object(platform, 'systemctl') as manager, \
                        mock.patch.object(platform, 'fresh_status') as status, \
                        mock.patch.object(platform, 'pocket_home_running', return_value=True):
                    stdin.buffer.read.return_value = payload + b'changed'
                    with self.assertRaisesRegex(ValueError, 'packaged build'):
                        platform.battery_session(True)
                    manager.assert_not_called()
                    stdin.buffer.read.return_value = payload
                    calls = ['', 'not-found', '', str(platform.SERVICE), '', '', '']
                    status.side_effect = ValueError('Stale battery status')
                    manager.side_effect = [*calls, '', '']
                    with self.assertRaisesRegex(ValueError, 'Stale battery'):
                        platform.battery_session(True)
                    self.assertFalse(platform.BATTERY.exists())
                    self.assertFalse(platform.SERVICE.exists())
                    self.assertFalse((self.root / 'battery.sha256').exists())
                    status.side_effect = None
                    manager.side_effect = [*calls, 'active']
                    platform.battery_session(True)
                    self.assertEqual(platform.BATTERY.read_bytes(), self.data)
                    self.assertEqual(platform.SERVICE.read_bytes(), platform.BATTERY_UNIT)
            else:
                self.assertEqual(data, (ROOT / 'integrations/pocketchip' / name).read_bytes())
            self.assertEqual((self.output / (name + '.sha256')).read_text(), hashlib.sha256(data).hexdigest() + '  ' + name + '\n')
        installer = self.output / 'bootstrap.sh'
        script = installer.read_bytes()
        subprocess.run(['sh', '-n', str(installer)], check=True)
        self.assertIn(b'/releases/download/v1.2.3/bootstrap.py', script)
        self.assertIn(b'--release v1.2.3', script)
        self.assertNotIn(b'raw.githubusercontent.com', script)
        self.assertIn(hashlib.sha256((self.output / 'bootstrap.py').read_bytes()).hexdigest().encode(), script)
        self.assertEqual((self.output / 'bootstrap.sh.sha256').read_text(),
                         hashlib.sha256(script).hexdigest() + '  bootstrap.sh\n')
        self.assertEqual(len(list(self.output.iterdir())), 4 + 2 * len(RELEASE.SESSION_HELPERS))

    def test_arm_soft_float_is_rejected(self):
        self.data = bytearray(84)
        self.data[:7] = b'\x7fELF\x01\x01\x01'
        struct.pack_into('<HHIIIIIHHH', self.data, 16, 2, 40, 1, 0, 52, 0, 0x05000200, 52, 32, 1)
        self.write_binaries()
        with self.assertRaisesRegex(ValueError, 'hard-float'):
            self.package('armv7-unknown-linux-gnueabihf')
        self.assertFalse(self.output.exists())

    def test_existing_output_is_never_overwritten(self):
        self.output.mkdir()
        sentinel = self.output / 'keep'
        sentinel.write_text('previous release')
        with self.assertRaisesRegex(ValueError, 'already exists'):
            self.package()
        self.assertEqual(sentinel.read_text(), 'previous release')


if __name__ == '__main__':
    unittest.main()
