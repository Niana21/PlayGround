#!/usr/bin/env python3
"""Disposable build acceleration only; never packages credentials/cache files."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import shutil,time
src=Path('/home/user/.local/ember-gradle');dst=Path('/var/tmp/ember-gradle-fast')
# Do not copy thousands of tiny compiled Groovy scripts. Regenerate on local FS.
shutil.rmtree(dst/'caches/8.11.1/groovy-dsl',ignore_errors=True)
files=[]
for n in ['caches/modules-2','caches/8.11.1/transforms','wrapper']:
 files.extend(p for p in (src/n).rglob('*') if p.is_file() and not p.name.endswith('.lock'))
print('COPY_FILES',len(files),flush=True)
def copy(p):
 q=dst/p.relative_to(src);q.parent.mkdir(parents=True,exist_ok=True)
 if q.exists() and q.stat().st_size==p.stat().st_size:return
 shutil.copyfile(p,q)
 q.chmod(p.stat().st_mode & 0o777)
with ThreadPoolExecutor(max_workers=12) as pool:list(pool.map(copy,files))
print('GRADLE_FAST_READY',flush=True)
