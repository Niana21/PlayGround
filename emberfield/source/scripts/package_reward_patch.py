#!/usr/bin/env python3
"""Cumulative source patch; validates plain0.22 and the prior motion-patched source."""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
import hashlib,json,shutil,subprocess,sys,tempfile
R=Path(__file__).resolve().parents[1];A=R/'artifacts/rewards';BASE=R.parent/'EMBERFIELD-0.22.0-source.zip';MOTION=R.parent/'EMBERFIELD-next-motion-patch.zip'
def digest(b):return hashlib.sha256(b).hexdigest()
def sha(p):return digest(p.read_bytes())
assert sha(BASE)=='978c81c6bb00a32aebb2029fd734029394c788e3a54629ae8398dd3dd11f08db'
assert sha(MOTION)=='122437478ec899fc2d736a206c84efad65a48627d22237e07be813130992c97f'
summary=json.loads((A/'summary.json').read_text());assert summary['total_tests']==522 and not summary['apk_rebuilt']
for n,s in json.loads((A/'verified-source.json').read_text()).items():assert sha(R/n)==s,n
for d in json.loads((A/'offline.json').read_text()):assert not(d['overflow'] or d['badImages'] or d['errors'] or d['external'])
with ZipFile(BASE) as z:base={n.removeprefix('emberfield/'):digest(z.read(n)) for n in z.namelist()}
with ZipFile(MOTION) as z:prior=json.loads(z.read('emberfield-motion-patch/manifest.json'))
exclude={'artifacts','reports','target','build','.gradle','.git','jniLibs','__pycache__','node_modules'}
items=[]
for p in sorted(R.rglob('*')):
 if not p.is_file() or p.is_symlink():continue
 n=p.relative_to(R)
 if any(s in exclude for s in n.parts) or p.name in {'START_HERE.html','SHA256SUMS','local.properties'}:continue
 if p.suffix in {'.p12','.pfx','.jks','.keystore','.apk','.aab'}:continue
 if n.as_posix() not in base or sha(p)!=base[n.as_posix()]:items.append(n.as_posix())
assert set(prior['files']).issubset(items)
for n,s in base.items():
 if n not in items:assert sha(R/n)==s,n
