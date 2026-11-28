"""Battery Saver through real SDL, Linux status worker and a bundled app.

Run in the disposable 480×272 X11 simulator with read-only sysfs and no devices.
The companion Rust fixtures exercise available, denied and recovering controls.
"""
import json
import os
import re
import subprocess
import time

from lifecycle import ARTIFACTS, Shell, wait_for


def main():
    # Make the bundled native app use the handheld 480×272 geometry as well.
    os.environ['VITRALLIS_SESSION'] = '1'
    shell = Shell('saver-' + str(time.time_ns()), extra_args=('--linux-handheld', '--renderer', 'software'))
    journal = shell.home / '.config/vitrallis/battery-saver/recovery.json'
    log = ARTIFACTS / (shell.home.name + '.log')

    def enabled():
        return journal.exists() and json.loads(journal.read_text())['enabled']

    def focus(window):
        shell.xdo('windowactivate', '--sync', window)
        time.sleep(.3)

    def app_started():
        text = log.read_text()
        return re.findall(r'event=app_started app=io.vitrallis.notepad pid=(\d+)', text)

    def notepad_window(pid):
        matches = subprocess.run(
            ['xdotool', 'search', '--all', '--onlyvisible', '--pid', str(pid), '--name', 'Notepad'],
            capture_output=True, text=True, check=False,
        )
        windows = matches.stdout.splitlines()
        return windows[-1] if windows else None

    try:
        shell.key('XF86PowerOff')
        shell.click(180, 262)  # Power in the overview footer
        shell.shot('power-off-live')
        shell.key('Return')   # Settings → Power → Battery Saver
        wait_for(enabled, 'Enabled journal committed')
        shell.shot('power-on-live')
        shell.key('Escape', 'Escape')
        shell.click(240, 96)  # Bundled Notepad, second tile
        wait_for(app_started, 'Notepad launched')
        pid = int(app_started()[-1])
        wait_for(lambda: notepad_window(pid), 'Notepad window')
        window = notepad_window(pid)
        focus(window)
        focus(shell.window)
        shell.shot('saver-countdown-live')
        shell.key('Escape')  # default Return to App, same session
        wait_for(lambda: subprocess.check_output(['xdotool', 'getactivewindow'], text=True).strip() == window,
                 'Escape restored same Notepad window')
        assert len(app_started()) == 1 and os.path.exists(f'/proc/{pid}')
        shell.xdo('type', '--clearmodifiers', 'unsaved fixture')
        focus(shell.window)
        shell.click(350, 179)  # Close App requests advisory closure
        time.sleep(2.6)
        assert os.path.exists(f'/proc/{pid}'), 'Unsaved Notepad unexpectedly exited'
        shell.shot('saver-needs-attention-live')
        shell.click(110, 179)  # visible Return to App button
        wait_for(lambda: subprocess.check_output(['xdotool', 'getactivewindow'], text=True).strip() == window,
                 'Touch restored same Notepad window')
        # Close through the editor's own save/discard dialog for the protected case.
        time.sleep(.25)
        shell.xdo('key', '--delay', '150', 'Escape')
        time.sleep(.35)
        subprocess.run(['import', '-window', window, str(ARTIFACTS / 'notepad-unsaved-confirmation.png')], check=True)
        shell.xdo('key', '--delay', '170', 'Left', 'Return')  # Cancel wraps to Discard.
        wait_for(lambda: not os.path.exists(f'/proc/{pid}'), 'App closed after user resolved unsaved work')
        focus(shell.window)
        shell.click(240, 96)
        wait_for(lambda: len(app_started()) == 2, 'Fresh Notepad launched')
        clean_pid = int(app_started()[-1])
        wait_for(lambda: notepad_window(clean_pid), 'Clean Notepad window')
        focus(notepad_window(clean_pid))
        focus(shell.window)
        shell.click(80, 96)  # The modal, not the next app, owns the input.
        assert 'event=app_started app=io.vitrallis.terminal' not in log.read_text()
        wait_for(lambda: not os.path.exists(f'/proc/{clean_pid}'), 'Expiration closed clean Notepad safely')
        focus(shell.window)
        shell.key('XF86PowerOff')
        shell.click(180, 262)
        shell.click(240, 65)
        wait_for(lambda: not journal.exists(), 'Touch toggled mode off')
        shell.shot('power-off-after-toggle-live')
        print('PASS: Keyboard and touch Battery Saver, existing app return, protected close, and explicit shutdown')
    finally:
        shell.stop()
        os.environ.pop('VITRALLIS_SESSION', None)


if __name__ == '__main__':
    main()
