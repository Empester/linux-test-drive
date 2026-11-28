#!/usr/bin/env python3
"""Exercise the real pipe protocol and game-file roundtrip entirely in a temporary fixture."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

binary = Path(sys.argv[1]).resolve()
resources = Path(sys.argv[2]).resolve()
with tempfile.TemporaryDirectory(prefix='td3-host-smoke-') as temp:
    root = Path(temp)
    data = root / 'data'
    game = root / 'wt'
    (game / 'content/pkg_local').mkdir(parents=True)
    (game / 'UserMissions/Empester').mkdir(parents=True)
    (game / 'aces').write_text('fixture')
    env = dict(os.environ, HOME=str(root), XDG_DATA_HOME=str(root / 'xdg'))
    process = subprocess.Popen([str(binary), str(resources), str(data)], stdin=subprocess.PIPE,
                               stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=env)
    serial = 0
    def request(cmd, **args):
        global serial
        serial += 1
        process.stdin.write(json.dumps(dict(id=serial, cmd=cmd, args=args)) + '\n')
        process.stdin.flush()
        while True:
            line = process.stdout.readline()
            if not line:
                raise RuntimeError('Host exited: ' + process.stderr.read())
            reply = json.loads(line)
            if 'event' in reply:
                continue
            assert reply['id'] == serial, reply
            if 'error' in reply:
                raise RuntimeError(reply['error'])
            return reply['ok']
    try:
        assert request('app_paths')['data_dir'] == str(data)
        request('save_settings', settings=dict(shell='qt', skin='empester', sentinel='keep me'))
        assert request('load_settings')['sentinel'] == 'keep me'
        request('profile_save', name='Smoke')
        assert request('profiles_list') == ['Smoke']
        request('save_settings', settings=dict(shell='gtk', skin='clean'))
        request('profile_apply', name='Smoke')
        assert request('load_settings')['skin'] == 'empester'
        request('profile_delete', name='Smoke')
        assert request('profiles_list') == []
        target = game / 'UserMissions/Empester/empester_testdrive.blk'
        target.write_text('original')
        backup = request('apply_changes', wt=str(game), label='Qt protocol smoke', changes=[
            dict(path='UserMissions/Empester/empester_testdrive.blk', before='original', after='edited')])
        assert target.read_text() == 'edited'
        assert request('list_backups')[0]['id'] == backup
        request('restore_backup', id=backup)
        assert target.read_text() == 'original'
        try:
            request('apply_changes', wt=str(game), label='bad', changes=[dict(path='../escape', before=None, after='bad')])
        except RuntimeError:
            pass
        else:
            raise AssertionError('Path escape accepted')
        assert not (root / 'escape').exists()
        try:
            request('read_game_files', wt=str(game), paths='not an array')
        except RuntimeError:
            pass
        else:
            raise AssertionError('Malformed arguments accepted')
        prefs=request('accessory_preferences')
        assert prefs == dict(lowMemoryNotice=False, gameChangedNotice=False)
        request('accessory_set_preference', key='lowMemoryNotice', enabled=True)
        request('save_settings', settings=dict(skin='graphite'))
        assert request('accessory_preferences')['lowMemoryNotice'] is True
        request('accessory_set_preference', key='lowMemoryNotice', enabled=False)
        request('accessory_save_note', title='Rafale radar', text='Tracked at 20 km', wt=str(game))
        assert request('accessory_notes')[0]['text'] == 'Tracked at 20 km'
        disk=request('accessory_storage')
        assert disk['total_bytes'] > 0 and not disk['truncated']
        assert request('mem_status')['total_mb'] > 0
        print('PASS: pipe protocol, settings/profile roundtrip, apply/backup/restore, path safety, argument errors, memory')
    finally:
        process.stdin.close()
        process.wait(timeout=5)
        process.stdout.close()
        process.stderr.close()
        assert process.returncode == 0
