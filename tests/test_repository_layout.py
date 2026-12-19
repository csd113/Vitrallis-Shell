"""Host-only regression checks for build paths and the shipped source archive."""
import fnmatch
import os
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]


def setUpModule():
    # The source-archive test rebuilds the workspace and needs the toolchain.
    if shutil.which('cargo') is None:
        raise unittest.SkipTest('requires the Rust toolchain')


class BuildPaths(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix='vitrallis build paths ')
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name).resolve()
        self.checkout = self.root / 'source checkout'
        (self.checkout / 'scripts').mkdir(parents=True)
        self.script = self.checkout / 'scripts/build-armhf.sh'
        shutil.copyfile(ROOT / 'scripts/build-armhf.sh', self.script)
        self.caller = self.root / 'unrelated working directory'
        self.caller.mkdir()
        self.pkgconfig = self.root / 'private ARM libraries/pkgconfig'
        self.pkgconfig.mkdir(parents=True)
        (self.pkgconfig / 'sdl2.pc').write_text('# test fixture only\n')
        commands = self.root / 'mock commands'
        commands.mkdir()
        cargo = commands / 'cargo'
        cargo.write_text(
            '#!/bin/sh\n'
            'printf "%s\\n" "$PWD" "$PKG_CONFIG_LIBDIR" '
            '"$PKG_CONFIG_ALLOW_CROSS" "${PKG_CONFIG_PATH-unset}" "$@"\n'
        )
        cargo.chmod(0o755)
        self.env = dict(os.environ, PATH=str(commands) + os.pathsep + os.environ['PATH'],
                        PKG_CONFIG_LIBDIR=str(self.pkgconfig),
                        PKG_CONFIG_PATH='/unwanted/host/libraries')
        self.env.pop('VITRALLIS_ARM_GLIBC', None)

    def run_build(self):
        return subprocess.run(['sh', str(self.script)], cwd=self.caller, env=self.env,
                              capture_output=True, text=True, check=False)

    def test_cross_build_uses_script_root_and_explicit_target_libraries(self):
        result = self.run_build()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout.splitlines(), [
            str(self.checkout), str(self.pkgconfig), '1', 'unset',
            'zigbuild', '--locked', '--manifest-path', 'integrations/pocketchip/wayland/Cargo.toml',
            '--release', '--target', 'armv7-unknown-linux-gnueabihf.2.36',
            str(self.checkout), str(self.pkgconfig), '1', 'unset',
            'zigbuild', '--locked', '--workspace', '--all-features', '--release',
            '--target', 'armv7-unknown-linux-gnueabihf.2.36',
        ])

    def test_missing_target_library_fails_before_cargo(self):
        (self.pkgconfig / 'sdl2.pc').unlink()
        result = self.run_build()
        self.assertEqual(result.returncode, 1)
        self.assertIn('Missing target sdl2.pc', result.stderr)
        self.assertEqual(result.stdout, '')

    def test_invalid_glibc_fails_before_cargo(self):
        self.env['VITRALLIS_ARM_GLIBC'] = 'host'
        result = self.run_build()
        self.assertEqual(result.returncode, 1)
        self.assertIn('VITRALLIS_ARM_GLIBC must be', result.stderr)
        self.assertEqual(result.stdout, '')


class ArtworkProvenance(unittest.TestCase):
    def test_every_asset_file_is_classified_in_the_provenance_record(self):
        record = (ROOT / 'assets/PROVENANCE.md').read_text()
        patterns = re.findall(r'`(assets/[^`]+)`', record)
        self.assertTrue(patterns)
        actual = {str(path.relative_to(ROOT)) for path in (ROOT / 'assets').rglob('*')
                  if path.suffix in {'.png', '.svg'}}
        self.assertTrue(actual)
        unrecorded = {name for name in actual
                      if not any(fnmatch.fnmatch(name, pattern) for pattern in patterns)}
        self.assertEqual(unrecorded, set())
        self.assertIn('unclear', record)
        self.assertIn('THIRD_PARTY_NOTICES.md', record)
        self.assertIn('assets/PROVENANCE.md', (ROOT / 'THIRD_PARTY_NOTICES.md').read_text())


