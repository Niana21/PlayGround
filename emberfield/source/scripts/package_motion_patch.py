#!/usr/bin/env python3
"""Package only this source patch + evidence; test dry-run, bad-base rejection and idempotency."""
from pathlib import Path, PurePosixPath
from zipfile import ZipFile, ZIP_DEFLATED
import hashlib, json, shutil, subprocess, sys, tempfile
R=Path(__file__).resolve().parents[1];A=R/'artifacts/next-pass';BASE=R.parent/'EMBERFIELD-0.22.0-source.zip'
def digest(b): return hashlib.sha256(b).hexdigest()
def sha(p): return digest(p.read_bytes())
assert sha(BASE)=='978c81c6bb00a32aebb2029fd734029394c788e3a54629ae8398dd3dd11f08db'
summary=json.loads((A/'summary.json').read_text());assert summary['total_tests']==498 and not summary['apk_rebuilt']
for n,s in summary['evidence'].items():assert sha(A/n)==s,n
for n,s in json.loads((A/'verified-source.json').read_text()).items():assert sha(R/n)==s,n
for d in json.loads((A/'offline.json').read_text()):assert not(d['overflow'] or d['badImages'] or d['errors'] or d['external'])
payload=['README_RU.md','NEXT_MOTION_RU.md','crates/sim/src/lib.rs','crates/sim/src/hostile_motion_tests.rs','crates/sim/tests/hostile_motion.rs','crates/game/src/rendering.rs','crates/game/src/frontend.rs','scripts/capture_projectile_motion.py','scripts/audit_motion_patch.py','scripts/package_motion_patch.py']
with ZipFile(BASE) as z:
 baseline={n.removeprefix('emberfield/'):digest(z.read(n)) for n in z.namelist()}
 for n,s in baseline.items():
  if n not in payload:assert sha(R/n)==s,n
