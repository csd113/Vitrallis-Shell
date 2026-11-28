"""Real 480x272 Settings navigation and preference restart checks in the simulator."""
import json
import time

from lifecycle import ARTIFACTS, Shell, wait_for


def custom_title_and_splash(shell, preview):
    config = shell.home / '.config/vitrallis'
    title = config / 'home-title'
    splash = config / 'startup-splash'
    log = ARTIFACTS / (shell.home.name + '.log')
    default = preview('launcher-default')
    assert 'event=boot_complete' in log.read_text()
    shell.key('XF86PowerOff')
    shell.click(350, 153)  # Screen & Startup
    shell.click(240, 160)  # Boot splash; touch toggles
    wait_for(lambda: splash.exists() and splash.read_text() == 'off\n', 'Boot splash Off saved')
    shell.click(240, 208)  # Home title
    shell.key('ctrl+a')
    shell.xdo('type', '--clearmodifiers', "csd113's PocketCHIP")
    shell.key('Return')
    wait_for(lambda: title.exists() and title.read_text() == "csd113's PocketCHIP", 'Home title saved')
    shell.key('Escape', 'Escape')
    custom = preview('launcher-custom-title')
    assert custom != default

    shell.stop()
    offset = log.stat().st_size
    shell.start()
    assert 'event=boot_complete' not in log.read_text()[offset:]
    assert preview('launcher-custom-title-after-restart') == custom

    shell.key('XF86PowerOff')
    shell.click(350, 153)
    shell.key('Down', 'Down', 'Right')
    wait_for(lambda: splash.read_text() == 'on\n', 'Boot splash On saved')
    shell.click(240, 208)
    shell.click(145, 255)  # Clear
    shell.click(420, 255)  # Save
    wait_for(lambda: title.read_bytes() == b'', 'Intentionally blank title saved')
    shell.key('Escape', 'Escape')
    blank = preview('launcher-empty-title')
    assert blank not in (custom, default)

    shell.stop()
    offset = log.stat().st_size
    shell.start()
    assert 'event=boot_complete' in log.read_text()[offset:]
    assert preview('launcher-empty-title-after-restart') == blank


def keep_running_and_storage(shell, preferences):
    def policy():
        return json.loads(preferences.read_text())

    def checklist():
        shell.key('XF86PowerOff')
        shell.click(350, 108)  # Background Apps
        shell.click(240, 185)  # Keep apps running

    checklist()
    shell.key('space')
    wait_for(lambda: len(policy()['essential']) == 1, 'Space checks an app')
    first = set(policy()['essential'])
    shell.click(240, 122)
    wait_for(lambda: len(policy()['essential']) == 2, 'Tap checks a different app')
    checked = set(policy()['essential'])
    assert checked > first and policy()['background_seconds'] == 0
    shell.key('Up')  # compare the same focused row before and after restart
    region = (12, 65, 468, 228)
    before = shell.shot('settings-keep-running').crop(region).tobytes()
    shell.stop()
    shell.start()
    checklist()
    assert set(policy()['essential']) == checked
    assert shell.shot('settings-keep-running-restart').crop(region).tobytes() == before
    shell.key('Escape', 'Up', 'Right')
    wait_for(lambda: policy()['background_seconds'] == 60, 'Turn auto-close on independently')
    assert set(policy()['essential']) == checked
    shell.key('Down', 'Return')
    shell.shot('settings-keep-running-auto-close-on')
    shell.key('Escape', 'Escape')

    cache = shell.home / '.local/share/vitrallis/app-center/catalogs'
    cache.mkdir(parents=True, exist_ok=True)
    (cache / 'storage-fixture').write_bytes(bytes(128_000))
    data = shell.home / 'Documents/Vitrallis/AppData/io.vitrallis.notepad/Documents'
    data.mkdir(parents=True, exist_ok=True)
    (data / 'fixture.txt').write_text('Known app document allocation\n' * 8192)
    shell.click(100, 153)  # Storage
    shell.shot('settings-storage-overview')
    shell.click(350, 204)  # Storage details
    shell.shot('settings-storage-populated')
    shell.key('Escape')
    shell.click(110, 204)  # App storage
    shell.shot('settings-storage-apps')
    shell.click(240, 66)
    shell.shot('settings-storage-app-detail')
    shell.key('Escape', 'Escape', 'Escape', 'Escape')


