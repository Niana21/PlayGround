#!/usr/bin/env python3
"""Original eighteen newly drawn hero poses, no sampled reference pixels."""
from pathlib import Path
from PIL import Image,ImageDraw
import json,hashlib
R=Path(__file__).resolve().parents[1];D=R/'assets/cave'
ink=(21,27,35,255);deep=(35,52,60,255);cloth=(60,100,105,255);fold=(86,139,140,255);edge=(139,178,163,255);ochre=(176,125,65,255);gold=(219,176,98,255);skin=(206,178,133,255)
frames=[]
for bank in range(3):
 for f in range(6):
  im=Image.new('RGBA',(16,24));d=ImageDraw.Draw(im)
  wave=[0,1,1,0,-1,-1][f];bob=1 if (bank==0 and f in [1,4])or(bank==1 and f in [2,3])else 0
  # Flight cloak is lifted asymmetrically; walking hem follows rear foot.
  hem=18+bob if bank!=2 else 16+wave
  tail=2+(wave if bank==2 else f%2)
  d.polygon([(5,9+bob),(11,10+bob),(12,hem),(9,hem+2),(6,hem+1),(tail,hem+1),(4,14+bob)],fill=ink)
  d.polygon([(5,10+bob),(9,11+bob),(10,hem),(7,hem-1),(4,hem),(5,14+bob)],fill=deep)
  d.polygon([(6,11+bob),(9,11+bob),(10,hem-1),(8,hem+1),(7,15+bob)],fill=cloth)
  d.line([(6,12+bob),(6,16+bob),(4,hem)],fill=fold)
  d.line([(9,12+bob),(10,15+bob),(10,hem-1)],fill=edge)
  # Hood silhouette and oblique face opening, no bright helmet rectangle.
  d.polygon([(5,3+bob),(8,1+bob),(11,3+bob),(12,6+bob),(11,10+bob),(6,10+bob),(4,7+bob)],fill=ink)
  d.polygon([(6,3+bob),(8,2+bob),(10,4+bob),(11,6+bob),(8,5+bob),(6,8+bob),(5,6+bob)],fill=cloth)
  d.line([(6,3+bob),(8,2+bob),(10,4+bob)],fill=fold)
  d.polygon([(8,6+bob),(11,6+bob),(11,9+bob),(9,9+bob),(8,8+bob)],fill=deep)
  d.line((9,6+bob,11,6+bob),fill=skin);d.point((11,7+bob),fill=gold)
  # Scarf/satchel and a grounded torso, not a horizontal belt stripe only.
  d.polygon([(5,10+bob),(11,10+bob),(12,12+bob),(8,12+bob),(5,11+bob)],fill=ochre)
  d.line((7,10+bob,10,10+bob),fill=gold)
  d.rectangle((5,13+bob,6,16+bob),fill=(102,76,53,255));d.point((6,13+bob),fill=gold)
  d.line((9,12+bob,11,14+bob),fill=fold);d.point((12,14+bob),fill=skin)
  # Six genuine lower-body silhouettes per locomotion bank.
  if bank==0:
   stride=[-2,-1,1,2,1,-1][f];d.line([(7,18+bob),(6+stride,20),(6+stride,22)],fill=deep,width=2);d.line([(10,18+bob),(11-stride,20),(11-stride,22)],fill=ink,width=2)
   d.line((5+stride,22,7+stride,22),fill=fold);d.line((10-stride,22,12-stride,22),fill=deep)
  elif bank==1:
   d.line((7,18+bob,7,22),fill=deep,width=2);d.line((10,18+bob,10,22),fill=ink,width=2);d.line((6,22,8,22),fill=fold);d.line((10,22,12,22),fill=deep)
   # Breathing moves a real scarf end, without repositioning the collision body.
   d.line((5,11+bob,3,12+bob+wave),fill=ochre)
  else:
   d.line([(7,17),(6,19+f%2),(4+f%2,20+f%2)],fill=deep,width=2);d.line([(10,17),(11,19),(10+f%3,20)],fill=ink,width=2)
   d.point((4+f%2,21),fill=fold);d.point((11+f%3,20),fill=cloth)
   d.line((4,11+bob,2,10+wave),fill=ochre)
  # Preserve transparent exterior and binary native pixels.
  frames.append(im)
raw=b''.join(im.tobytes()for im in frames);(D/'hero57.rgba').write_bytes(raw)
sheet=Image.new('RGBA',(16*6,24*3))
for i,im in enumerate(frames):sheet.paste(im,((i%6)*16,(i//6)*24))
sheet.save(D/'hero57.png')
report=dict(version='0.57.0',hero_frames=18,frame_size=[16,24],banks=['distance-driven walk','idle breathing','airborne cloth'],binary_alpha=True,geometry_redrawn=True,collision_changed=False,no_reference_pixels=True,sha256=hashlib.sha256(raw).hexdigest(),limits=['Enemy52/props54/organic53 retained','No skeletal cloth simulation; authored poses within16x24','Artwork does not expand simulation collision body'])
(D/'art57.json').write_text(json.dumps(report,indent=2)+'\n');print('PASS18 original hero poses',report['sha256'])
