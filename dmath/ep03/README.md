# 第 3 集：套件互相依賴，要先裝誰？

影片裡的結果都在這裡，可以自己跑。

## 1. pip 印出來的順序

裝 `requests` 和 `jupyter`，檢查每一個被等的，是不是都排在等它的前面。會真的裝到容器裡的 `/tmp`，跑完容器就刪掉：

```
docker run --rm -v "$PWD/pip順序.py:/run/pip順序.py:ro" python:3.13-slim python3 /run/pip順序.py
```

```python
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
```

2026 年 12 月 30 日的結果。jupyter 有幾個套件會隨時間變：

```text
pip 26.2.2 from /usr/local/lib/python3.13/site-packages/pip (python 3.13)
===== requests 5 個套件 4 條箭頭
Installing collected packages: urllib3, idna, charset_normalizer, certifi, requests
順序對不上的箭頭： []
一輪可以裝幾個： [4, 1] 共 2 輪
===== jupyter 95 個套件 166 條箭頭
Installing collected packages: pure-eval, ptyprocess, widgetsnbextension, websocket-client, webcolors, wcwidth, urllib3, uri-template, tzdata, typing-extensions, turbohtml, truststore, traitlets, tornado, soupsieve, six, send2trash, rpds-py, rfc3986-validator, pyzmq, pyyaml, python-json-logger, pygments, pycparser, psutil, prometheus-client, platformdirs, pexpect, parso, pandocfilters, packaging, nest-asyncio2, mistune, MarkupSafe, lark, jupyterlab_widgets, jupyterlab-pygments, jsonpointer, json5, idna, h11, fqdn, fastjsonschema, executing, defusedxml, debugpy, comm, charset_normalizer, certifi, babel, attrs, async-lru, asttokens, terminado, stack_data, rfc3987-syntax, rfc3339-validator, requests, referencing, python-dateutil, prompt_toolkit, matplotlib-inline, jupyter-core, jinja2, jedi, ipython-pygments-lexers, httpcore2, cffi, beautifulsoup4, anyio, jupyter-server-terminals, jupyter-client, jupyter-builder, jsonschema-specifications, ipython, httpx2, arrow, argon2-cffi-bindings, jsonschema, isoduration, ipywidgets, ipykernel, argon2-cffi, nbformat, jupyter-console, nbclient, jupyter-events, nbconvert, jupyter-server, notebook-shim, jupyterlab-server, jupyter-lsp, jupyterlab, notebook, jupyter
順序對不上的箭頭： []
一輪可以裝幾個： [52, 18, 8, 5, 3, 1, 1, 1, 3, 1, 1, 1] 共 12 輪
```

## 2. Ubuntu 最底層，互相依賴的兩個套件

`libc6` 和 `libgcc-s1` 單獨裝都不行，一起裝就可以。平常用 `apt` 會自動把兩個一起抓下來，所以看不到這兩個錯誤。這裡用 `dpkg` 一個一個裝：

```
docker run --rm -v "$PWD/互相依賴.sh:/run/互相依賴.sh:ro" ubuntu:26.04 bash /run/互相依賴.sh
```

