#!/usr/bin/env python3
"""Focused art contracts. Complements Rust tests; no screenshot/phone claims."""
import unittest,json,sys,hashlib
from pathlib import Path
from PIL import Image
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'scripts'))
from art_heroes_v30 import pose,shadow
from art_actors import ENEMIES
class PixelArtContracts(unittest.TestCase):
 @classmethod
 def setUpClass(cls):
  cls.pages={n:(Image.open(R/f'assets/sprites/{n}.png').convert('RGBA'),json.loads((R/f'assets/sprites/{n}.json').read_text())) for n in ['atlas','actions']}
 def crop(self,key):
  for im,m in self.pages.values():
   if key in m:
    x,y,w,h=m[key];return im.crop((x,y,x+w,y+h))
  raise AssertionError(key)
 def test_all_54_hero_frames_are_native_authored_not_rescaled(self):
  for hero in ['player','seer','reaver']:
   for state,n in [('idle',4),('walk',6),('attack',4),('dash',4)]:
    for f in range(n):
     final=self.crop(f'{hero}_{state}_{f}');self.assertEqual(final.size,(72,88));self.assertEqual(final.tobytes(),pose(hero,f,state).tobytes())
 def test_animation_phases_remain_distinct(self):
  for hero in ['player','seer','reaver']:
   for state,n in [('idle',4),('walk',6),('attack',4),('dash',4)]:self.assertEqual(len({self.crop(f'{hero}_{state}_{f}').tobytes() for f in range(n)}),n)
 def test_new_toe_contacts_match_new_shadow_centres(self):
  for state,n in [('idle',1),('walk',6),('dash',4)]:
   for f in range(n):
    p=self.crop(f'pixel_hero_shadow_{state}_{f}');self.assertEqual(p.tobytes(),shadow(state,f).tobytes())
    step=[-2,-1,1,2,1,-1][f] if state=='walk' else [-2,-1,1,2][f] if state=='dash' else 0
    hero=pose('player',f,state).resize((36,44),Image.Resampling.NEAREST);sm=p.resize((32,12),Image.Resampling.NEAREST)
    for toe in [13+step,23-step]:
     self.assertEqual(hero.getpixel((toe,41))[3],255);self.assertEqual(sm.getpixel((toe-2,4))[3],170)
 def test_creature_material_detail_never_changes_alpha(self):
  baseline=json.loads((R/'scripts/baseline_alpha_v30.json').read_text())
  for page,(im,meta) in self.pages.items():
   for key,(x,y,w,h) in meta.items():
    if key.startswith('enemy_') or any(key.startswith(n+'_') for n in ENEMIES):
     alpha=im.crop((x,y,x+w,y+h)).getchannel('A').tobytes()
     self.assertEqual(hashlib.sha256(alpha).hexdigest(),baseline[key]['alpha_sha256'],key)
 def test_prop_details_keep_all_32_constructed_silhouettes(self):
  baseline=json.loads((R/'scripts/baseline_alpha_v30.json').read_text())
  for b in range(8):
   for v in range(4):
    k=f'prop_{b}_{v}';new=self.crop(k)
    self.assertEqual(hashlib.sha256(new.getchannel('A').tobytes()).hexdigest(),baseline[k]['alpha_sha256'])
    self.assertNotEqual(hashlib.sha256(new.tobytes()).hexdigest(),baseline[k]['rgba_sha256'])
 def test_texture_footprint_did_not_grow(self):
  with Image.open(R/'assets/maps/environment.png') as env:self.assertEqual(env.size,(1024,1536))
  self.assertEqual(self.pages['atlas'][0].size,(2048,1792));self.assertEqual(self.pages['actions'][0].size,(1024,1152))
if __name__=='__main__':unittest.main(verbosity=2)
