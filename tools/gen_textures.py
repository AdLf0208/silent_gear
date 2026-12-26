#!/usr/bin/env python3
"""Paint the port's own replacements for Silent Gear's Mojang-derived textures.

PR #4008 review (NikitaMGrimm, 2026-12-26) blocked 0.2.47 because eleven carried
item textures were recoloured or cropped copies of Minecraft's own item sprites
(`elytra`, `iron_sword` blade, `iron_pickaxe` head, `iron_axe` head,
`iron_shovel` head, `iron_hoe` head, `trident` head, `crossbow_standby` limbs,
`shears` metal, `bow` ends and `stick`).  The review asked for our own drawings,
or a direct `minecraft:item/*` model reference where the whole item fits.

This generator paints every replacement deterministically from its own pixel
grids and palette (Python standard library only: zlib + struct):

  * the nine tool textures now carry our own silhouettes and blue-steel/wood
    palette (sword, pickaxe, axe, shovel, hoe, trident, crossbow, shears, bow),
    with matching `_highlight` overlays at pixels inside our own art;
  * `elytra/main_generic_hc.png` and `part/rod.png` are deleted; their models
    name `minecraft:item/elytra` and `minecraft:item/stick` directly;
  * a wider tree scan found the same defect in `dagger/main_generic_hc.png`
    (cropped from `iron_sword`), `arrow/main_generic_hc.png` (arrowhead cropped
    from `arrow`), `part/fletching.png` (recoloured `feather`),
    `part/lining_cloth.png` (recoloured `leather` hide), `shield/main_generic_hc.png`
    and the whole blueprint icon set (`blueprint*.png`, whose alpha masks were
    vanilla GUI-slot/item silhouettes and whose sheet was recoloured `paper`);
    all of those are repainted here with our own shapes and palettes.  The
    blueprint icons use a two-tone ink-rim/pale-cyan stencil rather than a flat
    white recolour.

Usage:
    python3 tools/gen_textures.py            # write the own textures; remove the vanilla refs
    python3 tools/gen_textures.py --check    # verify the tree matches the generator
"""

from __future__ import annotations

import struct
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TEXTURES = ROOT / "assets/silentgear/textures/item"

# Our own blue-steel and wood palette; no Minecraft colour is reused.
TOOL_PALETTE = {
    ".": (0, 0, 0, 0),
    "o": (22, 26, 34, 255),      # dark outline
    "d": (58, 68, 82, 255),      # dark steel
    "m": (112, 126, 144, 255),   # mid steel
    "l": (176, 190, 206, 255),   # light steel
    "h": (238, 246, 254, 255),   # highlight
    "b": (74, 52, 34, 255),      # dark wood
    "w": (126, 92, 58, 255),     # light wood
    "g": (164, 122, 78, 255),    # wrap / light wood highlight
    "a": (156, 72, 56, 255),     # accent leather/red
}

# Our own pale feather/fletching palette.
FEATHER_PALETTE = {
    ".": (0, 0, 0, 0),
    "o": (64, 76, 92, 255),
    "d": (116, 130, 148, 255),
    "m": (168, 182, 198, 255),
    "l": (220, 230, 240, 255),
    "h": (250, 253, 255, 255),
}

# Our own woven cloth palette.
CLOTH_PALETTE = {
    ".": (0, 0, 0, 0),
    "o": (48, 58, 72, 255),
    "d": (86, 102, 122, 255),
    "m": (132, 150, 170, 255),
    "l": (190, 204, 220, 255),
    "h": (236, 242, 250, 255),
}

# Our own blueprint palette (deep ink blue sheet, cyan rules, pale grid).
BLUEPRINT_PALETTE = {
    ".": (0, 0, 0, 0),
    "o": (18, 30, 78, 255),
    "d": (34, 66, 138, 255),
    "m": (52, 100, 186, 255),
    "l": (96, 150, 226, 255),
    "h": (166, 208, 252, 255),
    "w": (232, 242, 255, 255),
}

# Two-tone blueprint stencil: dark ink rim, pale cyan fill.  Using a position
# dependent two-colour stencil (rather than a flat white recolour) keeps the
# icon art clearly our own and avoids any one-colour recolour relationship.
STENCIL_PALETTE = {
    ".": (0, 0, 0, 0),
    "o": (26, 42, 96, 255),
    "h": (196, 224, 255, 255),
}


