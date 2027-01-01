'''pip 最後印的那一行，順序有沒有意義：每一個被等的，是不是都排在等它的前面。會真的裝到 /tmp。'''
import json, subprocess, sys
subprocess.run([sys.executable,'-m','pip','install','-q','--root-user-action','ignore','packaging'],check=False)
from packaging.requirements import Requirement
from packaging.utils import canonicalize_name as N
print(subprocess.run([sys.executable,'-m','pip','--version'],capture_output=True,text=True).stdout.strip())
def go(what):
    rep=f'/tmp/{what}.json'
    cmd=[sys.executable,'-m','pip','install','--target',f'/tmp/t_{what}','--report',rep]+[what]
    r=subprocess.run(cmd,capture_output=True,text=True)
    line=[l for l in r.stdout.splitlines() if l.startswith(('Installing collected','Would install'))]
    d=json.load(open(rep)); meta={N(i['metadata']['name']):i for i in d['install']}
    edges=[]
    for n,i in meta.items():
        for q in i['metadata'].get('requires_dist',[]):
            q=Requirement(q); ex=i.get('requested_extras') or ['']
            if any(q.marker is None or q.marker.evaluate({'extra':e}) for e in ex) and N(q.name) in meta: edges.append((n,N(q.name)))
    edges=sorted(set(edges))
    print('=====',what,len(meta),'個套件',len(edges),'條箭頭')
    print(line[0] if line else r.stderr[-500:])
    if line and line[0].startswith('Installing'):
        order=[N(x) for x in line[0].split(': ',1)[1].split(', ')]; pos={n:k for k,n in enumerate(order)}
        print('順序對不上的箭頭：',[(a,b) for a,b in edges if pos[b]>pos[a]])
    json.dump({'nodes':list(meta),'edges':edges},open(f'/tmp/graph_{what}.json','w'))
    # 一輪一輪找不用等的
    left={n:{b for a,b in edges if a==n and b!=n} for n in meta}; rounds=[]
    while left:
        free=[n for n,w in left.items() if not w]
        if not free: print('卡住',left); break
        rounds.append(len(free))
        for n in free: del left[n]
        for w in left.values(): w.difference_update(free)
    print('一輪可以裝幾個：',rounds,'共',len(rounds),'輪')
go('requests'); go('jupyter')