manifest=dict(status='source development patch, not APK/new release',baseline_zip=BASE.name,baseline_zip_sha256=sha(BASE),baseline_files=baseline,files={n:sha(R/n) for n in payload})
apply=r'''#!/usr/bin/env python3
"""Apply only to exact EMBERFIELD0.22source. All source hashes checked before any write."""
from pathlib import Path,PurePosixPath
import argparse,hashlib,json,os,tempfile
P=Path(__file__).resolve().parent
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('target',type=Path,help='extracted source directory containing Cargo.toml')
parser.add_argument('--check',action='store_true',help='validate without writing')
a=parser.parse_args();root=a.target.resolve();m=json.loads((P/'manifest.json').read_text())
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest() if p.is_file() else None
def target(n):
 parts=PurePosixPath(n)
 if parts.is_absolute() or '..' in parts.parts:raise SystemExit('Unsafe path '+n)
 p=root/n
 if not p.resolve().is_relative_to(root) or p.is_symlink():raise SystemExit('Unsafe target '+n)
 return p
for n,s in m['files'].items():
 if sha(P/'files'/n)!=s:raise SystemExit('Corrupt patch payload: '+n)
base=m['baseline_files'];after={**base,**m['files']}
before_ok=all(sha(target(n))==s for n,s in base.items()) and all(not target(n).exists() for n in m['files'] if n not in base)
after_ok=all(sha(target(n))==s for n,s in after.items())
if after_ok:print('ALREADY APPLIED: all source hashes match. No changes.');raise SystemExit(0)
if not before_ok:raise SystemExit('BASE MISMATCH: use an unchanged extracted0.22source archive. Nothing written.')
if a.check:print('READY: exact0.22source validated. Dry run: nothing written.');raise SystemExit(0)
for n in m['files']:
 p=target(n);p.parent.mkdir(parents=True,exist_ok=True)
 mode=p.stat().st_mode & 0o777 if p.exists() else 0o644
 with tempfile.NamedTemporaryFile(dir=p.parent,prefix='.motion-',delete=False) as f:
  f.write((P/'files'/n).read_bytes());tmp=Path(f.name)
 os.chmod(tmp,mode);os.replace(tmp,p)
assert all(sha(target(n))==s for n,s in after.items())
print('APPLIED: all patched source hashes verified. This is NOT a new APK.')
'''
readme='''# EMBERFIELD — патч движения угроз поверх0.22.0

Это исходный патч разработки, не релиз0.23 и не APK. Уже опубликованная Android0.22
этих изменений не содержит. Версии/ID/profilev4/сохранения/арт не менялись.

## Применение

1. Распакуйте неизменный `EMBERFIELD-0.22.0-source.zip` в отдельную папку.
2. Распакуйте этот патч отдельно. В папке с APPLY.py выполните:

    python APPLY.py /путь/к/emberfield --check
    python APPLY.py /путь/к/emberfield

Перед любой записью проверяются SHA всех исходных файлов0.22, а не только изменяемых.
При несовпадении ничего не записывается. Уже применённый патч распознаётся без повторной
записи. Для возврата используйте отдельную исходную распаковку0.22; не удаляйте свои
изменения/сохранения. Скрипт не трогает Android-приложение или пользовательский профиль.

После применения читайте `NEXT_MOTION_RU.md`. Старые START_HERE/SHA/release-audit-v22
относятся к выпущенному дереву0.22, не к изменённому патчем дереву.

## Что проверено

498 тестов:423sim+75game. Строгий Clippy/all-targets двух crates, fmt, ресурсы,
desktop build. До исправления:4красных kernel-теста,6красных full-tick на точной0.22,
1красный renderer-тест. Это варианты нескольких ошибок, а не11разных дефектов.
16настоящих Linux-окон восьми биомов в render-only стенде live/frozen; подготовленные
нулевые снаряды, не естественный бой. Android не пересобран и на телефоне не испытан.

OVERVIEW.html — автономный обзор; evidence/ — сырые логи, SHA, JSON и16кадров.
Новый APK, устройство/touch/lifecycle/FPS/PSS/нагрев и глобальная replay-эквивалентность
не заявляются. Подробные технические ограничения — в документации патча.
'''
with tempfile.TemporaryDirectory(prefix='ember-motion-package-',dir='/var/tmp') as td:
 stage=Path(td)/'patch';stage.mkdir()
 (stage/'APPLY.py').write_text(apply);(stage/'README.md').write_text(readme)
 (stage/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
 for n in payload:
  p=stage/'files'/n;p.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(R/n,p)
 shutil.copyfile(R.parent/'EMBERFIELD-next-motion.html',stage/'OVERVIEW.html')
 for folder,dest in [(A,stage/'evidence'),(R/'reports/next-motion',stage/'evidence/frames')]:
  dest.mkdir(parents=True,exist_ok=True)
  for p in folder.iterdir():
   if p.is_file():shutil.copyfile(p,dest/p.name)
 # A fresh extraction, never the working tree or the separately tested baseline.
 root=Path(td)/'source'
 with ZipFile(BASE) as z:z.extractall(root)
 target=root/'emberfield'
 def run(*args,ok=True):
  p=subprocess.run([sys.executable,str(stage/'APPLY.py'),str(target),*args],capture_output=True,text=True)
  assert (p.returncode==0)==ok,(p.stdout,p.stderr);return p.stdout.strip() or p.stderr.strip()
 result={'dry_run':run('--check')}
 assert all(sha(target/n)==s for n,s in baseline.items())
 bad=target/'assets/data/balance.ron';original=bad.read_bytes();bad.write_bytes(original+b'\n// local change\n')
 result['bad_base_rejected']=run('--check',ok=False)
 assert bad.read_bytes()==original+b'\n// local change\n'
 for n,s in baseline.items():
  if n!='assets/data/balance.ron':assert sha(target/n)==s,n
 assert all(not(target/n).exists() for n in payload if n not in baseline)
 bad.write_bytes(original)
 result['apply']=run();result['idempotent']=run()
 for n,s in {**baseline,**manifest['files']}.items():assert sha(target/n)==s,n
 for n,s in json.loads((A/'verified-source.json').read_text()).items():assert sha(target/n)==s,n
 result['patched_compiled_inputs_match_tested_tree']=True
 (stage/'PATCH_SELF_TEST.json').write_text(json.dumps(result,indent=2)+'\n')
 output=R.parent/'EMBERFIELD-next-motion-patch.zip'
 with ZipFile(output,'w',ZIP_DEFLATED,compresslevel=6) as z:
  for p in sorted(stage.rglob('*')):
   if p.is_file():z.write(p,'emberfield-motion-patch/'+p.relative_to(stage).as_posix())
 with ZipFile(output) as z:
  assert z.testzip() is None
  for n in z.namelist():
   assert not n.endswith(('.p12','.jks','.keystore','.pfx','.apk','.aab'))
  for n,s in manifest['files'].items():assert digest(z.read('emberfield-motion-patch/files/'+n))==s
 report=dict(file=output.name,bytes=output.stat().st_size,sha256=sha(output),zip_crc_ok=True,apk_included=False,self_test=result,source_tests=summary['tests'])
 (R.parent/'EMBERFIELD-next-motion-PACKAGE-REPORT.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
 print('PASS',output.name,output.stat().st_size,'bytes SHA256',sha(output))
 print('PASS dry run / wrong-base-no-write / actual apply / idempotency / exact compiled-input parity')