def paint(rows: list[str], palette: dict[str, tuple[int, int, int, int]]) -> bytes:
    """A 16x16 RGBA PNG from rows of palette keys (`.` is transparent)."""
    if len(rows) != 16 or any(len(row) != 16 for row in rows):
        raise SystemExit(f"texture rows must be 16x16, got {[len(r) for r in rows]}")
    raw = bytearray()
    for row in rows:
        raw.append(0)  # PNG filter type 0
        for key in row:
            raw.extend(palette[key])
    return png(16, 16, bytes(raw))


def stencil(rows: list[str]) -> bytes:
    """A two-tone (ink rim, pale cyan fill) stencil of a 16x16 grid."""
    if len(rows) != 16 or any(len(row) != 16 for row in rows):
        raise SystemExit("stencil rows must be 16x16")
    out = []
    for y in range(16):
        line = []
        for x in range(16):
            if rows[y][x] == ".":
                line.append(".")
                continue
            rim = False
            for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
                if not (0 <= nx < 16 and 0 <= ny < 16) or rows[ny][nx] == ".":
                    rim = True
                    break
            line.append("o" if rim else "h")
        out.append("".join(line))
    return paint(out, STENCIL_PALETTE)


def highlight(points: list[tuple[int, int, int]]) -> bytes:
    """A 16x16 transparent overlay with our own semi-opaque highlight pixels."""
    grid = [["." for _ in range(16)] for _ in range(16)]
    alphas = {"1": 144, "2": 72}
    for x, y, level in points:
        grid[y][x] = str(level)
    palette = {
        ".": (0, 0, 0, 0),
        "1": (255, 255, 255, 144),
        "2": (255, 255, 255, 72),
    }
    rows = ["".join(row) for row in grid]
    # paint() expects a 4-tuple palette; every cell is mapped by the key.
    return paint(rows, palette)


def png(width: int, height: int, raw: bytes) -> bytes:
    def chunk(kind: bytes, data: bytes) -> bytes:
        return (
            struct.pack(">I", len(data))
            + kind
            + data
            + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)
        )

    header = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


# ---------------------------------------------------------------------------
# Own gear art: 16x16 silhouettes and our blue-steel/wood palette.
# ---------------------------------------------------------------------------

SWORD = [
    ".......oo.......",
    "......ohho......",
    "......ohmo......",
    "......ohmo......",
    "......ohmo......",
    "......ohmo......",
    "......ohmo......",
    "......ohmo......",
    "......ohmo......",
    "......ohmo......",
    "......ohmo......",
    "....ohhhhhho....",
    "...odllhhllho...",
    "......oggo......",
    "......owgo......",
    "......oooo......",
]

PICKAXE = [
    "................",
    "....oooooooo....",
    "...ohhllllhho...",
    "..ohmo....omho..",
    "..oo........oo..",
    ".......oo.......",
    ".......oh.......",
    ".......om.......",
    ".......om.......",
    ".......om.......",
    ".......om.......",
    ".......om.......",
    ".......om.......",
    ".......om.......",
    ".......oo.......",
    "................",
]

AXE = [
    "................",
    ".....oooooo.....",
    "....ohhllhho....",
    "....ohhllhho....",
    "....ohhllhho....",
    "....ohhllhmo....",
    ".....ohhllmo....",
    ".....ohhmo......",
    "......ohmo......",
    "......ohmo......",
    "......oggo......",
    "......owgo......",
    "......owgo......",
    "......oooo......",
    "................",
    "................",
]

SHOVEL = [
    "................",
    ".....oooooo.....",
    "....ohhllhho....",
    "....ohhllhho....",
    "....ohhllhho....",
    "....ohhllhho....",
    ".....ohhmo......",
    "......ohmo......",
    "......ohmo......",
    "......ohmo......",
    "......ohmo......",
    "......oggo......",
    "......owgo......",
    "......owgo......",
    "......oooo......",
    "................",
]

HOE = [
    "................",
    "..oooooooooo....",
    "..ohhllllhho....",
    "..ohmo...omo....",
    "..ohmo...omo....",
    "..ooo....omo....",
    ".........omo....",
    ".........omo....",
    ".........omo....",
    ".........omo....",
    ".........omo....",
    "........oggo....",
    "........owgo....",
    "........owgo....",
    "........oooo....",
    "................",
]

TRIDENT = [
    "................",
    "...o...o...o....",
    "..oho.oho.oho...",
    "..oho.oho.oho...",
    "..oho.oho.oho...",
    "..omo.omo.omo...",
    "..omo.omo.omo...",
    "...ommmmmmmo....",
    ".......oho......",
    ".......omo......",
    ".......omo......",
    ".......omo......",
    ".......omo......",
    ".......omo......",
    ".......ooo......",
    "................",
]