```bash
# libc6 和 libgcc-s1 互相依賴，單獨裝、一起裝各會怎樣。在用完就丟的容器裡跑
. /etc/os-release; echo "== $PRETTY_NAME"
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq >/dev/null 2>&1
mkdir -p /d && cd /d
base=$(dpkg-query -W -f='${Package}\n' 'gcc-*-base' | head -1); more=$(dpkg-query -W -f='${Package}\n' libc-gconv-modules-extra 2>/dev/null)
apt-get download libc6 libgcc-s1 $base $more >/dev/null 2>&1; ls
for p in libc6 libgcc-s1 $more $base; do echo "$p 等：$(dpkg-deb -f ${p}_*.deb Pre-Depends) $(dpkg-deb -f ${p}_*.deb Depends)　裝好後要跑的設定：$(dpkg-deb --ctrl-tarfile ${p}_*.deb | tar t | grep postinst || echo 沒有)"; done
# 工具都在、但套件資料庫是空的系統：dpkg 會當成什麼都還沒裝
mk(){ mkdir -p $1; for x in bin sbin lib lib64 usr etc; do [ -e /$x ] && cp -a /$x $1/; done; mkdir -p $1/tmp $1/dev $1/var/log $1/var/lib/dpkg/{info,updates,triggers} $1/var/lib/{pam,systemd} $1/var/cache/debconf; cp -a /dev/null $1/dev/; cp -a /var/lib/dpkg/info/debconf* $1/var/lib/dpkg/info/ 2>/dev/null; : > $1/var/lib/dpkg/status; : > $1/var/lib/dpkg/available; }
try(){ echo; echo "-- $1"; mk /r; shift; dpkg --root=/r -i "$@" 2>&1 | grep -vE '^\(Reading|Selecting|debconf:|dpkg: warning|Preparing' ; echo "結果："; dpkg --root=/r -l 2>/dev/null | grep ^[iu]; rm -rf /r; }
try "只裝 libc6" libc6_*.deb ${more:+${more}_*.deb}
try "只裝 libgcc-s1" ${base}_*.deb libgcc-s1_*.deb
try "一起裝" ${base}_*.deb ${more:+${more}_*.deb} libc6_*.deb libgcc-s1_*.deb
try "一起裝，順序反過來寫" libgcc-s1_*.deb libc6_*.deb ${more:+${more}_*.deb} ${base}_*.deb
```

<details><summary>Ubuntu 26.04 的完整輸出</summary>

