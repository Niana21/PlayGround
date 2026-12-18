#!/usr/bin/env python3
"""Current self-contained release overview at narrow/wide widths, no network."""
from pathlib import Path
import os,json
from playwright.sync_api import sync_playwright
R=Path(__file__).resolve().parents[1];records=[]
with sync_playwright() as p:
 browser=p.chromium.launch(executable_path=os.environ.get('CHROMIUM','/opt/playwright/browsers/chromium-1247/chrome-linux64/chrome'),headless=True,args=['--no-sandbox'])
 for w in [390,1280]:
  page=browser.new_page(viewport=dict(width=w,height=960));errors=[];external=[]
  page.on('pageerror',lambda e:errors.append(str(e)))
  page.on('request',lambda r:external.append(r.url) if r.url.startswith(('http:','https:')) else None)
  page.goto((R/'START_HERE.html').as_uri());page.locator('details').evaluate_all('els=>els.forEach(e=>e.open=true)');page.locator('img').evaluate_all("els=>els.forEach(e=>e.loading='eager')");page.wait_for_function('Array.from(document.images).every(i=>i.complete&&i.naturalWidth>0)',timeout=10000)
  result=page.evaluate('''() => ({images:document.images.length,badImages:[...document.images].filter(i=>!i.complete||!i.naturalWidth).map(i=>i.alt),overflow:document.documentElement.scrollWidth>innerWidth})''')
  assert not errors and not external and not result['badImages'] and not result['overflow'],(w,result,errors,external)
  page.screenshot(path=str(R.parent/f'overview-v21-{w}.png'))
  records.append(dict(file='START_HERE.html',width=w,**result,errors=errors,external_requests=external));page.close()
 browser.close()
(R/'artifacts/offline-review-v21.json').write_text(json.dumps(dict(version='0.21.0',checked=records),indent=2)+'\n')
print('PASS offline release HTML x2widths;embeddedimages/noexternalrequests/scriptErrors/overflow;all details expanded')
