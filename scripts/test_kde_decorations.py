"""Config selection and extraction checks, using only a temporary theme fixture."""
import base64
import gzip
import importlib.util
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import xml.etree.ElementTree as ET
spec=importlib.util.spec_from_file_location('decorations',Path(__file__).with_name('kde_decorations.py'))
mod=importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)

class ThemeTests(unittest.TestCase):
    def test_config_selects_installed_svg_and_preserves_state_art(self):
        with tempfile.TemporaryDirectory() as td:
            root=Path(td);cfg=root/'config';cfg.mkdir();data=root/'data'
            folder=data/'aurorae/themes/Example';folder.mkdir(parents=True)
            (cfg/'kwinrc').write_text('[org.kde.kdecoration2]\nlibrary=org.kde.kwin.aurorae.v2\ntheme=__aurorae__svg__Example\n')
            (folder/'Examplerc').write_text('[General]\nActiveTextColor=#abc\nInactiveTextColor=#456\n[Layout]\nButtonWidth=40\nButtonHeight=30\n')
            svg='<svg xmlns="http://www.w3.org/2000/svg"><defs/><g id="active-center" transform="matrix(1,0,0,1,0,30)"><rect x="0" y="0" width="40" height="30" opacity="0"/><path d="M1 1h10" stroke="currentColor"/></g><g id="hover-center"><rect x="0" y="0" width="40" height="30" fill="#f00"/></g></svg>'
            for n in ['minimize','maximize','restore','close']:(folder/(n+'.svgz')).write_bytes(gzip.compress(svg.encode()))
            with patch.dict(os.environ,{'XDG_CONFIG_HOME':str(cfg),'XDG_DATA_HOME':str(data),'XDG_DATA_DIRS':str(root/'empty')}):result=mod.theme()
            self.assertTrue(result['supported']);self.assertEqual(result['name'],'Example')
            active=result['buttons']['close']['active'];art=ET.fromstring(base64.b64decode(active.split(',',1)[1]))
            self.assertEqual(art.get('viewBox'),'0 30 40 30');self.assertEqual(art.get('style'),'color:#abc')
            self.assertIsNotNone(art.find('.//{http://www.w3.org/2000/svg}path'))
            self.assertNotEqual(active,result['buttons']['close']['hover'])
    def test_non_svg_plugin_retains_fallback(self):
        with tempfile.TemporaryDirectory() as td:
            Path(td,'kwinrc').write_text('[org.kde.kdecoration2]\nlibrary=org.kde.breeze\n')
            with patch.dict(os.environ,{'XDG_CONFIG_HOME':td}):self.assertFalse(mod.theme()['supported'])
    def test_config_cannot_escape_theme_directory(self):
        with tempfile.TemporaryDirectory() as td:
            Path(td,'kwinrc').write_text('[org.kde.kdecoration2]\ntheme=__aurorae__svg__../private\n')
            with patch.dict(os.environ,{'XDG_CONFIG_HOME':td}):
                with self.assertRaises(ValueError):mod.theme()
if __name__=='__main__':unittest.main()