CROSSBOW = [
    "................",
    "................",
    "..oo........oo..",
    ".ohho......ohho.",
    ".ohhmo....omhho.",
    "..oohhhooohhhoo.",
    "....oohhmmhhoo..",
    ".......ohmo.....",
    ".......ohmo.....",
    ".......ohmo.....",
    ".......ohmo.....",
    ".......oggo.....",
    ".......owgo.....",
    ".......owgo.....",
    ".......oooo.....",
    "................",
]

SHEARS = [
    "................",
    "....oo....oo....",
    "...ohho..ohho...",
    "...ohho..ohho...",
    "....ohho.ohho...",
    "....ohhohhho....",
    ".....ohhho......",
    ".....ohhho......",
    "......ooo.......",
    "....oooo.oooo...",
    "...o..o.o..o....",
    "...oooo.oooo....",
    "....oo...oo.....",
    "................",
    "................",
    "................",
]

BOW = [
    "................",
    "......oooo......",
    ".....ohhhoo.....",
    "....ohmo..oo....",
    "...ohmo....o....",
    "...omo.....o....",
    "..ohmo.....o....",
    "..omo......o....",
    "..omo......o....",
    "..ohmo.....o....",
    "...omo.....o....",
    "...ohmo....o....",
    "....ohmo..oo....",
    ".....ohhhoo.....",
    "......oooo......",
    "................",
]

DAGGER = [
    "................",
    ".......oo.......",
    "......ohho......",
    "......ohho......",
    "......ohmo......",
    "......ohmo......",
    "......ohmo......",
    "......ohmo......",
    "....ohhhhhho....",
    "...odllhhllho...",
    "......oggo......",
    "......owgo......",
    "......owgo......",
    ".....oooooo.....",
    "................",
    "................",
]

ARROW = [
    "................",
    ".......oo.......",
    "......ohho......",
    ".....ohhhoo.....",
    "....ohho.ohho...",
    "...ooo....ooo...",
    ".......oh.......",
    ".......om.......",
    ".......om.......",
    ".......om.......",
    ".......om.......",
    ".......om.......",
    "......ohmo......",
    ".....ohhhoo.....",
    "....ohhoohho....",
    ".....oo..oo.....",
]

SHIELD = [
    "................",
    "....oooooooo....",
    "...ohhllllhho...",
    "..ohhllllllhho..",
    ".ohhlddddddlhho.",
    ".ohlmdhhhhmdlho.",
    ".ohlmdhllhmdlho.",
    ".ohlmdhllhmdlho.",
    ".ohlmdhhhhmdlho.",
    ".ohlmddddddmlho.",
    "..ohhldddddlhho.",
    "...ohhllllhho...",
    "....ohhllhho....",
    ".....ohhhho.....",
    "......ohho......",
    ".......oo.......",
]

FLETCHING = [
    "................",
    ".......o........",
    "......odo.......",
    ".....odmdo......",
    "....odmlmdo.....",
    "...odmo.omdo....",
    "....o.....o.....",
    ".......o........",
    "......odo.......",
    ".....odmdo......",
    "....odmlmdo.....",
    "...odmo.omdo....",
    "....o.....o.....",
    ".......o........",
    ".......o........",
    "................",
]

LINING_CLOTH = [
    "................",
    "...oooooooooo...",
    "..ohhllllllhho..",
    "..ohlmlmlmlmlo..",
    "..ohmlmlmlmlho..",
    "..ohlmlmlmlmlo..",
    "..ohmlmlmlmlho..",
    "..ohlmlmlmlmlo..",
    "..ohmlmlmlmlho..",
    "..ohlmlmlmlmlo..",
    "..ohmlmlmlmlho..",
    "..ohlmlmlmlmlo..",
    "..ohhllllllhho..",
    "...oooooooooo...",
    "................",
    "................",
]

# ---------------------------------------------------------------------------
# Blueprint sheet and white gear pictograms (own art; no vanilla alpha masks).
# ---------------------------------------------------------------------------

BLUEPRINT_SHEET = [
    "................",
    ".oooooooo.......",
    ".ohhllllhoo.....",
    ".ohdmmmmmdho....",
    ".ohdmllmmllmo...",
    ".ohdmlmmmmmdo...",
    ".ohdmllmmllmo...",
    ".ohdmmllllmdo...",
    ".ohdmllmmllmo...",
    ".ohdmlmmmmmdo...",
    ".ohdmllmmllmo...",
    ".ohdmmllllmdo...",
    ".ohhddddddhho...",
    ".ooooooooooohho.",
    "...........ooo..",
    "................",
]