def main():
    shell = Shell('settings-' + str(time.time_ns()))
    results = []
    preferences = shell.home / '.config/vitrallis/preferences.json'

    def open_settings():
        shell.key('XF86PowerOff')  # The simulator home has no imported Settings tile.
        return shell.shot('settings-home')

    def clock_page():
        open_settings()
        shell.click(350, 63)

    def saved_clock(ampm):
        return preferences.exists() and json.loads(preferences.read_text())['ampm'] is ampm

    try:
        clock_page()
        shell.click(240, 90)
        wait_for(lambda: saved_clock(True), '12-hour preference saved')
        clock12 = shell.shot('settings-clock-12').crop((12, 44, 468, 135)).tobytes()
        shell.stop()
        shell.start()
        clock_page()
        assert saved_clock(True)
        assert shell.shot('settings-clock-restart').crop((12, 44, 468, 135)).tobytes() == clock12
        shell.click(240, 90)
        wait_for(lambda: saved_clock(False), '24-hour preference saved')
        clock24 = shell.shot('settings-clock-24').crop((12, 44, 468, 135)).tobytes()
        assert clock24 != clock12
        shell.stop()
        shell.start()
        clock_page()
        assert saved_clock(False)
        assert shell.shot('settings-clock-24-restart').crop((12, 44, 468, 135)).tobytes() == clock24
        results.append('12/24-hour choices survive actual Shell restarts and render consistently')
        shell.key('Escape')
        # Compare the page title without the live clock/status row below it.
        home_title = shell.shot('settings-home-return').crop((0, 0, 480, 20)).tobytes()
        for iteration in range(3):
            for x, y in [(100, 63), (350, 63), (100, 108), (350, 108),
                         (100, 153), (350, 153), (100, 198), (350, 198)]:
                shell.click(x, y)
                title = shell.shot(f'settings-category-{iteration}-{x}-{y}').crop((0, 0, 480, 20)).tobytes()
                assert title != home_title, 'Category did not open'
                shell.key('Escape')
                assert shell.shot('settings-category-return').crop((0, 0, 480, 20)).tobytes() == home_title
        results.append('Repeated navigation through all eight categories returns one level on Escape')
        shell.click(350, 198)
        shell.shot('settings-about-version')
        shell.key('Escape')
        shell.click(100, 108)
        wireless_title = shell.shot('settings-wireless').crop((0, 0, 480, 20)).tobytes()
        shell.click(240, 210)
        tor = shell.shot('settings-tor')
        assert tor.crop((0, 0, 480, 20)).tobytes() != wireless_title
        shell.key('Down', 'Down')
        assert shell.shot('settings-tor-back-focus').getpixel((12, 255)) == (112, 215, 255)
        shell.key('Return')
        assert shell.shot('settings-wireless-return').crop((0, 0, 480, 20)).tobytes() == wireless_title
        shell.key('Escape', 'Escape')
        results.append('Visible Tor row opens with a click; arrows reach Back and return to Wireless')
        assert shell.process.poll() is None
        preview = lambda name: shell.shot(name).crop((45, 0, 435, 20)).tobytes()
        custom_title_and_splash(shell, preview)
        results.append('Live SDL entry points save custom and blank titles and restore Boot splash per launch')
        keep_running_and_storage(shell, preferences)
        results.append('Keyboard and mouse check multiple apps across restarts and open populated Storage views')

    finally:
        shell.stop()
    (ARTIFACTS / 'settings.json').write_text(json.dumps(results, indent=2) + '\n')
    for result in results:
        print('PASS:', result, flush=True)


if __name__ == '__main__':
    main()
