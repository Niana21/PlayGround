#!/usr/bin/env python3
"""Validate self-contained deliverables at desktop/mobile widths,no remote resources."""
from pathlib import Path
import os,json
from playwright.sync_api import sync_playwright
R=Path(__file__).resolve().parents[1];records=[]
with sync_playwright() as p:
 browser=p.chromium.launch(executable_path=os.environ.get('CHROMIUM','/opt/playwright/browsers/chromium-1247/chrome-linux64/chrome'),headless=True,args=['--no-sandbox'])
 for name in ['HERO_REVIEW_0_18.html','START_HERE.html']:
  for w in [390,1280]:
   page=browser.new_page(viewport=dict(width=w,height=900));errors=[];external=[]
   page.on('pageerror',lambda e:errors.append(str(e)))
   page.on('request',lambda r:external.append(r.url) if r.url.startswith(('http:','https:')) else None)
   page.goto((R/name).as_uri());page.wait_for_timeout(300)
   result=page.evaluate('''() => ({images:document.images.length,badImages:[...document.images].filter(i=>!i.complete||!i.naturalWidth).map(i=>i.alt),overflow:document.documentElement.scrollWidth>innerWidth,animations:document.getAnimations().length})''')
   assert not errors and not external and not result['badImages'] and not result['overflow'],(name,w,result,errors,external)
   if name=='HERO_REVIEW_0_18.html':
    page.locator('button').click();assert page.evaluate("document.body.classList.contains('paused')")
    assert page.evaluate("document.getAnimations().every(a=>a.playState==='paused')")
    page.locator('button').click();page.emulate_media(reduced_motion='reduce');page.wait_for_timeout(60)
    assert page.evaluate("document.getAnimations().every(a=>a.playState==='paused')")
    page.emulate_media(reduced_motion='no-preference')
   else:
    page.locator('details').evaluate_all("els=>els.forEach(e=>e.open=true)")
    assert not page.evaluate('document.documentElement.scrollWidth>innerWidth')
   records.append(dict(file=name,width=w,**result,errors=errors,external_requests=external));page.close()
 browser.close()
(R/'artifacts/offline-review-v18.json').write_text(json.dumps(dict(version='0.18.0',checked=records),indent=2)+'\n')
print('PASS2offlineHTML x2widths;allimagesembedded/loaded;noexternalrequests/scriptErrors/horizontaloverflow')
