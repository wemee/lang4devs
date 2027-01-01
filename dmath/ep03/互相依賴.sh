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