manifest=dict(status='cumulative rewards+motion development source patch; no APK',bases={'released0.22':base,'motion_patch':{**base,**prior['files']}},files={n:sha(R/n) for n in items},baseline_zip_sha256=sha(BASE),motion_patch_sha256=sha(MOTION))
apply=r'''#!/usr/bin/env python3
"""Apply to exact0.22source or exact prior motion patch. No Android installation."""
from pathlib import Path,PurePosixPath
import argparse,hashlib,json,os,tempfile
P=Path(__file__).resolve().parent
p=argparse.ArgumentParser(description=__doc__);p.add_argument('target',type=Path);p.add_argument('--check',action='store_true');a=p.parse_args()
root=a.target.resolve();m=json.loads((P/'manifest.json').read_text())
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest() if p.is_file() else None
def target(n):
 q=PurePosixPath(n)
 if q.is_absolute() or '..' in q.parts:raise SystemExit('Unsafe path '+n)
 f=root/n
 if not f.resolve().is_relative_to(root) or f.is_symlink():raise SystemExit('Unsafe target '+n)
 return f
for n,s in m['files'].items():
 if sha(P/'files'/n)!=s:raise SystemExit('Corrupt patch payload: '+n)
after={**m['bases']['released0.22'],**m['files']}
if all(sha(target(n))==s for n,s in after.items()):print('ALREADY APPLIED. All source hashes match; no writes.');raise SystemExit(0)
matched=None
for name,base in m['bases'].items():
 if all(sha(target(n))==s for n,s in base.items()) and all(not target(n).exists() for n in m['files'] if n not in base):matched=name;break
if matched is None:raise SystemExit('BASE MISMATCH. Use exact0.22source or exact prior motion patch. Nothing written.')
if a.check:print('READY: '+matched+'. Dry run; nothing written.');raise SystemExit(0)
for n in m['files']:
 f=target(n);f.parent.mkdir(parents=True,exist_ok=True);mode=f.stat().st_mode & 0o777 if f.exists() else 0o644
 with tempfile.NamedTemporaryFile(dir=f.parent,prefix='.rewards-',delete=False) as out:
  out.write((P/'files'/n).read_bytes());tmp=Path(out.name)
 os.chmod(tmp,mode);os.replace(tmp,f)
assert all(sha(target(n))==s for n,s in after.items())
print('APPLIED from '+matched+'. All source hashes verified. No new APK.')
'''
readme='''# EMBERFIELD — награды и движение угроз: кумулятивный патч

Это исходный патч разработки, не релиз0.23 и не Android APK. Предыдущие исправления
относительного движения/ориентации снарядов уже включены.

## Две допустимые основы

- Неизменная распаковка `EMBERFIELD-0.22.0-source.zip`.
- Она же с точно применённым ранее переданным `EMBERFIELD-next-motion-patch.zip`.

Распакуйте этот архив отдельно и запустите в папке APPLY.py:

    python APPLY.py /путь/к/emberfield --check
    python APPLY.py /путь/к/emberfield

Проверяются все исходные файлы выбранной основы и payload перед любой записью.
При несовпадении нет записи. Повторное применение распознаётся без изменения файлов.
Если вы самостоятельно дорабатывали исходники, сохраните их отдельно: используйте
новую распаковку основы, не пытайтесь обходить проверку. Патч не устанавливает APK,
не открывает профиль и не удаляет пользовательские сохранения.

В конце применённого дерева: README_RU.md и NEXT_REWARDS_RU.md. Старые START_HERE,
SHA и release-audit-v22 — отчёты выпущенной0.22, не изменённого дерева.

## Суть

- Предел32 предмета сохранён. Лишний элитный сундук при полном пуле сундуков
  объединяется с ближайшим, не стирает награду. Это расширение прежнего правила.
- До32 логических открытий суммарно за шаг, до160 наград в последней квитанции.
  Остаток на земле, только в текущем забеге; обычная добыча всё ещё может не выпасть.
- Видимые стопки из прежних спрайтов и количество на указателе.
- Справка RU/EN не обещает автоэволюцию: все6 рецептов берутся из строк сборки.

522 теста:443sim+79game. Строгий Clippy, fmt, ресурсы, desktop build.2304 одиночных
сундука совпали с выпущенной0.22.24новых Linux-кадра — подготовленные стенды,
не естественно заработанный бой и не телефонный FPS. Подробные ограничения в документации.

OVERVIEW.html — автономный обзор. evidence/ — логи, SHA, JSON,24кадра и отдельная
история прошлого motion-патча. PATCH_SELF_TEST.json — dry-run/отказ без записи/
применение/повторное применение на обеих основах.

Android с изменениями не собран и на устройстве не проверен. Не выдаём старый APK0.22
за новую сборку. Нет проверок touch/lifecycle/FPS/PSS/нагрева или глобального паритета
боевых исходов. ID/версии/Java-shell/profilev4 и зависимости не менялись.
'''
with tempfile.TemporaryDirectory(prefix='ember-rewards-package-',dir='/var/tmp') as td:
 td=Path(td);stage=td/'patch';stage.mkdir();(stage/'APPLY.py').write_text(apply);(stage/'README.md').write_text(readme)
 (stage/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
 for n in items:
  p=stage/'files'/n;p.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(R/n,p)
 shutil.copyfile(R.parent/'EMBERFIELD-next-rewards.html',stage/'OVERVIEW.html')
 for src,dest in [(A,stage/'evidence'),(R/'reports/next-rewards',stage/'evidence/frames')]:
  dest.mkdir(parents=True,exist_ok=True)
  for f in src.iterdir():
   if f.is_file():shutil.copyfile(f,dest/f.name)
 history=stage/'evidence/previous-motion';history.mkdir()
 for n in ['summary.json','hostile-before.log','integration-before.log','render-before.log','verified-source.json']:
  shutil.copyfile(R/'artifacts/next-pass'/n,history/n)
 results={}
 for name in ['released0.22','motion_patch']:
  folder=td/name;folder.mkdir()
  with ZipFile(BASE) as z:z.extractall(folder)
  root=folder/'emberfield'
  if name=='motion_patch':
   with ZipFile(MOTION) as z:z.extractall(folder)
   subprocess.run([sys.executable,str(folder/'emberfield-motion-patch/APPLY.py'),str(root)],check=True,capture_output=True)
  state=manifest['bases'][name]
  def run(*args,ok=True):
   q=subprocess.run([sys.executable,str(stage/'APPLY.py'),str(root),*args],capture_output=True,text=True)
   assert (q.returncode==0)==ok,(q.stdout,q.stderr);return q.stdout.strip() or q.stderr.strip()
  out={'dry_run':run('--check')}
  assert all(sha(root/n)==s for n,s in state.items())
  bad=root/'assets/data/balance.ron';old=bad.read_bytes();bad.write_bytes(old+b'\n// local user change\n')
  out['bad_base_rejected']=run('--check',ok=False)
  for n,s in state.items():
   if n!='assets/data/balance.ron':assert sha(root/n)==s,n
  assert bad.read_bytes()==old+b'\n// local user change\n'
  assert all(not(root/n).exists() for n in items if n not in state)
  bad.write_bytes(old);out['apply']=run();out['idempotent']=run()
  for n,s in {**base,**manifest['files']}.items():assert sha(root/n)==s,n
  for n,s in json.loads((A/'verified-source.json').read_text()).items():assert sha(root/n)==s,n
  out['compiled_inputs_equal_tested_tree']=True;results[name]=out
 (stage/'PATCH_SELF_TEST.json').write_text(json.dumps(results,indent=2)+'\n')
 files={p.relative_to(stage).as_posix():sha(p) for p in stage.rglob('*') if p.is_file()}
 (stage/'CONTENTS_SHA256.json').write_text(json.dumps(files,indent=2)+'\n')
 output=R.parent/'EMBERFIELD-next-rewards-patch.zip'
 with ZipFile(output,'w',ZIP_DEFLATED,compresslevel=6) as z:
  for p in sorted(stage.rglob('*')):
   if p.is_file():z.write(p,'emberfield-rewards-patch/'+p.relative_to(stage).as_posix())
 with ZipFile(output) as z:
  assert z.testzip() is None;names=z.namelist();assert len(names)==len(set(names))
  assert len(names)==len(files)+1
  for n,s in files.items():assert digest(z.read('emberfield-rewards-patch/'+n))==s,n
  assert not any(n.endswith(('.p12','.pfx','.jks','.keystore','.apk','.aab')) for n in names)
 report=dict(file=output.name,bytes=output.stat().st_size,sha256=sha(output),zip_crc_ok=True,all_member_hashes_verified=True,source_payload_files=len(items),tests=summary['tests'],apk_included=False,self_tests=results)
 (R.parent/'EMBERFIELD-next-rewards-PACKAGE-REPORT.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
 print('PASS',output.name,output.stat().st_size,'bytes SHA256',sha(output))
 print('PASS both bases:dry-run / bad-base-no-write / actual apply / idempotency /104compiled-input parity; all ZIP members verified')
