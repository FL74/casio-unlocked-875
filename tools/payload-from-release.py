"""Rebuilds payload/ from a released casio-unlocked binary, for a local build without ref/.

    python3 -I tools/payload-from-release.py casio-unlocked-linux-x86_64/casio-unlocked

The binary carries every payload file as a zstd frame plus its own SHA256SUMS and SIZES. Each frame is kept only
if its unpacked SHA-256 is in that list, so nothing unchecked gets in; the app checks them again when it runs.
Then it adds what tools/pack-payload.sh adds for model 875 on 02.20 (the model ID patch and the two derived
images' SHA-256), from the 876 images it just checked. Needs zstd. payload/ stays out of git (.gitignore).
"""
import hashlib, os, re, struct, subprocess, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "payload")
ID_AT, ID_875 = 0xB5FE80, b"875\x00\x00U"
PATCH_875 = b"CUP1" + struct.pack(">II", ID_AT, len(ID_875)) + ID_875


def die(msg):
    sys.exit("payload-from-release: " + msg)


def frame_end(d, p):
    """End of the zstd frame at p (RFC 8878 header and block headers), or None if it isn't one."""
    try:
        q, fhd = p + 5, d[p + 4]
        if fhd & 8:
            return None
        single = (fhd >> 5) & 1
        q += (0 if single else 1) + [0, 1, 2, 4][fhd & 3] + [single, 2, 4, 8][fhd >> 6]
        while True:
            bh = int.from_bytes(d[q:q + 3], "little")
            q += 3
            if (bh >> 1) & 3 == 3 or bh >> 3 > 1 << 17:
                return None
            q += 1 if (bh >> 1) & 3 == 1 else bh >> 3
            if q > len(d):
                return None
            if bh & 1:
                return q + (4 if fhd & 4 else 0)
    except IndexError:
        return None


def unzstd(b):
    r = subprocess.run(["zstd", "-q", "-d", "--long=27", "-c"], input=b, capture_output=True)
    return r.stdout if r.returncode == 0 else None


def apply_patch(img, p):
    img, r = bytearray(img), p[4:]
    assert p[:4] == b"CUP1"
    while r:
        off, n = struct.unpack(">II", r[:8])
        img[off:off + n] = r[8:8 + n]
        r = r[8 + n:]
    return bytes(img)


def main():
    if len(sys.argv) != 2:
        die("usage: python3 -I tools/payload-from-release.py RELEASE_BINARY")
    if os.path.exists(os.path.join(OUT, "SHA256SUMS")) and os.path.getsize(os.path.join(OUT, "SHA256SUMS")) > 0:
        die("payload/ is already there; move it away first")
    data = open(sys.argv[1], "rb").read()
    sums_m = re.search(rb"(?:[0-9a-f]{64}  [A-Za-z0-9._-]+\n){5,}", data)
    sizes_m = re.search(rb"(?:[0-9]{1,9}  [A-Za-z0-9._-]+\n){5,}", data)
    # CGOS.info, "<commit> <date>\n": only shown on screen. Strings sit back to back, so take the first one.
    info_m = re.search(rb"([0-9a-f]{7,40} \d{4}-\d{2}-\d{2}\n)", data)
    if not (sums_m and sizes_m and info_m):
        die("no SHA256SUMS / SIZES / CGOS.info in that file: not a casio-unlocked build?")
    sums_txt, sizes_txt = sums_m.group(0).decode(), sizes_m.group(0).decode()
    want = {}
    for line in sums_txt.splitlines():
        h, n = line.split("  ")
        want[n] = h
    names = re.findall(r'zst!\("([^"]+)"\)', open(os.path.join(ROOT, "src", "payload.rs")).read())
    by_hash = {}
    for n, h in want.items():
        by_hash.setdefault(h, []).append(n)

    os.makedirs(OUT, exist_ok=True)
    got, raw = {}, {}
    for m in re.finditer(re.escape(b"\x28\xb5\x2f\xfd"), data):
        e = frame_end(data, m.start())
        out = unzstd(data[m.start():e]) if e else None
        if out is None:
            continue
        for n in by_hash.get(hashlib.sha256(out).hexdigest(), []):
            got[n], raw[n] = data[m.start():e], out
    new = "os-2.20-cu-875.bin.patch"
    missing = [n for n in names if n not in got and n != new]
    if missing:
        die("not found in the binary: " + ", ".join(missing))

    # The 876 images, checked against the release's own list, then the 875-on-02.20 ones made from them.
    sizes = dict(reversed(l.split("  ")) for l in sizes_txt.splitlines())
    cu876 = raw["os-pair.bin"][:int(sizes["os-2.20-cu-876.bin"])]
    st876 = apply_patch(cu876, raw["os-2.20-stock-876.bin.patch"])
    for n, img in (("os-2.20-cu-876.bin", cu876), ("os-2.20-stock-876.bin", st876)):
        if hashlib.sha256(img).hexdigest() != want[n]:
            die(n + " doesn't match the release's SHA-256")
    cu875, st875 = apply_patch(cu876, PATCH_875), apply_patch(st876, PATCH_875)
    if apply_patch(cu875, raw["os-2.20-stock-876.bin.patch"]) != st875:
        die("the stock patch touches the model ID; not making the 875 02.20 images")
    r = subprocess.run(["zstd", "-q", "-19", "-c"], input=PATCH_875, capture_output=True, check=True)
    got[new] = r.stdout

    for n in names:
        with open(os.path.join(OUT, n + ".zst"), "wb") as f:
            f.write(got[n])
    with open(os.path.join(OUT, "SHA256SUMS"), "w") as f:
        f.write(sums_txt)
        f.write("%s  %s\n" % (hashlib.sha256(PATCH_875).hexdigest(), new))
        f.write("%s  os-2.20-cu-875.bin\n" % hashlib.sha256(cu875).hexdigest())
        f.write("%s  os-2.20-stock-875.bin\n" % hashlib.sha256(st875).hexdigest())
    with open(os.path.join(OUT, "SIZES"), "w") as f:
        f.write(sizes_txt)
        f.write("%d  %s\n" % (len(PATCH_875), new))
    with open(os.path.join(OUT, "CGOS.info"), "w") as f:
        f.write(info_m.group(1).decode())
    print("payload/: %d files from %s, all SHA-256 checked, + %s" % (len(names) - 1, sys.argv[1], new))


main()