class SourcePackage(unittest.TestCase):
    def test_archive_contains_installation_helpers_and_embedded_assets(self):
        with tempfile.TemporaryDirectory(prefix='vitrallis source package ') as temp:
            output = Path(temp).resolve() / 'package output'
            result = subprocess.run([
                'python3', str(ROOT / 'scripts/package-source.py'), '--output', str(output / 'source.tar.gz'),
            ], cwd=ROOT, capture_output=True, text=True, check=False)
            self.assertEqual(result.returncode, 0, result.stderr)
            archives = list(output.glob('*.tar.gz'))
            self.assertEqual(len(archives), 1)
            required = {
                'Cargo.toml', 'Cargo.lock', 'clippy.toml', 'rust-toolchain.toml', 'README.md',
                'scripts/build-armhf.sh',
                'scripts/validate.sh', 'integrations/pocketchip/install-session.py',
                'integrations/pocketchip/vitrallis-session.py',
                'integrations/pocketchip/bootstrap.py', 'integrations/pocketchip/bootstrap.sh',
                'integrations/pocketchip/uninstall.py',
                'CONTRIBUTING.md', 'SECURITY.md', 'docs/images/shell-480x272.png',
                'scripts/check-doc-links.py', 'assets/PROVENANCE.md',
                'assets/PROVENANCE.sha256', 'docs/application-storage.md',
                'scripts/import-app-data.py', 'tests/test_app_data_import.py',
                'integrations/pocketchip/run-session.sh',
                'docs/devices/pocketchip.md', 'docs/repository-layout.md',
                'src/layout.rs', 'src/renderer.rs', 'src/renderer/system.rs',
                'src/discovery/catalog.rs', 'src/discovery/executable.rs',
                'src/discovery/pockethome.rs', 'src/platform/linux_handheld/recovery.rs',
            }
            required.update('assets/system/' + name + '.png'
                            for name in ('gear', 'wifi', 'sun', 'speaker', 'power', 'restart'))
            required.update(f'apps/{app}/{name}' for app in ('terminal','notepad','files')
                            for name in ('Cargo.toml','src/main.rs','src/lib.rs'))
            required.update({'crates/vitrallis-native/Cargo.toml','crates/vitrallis-native/src/lib.rs',
                             'src/native.rs','src/updater/bundle.rs','scripts/package-source.py'})
            required.update('assets/native/' + name + extension
                            for name in ('terminal','notepad','files') for extension in ('.png','.svg'))
            with tarfile.open(archives[0], 'r:gz') as archive:
                members = {member.name.split('/', 1)[1]: member
                           for member in archive.getmembers()}
                self.assertTrue(required <= members.keys(), required - members.keys())
                for name, member in members.items():
                    self.assertTrue(member.isfile(), name)
                    self.assertNotIn('target', Path(name).parts)
                    self.assertNotIn('__pycache__', Path(name).parts)
                for name in required:
                    with archive.extractfile(members[name]) as stream:
                        self.assertEqual(stream.read(), (ROOT / name).read_bytes(), name)
                extracted = Path(temp) / 'extracted workspace with spaces'
                for name, member in members.items():
                    self.assertFalse(Path(name).is_absolute())
                    self.assertNotIn('..', Path(name).parts)
                    destination = extracted / name
                    destination.parent.mkdir(parents=True, exist_ok=True)
                    with archive.extractfile(member) as stream:
                        destination.write_bytes(stream.read())
                    destination.chmod(member.mode & 0o777)
            target = Path(os.environ.get('CARGO_TARGET_DIR', str(ROOT / 'target'))).resolve() / 'source-archive-check'
            rebuilt = subprocess.run([
                'cargo', 'build', '--workspace', '--all-features', '--locked', '--offline',
                '--target-dir', str(target),
            ], cwd=extracted, capture_output=True, text=True, check=False)
            self.assertEqual(rebuilt.returncode, 0, rebuilt.stderr)
            for name in ('vitrallis', 'vitrallis-terminal', 'vitrallis-notepad', 'vitrallis-files'):
                binary = target / 'debug' / name
                self.assertTrue(binary.is_file(), str(binary))
                result = subprocess.run([str(binary), '--version'], capture_output=True, text=True, check=True)
                self.assertTrue(result.stdout.startswith(name + ' '), result.stdout)



if __name__ == '__main__':
    unittest.main()
