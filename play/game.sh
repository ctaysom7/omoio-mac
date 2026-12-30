# SuDokuL (MIT, github.com/Mode8fx/SuDokuL) for the GameCube, put on a disc
# image with the loader Swiss (GPL) puts its own discs together with.
set -x
gh api repos/Mode8fx/SuDokuL/releases --jq '.[]|.tag_name as $t|.assets[]|[$t,.name,.browser_download_url]|@tsv' | tee assets.txt
url=$(grep -iE 'gamecube|[_ -]gc[._ -]|ngc' assets.txt | head -1 | awk -F'\t' '{print $3}')
curl -fsSL -o game.pack "$url"; mkdir -p gc; tar -xf game.pack -C gc || unzip -qo game.pack -d gc; find gc -type f | head -20
brew install -q cdrtools >/dev/null 2>&1 || brew install -q xorriso >/dev/null 2>&1
curl -fsSL -O https://raw.githubusercontent.com/emukidid/swiss-gc/master/buildtools/iso/eltorito-u.hdr
python3 - <<'P'
b=bytearray(open('eltorito-u.hdr','rb').read())
print(bytes(b[:0x60]))
t=b'SuDokuL'; b[:6]=b'GSDE01'; b[0x20:0x60]=t.ljust(64,b'\0')
open('hdr','wb').write(b)
P
mkdir -p disc; cp "$(find gc -iname '*.dol' | head -1)" disc/boot.dol
mk=$(command -v mkisofs || command -v xorrisofs)
"$mk" -R -J -G hdr -no-emul-boot -eltorito-platform PPC -b boot.dol -o SuDokuL.iso disc
