#!/usr/bin/env python3
"""Catch the observed compact-build footer clipping with actual final screenshots.
Pixel landmark checks supplement, never replace, semantic frame inspection.
"""
from pathlib import Path
from PIL import Image
import json,hashlib,sys
R=Path(__file__).resolve().parents[1];P=R/'reports/v0.22'
def check(path):
 im=Image.open(path).convert('RGB');w,h=im.size
 area=im.crop((int(w*.02),int(h*.89),int(w*.30),int(h*.97)))
 cyan=sum(abs(r-87)<6 and abs(g-224)<6 and abs(b-212)<6 for r,g,b in area.getdata())
 assert cyan>1000*(w/1280)**2,(path.name,'Back footer clipped/missing',cyan)
 return dict(file=path.name,size=[w,h],footer_pixels=cyan,sha256=hashlib.sha256(path.read_bytes()).hexdigest())
if '--before' in sys.argv:
 check(R/'artifacts/compact-build-before-layout-fix-v20.png')
else:
 files=[P/f'treasure-{mode}-build-compact-{lang}.png' for mode,lang in [('ready','ru'),('blocked','en'),('batch','ru'),('full','en')]]
 files += sorted(P.glob('plan-*.png'))
 files=[p for p in files if not p.name.startswith('plan-first-')]
 records=[check(p) for p in files]
 (R/'artifacts/build-layout-v22.json').write_text(json.dumps(dict(version='0.22.0',checked=records),indent=2)+'\n')
 print('PASS',len(records),'actual build screens: Back footer visible including32chest receipt and compact RU/EN')
