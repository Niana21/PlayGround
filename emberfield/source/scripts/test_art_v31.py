#!/usr/bin/env python3
"""Native enemy construction and retained-resource contracts. No device claims."""
import unittest,json,sys,hashlib
from pathlib import Path
from PIL import Image
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'scripts'))
from art_enemies_v31 import REDRAW,draw
from art_world_v31 import terrain
from art_actors import ENEMIES

def digest(v):return hashlib.sha256(v).hexdigest()
def enemy_key(key):
 if key.startswith('enemy_'):
  _,idx,state,f=key.split('_');return ENEMIES[int(idx)],int(f),state
 for k in REDRAW:
  if key.startswith(k+'_') and key[len(k)+1:].isdigit():return k,int(key[len(k)+1:]),'walk'
 return None
class PixelConstruction(unittest.TestCase):
 @classmethod
 def setUpClass(cls):
  cls.sprites={}
  for page in ['atlas','actions']:
   with Image.open(R/f'assets/sprites/{page}.png') as file:im=file.convert('RGBA')
   meta=json.loads((R/f'assets/sprites/{page}.json').read_text())
   for k,(x,y,w,h) in meta.items():cls.sprites[k]=im.crop((x,y,x+w,y+h))
  cls.baseline=json.loads((R/'scripts/baseline_regions_v31.json').read_text())
 def test_all162_replaced_frames_match_native_authored_geometry(self):
  count=0
  for k,im in self.sprites.items():
   info=enemy_key(k)
   if info and info[0] in REDRAW:
    kind,f,state=info;self.assertEqual(im.tobytes(),draw(kind,f,state,im.size).tobytes(),k);self.assertNotEqual(digest(im.tobytes()),self.baseline[k]['sha256'],k);count+=1
  self.assertEqual(count,162);self.assertEqual(len(REDRAW),19)
 def test_all19_walk_loops_have_six_distinct_frames(self):
  for k in REDRAW:self.assertEqual(len({self.sprites[f'{k}_{f}'].tobytes() for f in range(6)}),6,k)
 def test_redrawn_action_phases_are_distinct(self):
  count=0
  for idx,k in enumerate(ENEMIES):
   if k not in REDRAW:continue
   key=f'enemy_{idx}_windup_0'
   if key not in self.sprites:continue
   frames=[self.sprites[f'enemy_{idx}_{s}_{f}'].tobytes() for s in ['windup','release'] for f in range(2)]
   self.assertEqual(len(set(frames)),4,k);count+=4
  self.assertEqual(count,48)
 def test_every_other_sprite_is_byte_identical_to_030(self):
  count=0
  for k,im in self.sprites.items():
   info=enemy_key(k)
   if info and info[0] in REDRAW:continue
   self.assertEqual(digest(im.tobytes()),self.baseline[k]['sha256'],k);count+=1
  self.assertEqual(count,682)
 def test_final_grid_and_sizes_preserved(self):
  for k,im in self.sprites.items():
   self.assertEqual(list(im.size),self.baseline[k]['size'],k)
   self.assertEqual(im.tobytes(),im.resize((im.width//2,im.height//2),Image.Resampling.NEAREST).resize(im.size,Image.Resampling.NEAREST).tobytes(),k)
 def test_eight_quiet_opaque_floors_match_the_authored_generator(self):
  hashes=[]
  for b in range(8):
   with Image.open(R/f'assets/maps/terrain_{b}.png') as file:im=file.convert('RGBA')
   self.assertEqual(im.size,(256,256));self.assertEqual(set(im.getchannel('A').tobytes()),{255});self.assertEqual(im.tobytes(),terrain(b).tobytes());hashes.append(digest(im.tobytes()))
   self.assertNotEqual(hashes[-1],self.baseline[f'terrain_{b}']['sha256'])
   colors=im.getdata();lums=[(54*r+183*g+19*bb)//256 for r,g,bb,a in colors];self.assertLess(max(lums)-min(lums),25)
  self.assertEqual(len(set(hashes)),8)
 def test_semantic_wall_bank_and_effect_boundaries_untouched(self):
  with Image.open(R/'assets/maps/environment.png') as file:im=file.convert('RGBA')
  self.assertEqual(im.size,(1024,1536));meta=json.loads((R/'assets/maps/environment.json').read_text())
  for k,(x,y,w,h) in meta.items():
   hsh=digest(im.crop((x,y,x+w,y+h)).tobytes())
   if k.startswith('surface_') and k.endswith('_0'):self.assertNotEqual(hsh,self.baseline[k]['sha256'],k)
   else:self.assertEqual(hsh,self.baseline[k]['sha256'],k)
if __name__=='__main__':unittest.main(verbosity=2)
