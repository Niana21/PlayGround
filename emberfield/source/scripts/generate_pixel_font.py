#!/usr/bin/env python3
"""Deterministic pixel-outline derivative of bundled DejaVu Sans (same font license).

Rasterize once at 12px, threshold to 1-bit, trace union boundaries as
orthogonal TrueType polygons. Rendering has no curve contours or antialiasing. Covers
catalogs plus Latin/Cyrillic alphabets, digits and UI punctuation.
"""
from pathlib import Path
import json
from PIL import Image, ImageDraw, ImageFont, ImageChops
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
ROOT=Path(__file__).resolve().parents[1]
chars=set()
for lang in ['ru','en']:
 chars.update(''.join(json.loads((ROOT/f'assets/i18n/{lang}.json').read_text()).values()))
chars.update(chr(i) for i in range(32,127));chars.update(chr(i) for i in range(0x410,0x450));chars.update('Ёё→←↑↓×•–—…№')
chars-=set('\n\t\r')
source=ImageFont.truetype(str(ROOT/'assets/fonts/DejaVuSans.ttf'),12)
# 2x supersample: shapes decided at 24px, box-reduced onto the 12px
# grid, so stems land on whole pixels instead of clipping mid-pixel.
source_hi=ImageFont.truetype(str(ROOT/'assets/fonts/DejaVuSans.ttf'),24)
order=['.notdef']+[f'uni{ord(c):04X}' for c in sorted(chars)]
glyphs={};metrics={};cmap={};unit=64
for char,name in [(None,'.notdef')]+[(c,f'uni{ord(c):04X}') for c in sorted(chars)]:
 if char is None:
  im=Image.new('L',(24,20));d=ImageDraw.Draw(im)
  d.rectangle((1,3,6,11),outline=255)
 else:
  hi=Image.new('L',(48,40));d=ImageDraw.Draw(hi)
  d.text((2,28),char,font=source_hi,fill=255,anchor='ls',stroke_width=0)
  im=hi.resize((24,20),Image.BOX)
 # Balanced threshold: 1px Cyrillic strokes without patched weight.
 im=im.point(lambda p:255 if p>=76 else 0)
 # Trace the UNION boundary, not independent scanline rectangles. Adjacent
 # rectangle contours can leave rasterizer seams at noninteger UI scales.
 edges=set()
 for y in range(20):
  for x in range(24):
   if not im.getpixel((x,y)):continue
   yy=13-y
   pts=[(x,yy+1),(x+1,yy+1),(x+1,yy),(x,yy)]
   for u,v in zip(pts,pts[1:]+pts[:1]):
    if (v,u) in edges:edges.remove((v,u))
    else:edges.add((u,v))
 pen=TTGlyphPen(None)
 while edges:
  u,v=min(edges);edges.remove((u,v));points=[u];first=u
  while v!=first:
   points.append(v);dx=v[0]-u[0];dy=v[1]-u[1]
   directions=[(dy,-dx),(dx,dy),(-dy,dx),(-dx,-dy)]
   nxt=next((w for dd in directions for aa,w in edges if aa==v and (w[0]-v[0],w[1]-v[1])==dd),None)
   assert nxt is not None,(char,u,v)
   edges.remove((v,nxt));u,v=v,nxt
  # Remove redundant collinear corners to keep contours compact.
  corners=[]
  for n,v in enumerate(points):
   prev=points[n-1];after=points[(n+1)%len(points)]
   if (v[0]-prev[0])*(after[1]-v[1])!=(v[1]-prev[1])*(after[0]-v[0]):corners.append(v)
  if not corners:continue
  pen.moveTo((corners[0][0]*unit,corners[0][1]*unit))
  for x,y in corners[1:]:pen.lineTo((x*unit,y*unit))
  pen.closePath()
 glyphs[name]=pen.glyph()
 # Retain proportional text width to avoid menu overflow from a monospace font.
 advance=round(source.getlength(char))*unit+2*unit if char else 8*unit
 metrics[name]=(max(advance,3*unit),0)
 if char:cmap[ord(char)]=name
fb=FontBuilder(16*unit,isTTF=True);fb.setupGlyphOrder(order);fb.setupCharacterMap(cmap);fb.setupGlyf(glyphs);fb.setupHorizontalMetrics(metrics);fb.setupHorizontalHeader(ascent=13*unit,descent=-3*unit)
fb.setupNameTable({'familyName':'Emberfield Pixel','styleName':'Regular','uniqueFontIdentifier':'Emberfield Pixel 0.6','fullName':'Emberfield Pixel Regular','psName':'EmberfieldPixel-Regular','version':'Version 0.6','licenseDescription':'Derivative of DejaVu Sans. See DEJAVU-FONT.txt. Modified font name: Emberfield Pixel.'})
fb.setupOS2(sTypoAscender=13*unit,sTypoDescender=-3*unit,usWinAscent=14*unit,usWinDescent=4*unit);fb.setupPost();fb.setupMaxp();fb.font['head'].created=fb.font['head'].modified=2082844800
fb.save(ROOT/'assets/fonts/EmberfieldPixel.ttf')
print(f'EmberfieldPixel.ttf: {len(cmap)} pixel glyphs; no curves; 1-bit source.')
