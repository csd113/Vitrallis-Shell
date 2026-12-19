"""One-paste prerequisites and post-install startup without host package changes."""
import os
from pathlib import Path
import re
import subprocess
import tempfile
import unittest
from unittest.mock import Mock, patch

from bootstrap_fixture import ShellFixture
from test_bootstrap import b, DEVICE, ROOT


class Prerequisites(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix='vtr-')
        self.addCleanup(self.temp.cleanup)
        source = (DEVICE / 'bootstrap.sh').read_text()
        self.fixture = ShellFixture(Path(self.temp.name), source)

    def run_script(self):
        return subprocess.run(['/bin/sh', '-c', self.fixture.script], env=self.fixture.env,
                              text=True, capture_output=True, timeout=15)

    def test_guide_block_is_the_canonical_entry_point(self):
        guide = (ROOT / 'docs/devices/pocketchip.md').read_text()
        block = re.search(r'<!-- pocketchip-bootstrap -->\n```sh\n(.*?)\n```', guide, re.S).group(1)
        self.assertEqual(block, (DEVICE / 'bootstrap.sh').read_text().split('\n', 2)[2].rstrip())

    def test_missing_packages_are_planned_pinned_verified_then_downloaded(self):
        result = self.run_script()
        self.assertEqual(result.returncode, 0, result.stderr)
        calls = self.fixture.calls()
        self.assertEqual(len(calls), 4)
        self.assertEqual(calls[0], ['-v'])
        self.assertIn('--simulate', calls[2])
        self.assertEqual(calls[2][-1], 'libseat1')
        self.assertEqual(calls[3][-1], 'libseat1=12.5-1')
        self.assertIn('--no-remove', calls[3])
        self.assertIn('--no-upgrade', calls[3])
        self.assertTrue(any('DPkg::Pre-Install-Pkgs::=' in arg for arg in calls[3]))
        self.assertTrue((self.fixture.root / 'bootstrap-executed').exists())
        self.assertFalse(Path((self.fixture.root / 'download-path').read_text()).exists())

    def test_repeat_with_complete_packages_never_runs_apt(self):
        self.fixture.marker.touch()
        result = self.run_script()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.fixture.calls(), [])

    def test_upgrade_removal_unrelated_repair_and_injection_fail_before_install(self):
        for plan in ('Inst libc6 [2.36] (2.41 Debian [armhf])\n', 'Remv awesome [4.3]\n',
                     'Conf broken-package (1.0 Debian [armhf])\n',
                     'Inst libseat1 (1;touch-pwned Debian [armhf])\n', ''):
            with self.subTest(plan=plan):
                self.fixture.plan.write_text(plan)
                self.fixture.log.unlink(missing_ok=True)
                result = self.run_script()
                self.assertNotEqual(result.returncode, 0)
                self.assertFalse(self.fixture.marker.exists())
                self.assertFalse((self.fixture.root / 'bootstrap-executed').exists())
                self.assertEqual(len(self.fixture.calls()), 3)

    def test_root_old_os_wrong_board_and_disabled_greetd_never_mutate(self):
        for name, code in [('id', 'print("0")'), ('uname', 'print("Darwin")'),
                           ('systemctl', 'sys.exit(1)')]:
            original = (self.fixture.commands / name).read_text()
            self.fixture.write(name, code)
            result = self.run_script()
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(self.fixture.calls(), [])
            (self.fixture.commands / name).write_text(original)
        self.fixture.os_release.write_text('ID=debian\nVERSION_ID=8\n')
        self.assertNotEqual(self.run_script().returncode, 0)
        self.assertEqual(self.fixture.calls(), [])

    def test_insufficient_disk_space_fails_before_packages(self):
        self.fixture.write('df', 'print("fixture 100 99 1 99% /")')
        result = self.run_script()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('128 MiB', result.stderr)
        self.assertEqual(self.fixture.calls(), [])
    def test_wrong_board_abi_libc_future_release_and_home_never_mutate(self):
        for name, code in [('uname', 'print("Linux" if sys.argv[1] == "-s" else "aarch64")'),
                           ('dpkg', 'print("armel")'), ('getconf', 'print("glibc 2.35")'),
                           ('getent', 'print("chip:x:1000:1000:chip:/wrong-home:/bin/bash")')]:
            original = (self.fixture.commands / name).read_text()
            self.fixture.write(name, code)
            result = self.run_script()
            self.assertNotEqual(result.returncode, 0, name)
            self.assertEqual(self.fixture.calls(), [])
            self.assertFalse((self.fixture.root / 'download-path').exists())
            (self.fixture.commands / name).write_text(original)
        for compatible in (b'nextthing,chip\0', b'nextthing,pocketchip-impostor\0'):
            (self.fixture.root / 'compatible').write_bytes(compatible)
            self.assertNotEqual(self.run_script().returncode, 0)
            self.assertEqual(self.fixture.calls(), [])
        (self.fixture.root / 'compatible').write_bytes(b'nextthing,pocketchip\0')
        self.fixture.os_release.write_text('ID=debian\nVERSION_ID=14\n')
        self.assertNotEqual(self.run_script().returncode, 0)
        self.assertEqual(self.fixture.calls(), [])

    def test_missing_greeter_fails_before_packages(self):
        self.fixture.script = self.fixture.script.replace(' -x ', ' ! -x ', 1)
        result = self.run_script()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('greetd', result.stderr)
        self.assertEqual(self.fixture.calls(), [])

    def test_network_package_and_download_failure_stop_and_clean(self):
        for flag in ('FIXTURE_UPDATE_FAIL', 'FIXTURE_INSTALL_FAIL', 'FIXTURE_DOWNLOAD_FAIL'):
            with self.subTest(flag=flag):
                self.fixture.env[flag] = '1'
                result = self.run_script()
                self.assertNotEqual(result.returncode, 0)
                self.assertFalse((self.fixture.root / 'bootstrap-executed').exists())
                download = self.fixture.root / 'download-path'
                if download.exists():
                    self.assertFalse(Path(download.read_text()).exists())
                self.fixture.env.pop(flag)

    def test_root_archive_guard_rejects_replacement_and_unplanned_archives(self):
        self.assertEqual(self.run_script().returncode, 0)
        option = next(a for a in self.fixture.calls()[-1] if a.startswith('DPkg::Pre-Install-Pkgs::='))
        guard = option.split('=', 1)[1]
        self.fixture.write('dpkg-deb', 'print({"Package": "libseat1", "Version": "12.5-1", "Architecture": "armhf"}[sys.argv[-1]])')
        self.fixture.write('dpkg-query', 'sys.exit(1)')
        guard = guard.replace('/usr/bin/dpkg-deb', str(self.fixture.commands / 'dpkg-deb'))
        guard = guard.replace('/usr/bin/dpkg-query', str(self.fixture.commands / 'dpkg-query'))
        guard = guard.replace('/usr/bin/dpkg ', str(self.fixture.commands / 'dpkg') + ' ')
        def execute():
            return subprocess.run(['/bin/sh', '-c', guard], input='/tmp/example.deb\n',
                                  text=True, capture_output=True)
        self.assertEqual(execute().returncode, 0, execute().stderr)
        self.fixture.write('dpkg-query', 'assert sys.argv[2] == "-f=${Status}"; print("install ok installed")')
        self.assertNotEqual(execute().returncode, 0)
        self.fixture.write('dpkg-query', 'sys.exit(2)')
        self.assertNotEqual(execute().returncode, 0)
        self.fixture.write('dpkg-query', 'sys.exit(1)')
        self.fixture.write('dpkg-deb', 'print({"Package": "unexpected", "Version": "12.5-1", "Architecture": "armhf"}[sys.argv[-1]])')
        self.assertNotEqual(execute().returncode, 0)


class InstallationEnvironment(unittest.TestCase):
    def setUp(self):
        self.addCleanup(patch.stopall)
        patch.object(b.os, 'getuid', return_value=1000).start()
        patch.object(b.os, 'geteuid', return_value=1000).start()
        patch.object(b.os, 'uname', return_value=Mock(sysname='Linux', machine='armv7l')).start()
        patch.object(b.Path, 'read_bytes', return_value=b'nextthing,pocketchip\0').start()
        patch.object(b.Path, 'home', return_value=Path('/home/chip')).start()
        patch.object(b.Path, 'resolve', lambda path: path).start()
        patch.object(b.pwd, 'getpwuid', return_value=Mock(pw_dir='/home/chip')).start()

    def test_insufficient_space_blocks_download(self):
        release = {'assets': [{'name': b.BUNDLE, 'size': 1000}]}
        with patch.object(b.shutil, 'disk_usage', return_value=Mock(free=1)):
            with self.assertRaisesRegex(ValueError, 'Insufficient free space'):
                b.check_download_space(release, Path('/tmp'))



if __name__ == '__main__':
    unittest.main()
