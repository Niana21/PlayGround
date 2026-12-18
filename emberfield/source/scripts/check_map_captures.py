#!/usr/bin/env python3
"""Checks actual0.21runtime evidence, not generated map-card illustrations.
Image semantics still need human inspection; these tests catch wrong screen,
missing markers, cropped controls, edge blanks and stale/missing captures.
"""
from pathlib import Path
from PIL import Image
import hashlib,json
R=Path(__file__).resolve().parents[1];P=R/'reports/v0.21'
manifest=json.loads((P/'capture-manifest.json').read_text());assert len(manifest)==8
names={n for item in manifest for n in item['files']}
records=[]
for name in sorted(names):
 path=P/name;im=Image.open(path).convert('RGB');w,h=im.size
 assert (w,h) in [(1280,720),(960,540),(2400,1080)],(name,im.size)
 if 'survey' in name:
  # Center marker and Back touch target are visible in compact and wide layouts.
  center=im.getpixel((w//2,round(h*.477)))
  assert min(center)>200,(name,'missing center player',center)
  cyan=lambda p:abs(p[0]-87)<5 and abs(p[1]-224)<5 and abs(p[2]-212)<5
  assert cyan(im.getpixel((round(w*.04),round(h*.93)))),(name,'Back is cropped/wrong screen')
 if 'gameplay' in name:
  # A stone causeway can legitimately have a flat outermost column. Check
  # a32px strip instead of misclassifying solid terrain as a black viewport gap.
  for left,right in [(0,32),(w-32,w)]:
   pixels=set(im.crop((left,0,right,h)).getdata())
   assert len(pixels)>2 and max(max(p) for p in pixels)>40,(name,'empty edge strip')
 records.append({'file':name,'size':[w,h],'sha256':hashlib.sha256(path.read_bytes()).hexdigest()})
for b in ['forest','desert','frost','mire','crypt','abyss','volcano','storm']:
 text=(R/f'artifacts/runtime-v21-{b}.log').read_text()
 assert '0.21.0' in text and 'panicked' not in text and 'ERROR' not in text,(b,text)
required={'crypt-survey-compact-ru.png','storm-survey-compact-en.png','storm-survey-en.png','abyss-survey-20x9-ru.png','abyss-gameplay-20x9-ru.png','pause-compact-ru.png'}
assert required<=names
assert len({hashlib.sha256((P/f'{b}-gameplay-ru.png').read_bytes()).hexdigest() for b in ['forest','desert','frost','mire','crypt','abyss','volcano','storm']})==8
report={'version':'0.21.0','physical_android_tested':False,'source':'Actual Linux Bevy runtime;seed42/position480,320/1000HP;normal director and starter weapon','checked':records,'limits':'Not image-quality proof, phone FPS or touch/lifecycle validation.'}
(P/'runtime-checks.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print(f'PASS:{len(records)}actual runtime captures;8distinct game maps;RU/ENsurvey;compact/wide hero marker and Back;no runtime panic/error.')
