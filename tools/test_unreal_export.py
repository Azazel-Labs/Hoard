"""The worker must report terminal export failures without confusing them with a missing worker/report."""
import array
import importlib.util
import json
from pathlib import Path
import sys
import tempfile
import types
import unittest
import wave
from unittest.mock import patch


class ExportReporting(unittest.TestCase):
    def test_a_crash_leaves_what_was_done_and_what_it_was_on(self):
        class Crash(BaseException):
            """Like the editor dying: nothing in the script handles it."""

        names = ['/Game/C', '/Game/A', '/Game/B']
        assets = [types.SimpleNamespace(package_name=n, asset_class='SoundWave', get_asset=lambda n=n: n)
                  for n in sorted(names)]
        registry = types.SimpleNamespace(search_all_assets=lambda _: None, get_assets_by_path=lambda *a, **kw: assets)
        unreal = types.SimpleNamespace(AssetRegistryHelpers=types.SimpleNamespace(get_asset_registry=lambda: registry),
                                       log=lambda _: None, log_warning=lambda _: None)
        with patch.dict(sys.modules, unreal=unreal), tempfile.TemporaryDirectory() as folder:
            spec = importlib.util.spec_from_file_location('hoard_export_test', Path(__file__).with_name('unreal_export.py'))
            module = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(module)
            root = Path(folder)
            (root / 'only.txt').write_text('\n'.join(names), encoding='utf-8')
            journal = root / 'out' / 'hoard-journal.jsonl'
            def export(obj, filename, ext):
                if obj == '/Game/A':
                    # Already on disk, not waiting in a buffer the crash would lose.
                    self.assertEqual([(e['event'], e['package']) for e in map(json.loads, journal.read_text().splitlines())],
                                     [('started', '/Game/C'), ('exported', '/Game/C'), ('started', '/Game/A')])
                    raise Crash
                return True
            with patch.object(module, 'export_one', export), self.assertRaises(Crash):
                module.main(['--out', str(root / 'out'), '--only', str(root / 'only.txt')])
            self.assertFalse((root / 'out' / 'hoard-export.json').exists())

    def test_load_failure_does_not_stop_other_exports_and_missing_packages_are_reported(self):
        def asset(name, cls, broken=False):
            def get_asset():
                if broken:
                    raise RuntimeError('unreadable source')
                return object()
            return types.SimpleNamespace(package_name=name, asset_class=cls, get_asset=get_asset)

        assets = [asset('/Game/Broken', 'StaticMesh', True), asset('/Game/Good', 'Texture2D'),
                  asset('/Game/Logic', 'Blueprint')]
        registry = types.SimpleNamespace(search_all_assets=lambda _: None, get_assets_by_path=lambda *a, **kw: assets)
        unreal = types.SimpleNamespace(AssetRegistryHelpers=types.SimpleNamespace(get_asset_registry=lambda: registry),
                                       log=lambda _: None, log_warning=lambda _: None)
        with patch.dict(sys.modules, unreal=unreal), tempfile.TemporaryDirectory() as folder:
            spec = importlib.util.spec_from_file_location('hoard_export_test', Path(__file__).with_name('unreal_export.py'))
            module = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(module)
            root = Path(folder)
            only = root / 'only.txt'
            only.write_text('/Game/Broken\n/Game/Good\n/Game/Logic\n/Game/Missing\n', encoding='utf-8')
            def export(obj, filename, ext):
                Path(filename).write_bytes(b'portable output')
                return True
            with patch.object(module, 'export_one', export):
                module.main(['--out', str(root / 'out'), '--only', str(only)])
            report = json.loads((root / 'out' / 'hoard-export.json').read_text(encoding='utf-8'))
            self.assertEqual([e['package'] for e in report['exported']], ['/Game/Good'])
            self.assertEqual([e['package'] for e in report['skipped']], ['/Game/Logic'])
            self.assertEqual({e['package'] for e in report['failed']}, {'/Game/Broken', '/Game/Missing'})

    def test_an_animation_loaded_with_errors_is_exported_unless_its_skeleton_is_missing(self):
        def asset(name, cls, skeleton):
            loads = []
            def get_asset():
                loads.append(name)
                if len(loads) == 1:
                    raise RuntimeError('Unable to retrieve bone index for track: teeth')
                return types.SimpleNamespace(get_editor_property=lambda p: {'skeleton': skeleton}[p])
            return types.SimpleNamespace(package_name=name, asset_class=cls, get_asset=get_asset)

        assets = [asset('/Game/Idle', 'AnimSequence', 'SKEL_Girl'), asset('/Game/Lost', 'AnimSequence', None)]
        registry = types.SimpleNamespace(search_all_assets=lambda _: None, get_assets_by_path=lambda *a, **kw: assets)
        unreal = types.SimpleNamespace(AssetRegistryHelpers=types.SimpleNamespace(get_asset_registry=lambda: registry),
                                       log=lambda _: None, log_warning=lambda _: None)
        with patch.dict(sys.modules, unreal=unreal), tempfile.TemporaryDirectory() as folder:
            spec = importlib.util.spec_from_file_location('hoard_export_test', Path(__file__).with_name('unreal_export.py'))
            module = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(module)
            with patch.object(module, 'export_one', lambda obj, filename, ext: True):
                module.main(['--out', folder])
            report = json.loads((Path(folder) / 'hoard-export.json').read_text(encoding='utf-8'))
            self.assertEqual([e['package'] for e in report['exported']], ['/Game/Idle'])
            self.assertEqual([e['package'] for e in report['failed']], ['/Game/Lost'])

    def test_a_sound_of_four_channels_is_one_file_and_many_long_ones_start_the_editor_again(self):
        names = ['/Game/Rain', '/Game/Wind', '/Game/Zoo']
        unloaded = []
        def asset(name):
            obj = types.SimpleNamespace(get_outermost=lambda: name)
            return types.SimpleNamespace(package_name=name, asset_class='SoundWave', get_asset=lambda: obj)
        registry = types.SimpleNamespace(search_all_assets=lambda _: None,
                                         get_assets_by_path=lambda *a, **kw: [asset(n) for n in names])
        unreal = types.SimpleNamespace(AssetRegistryHelpers=types.SimpleNamespace(get_asset_registry=lambda: registry),
                                       EditorLoadingAndSavingUtils=types.SimpleNamespace(unload_packages=unloaded.extend),
                                       log=lambda _: None, log_warning=lambda _: None)
        with patch.dict(sys.modules, unreal=unreal), tempfile.TemporaryDirectory() as folder:
            spec = importlib.util.spec_from_file_location('hoard_export_test', Path(__file__).with_name('unreal_export.py'))
            module = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(module)
            def export(obj, filename, ext):
                # As Unreal does: a file for each channel, none by the name asked for.
                for i, speaker in enumerate(('_fl', '_fr', '_sl', '_sr')):
                    with wave.open(filename[:-4] + speaker + '.WAV', 'wb') as out:
                        out.setparams((1, 2, 48000, 0, 'NONE', ''))
                        out.writeframes(array.array('h', [i * 10 + n for n in range(3)]).tobytes())
                return False
            with patch.object(module, 'export_one', export), patch.object(module, 'SOUNDS_AT_A_TIME', 100):
                module.main(['--out', folder])
            out = Path(folder)
            with wave.open(str(out / 'Rain.wav')) as rain:
                self.assertEqual(rain.getparams()[:4], (4, 2, 48000, 3))
                self.assertEqual(list(array.array('h', rain.readframes(3))), [0, 10, 20, 30, 1, 11, 21, 31, 2, 12, 22, 32])
            self.assertEqual(sorted(p.name for p in out.glob('*.[wW][aA][vV]')), ['Rain.wav', 'Wind.wav'])
            events = [json.loads(line) for line in (out / 'hoard-journal.jsonl').read_text().splitlines()]
            self.assertEqual([e.get('joined') for e in events if e['event'] == 'exported'], [4, 4])
            self.assertEqual(events[-1], {'event': 'paused'})
            self.assertFalse((out / 'hoard-export.json').exists())
            self.assertEqual(unloaded, names[:2])


if __name__ == '__main__':
    unittest.main()
