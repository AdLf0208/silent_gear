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
speed 8 with 1561 max damage. The folded enchantment value is the stack's `minecraft:enchantable`
since 0.2.42, so the enchanting table reads the assembled value (iron 14, diamond 10) instead of
the template's. A wrong part, a missing
part, an unknown material or another gear type is refused.

**Traits (0.2.23–0.2.37).** Material traits are carried, aggregated by level and condition-filtered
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
`living_incoming_damage` with the worn levels refreshed on the player tick. Its fall half
(0.2.37) cancels the fall handling in `living_fall`: a worn bounce gear nullifies the fall damage
of a fall over 3 blocks (upstream `GearEvents.onLivingFall`), and the bounce push, the feet wear
and the slime sound are recorded blocked because that hook carries no Host.

**Weapon attack fold (0.2.38).** The sword's and dagger's blade attack is folded and driven
per stack: `assemble_sword` folds the material `attack_damage` average plus the sword blade's
own ADD 3.0 (iron 5.0, diamond 6.0), `assemble_dagger` the dagger blade's ADD 2.0 and
MULTIPLY_BASE −0.5 (iron 3.0, diamond 3.5), and assembly writes the stack's
`minecraft:attribute_modifiers` with the template's rows kept and the attack_damage row's
amount replaced by the folded value (upstream `GearHelper.onAddAttackDamageModifier`). Proven in
game against a penned zombie: the iron and diamond swords drop 5.904 and 6.888 parsed health
(1.0 folded differential through the zombie's 0.984 armour factor), the daggers 3.936 and 4.428,
with `SELFTEST=attack-fold` inverting the diamond-sword expectation to exit 1.

**Weapon attack speed (0.2.39).** The other half of the same fold: `assemble_sword` and
`assemble_dagger` now also fold the material `attack_speed` average plus the blade's own
ADD (sword blade 1.6, dagger blade 2.8), and assembly writes the `minecraft:attack_speed`
row at `minecraft:base_attack_speed` as the folded value minus the player's base 4.0
(upstream `GearHelper.onAddAttackSpeedModifier`): the sword keeps the template's −2.4, the
dagger gets −1.2. Proven in game with a partial-charge differential: after a full hit
resets the charge, the immediate hit on a second penned zombie reads a higher parsed drop
for the dagger (delay 20/2.8) than the sword (20/1.6), each matching its computed charge
expectation, with `SELFTEST=attack-speed` inverting the dagger expectation to exit 1.

**Harvest tool attack fold (0.2.40).** The same fold reaches every melee tool: the axe,
pickaxe, shovel, hoe, hammer, excavator and sickle heads carry their own
`attack_damage`/`attack_speed` properties (axe ADD 5.0 / 1.0, pickaxe 1.0 / 1.2, shovel
1.5 / 1.0, hoe MULTIPLY_BASE −1.0 / ADD 3.0, hammer 4.0 / 0.8, excavator 2.0 / 1.0,
sickle 1.0 / 2.2), and assembly writes the folded pair into the held stack's
`minecraft:attribute_modifiers` rows for all of them. Proven in game on penned zombies:
the iron axe reads its folded 7.0 row (below the iron template's 8.0), the diamond axe its
8.0 (the template's value), and the lumium axe 9.0 (above the template's), with
`SELFTEST=attack-fold-tools` inverting the lumium expectation to the template's value to
exit 1.

**Trident attack fold (0.2.41).** The last attacking gear: the trident's prongs carry
attack ADDs of their own (jar `trident_prongs.json`: 4.0 damage / 1.1 speed), so
`assemble_trident` now folds both halves (iron 6.0 / 1.1, diamond 7.0 / 1.1) and the trident
joins `is_attacking_gear`, writing the rows over the `minecraft:trident` template's 8.0 / −2.9.
Upstream's `GearHelper.isAttackingItem` misses the trident (its type is a HYBRID_WEAPON, a
sibling of MELEE_WEAPON), which the port fixes rather than reproduces. Proven in game on
penned zombies: the iron trident drops 6.888 parsed health and the diamond 7.872, both below
the template's 8.856, with `SELFTEST=attack-fold-trident` inverting the diamond expectation
to the template's value to exit 1.

`notes.md` has the behaviour, the hook mapping, that limitation (`FINDINGS.md`), the deviations and
the verification; `LICENSE-NOTICE.md` lists the carried content and its provenance; the other
tools, materials, traits and the remaining recipe types are the gap list in `notes.md`.

**Crafting station recipe types (0.2.43; the sword chain in 0.2.44).** The jar's two crafting
recipe types are registered as crafting serializers, so they work in a vanilla crafting table:
`silentgear:compound_part` (a blueprint plus materials makes one part; the blueprint is
reusable) and `silentgear:gear_crafting` (parts make the gear). The pickaxe chain is proven in
game: a pickaxe blueprint + 3 iron ingots gives a `silentgear:pickaxe_head` whose
`silentgear:part` component carries the folded 250/6/14/iron, and that head + a rod gives a
`silentgear:pickaxe` in the result slot, consuming both; an axe head on the pickaxe recipe gives
an empty result slot, with `SELFTEST=gear-station` inverting that expectation. The sword chain is
proven the same way: a sword blueprint + 2 iron ingots compounds a `silentgear:sword_blade`, that
blade + a rod gives `silentgear:sword`, and a pickaxe head on the sword recipe gives an empty
result slot with `SELFTEST=gear-station-sword` inverting it.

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