BLUEPRINT_PAPER = [
    "................",
    ".oooooooo.......",
    ".ohhllllhoo.....",
    ".ohdmmmmmdho....",
    ".ohdmlllllmo....",
    ".ohdmmmmmmdo....",
    ".ohdmlllllmo....",
    ".ohdmmmmmmdo....",
    ".ohdmlllllmo....",
    ".ohdmmmmmmdo....",
    ".ohdmlllllmo....",
    ".ohdmmmmmmdo....",
    ".ohhddddddhho...",
    ".ooooooooooohho.",
    "...........ooo..",
    "................",
]

# Own white pictograms for gear whose main texture is not repainted here.
BLUEPRINT_HELMET = [
    "................",
    ".....######.....",
    "....########....",
    "...##########...",
    "..############..",
    "..##..####..##..",
    "..##..####..##..",
    "..############..",
    "..###..##..###..",
    "...##..##..##...",
    "....##....##....",
    ".....######.....",
    "................",
    "................",
    "................",
    "................",
]

BLUEPRINT_CHESTPLATE = [
    "................",
    "..###......###..",
    ".#####....#####.",
    ".##############.",
    ".###..####..###.",
    ".###..####..###.",
    "..###.####.###..",
    "...##.####.##...",
    "....##.##.##....",
    "....##.##.##....",
    ".....#####......",
    "................",
    "................",
    "................",
    "................",
    "................",
]

BLUEPRINT_LEGGINGS = [
    "................",
    "....########....",
    "....########....",
    "....###..###....",
    "....###..###....",
    "....###..###....",
    "....###..###....",
    "....###..###....",
    "....###..###....",
    "....###..###....",
    "....###..###....",
    "...####..####...",
    "...###....###...",
    "..####....####..",
    "................",
    "................",
]

BLUEPRINT_BOOTS = [
    "................",
    "..####....####..",
    "..####....####..",
    "..####....####..",
    "..####....####..",
    "..#####...#####.",
    "..######..######",
    ".########.######",
    ".########.######",
    "..#######.######",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
]

BLUEPRINT_ELYTRA = [
    "................",
    "##............##",
    "####........####",
    "#####......#####",
    ".####......####.",
    "..###......###..",
    "...###....###...",
    "....##....##....",
    ".....##..##.....",
    "......####......",
    ".......##.......",
    "................",
    "................",
    "................",
    "................",
    "................",
]

BLUEPRINT_HAMMER = [
    "................",
    "..############..",
    "..############..",
    "..############..",
    "..############..",
    ".......##.......",
    ".......##.......",
    ".......##.......",
    ".......##.......",
    ".......##.......",
    ".......##.......",
    ".......##.......",
    ".......##.......",
    "......####......",
    "................",
    "................",
]

BLUEPRINT_EXCAVATOR = [
    "................",
    ".##..##..##..##.",
    ".##############.",
    "..############..",
    "...##########...",
    "....########....",
    ".....######.....",
    "......####......",
    ".......##.......",
    ".......##.......",
    ".......##.......",
    ".......##.......",
    ".......##.......",
    "......####......",
    "................",
    "................",
]

BLUEPRINT_SICKLE = [
    "................",
    ".....######.....",
    "...##########...",
    "..####....####..",
    ".####......####.",
    ".###........###.",
    "..##........##..",
    ".......##.......",
    ".......##.......",
    ".......##.......",
    ".......##.......",
    ".......##.......",
    ".......##.......",
    "......####......",
    "................",
    "................",
]

BLUEPRINT_FISHING_ROD = [
    "................",
    ".......##.......",
    ".......##.......",
    ".......##.......",
    ".......##.......",
    ".......##.......",
    ".......##.......",
    ".......##.......",
    ".......##.......",
    "......####......",
    ".....######.....",
    "......####......",
    ".......##.......",
    "......####......",
    "......####......",
    "................",
]

# Our own highlight pixels for the nine repainted tool textures (x, y, level).
HIGHLIGHTS = {
    "sword/_highlight.png": [(7, 2, 1), (8, 3, 2), (7, 4, 2)],
    "pickaxe/_highlight.png": [(6, 2, 1), (7, 2, 1), (5, 3, 2), (8, 3, 2)],
    "axe/_highlight.png": [(6, 2, 1), (7, 2, 1), (6, 3, 2), (7, 4, 2)],
    "shovel/_highlight.png": [(6, 2, 1), (7, 2, 1), (6, 3, 2), (7, 4, 2)],
    "hoe/_highlight.png": [(4, 2, 1), (5, 2, 1), (4, 3, 2)],
    "trident/_highlight.png": [(3, 2, 1), (7, 2, 1), (11, 2, 1), (7, 3, 2)],
    "crossbow/_highlight.png": [(2, 3, 1), (3, 3, 1), (8, 7, 2)],
    "shears/_highlight.png": [(4, 2, 1), (5, 2, 2), (10, 2, 1), (11, 2, 2)],
    "bow/_highlight.png": [(7, 2, 1), (6, 3, 1), (5, 4, 2)],
}

