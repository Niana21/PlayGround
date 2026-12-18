#!/usr/bin/env python3
"""Build original province-aware cave enemy skins from our own v0.52 sprites.

The six skins share authored anatomy and animation timing, but each province has
its own material palette and restrained surface marks. Alpha masks are copied
byte-for-byte: art never changes actor collision or hitboxes.
"""
from pathlib import Path
import hashlib
import json
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets" / "cave"
SOURCE = ASSETS / "enemies52.rgba"
OUTPUT = ASSETS / "enemies80.rgba"
PREVIEW = ASSETS / "enemies80-preview.png"
MANIFEST = ASSETS / "art80-manifest.json"

W = H = 24
KINDS = 5
FRAMES = 6
PROVINCES = [
    ("Timber", 0, [(23, 35, 29), (48, 69, 49), (83, 112, 69), (139, 158, 101), (205, 194, 139)], (151, 185, 112)),
    ("Shale", 0, [(27, 34, 43), (58, 72, 83), (98, 116, 126), (151, 157, 151), (207, 192, 160)], (191, 184, 155)),
    ("Karst", 1, [(20, 39, 49), (43, 82, 96), (75, 127, 139), (137, 179, 171), (211, 226, 203)], (176, 220, 213)),
    ("Mycelium", 1, [(37, 28, 47), (72, 49, 79), (119, 77, 117), (172, 119, 158), (222, 194, 207)], (196, 155, 213)),
    ("Basalt", 2, [(31, 29, 37), (69, 48, 53), (116, 68, 61), (177, 105, 69), (231, 173, 101)], (235, 137, 74)),
    ("Oil", 2, [(25, 34, 39), (48, 68, 70), (78, 105, 97), (133, 151, 112), (199, 186, 128)], (151, 184, 139)),
]

def main():
    source = SOURCE.read_bytes()
    expected = 3 * KINDS * FRAMES * W * H * 4
    if len(source) != expected:
        raise SystemExit(f"bad source length: {len(source)} != {expected}")

    output = bytearray()
    preview = Image.new("RGBA", (W * 6, H * (len(PROVINCES) * KINDS)))
    source_frames = []
    for i in range(3 * KINDS * FRAMES):
        start = i * W * H * 4
        source_frames.append(Image.frombytes("RGBA", (W, H), source[start:start + W * H * 4]))

    for province_index, (name, source_biome, ramp, accent) in enumerate(PROVINCES):
        for kind in range(KINDS):
            for frame in range(FRAMES):
                src_index = (source_biome * KINDS + kind) * FRAMES + frame
                src = source_frames[src_index]
                pixels = src.load()
                dst = Image.new("RGBA", (W, H))
                out = dst.load()
                for y in range(H):
                    for x in range(W):
                        r, g, b, a = pixels[x, y]
                        if a == 0:
                            out[x, y] = (0, 0, 0, 0)
                            continue
                        lum = (r * 3 + g * 6 + b) // 10
                        level = 0 if lum < 36 else 1 if lum < 76 else 2 if lum < 126 else 3 if lum < 181 else 4
                        color = ramp[level]
                        neighbours = sum(
                            1 for dy in (-1, 0, 1) for dx in (-1, 0, 1)
                            if (dx or dy) and 0 <= x + dx < W and 0 <= y + dy < H
                            and pixels[x + dx, y + dy][3] > 0
                        )
                        interior = neighbours >= 5
                        mark = False
                        if interior:
                            if province_index == 0:       # Timber: moss / living grain
                                mark = y >= 7 and (x * 7 + y * 11 + kind * 3 + frame) % 29 == 0
                            elif province_index == 1:     # Shale: thin fractured facets
                                mark = 5 <= y <= 18 and (x * 5 + y * 3 + kind * 7 + frame * 2) % 31 == 0
                            elif province_index == 2:     # Karst: calcite / water glints
                                mark = y < 16 and (x * 11 + y * 3 + kind + frame * 5) % 37 == 0
                            elif province_index == 3:     # Mycelium: small spore inclusions
                                mark = (x * 3 + y * 7 + kind * 5 + frame) % 23 == 0
                            elif province_index == 4:     # Basalt: ember seams
                                mark = (x * 13 + y * 5 + kind * 2 + frame * 3) % 29 == 0
                            else:                         # Oil: muted iridescent flecks
                                mark = (x * 5 + y * 11 + kind * 7 + frame) % 31 == 0
                        if mark:
                            color = accent
                        out[x, y] = (*color, a)
                output.extend(dst.tobytes())
                preview.paste(dst, ((frame % 6) * W, (province_index * KINDS + kind) * H))
    OUTPUT.write_bytes(output)
    preview = preview.resize((preview.width * 2, preview.height * 2), Image.Resampling.NEAREST)
    preview.save(PREVIEW)
    manifest = {
        "version": "0.80.0",
        "source": "enemies52.rgba",
        "source_sha256": hashlib.sha256(source).hexdigest(),
        "file": OUTPUT.name,
        "preview": PREVIEW.name,
        "frames": len(PROVINCES) * KINDS * FRAMES,
        "frame_size": [W, H],
        "layout": "province-major, enemy-kind, animation-frame",
        "provinces": [p[0] for p in PROVINCES],
        "enemy_kinds": ["burrow-bat", "armoured-marksman", "spore-bell", "bronze-moth", "mineral-sentinel"],
        "sha256": hashlib.sha256(output).hexdigest(),
        "alpha_masks": "copied from source frames exactly; binary alpha",
        "collision_changed": False,
        "origin": "original Emberfield sprite family, recoloured and surface-detailed; no Noita/reference pixels imported",
    }
    MANIFEST.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n")
    print(f"PASS: {len(PROVINCES)} provinces x {KINDS} enemy roles x {FRAMES} frames; alpha masks preserved")

if __name__ == "__main__":
    main()
