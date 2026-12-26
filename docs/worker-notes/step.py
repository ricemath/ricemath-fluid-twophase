p='tools/gate.sh'
s=open(p).read()
marker='print(f"crates.io package: {len(paths)} files, archive {size} bytes")\nPY\n'
assert marker in s
step=open('docs/worker-notes/step.txt').read()
s=s.replace(marker,marker+step,1)
open(p,'w').write(s)