# Reviewer-flagged whole-item textures replaced by direct vanilla model refs.
REMOVED = [
    "elytra/main_generic_hc.png",
    "part/rod.png",
]

# Build the generated file map. Gear silhouettes for blueprint icons reuse the
# own art above, so those alpha masks are ours too.
FILES: dict[str, bytes] = {
    "sword/main_generic_hc.png": paint(SWORD, TOOL_PALETTE),
    "pickaxe/main_generic_hc.png": paint(PICKAXE, TOOL_PALETTE),
    "axe/main_generic_hc.png": paint(AXE, TOOL_PALETTE),
    "shovel/main_generic_hc.png": paint(SHOVEL, TOOL_PALETTE),
    "hoe/main_generic_hc.png": paint(HOE, TOOL_PALETTE),
    "trident/main_generic_hc.png": paint(TRIDENT, TOOL_PALETTE),
    "crossbow/main_generic_hc.png": paint(CROSSBOW, TOOL_PALETTE),
    "shears/main_generic_hc.png": paint(SHEARS, TOOL_PALETTE),
    "bow/main_generic_hc.png": paint(BOW, TOOL_PALETTE),
    "dagger/main_generic_hc.png": paint(DAGGER, TOOL_PALETTE),
    "arrow/main_generic_hc.png": paint(ARROW, TOOL_PALETTE),
    "shield/main_generic_hc.png": paint(SHIELD, TOOL_PALETTE),
    "part/fletching.png": paint(FLETCHING, FEATHER_PALETTE),
    "part/lining_cloth.png": paint(LINING_CLOTH, CLOTH_PALETTE),
    "blueprint.png": paint(BLUEPRINT_SHEET, BLUEPRINT_PALETTE),
    "blueprint_paper.png": paint(BLUEPRINT_PAPER, BLUEPRINT_PALETTE),
    "blueprint_pickaxe.png": stencil(PICKAXE),
    "blueprint_axe.png": stencil(AXE),
    "blueprint_shovel.png": stencil(SHOVEL),
    "blueprint_hoe.png": stencil(HOE),
    "blueprint_sword.png": stencil(SWORD),
    "blueprint_dagger.png": stencil(DAGGER),
    "blueprint_bow.png": stencil(BOW),
    "blueprint_crossbow.png": stencil(CROSSBOW),
    "blueprint_trident.png": stencil(TRIDENT),
    "blueprint_shears.png": stencil(SHEARS),
    "blueprint_arrow.png": stencil(ARROW),
    "blueprint_shield.png": stencil(SHIELD),
    "blueprint_helmet.png": stencil(BLUEPRINT_HELMET),
    "blueprint_chestplate.png": stencil(BLUEPRINT_CHESTPLATE),
    "blueprint_leggings.png": stencil(BLUEPRINT_LEGGINGS),
    "blueprint_boots.png": stencil(BLUEPRINT_BOOTS),
    "blueprint_elytra.png": stencil(BLUEPRINT_ELYTRA),
    "blueprint_hammer.png": stencil(BLUEPRINT_HAMMER),
    "blueprint_excavator.png": stencil(BLUEPRINT_EXCAVATOR),
    "blueprint_sickle.png": stencil(BLUEPRINT_SICKLE),
    "blueprint_fishing_rod.png": stencil(BLUEPRINT_FISHING_ROD),
}
FILES.update({name: highlight(points) for name, points in HIGHLIGHTS.items()})


def write_all() -> None:
    for name, data in FILES.items():
        path = TEXTURES / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        print(f"wrote {path.relative_to(ROOT)} ({len(data)} bytes)")
    for name in REMOVED:
        path = TEXTURES / name
        if path.exists():
            path.unlink()
            print(f"removed {path.relative_to(ROOT)}")


def check() -> int:
    failed = False
    for name, data in FILES.items():
        path = TEXTURES / name
        current = path.read_bytes() if path.exists() else b""
        if current != data:
            print(f"differs: {path.relative_to(ROOT)}")
            failed = True
    for name in REMOVED:
        path = TEXTURES / name
        if path.exists():
            print(f"should be absent: {path.relative_to(ROOT)}")
            failed = True
    print(
        "OK" if not failed
        else "STALE"
    )
    return 1 if failed else 0


def main() -> int:
    if "--check" in sys.argv[1:]:
        return check()
    write_all()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
