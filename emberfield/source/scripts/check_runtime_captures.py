#!/usr/bin/env python3
"""Check saved 0.10 runtime captures. Requires Pillow and complete-package reports.
This is not a phone/FPS/accessibility proof; actual UI transitions were exercised separately.
"""
from pathlib import Path
import hashlib,json
from PIL import Image
ROOT=Path(__file__).resolve().parents[1]
REPORTS=ROOT/'reports/v0.10'
records=[]
for name in ['vows-selected-ru.png','vows-compact-ru.png','recipes-page2-compact-ru.png',
             'journal-compact-ru.png','vows-readonly-compact-ru.png','vows-readonly-en.png',
             'vows-readonly-20x9-en.png','journal-20x9-en.png','gameplay-20x9-en.png']:
    path=REPORTS/name
    with Image.open(path) as im:
        assert im.size in [(1280,720),(960,540),(2400,1080)],(name,im.size)
        records.append(dict(file=name,size=list(im.size),sha256=hashlib.sha256(path.read_bytes()).hexdigest()))
for name in ['journal-compact-ru.png','recipes-page2-compact-ru.png']:
    im=Image.open(REPORTS/name).convert('RGB')
    for point in [(30,490),(30,510)]:
        r,g,b=im.getpixel(point)
        assert r<140 and g>150 and b>150,(name,point,(r,g,b))
a=Image.open(REPORTS/'journal-compact-ru.png').crop((488,95,937,300))
b=Image.open(REPORTS/'recipes-page2-compact-ru.png').crop((488,95,937,300))
assert a.tobytes()!=b.tobytes(),'recipe pages identical'
im=Image.open(REPORTS/'gameplay-20x9-en.png').convert('RGB');w,h=im.size
boxes=[(0,h//3,w//32,2*h//3),(31*w//32,h//3,w,2*h//3),(w//3,0,2*w//3,h//32),(w//3,31*h//32,2*w//3,h)]
colors=[len(set(im.crop(box).get_flattened_data())) for box in boxes]
assert min(colors)>1,colors
result=dict(captures=records,compact_journal_back_button_bottom_visible=True,recipe_pages_differ=True,
            gameplay_edge_colors=colors,no_uniform_empty_borders=True,
            caveat='Actual Xvfb/softwareVulkan. Injected max ranks/1000HP/6starting chests/highHP enemies. Not natural progression or phone proof.')
(REPORTS/'runtime-checks.json').write_text(json.dumps(result,indent=2)+'\n')
print('PASS: current RU/EN runtime captures,compact full-inventory journal/back button,two different recipe pages,nonuniform20:9gameplay borders.')
