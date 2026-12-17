#!/usr/bin/env python3
"""Validate currentZIPs after packaging. Writes only an external report; leaves checksummed tree intact."""
from pathlib import Path,PurePosixPath
from zipfile import ZipFile
import hashlib,json,re
R=Path(__file__).resolve().parents[1];V='0.22.0'
def sha(b):return hashlib.sha256(b).hexdigest()
results=[]
for kind in ['source','complete']:
 p=R.parent/f'EMBERFIELD-{V}-{kind}.zip'
 with ZipFile(p) as z:
  names=z.namelist();assert len(names)==len(set(names));assert z.testzip() is None
  for n in names:
   parts=PurePosixPath(n).parts;assert parts[0]=='emberfield' and '..' not in parts
   assert not any(x in {'target','build','.gradle','.git','jniLibs','__pycache__'} for x in parts)
   assert not n.endswith(('.p12','.pfx','.jks','.keystore','local.properties'))
  m='SOURCE_SHA256SUMS' if kind=='source' else 'SHA256SUMS'
  records={}
  for line in z.read('emberfield/'+m).decode().splitlines():
   digest,n=line.split('  ',1);assert len(digest)==64 and n not in records;records[n]=digest
  assert {n.removeprefix('emberfield/') for n in names}==set(records)|{m}
  for n,d in records.items():assert sha(z.read('emberfield/'+n))==sha((R/n).read_bytes())==d,n
  if kind=='complete':
   for suffix in ['debug.apk','unsigned.aab']:assert f'artifacts/emberfield-{V}-arm64-{suffix}' in records
  else:assert not any(n.startswith(('artifacts/','reports/')) for n in records)
 results.append(dict(file=p.name,bytes=p.stat().st_size,entries=len(names),sha256=sha(p.read_bytes()),crc_ok=True,all_member_hashes_match_tree=True,keys_caches_absent=True))
a=json.loads((R/'artifacts/package-integrity-v22.json').read_text());s=json.loads((R/'artifacts/improvement-summary-v22.json').read_text())
assert a['version']==s['version']==V and a['version_code']==23 and a['apk_signature_valid'] and a['debug_hooks_absent']
assert s['total_tests']==475 and s['runtime_frames']==103
for suffix,key in [('debug.apk','apk_sha256'),('unsigned.aab','aab_sha256')]:assert sha((R/f'artifacts/emberfield-{V}-arm64-{suffix}').read_bytes())==a[key]
for kind,want in [('sim',402),('game',73)]:
 text=(R/f'artifacts/tests-{kind}-v22.log').read_text();assert sum(map(int,re.findall(r'test result: ok\. (\d+) passed',text)))==want and 'FAILED' not in text
offline=json.loads((R/'artifacts/offline-review-v22.json').read_text())
assert offline['version']==V and len(offline['checked'])==2
for d in offline['checked']:assert not d['badImages'] and not d['overflow'] and not d['errors'] and not d['external_requests']
report=dict(version=V,date='2026-12-07',archives=results,android=a,current_evidence=s,physical_android_tested=False)
p=R.parent/f'EMBERFIELD-{V}-PACKAGE-REPORT.txt';p.write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
for r in results:print('PASS',r['file'],r['bytes'],'bytes SHA256',r['sha256'])
print('PASS externalreport',p.name)
