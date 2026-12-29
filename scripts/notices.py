"""Collect license texts from the exact Rust packages and inventory shipped Android libraries."""
import json, pathlib, subprocess
root=pathlib.Path(__file__).resolve().parents[1]
metadata=json.loads(subprocess.check_output(['cargo','metadata','--format-version=1','--filter-platform','aarch64-linux-android','--locked'],cwd=root))
licenses={}
parts=[(root/'LICENSE').read_text(),'Third-party software\n\nManrope · SIL Open Font License 1.1\nLucide · ISC and MIT\nSee MANROPE.txt and LUCIDE.txt for details.\n\nAndroid libraries\nAndroidX and Kotlin · Apache 2.0\nGoogle Play services · Android SDK terms at https://developer.android.com/studio/terms\n']
for line in (root/'app/gradle.lockfile').read_text().splitlines():
 if 'releaseRuntimeClasspath' in line and not line.startswith('empty='):parts.append(line.split('=')[0])
parts.append('\nRust libraries and build dependencies\n')
for pkg in metadata['packages']:
 if pkg['name']=='marzuki':continue
 parts.append(pkg['name']+' '+pkg['version']+' · '+str(pkg.get('license','See license')))
 folder=pathlib.Path(pkg['manifest_path']).parent
 for path in sorted(folder.iterdir()):
  if path.name.upper().startswith(('LICENSE','COPYING','NOTICE')) and path.is_file():
   text=path.read_text(errors='replace').strip()
   licenses.setdefault(text,[]).append(pkg['name'])
for text,packages in licenses.items():parts.extend(['\n'+' · '.join(packages),text])
(root/'app/src/main/assets/NOTICES.txt').write_text('\n'.join(parts)+'\n')