```text
== Ubuntu 26.04.1 LTS
gcc-16-base_16-20260322-1ubuntu1.1_arm64.deb
libc-gconv-modules-extra_2.43-2ubuntu2.9_arm64.deb
libc6_2.43-2ubuntu2.9_arm64.deb
libgcc-s1_16-20260322-1ubuntu1.1_arm64.deb
libc6 等： libgcc-s1, libc-gconv-modules-extra (= 2.43-2ubuntu2.9)　裝好後要跑的設定：./postinst
libgcc-s1 等： gcc-16-base (= 16-20260322-1ubuntu1.1), libc6 (>= 2.35)　裝好後要跑的設定：沒有
libc-gconv-modules-extra 等： 　裝好後要跑的設定：沒有
gcc-16-base 等： 　裝好後要跑的設定：沒有

-- 只裝 libc6
Unpacking libc6:arm64 (2.43-2ubuntu2.9) ...
Unpacking libc-gconv-modules-extra:arm64 (2.43-2ubuntu2.9) ...
dpkg: dependency problems prevent configuration of libc6:arm64:
 libc6:arm64 depends on libgcc-s1; however:
  Package libgcc-s1 is not installed.

dpkg: error processing package libc6:arm64 (--install):
 dependency problems - leaving unconfigured
Setting up libc-gconv-modules-extra:arm64 (2.43-2ubuntu2.9) ...
Errors were encountered while processing:
 libc6:arm64
結果：
ii  libc-gconv-modules-extra:arm64 2.43-2ubuntu2.9 arm64        GNU C Library: Non-essential gconv modules
iU  libc6:arm64                    2.43-2ubuntu2.9 arm64        GNU C Library: Shared libraries

-- 只裝 libgcc-s1
Unpacking gcc-16-base:arm64 (16-20260322-1ubuntu1.1) ...
Unpacking libgcc-s1:arm64 (16-20260322-1ubuntu1.1) ...
Setting up gcc-16-base:arm64 (16-20260322-1ubuntu1.1) ...
dpkg: dependency problems prevent configuration of libgcc-s1:arm64:
 libgcc-s1:arm64 depends on libc6 (>= 2.35); however:
  Package libc6 is not installed.

dpkg: error processing package libgcc-s1:arm64 (--install):
 dependency problems - leaving unconfigured
Errors were encountered while processing:
 libgcc-s1:arm64
結果：
ii  gcc-16-base:arm64 16-20260322-1ubuntu1.1 arm64        GCC, the GNU Compiler Collection (base package)
iU  libgcc-s1:arm64   16-20260322-1ubuntu1.1 arm64        GCC support library

-- 一起裝
Unpacking gcc-16-base:arm64 (16-20260322-1ubuntu1.1) ...
Unpacking libc-gconv-modules-extra:arm64 (2.43-2ubuntu2.9) ...
Unpacking libc6:arm64 (2.43-2ubuntu2.9) ...
Unpacking libgcc-s1:arm64 (16-20260322-1ubuntu1.1) ...
Setting up gcc-16-base:arm64 (16-20260322-1ubuntu1.1) ...
Setting up libc-gconv-modules-extra:arm64 (2.43-2ubuntu2.9) ...
Setting up libgcc-s1:arm64 (16-20260322-1ubuntu1.1) ...
Setting up libc6:arm64 (2.43-2ubuntu2.9) ...
結果：
ii  gcc-16-base:arm64              16-20260322-1ubuntu1.1 arm64        GCC, the GNU Compiler Collection (base package)
ii  libc-gconv-modules-extra:arm64 2.43-2ubuntu2.9        arm64        GNU C Library: Non-essential gconv modules
ii  libc6:arm64                    2.43-2ubuntu2.9        arm64        GNU C Library: Shared libraries
ii  libgcc-s1:arm64                16-20260322-1ubuntu1.1 arm64        GCC support library

-- 一起裝，順序反過來寫
Unpacking libgcc-s1:arm64 (16-20260322-1ubuntu1.1) ...
Unpacking libc6:arm64 (2.43-2ubuntu2.9) ...
Unpacking libc-gconv-modules-extra:arm64 (2.43-2ubuntu2.9) ...
Unpacking gcc-16-base:arm64 (16-20260322-1ubuntu1.1) ...
Setting up libc-gconv-modules-extra:arm64 (2.43-2ubuntu2.9) ...
Setting up gcc-16-base:arm64 (16-20260322-1ubuntu1.1) ...
Setting up libgcc-s1:arm64 (16-20260322-1ubuntu1.1) ...
Setting up libc6:arm64 (2.43-2ubuntu2.9) ...
結果：
ii  gcc-16-base:arm64              16-20260322-1ubuntu1.1 arm64        GCC, the GNU Compiler Collection (base package)
ii  libc-gconv-modules-extra:arm64 2.43-2ubuntu2.9        arm64        GNU C Library: Non-essential gconv modules
ii  libc6:arm64                    2.43-2ubuntu2.9        arm64        GNU C Library: Shared libraries
ii  libgcc-s1:arm64                16-20260322-1ubuntu1.1 arm64        GCC support library
```

</details>

Debian 13 也跑過，結果一樣。

## 3. 程式碼互相 import

貼到 [Go Playground](https://go.dev/play/) 就能跑。

互相 import：

```text
-- go.mod --
module play

go 1.24
-- main.go --
package main

import (
	"fmt"
	"play/order"
)

func main() { fmt.Println(order.Total(3)) }
-- order/order.go --
package order

import "play/user"

const Price = 100

func Total(n int) int { return n * Price * user.Discount() / 100 }
-- user/user.go --
package user

import "play/order"

func Discount() int { return 90 }
func Spent(n int) int { return n * order.Price }
```

```text
package play
	imports play/order from main.go
	imports play/user from order.go
	imports play/order from user.go: import cycle not allowed
```

把兩邊都要用的拆出來：

```text
-- go.mod --
module play

go 1.24
-- main.go --
package main

import (
	"fmt"
	"play/order"
	"play/user"
)

func main() { fmt.Println(order.Total(3), user.Spent(3)) }
-- price/price.go --
package price

const Price = 100
-- order/order.go --
package order

import (
	"play/price"
	"play/user"
)

func Total(n int) int { return n * price.Price * user.Discount() / 100 }
-- user/user.go --
package user

import "play/price"

func Discount() int { return 90 }
func Spent(n int) int { return n * price.Price }
```

```text
270 300
```
