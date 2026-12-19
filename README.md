# Silent Gear → Horizon

Silent Gear **4.2.1.1** (`silent-gear-1.21.1-neoforge-4.2.1.1.jar`, MIT) ported to Horizon as **one
flat SDK package** (`api = "0.2"`): `horizon-mod.toml` + `Cargo.toml` + `src/` beside the carried
`assets/` and `data/`, built by `cargo horizon-mod build` against the pinned SDK. The retired
`.hnmod` container and its embedded content (the AE2 `content_root` write-out) are gone: one
`.hmod` carries the items **and** the behaviour, so one install is enough.

**Slice 1:** one `silentgear:pickaxe`, assembled by `/silentgear assemble pickaxe iron wood` from
the carried blueprint, pickaxe head and rod. The pure runtime folds Silent Gear's material
properties (weighted AVERAGE, MAX, MULTIPLY_BASE, MULTIPLY_TOTAL, ADD) into the stat block (250
durability, 6.0 mining speed, 14 enchantability, iron tier for iron head + wood rod) and stores it
in the stack's `silentgear:gear` component; `/silentgear stats` and the item's tooltip read it back.

**Per-stack tool stats (0.2.2).** At pin `11cd443` the folded block drives mining per stack: the
stamped `player_break_speed` hook rescales destroy speed by the gear component's harvest speed
over the item's 6.0, and assembly writes the stack's vanilla `minecraft:tool`/`minecraft:max_damage`
patch (tier correct-for-drops rules, wear 1, folded durability) — the reads the engine makes
before the item's iron-template defaults. A diamond head + wood rod therefore breaks stone at
speed 8 with 1561 max damage. Enchantment value stays the item's 14. A wrong part, a missing
part, an unknown material or another gear type is refused.

**Traits (0.2.23–0.2.36).** Material traits are carried, aggregated by level and condition-filtered
(the harvest-speed, break-speed, wear, XP and self-repair families are landed; armour-set wielder
effects too, refreshed once per second on the level clock). The `item_magnet` family pulls dropped
items while a magnet-carrying gear is equipped: range `effect_range × level + 1` (blaze gold's
`greedy` 3 → 7 blocks), a normalised 0.06 pull toward the player with the below-target lift, the
attracted-item tag filter, no pickup of delayed items, and crouch-to-disable. The
`block_mining_speed` family speeds the dig of tagged blocks: `greedy` adds `level × 0.2` speed on
`c:ores` when the tool is correct for drops (blaze gold's greedy 3: a 1.6× ore dig, 4 ticks
instead of 6 on hardness-3 stone). The `block_placer` family places a trait's block on a use:
lumium's `refractive` places `silentgear:phantom_light` on the clicked face and wears the gear by
5 (the gear's durability traits roll that wear); end_rod's rod carries the same `refractive`
(0.2.35) beside `flexible` and `sturdy`. The `negate_damage` family reduces a tagged hit:
a slime lining's `bounce` (0.2.36) negates 20% of the hit's original damage per level per worn
armour piece off `silentgear:bounce_protects` (`minecraft:fly_into_wall`), applied in
`living_incoming_damage` with the worn levels refreshed on the player tick.

`notes.md` has the behaviour, the hook mapping, that limitation (`FINDINGS.md`), the deviations and
the verification; `LICENSE-NOTICE.md` lists the carried content and its provenance; the other
tools, materials, traits and recipe types are the gap list in `notes.md`.

## Build and test

Every command runs in the port. `cargo horizon-mod build` fetches `.horizon/sdk/` (gitignored) on
first use; the launcher compiles the native code against its own copy of the same pinned build.

```sh
# The pure runtime and the glue, on the host target:
CARGO_INCREMENTAL=0 cargo test --offline
CARGO_INCREMENTAL=0 cargo clippy --all-targets --offline -- -D warnings
cargo fmt --check

# The package (a Cargo.lock must not be packed, or the artifact changes):
rm -f Cargo.lock
CARGO_INCREMENTAL=0 cargo horizon-mod build      # -> target/horizon-mod/silentgear.hmod
cp target/horizon-mod/silentgear.hmod ./silentgear.hmod

# The registry's own checks on the delivered file:
cargo horizon-mod check silentgear.hmod
cargo horizon-mod fits silentgear.hmod --build nightly
```

The campaign runs the acceptance ladder hosted (GitHub Actions is the primary pipeline):

```sh
ports/tools/gh-slice.sh prepare  silentgear   # test branch with the exact slice bytes
ports/tools/gh-slice.sh dispatch silentgear   # ladder + native build + e2e + inverted SELFTEST
ports/tools/gh-slice.sh watch-bg silentgear <run-id>
ports/tools/gh-slice.sh await    silentgear <run-id>
ports/tools/gh-slice.sh mirror   silentgear <run-id>
```

**In game:** `tools/e2e.sh` is the scenario (`GAME=` a launcher-built game, `SELFTEST=1` for the
fail-capability leg); it runs in the hosted pipeline above, which exports the screenshots as a
short-retention artifact for read-open analysis.
