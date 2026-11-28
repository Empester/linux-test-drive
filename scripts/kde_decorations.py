"""Read the current user's Aurorae selection and return its real SVG button states. No writes."""
import base64
import configparser
import copy
import gzip
import json
import os
from pathlib import Path
import re
import xml.etree.ElementTree as ET

SVG = 'http://www.w3.org/2000/svg'
ET.register_namespace('', SVG)

def config(path):
    c = configparser.ConfigParser(interpolation=None, strict=False)
    c.optionxform = str
    c.read(path, encoding='utf-8')
    return c

def setting(c, section, key, default=''):
    return c.get(section, key, fallback=default)

def color(value, default):
    if re.fullmatch(r'#[0-9a-fA-F]{3,8}', value):
        return value
    if re.fullmatch(r'\d{1,3},\d{1,3},\d{1,3}', value):
        return 'rgb(' + value + ')'
    return default

def bounds(group):
    # Aurorae SVG buttons include their transparent center rectangle as the full button extent.
    rects = [e for e in group.iter() if e.tag == '{'+SVG+'}rect' and float(e.get('width',0)) > 0 and float(e.get('height',0)) > 0]
    if not rects:
        raise ValueError('Button has no center rectangle')
    rect = max(rects, key=lambda e:float(e.get('width'))*float(e.get('height')))
    x,y,w,h = [float(rect.get(k,0)) for k in ('x','y','width','height')]
    transform = group.get('transform','')
    if transform:
        if not re.fullmatch(r'\s*matrix\([^)]*\)\s*', transform):
            raise ValueError('Unsupported button transform')
        a,b,c,d,tx,ty = map(float,re.findall(r'[-+]?(?:\d*\.\d+|\d+\.?\d*)(?:[eE][-+]?\d+)?',transform))
        pts=[(a*px+c*py+tx,b*px+d*py+ty) for px,py in ((x,y),(x+w,y),(x,y+h),(x+w,y+h))]
        x,y = min(p[0] for p in pts),min(p[1] for p in pts)
        w,h = max(p[0] for p in pts)-x,max(p[1] for p in pts)-y
    return x,y,w,h

def asset(path, colors):
    raw=path.read_bytes()
    if len(raw)>512*1024:
        raise ValueError('Decoration asset too large')
    if path.suffix=='.svgz':
        raw=gzip.decompress(raw)
    if len(raw)>2*1024*1024:
        raise ValueError('Decoration SVG too large')
    root=ET.fromstring(raw)
    groups={e.get('id'):e for e in root if e.get('id')}
    out={}
    for name in ('active','inactive','hover','hover-inactive','pressed','pressed-inactive'):
        candidates=[name+'-center']
        if 'inactive' in name:candidates+=['inactive-center']
        candidates+=['active-center','center']
        g=next((groups[k] for k in candidates if k in groups),None)
        if g is None:raise ValueError('Missing button center')
        x,y,w,h=bounds(g)
        fg=colors['inactive' if 'inactive' in name else 'active']
        svg=ET.Element('{'+SVG+'}svg',{'viewBox':f'{x:g} {y:g} {w:g} {h:g}','width':f'{w:g}','height':f'{h:g}','style':'color:'+fg})
        for e in root:
            if e.tag in ('{'+SVG+'}defs','{'+SVG+'}style'):svg.append(copy.deepcopy(e))
        svg.append(copy.deepcopy(g))
        out[name]='data:image/svg+xml;base64,'+base64.b64encode(ET.tostring(svg,encoding='utf-8')).decode('ascii')
    return out

def theme():
    cfg=Path(os.environ.get('XDG_CONFIG_HOME',str(Path.home()/'.config')))
    kwin=config(cfg/'kwinrc')
    section=next((s for s in ('org.kde.kdecoration2','org.kde.kdecoration3') if kwin.has_section(s)), 'org.kde.kdecoration2')
    selection=setting(kwin,section,'theme')
    if not selection.startswith('__aurorae__svg__'):
        return {'supported':False,'reason':'The selected decoration is not an Aurorae SVG theme.'}
    name=selection.removeprefix('__aurorae__svg__')
    if not name or '/' in name or name in ('.','..'):
        raise ValueError('Invalid decoration theme name')
    homes=[Path(os.environ.get('XDG_DATA_HOME',str(Path.home()/'.local/share')))]
    homes += [Path(p) for p in os.environ.get('XDG_DATA_DIRS','/usr/local/share:/usr/share').split(':') if p]
    folder=next((p/'aurorae/themes'/name for p in homes if (p/'aurorae/themes'/name).is_dir()),None)
    if folder is None:raise ValueError('Installed decoration theme not found')
    rc=config(folder/(name+'rc'))
    palette=config(cfg/'kdeglobals')
    colors={k:color(setting(rc,'General',key,setting(palette,'WM',fallback)),default) for k,key,fallback,default in (
        ('active','ActiveTextColor','activeForeground','#cccccc'),('inactive','InactiveTextColor','inactiveForeground','#666666'))}
    buttons={}
    for button in ('minimize','maximize','restore','close'):
        path=next((folder/(button+ext) for ext in ('.svg','.svgz') if (folder/(button+ext)).is_file()),None)
        if path is None:raise ValueError('Missing '+button+' decoration asset')
        buttons[button]=asset(path,colors)
    number=lambda key,default:max(1,min(128,rc.getint('Layout',key,fallback=default)))
    return {'supported':True,'name':name,'library':setting(kwin,section,'library'),'width':number('ButtonWidth',40),'height':number('ButtonHeight',30),'buttons':buttons}

if __name__=='__main__':
    try:print(json.dumps(theme(),separators=(',',':')))
    except Exception as e:print(json.dumps({'supported':False,'reason':str(e)}))
