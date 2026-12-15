# Silent Gear — port notes (slice 1: gear crafting + tool stats)

Port of **Silent Gear 4.2.1.1** to Horizon, now as **one flat SDK package** (`api = "0.2"`,
version **0.2.26**): Horizon **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`**,
horizon-mixins **`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**. The 0.2.1 package is recorded
below as historical. The retired
`.hnmod` bundle (0.1.0, campaign pin `1d63e0a5`) and its closed submission **#851** are superseded
— see *Migration to the SDK format* below for the file map, the hook table and the changelog.

Ported from **Silent Gear 4.2.1.1** (`silent-gear-1.21.1-neoforge-4.2.1.1.jar`,
SHA-1 `928064b09748d6e963077c114d65f5ce79aff581`, the exact ATM10 jar) for
Minecraft Java 1.21.1 / NeoForge. **MIT → licence rank 0**; local-only until
publishing is approved (ARCHITECTURE.md §8).

Status: **ported-partial** — slice 1 (the pickaxe's material stat block, its
assembly and the vanilla mining it drives) is implemented, and its pure model and glue are green
on the SDK ladder. **0.2.1 re-cut at pin `11cd443`**: the full ladder and the
launcher-built in-game run (default PASS, SELFTEST counterfactual, control game
refusing the ids) are recorded in the recut section below; gap 0 is closed.
**0.2.2 (per-stack stats, below)**: gap 1's four stats re-measured at `11cd443` and
driven per stack — diamond head + wood rod assembles and breaks stone in 6 ticks
(iron: 8), held `max_damage` 1561. **Gap 1 remainder closed as evidence-only**
(no version bump; the delivered 0.2.2 package is byte-unchanged): the tier
gate itself is now break-proven in game — diamond drops obsidian in exactly
188 ticks in a shared 12 s budget while iron times out intact in the same
budget (see *Tier-gated correct-for-drops proof* below). **0.2.3 (the axe,
below)**: gap 2's second gear — `silentgear:axe` assembles (iron/diamond
folds) on the same hook+patch drivers and is break-proven in game.
**0.2.4 (the shovel, below)**: gap 2's third gear — `silentgear:shovel`
assembles (iron/diamond folds) on the same drivers and is break-proven in
game. **0.2.5 (the hoe, below)**: gap 2's fourth gear — `silentgear:hoe`
assembles (iron/diamond folds) on the same drivers and is break-proven in
game. **0.2.6 (the sword, below)**: gap 2's fifth gear —
`silentgear:sword` assembles from a `sword_blade` + rod, but on the
template's fixed mining rules, not the diggers' tier-speed drivers:
upstream `GearSwordItem` never reads the folded harvest speed/tier (see
*Fifth gear: the sword* below; the tier-window gate leg is
`blocked(...)` there). **0.2.7 (the dagger, below)**: gap 2's sixth gear —
`silentgear:dagger` assembles from a `dagger_blade` + rod on the sword's
branch (`GearDaggerItem extends GearSwordItem`, same fixed template
rules and max_damage-only patch); its one extra override, `hurtEnemy`'s
invulnerability-time cut, is recorded `blocked(...)` at this pin (see
*Sixth gear: the dagger* below). **0.2.8 (the helmet, below)**: gap 2's
first armour piece — `silentgear:helmet` assembles on the armour fold
(durability = 11 × `armor_durability`, worn `armor/helmet` +
`armor_toughness` rows patched per stack) and is equip-proven in game
(worn slot-36 readback; the pin's equip double-apply and the custom
magic-armour attribute are recorded `blocked(...)` there). **0.2.9 (the
chestplate, below)**: gap 2's second armour piece —
`silentgear:chestplate` assembles on the same armour fold (durability =
16 × `armor_durability`, worn `armor/chestplate` + `armor_toughness` rows
patched per stack) and is equip-proven in game (worn armor[1]/slot-37
readback; the same two `blocked(...)` surfaces as the helmet). **0.2.10 (the
leggings, below)**: gap 2's third armour piece —
`silentgear:leggings` assembles on the same armour fold (durability =
15 × `armor_durability`, worn `armor/leggings` + `armor_toughness` rows
patched per stack) and is equip-proven in game (worn armor[2]/slot-38
readback; the same two `blocked(...)` surfaces as the helmet and
chestplate). **0.2.11 (the boots, below)**: gap 2's fourth armour piece —
`silentgear:boots` assembles on the same armour fold (durability =
13 × `armor_durability`, worn `armor/boots` + `armor_toughness` rows
patched per stack) and is equip-proven in game (worn armor[3]/slot-39
readback; the same two `blocked(...)` surfaces as the helmet,
chestplate and leggings). **0.2.12 (the elytra, below)**: gap 2's
fifth armour piece — `silentgear:elytra` assembles on its own fold
(durability = 25 × `armor_durability`, one worn generic-armor row
patched per stack over the `minecraft:elytra` template) and is
equip-proven in game (worn armor[1]/slot-37 readback; the same two
`blocked(...)` surfaces as the helmet, chestplate, leggings and
boots). **0.2.13 (the hammer, below)**: gap 2's seventh tool family —
`silentgear:hammer` assembles from a `hammer_head` + rod on the digger
drivers with the head's own fold modifiers (iron 500/3/7, diamond
3122/4/5 — not the pickaxe fold) and mines its 3x3 area in game
(isolated-block speed boost, hardest-block ratio, per-extra wear).
**0.2.14 (the excavator, below)**: gap 2's eighth tool family —
`silentgear:excavator` assembles from an `excavator_head` + rod on the
shovel digger drivers with the head's own fold modifiers (iron
500/3/7, diamond 3122/4/5) and mines its 3x3 area in game on the
shovel axis (isolated dirt boost, dirt wall, muddy-roots hardness
ratio). **0.2.15 (the sickle, below)**: gap 2's ninth tool family —
`silentgear:sickle` assembles from a `sickle_blade` + rod on the digger
drivers with the **plain** fold (the jar blade carries no fold
modifiers: iron 250/6/14, diamond 1561/8/10) over this mod's own
`#silentgear:mineable/sickle` tag, and breaks same-block plant
neighbours in a horizontal ±4 plane in game (upstream
`BreakEventHandler`, not `IAoeTool`); the right-click area harvest is
`blocked(...)` there. **0.2.16 (the shears, below)**: gap 2's tenth
tool family — `silentgear:shears` assembles from a `shear_blades` +
rod on its own shears-branch rules (the vanilla shears rules scaled
by folded/6, written by the patch itself) with a durability-only
fold modifier (iron 238/6/14, diamond 1486/8/10) over the
`minecraft:shears` template, and breaks single blocks in game; the
`can_shear` loot gate is `blocked(...)` there. **0.2.17 (the bow,
below)**: gap 2's eleventh tool family — `silentgear:bow` assembles
from `bow_limbs` + rod + **cord** (the jar's only three-part recipe)
on the ranged drivers (folded draw speed / ranged damage driving a
release part's shot: a summoned arrow entity with the folded base
damage), with the limbs' own fold modifiers (enchantment
MULTIPLY_BASE −0.45, draw/ranged ADD 1.0) over the `minecraft:bow`
template. **0.2.18 (the crossbow,
below)**: gap 2's twelfth tool family — `silentgear:crossbow` assembles
from `crossbow_limbs` + rod + **cord** on the charged-shot drivers
(charge time `round(clamp(25/draw_speed, 5, 50))` — iron 23 ticks,
diamond 32 — and a fixed-power shot whose arrow base damage is
`1.0 + folded ranged_damage`: iron 4.0, diamond 5.0), with the limbs'
own fold modifiers (enchantment MULTIPLY_BASE −0.45, draw ADD 1.0,
ranged ADD **2.0** — not the bow's 1.0, verified from the jar) over
the `minecraft:crossbow` template; the pin's vanilla crossbow paths
are exact-id only, so the charged shot rides the bow's release-part
route. **0.2.19 (the shield, below)**: gap 2's thirteenth tool family —
`silentgear:shield` assembles on its own fold (durability =
337/15 × `armor_durability`, the jar plate carrying no fold
modifiers) over the `minecraft:shield` template, whose
`blocks_attacks` component carries the raised blocking through the
pin's generic raise path. **0.2.20 (the fishing rod, below)**: gap
2's fourteenth tool family — `silentgear:fishing_rod` assembles
from a `fishing_reel_and_hook` + rod + **cord** on the reel part's
own fold (durability MULTIPLY_BASE -0.5, enchantment -0.75: iron
125, diamond 781) over the `minecraft:fishing_rod` template, whose
cast path the pin resolves generically over the template (no mod
Part); bobber presence is parsed on a pressure-plate field and the
pre-bite water reel's wear is exactly 0, with the catch recorded
`blocked(...)` there. **0.2.21 (the trident, below)**: gap 2's
fifteenth tool family — `silentgear:trident` assembles from
`trident_prongs` + rod on the plain fold (the jar prongs carry no
durability/harvest/enchantment modifiers: iron 250, diamond 1561)
over the `minecraft:trident` template with a max_damage-only patch,
its throw recorded `blocked(...)` there (the pin's trident paths are
exact-id only and its thrown damage is fixed at 8.0). **0.2.22 (the
arrow, below)**: gap 2's sixteenth tool family — `silentgear:arrow`
assembles from `arrow_heads` + rod + **fletching** on the projectile
fold (iron 250 -> a stack of 8, ranged_damage 1.0 / speed 0.9508 /
accuracy 1.1) over the `minecraft:arrow` template with **no** vanilla
patch, and is shot as ammo by the assembled bow/crossbow (folded
base-damage differential parsed: diamond gear arrow + iron bow stuck
at 4.0d vs vanilla's 3.0d). **Curios gate (audit-only, no bump)**:
gap 2's remaining family — `silentgear:bracelet` / `silentgear:necklace`
— was probed derivation-first and recorded `blocked(...)` per part at
pin `11cd443` (no mod-slot registration/storage/readback surface; see
the curios section below), keeping the published 0.2.22 bytes green. **0.2.23
(traits, below)**: gap 3's first landed family — the trait carry +
aggregation + conditions for this port's materials, and the
`number_property_modifier` harvest-speed bonus applied dynamically in the
break-speed hook (gold soft: pristine stone 4 ticks, worn-to-half stone
5 ticks, proven in game); every other trait family is gated per surface
and recorded tested/blocked/deferred in the traits section below. **0.2.24
(lustrous, below)**: gap 3's hardcoded break-speed trait — `+4*level*light/15`
in `player_break_speed` at the player's block position (diamond pickaxe:
stone in exactly 4 ticks at sky 15 vs exactly 6 in a sealed darkness box,
proven in game; a diamond sword carries no lustrous). **0.2.26
(ancient XP, below)**: gap 3's hardcoded XP trait — block breaks add
`(int)(sampledXP * 0.25 * level)` in `block_drops` and mob kills add
the same bonus cut from the ORIGINAL XP in `living_experience_drop`
(stone pickaxe ancient=1: 478 vs 396 XP over 120 lapis breaks each,
zombie 6 vs 5 exact, both parsed in game). **0.2.25
(durability + recut, below)**: re-cut at pin `7ec3f5b` (125 tests green
before any new behaviour, zero glue adaptations), the five curios slot
surfaces re-probed at `7ec3f5b` — all still absent, rows stay
`blocked(no mod-slot surface)` — and gap 3's wear-modification trait
family landed: malleable/flexible/brittle/bending (sturdy carried, no
instance on this table) roll sequentially per wear event in the pin's
`damage_item` hook (iron pickaxe malleable=3+flexible=2: 20 stone breaks
wear strictly under 20 parsed; stone+leather no-trait control exactly
20; diamond+diamond brittle=4: over 40 wear over 40 breaks parsed).
Every prior exact-wear leg is re-derived to deterministic per-family
bounds in the durability section below.

**Why this mod now:** the rank-0 deep mechanics slice the campaign queue
dispatched as wave 6 (`ports/_shared/queue/repin-wave-resume.md`, `sg-1d63e0a`),
after the machines waves. `precheck-mod.py silentgear` →
`DISPATCHABLE`, jar licence MIT (rank 0).

## Class + tier and the approach

- **Class:** `content`; **tier:** `deep` (source-map row and ledger).
- **Approach:** per `horizon/docs/modpacks.md` a deep gear mod is an **agent
  port**: carried content (items, models, textures, lang, one vanilla recipe)
  plus native Rust logic (the material property fold, the assembly, the
  component). This slice is not a data-only carry and builds no entity,
  renderer or dimension feature.

## Behaviour implemented (slice 1)

- **One gear: `silentgear:pickaxe`**, assembled by
  `/silentgear assemble pickaxe <head> <rod>` from a carried
  `silentgear:pickaxe_blueprint`, `silentgear:pickaxe_head` and
  `silentgear:rod` (one of each from the main inventory, then the off hand; the
  blueprint, head and rod are consumed).
- **Material stat block.** The material table is the jar's own data
  (`data/silentgear/silentgear_materials/*.json`) for iron, wood, stone,
  diamond, gold, flint (and the empty netherite entry). The runtime folds each
  part's properties with Silent Gear's `NumberProperty.compute`: weighted
  `AVERAGE`, `MAX`, `MULTIPLY_BASE`, `MULTIPLY_TOTAL`, `ADD`, clamped to
  `0..i32::MAX`, durability rounded. Iron head + wood rod = **250 / 6.0 / 14 /
  iron** — exactly the jar's numbers and exactly vanilla's iron pickaxe
  components in 26.3.
- **The stat block lives on the item.** The assembled stack carries a
  `silentgear:gear` component (registered before content loads) with the gear
  type, the parts and their materials, and the stats; `/silentgear stats` and
  the item tooltip read it back. `silentgear:pickaxe` is declared from the
  `minecraft:iron_pickaxe` template, so vanilla's own `minecraft:tool` rule
  (`#minecraft:mineable/pickaxe`, speed 6, correct for drops), `max_damage`
  250, `enchantable` 14 and `repairable` are the iron stat block written as
  item components (`docs/mods.md`: "that is how … a tool its mining speed").
- **Vanilla mining drives it:** stone breaks in 8 ticks with the pickaxe and
  drops cobblestone, and the held stack loses one durability per block; a
  stick in the same budget breaks nothing (16-tick timeout) and drops nothing.
- **Refusals, not lies.** *Superseded in part by 0.2.2 (below):* at 0.2.1 the
  command refused a combination whose folded block was not the item's fixed
  components (e.g. a diamond head: 1561 / 8 / 10). Since 0.2.2 the four folded
  stats are driven per stack (speed by hook, correct-for-drops/wear/max-damage
  by the stack's vanilla component patch), so every structurally valid fold
  assembles; a wrong part (`silentgear:axe_head`), a missing
  blueprint/head/rod, an unknown material, or another gear type is still
  refused. Enchantment value remains the item's iron 14 (gap 7) — the one
  stat the component claims that the item does not honour per stack.

## Hooks (0.1.0, retired `.hnmod` — the SDK mapping is in *Migration to the SDK format*)

| Hook (API) | Helper | What it does |
|---|---|---|
| `component_types` (65) | `component_types.rs` | registers `silentgear:gear` before content loads |
| `register_commands` (8) | `register.rs` | `/silentgear assemble|stats|help` at op level 2 |
| `perform_command` (8) | `perform.rs` | the command body, in the acting player's state |
| `tooltip` (12) | `tooltip.rs` | the gear's stat line in its tooltip |

No pending/unstamped hook is named; see the pin gap below.

## The pin's limitation this slice had to respect (superseded at `11cd443` by 0.2.2 — see *Per-stack tool stats* below)

Upstream sets `Tool`, `getMaxDamage` and `ENCHANTABLE` **per stack** when a gear
is assembled (`GearDiggerTool.createToolProperties`, `BasicGearItem.getMaxDamage`),
and NeoForge 1.21.1 reads them per stack. Horizon at `1d63e0a` reads the
**item's defaults**:

| What | Pin file:line |
|---|---|
| mining speed | `crates/horizon-items/src/items.rs:1135` (`Items::mining_speed` → `ItemInfo.tool`) |
| correct-for-drops | `crates/horizon-items/src/items.rs:1156` |
| wear per block / breaking point | `crates/horizon-client/src/game.rs:6531`, `:14312-14314` |
| HUD bar denominator | `crates/horizon-client/src/game.rs:9118` |
| the faithful per-stack hook (`BreakSpeed`), **pending** | impl `crates/horizon-client/src/game/native_hooks.rs:2768`, called at `game/hand.rs:421`; fragment `tools/native-hook-fragments/break_speed.json` — **not in `native-hooks.json`**, so `E_HOOK_UNKNOWN` |

So a per-stack stat block could not drive vanilla mining at this pin (at
`11cd443` the surface stamps `hook:player_break_speed` — whether it closes this
gap is the next slice, below), and
`native_set_component` only accepts custom (`silentgear:`) component ids
(`crates/horizon-client/src/game/native_components.rs:48`). Slice 1 therefore
builds the one combination the item components can honour (iron head + wood
rod) and keeps the general fold tested for iron/stone/diamond/gold. Closing
this needs the upstream `break_speed` stamp plus engine reads of the stack's
`minecraft:tool`/`max_damage` — recorded as the first gap, not worked around
with a raw mixin.

## Content (targeted carry, no invented assets)

Full carry: `ports/_shared/carry-work/silentgear/mods/silentgear/carry`
(2952 files, 314 item definitions, 63 blocks — the whole mod). The slice's
`content/` keeps only what it uses; `content/PATCHES.md` lists every file and
every patch:

- item definitions and assets for `pickaxe`, `pickaxe_head`, `rod`,
  `pickaxe_blueprint`, `axe_head` (models, textures, 26.3 `items/` files);
  `pickaxe`'s definition is patched from the carry's `minecraft:stick` guess to
  the iron stat block, and the gear model from the unrenderable
  `builtin/entity`/`silentgear:gear` parent to a generated model built from
  upstream's own textures;
- the jar's `en_us.json` (plus a `item.silentgear.pickaxe_blueprint` key: the
  jar names blueprints with a `%s` code template);
- the vanilla blueprint recipe (`3 paper + 2 sticks`) upgraded by the carry,
  with `silentgear:blueprint_paper` and a `c:rods/wooden` tag that adds
  `minecraft:stick` (the jar's own convention tag lists only netherwood sticks);
- a `Silent Gear` creative tab with the five items.

## Embedded content (AE2 pattern) — 0.1.0, retired with `.hnmod`

The registry stores **one file per project** (playbook §1.0), so a port with both
halves could not be listed faithfully: an `.hnmod` is code-only and an `.hmod`
is content. This bundle now carries its content, exactly as the merged AE2 entry
does and as `charginggadgets` first proved here:

- **`mixins/silentgear/data/silentgear-content.hmod`** is the built
  `content/silentgear.hmod`, byte for byte (24,569 B,
  `ec9806d9…df729`). `tools/package.py` packs `data/**` as
  `mixins/<id>/data/…` (top-level `.rs`/`.toml` plus everything under `data/`)
  with the same fixed zip timestamps, and it refuses a
  `data/<id>-content.hmod` that is not byte-identical to `content/<id>.hmod`, so
  a rebuilt content mod can never ship stale inside the bundle. Two consecutive
  packaging runs gave the same SHA-256.
- **`mixins/silentgear/embedded_content.rs`** with the `embedded-content`
  `[[injection]]` (`target = "horizon_client::game::mods::content_root"`,
  `kind = "HEAD"`, `cancellable = true`, bindings `root`/`enabled`/`dev`)
  compiles the file in with `native_data!` (API 41), writes it to
  `.horizon-cache/silentgear-embedded-content.hmod` when the copy on disk
  differs, appends it to the dev-mod list and returns its `content_root`. The
  helper calls `content_root` once more and stops at its own
  `dev.contains(&file)` guard, so the second call runs the vanilla body — the
  same one-level recursion AE2 uses. An unwritable cache logs a warning and
  `Continue`s (no content) instead of failing the game.
- **`tools/package.sh`** builds the `.hmod` with the pin's own
  `cargo-horizon-mod`, syncs it into `data/`, runs `tools/package.py`, then
  checks the `.hnmod` with `horizon-mod check --kind native-mod`. The delivered
  `.hnmod` is written into the port root, never `target/`.
- `content/horizon-mod.toml` now names the **port's** version (`0.1.0`), per
  `AGENT_MOD_STRUCTURE.md` §6, so the one registry artifact and its embedded
  content agree.

Verified in game with **only the bundle** (`EMBEDDED=1`, no `--dev-mod`): the
whole scenario A–E passes, and the file the helper wrote is byte-identical to
`content/silentgear.hmod`. The control (`CONTROL=1`) launches the same binary
with `.horizon-cache` replaced by a plain file, so the helper refuses its
content: `give @s silentgear:pickaxe_blueprint` answers
`Unknown item 'silentgear:pickaxe_blueprint'` and no blueprint arrives — while
the native `/silentgear` command still answers (`carry a
silentgear:pickaxe_blueprint first.`), so the run distinguishes "no content"
from "no mod at all". The PASS is therefore not vacuous.

This makes the `.hnmod` the single listable artifact of this port; it does not
by itself publish it (licence approval is still required, ARCHITECTURE.md §8).

### In-game transcript (quoted from `e2e-embedded.log`)

```
== control: the same game with no embedded content file ==
  launch: no --dev-mod; the bundle carries its own content
  give: give @s silentgear:pickaxe_blueprint 1<--[HERE]|Unknown item 'silentgear:pickaxe_blueprint'|…
  native command: carry a silentgear:pickaxe_blueprint first.
  without the embedded file: no blueprint item; the native command still refuses (it is in the binary)
== launch (Overworld arena, content + native bundle) ==
  launch: no --dev-mod; the bundle carries its own content
  embedded content: 24569 B at /tmp/opencode/silentgear-home.CtDDXp/.horizon-cache/silentgear-embedded-content.hmod, identical to content/silentgear.hmod
== A. an unassembled blueprint builds nothing ==
  refusal: carry a silentgear:pickaxe_head first.
== B. blueprint + head + rod assemble the pickaxe ==
  Assembled silentgear:pickaxe from iron and wood: durability=250/250 harvest_speed=6 enchantment_value=14 tier=iron
  stats: durability=250/250 harvest_speed=6 enchantment_value=14 tier=iron
== C. the pickaxe mines stone: a drop, its speed, one durability ==
  break: {"block":"minecraft:air","block_before":"minecraft:stone","drops":{"minecraft:cobblestone":1},…,"ticks":8}
  held damage after one block: 1
== D. control: a stick in the same budget breaks nothing ==
  stick break: {"block":"minecraft:stone","error":"timed out before the block broke","pos":[1,101,2],"ticks":16}
== E. control: a wrong part is refused ==
  refusal: a silentgear:axe_head is not a silentgear:pickaxe_head.
PASS: …
EXIT:0
```

The same scenario with `SELFTEST=1 EMBEDDED=1` ends `FAIL` + `EXIT:1`
(`the pickaxe's damage is 1, expected 2`, `e2e-embedded-selftest.log`), after
the same embedded-content check — so the fail-capability leg still runs from the
one file.

## Verification (0.1.0 — historical; the 0.2.0 ladder is in *Migration to the SDK format*)

Every build/test/e2e ran through `ports/tools/build-slot.sh` with
`CARGO_INCREMENTAL=0`; no bare `cargo`, no `--target-dir`. Evidence:
`ports/_shared/evidence/silentgear/`.

| Step | Evidence | Result |
|---|---|---|
| runtime TDD (red) | `test-red.log` | **0 passed, 22 failed**, each `not yet implemented` |
| runtime TDD (green) | `test-green.log` | **21 passed**, 0 failed |
| fmt | `fmt.log`, `fmt-helper.log` | `cargo fmt --all -- --check` and `rustfmt --check` on the injected helper both exit 0 (empty) |
| clippy | `clippy.log` | `--all-targets --locked --offline -- -D warnings`, exit 0 |
| stage | `stage.log` | `stage_changed: true`; the plan now carries 5 injections (the 4 existing hooks + `embedded-content`) |
| check | `check.log`, `target/horizon-check.log` | `cargo_exit: 0`, **0 warnings** |
| embedded test | `test.log` | `test result: ok. **21 passed**; 0 failed; 1240 filtered` |
| fast build | `build.log` | `cargo_exit: 0`, 0 warnings |
| e2e (dev-mod) | `e2e.log` | **PASS**, `EXIT:0` |
| fail-capability (dev-mod) | `selftest.log` | `SELFTEST=1` → **EXIT:1** (`the pickaxe's damage is 1, expected 2`) |
| e2e, one file only (`EMBEDDED=1`, no `--dev-mod`) | `e2e-embedded.log` | **PASS**, `EXIT:0`; the control leg (same binary, `.horizon-cache` unusable) shows the ids unknown while the command still answers |
| embed fail-capability | `e2e-embedded-selftest.log` | `SELFTEST=1 EMBEDDED=1` → **EXIT:1** |
| log checker | `check-e2e-logs.py silentgear --strict` | `logs=3 ok=3 missing-exit=0 bad-exit=0` |
| `.hmod` build/check | `hmod-check.log`, `package.log` | 24,569 B, `ec9806d9…f729`, `no code: content only` |
| `.hnmod` (content embedded) | `package.log` | 34,940 B, `59e43dee…56b8`, 10 entries incl. `mixins/silentgear/data/silentgear-content.hmod` |
| `cargo horizon-mod check --kind native-mod` | `check-native.log` | exit 0, `native-mod … for 26.3` |
| load-check | `hmod-load.log` (previous slice) | **PASS** with `--dev-mod`, negative control registers none |

Reproduction: `tools/e2e-embed.sh` runs both embedded game legs in one lease
(control + scenario, then the selftest) and `tools/selftest-embed.sh` runs the
fail-capability leg alone; both go through `build-slot.sh` (`BUILD_LOCAL=1` when
the leg must stay on this box).

### In-game transcript (quoted from `e2e.log`)

```
  refusal: carry a silentgear:pickaxe_head first.
  Assembled silentgear:pickaxe from iron and wood: durability=250/250 harvest_speed=6 enchantment_value=14 tier=iron
  stats: durability=250/250 harvest_speed=6 enchantment_value=14 tier=iron
  held: {"components":"{\"silentgear:gear\":{durability:250,enchantment_value:14,gear_type:\"silentgear:pickaxe\",harvest_speed:6.0d,harvest_tier:\"iron\",parts:[{material:\"silentgear:iron\",part:\"silentgear:main\"},{material:\"silentgear:wood\",part:\"silentgear:rod\"}]}}","count":1,"item":"silentgear:pickaxe"}
  break: {"block":"minecraft:air","block_before":"minecraft:stone","drops":{"minecraft:cobblestone":1},...,"ticks":8}
  held damage after one block: 1
  stick break: {"block":"minecraft:stone","error":"timed out before the block broke","pos":[1,101,2],"ticks":16}
  refusal: a silentgear:axe_head is not a silentgear:pickaxe_head.
PASS: …
EXIT:0
```

Fail-capability: `SELFTEST=1` expects damage 2 instead of 1 and the run exits 1;
the stick phase is a same-run differential (nothing breaks, nothing drops) and
the two refusals are the negative controls.

### Packaged artifacts

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `silentgear.hnmod` (content embedded) | 34,940 B | `59e43deeb731f2f788046a9cdd731c554a228fc80a9294c7f244d2d45b4d56b8` | 10 |
| `content/silentgear.hmod` | 24,569 B | `ec9806d9eac596e656d5e0a0be2ea3e48c88a0006205b32876ffb7981a4df729` | 29 |

The `.hnmod` carries the content mod as
`mixins/silentgear/data/silentgear-content.hmod` (24,569 B, the same SHA-256),
so it is the single artifact a registry entry needs. Both were packaged twice
with identical SHA-256. The `.hmod` load-check stays fail-capable: the same
launch **without** `--dev-mod` registers none of the five ids (`hmod-load.log`).

### Campaign gates at this touch

- `python3 ports/tools/precheck-mod.py silentgear` → exit 3, **not a new
  dispatch**: `status=ported-partial`, the jar licence is MIT (rank 0) and the
  port directory exists; this is a continuation slice, which the orchestrator
  dispatched.
- `python3 ports/tools/check-pin-updates.py` → exit **2** (`PIN MOVED`):
  upstream is 4,490 commits ahead and the mixins pin also moved, catalog
  **+2 hooks** (`world_hold`, `world_warp`) **+3 helpers** (`force_chunk`,
  `force_chunk_in`, `forced_chunks`) — worldgen holds/warps, unrelated to this
  slice. Stayed on the brief's pin `1d63e0a`; a repin decision belongs to the
  orchestrator.
- `python3 ports/tools/check-e2e-logs.py silentgear --strict` → `logs=3 ok=3
  missing-exit=0 bad-exit=0`.
- `python3 ports/tools/check-skills.py --notes ports/silentgear` → `Skills line
  present`, gate PASS.
- `python3 ports/tools/upstream_ready.py silentgear` → **READY** (MIT), 0
  blocked of 1.

## Review repairs (PR #583, 2026-11-11)

Review: `ports/_shared/horizon-mods/reviews/pr-583-silentgear.md` (CHANGES_REQUESTED, 5 items).

| Reviewer's item | This job |
|---|---|
| [P1] artifact not staged | **orchestrator** (no write access) |
| **[P1] the packager omits `data/silentgear-content.hmod` and `package.sh` checks the stale root file** | **fixed**: the publish tree's `tools/package.py` is the port's recursive packager (it now refuses a bundle whose `data/` file is not the built content and writes the bundle it just produced), and `tools/package.sh` synced |
| [P2] `blueprint_paper` tag names only `silentgear:blueprint_paper`, which the archive never defines | **fixed**: the item is carried (item definition, 26.3 `items/` file, model, 16×16 texture, lang already present) with its jar recipe (4 paper + a blue dye → 4 paper), plus the `c:paper` and `c:dyes/blue` tags the recipe needs (26.3 ships no `c:` tags) |
| [P2] the "folded stats drive mining" claim is not implemented; assembly refuses everything but iron | **fixed as disclosure**: the description now states the hard limitation — the pin has no per-stack tool stats, so the pickaxe is always a vanilla iron pickaxe and the folded numbers are a readout; assembly refuses a combination whose folded stats differ rather than producing an item that cannot honour them |
| [P2] MIT notices missing from the archive | **fixed** by the packager |

Verified after the content change: `tools/e2e.sh` — **PASS + `EXIT:0`**: the unassembled
blueprint builds nothing, blueprint + head + rod gives one pickaxe with its folded component,
it breaks stone with its drop and takes 1 damage, a stick breaks nothing and an axe head is
refused (`ports/_shared/evidence/silentgear/review-repairs-e2e.log`). The new
`blueprint_paper` item and recipe are content, so the assembly legs stand on the same
`ctl give` path as before.

Artifact: `silentgear.hnmod` **37,360 B** `474a5fd4a686c5b7111317c59109b465fbf98c215bb423fee70622e927cc0516`
(content `silentgear.hmod`).

## Migration to the SDK format (0.2.0, 2026-11-18)

Horizon's mod-API merge (#16941, launcher ≥ 0.2.70, PR #17992) retired the `.hnmod` container, and
the registry closed every `.hnmod` submission on 2026-11-18 with one reason: *"republish this as a
native `.hmod` with the SDK from the next Nightly"*. This port's submission, **PR #851**
(`silentgear` 0.1.0), was closed by that purge. **0.2.0** is the same slice republished as **one
flat SDK `.hmod`** — content, native code and the manifest in one archive. Recipe followed:
`ports/imfast/notes.md` → *Migration to the SDK format*, then `ports/enderstorage/notes.md` (the
closest analogue: a custom item component + commands) and `ports/framedblocks/notes.md`
(`Registrar` declarations and the 0.2 ladder discipline).

Pins: **`0b14f8acfd97fa2c750e42795249dcc981178ca4`** (nightly 2026-11-18, `package_format` 6,
`content_api` "0.2"), mixins **`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (moved from
`5a64af93…`), launcher 0.2.78. The old campaign pin `1d63e0a` does not apply to a package build.
The SDK is cached in-tree at `../_shared/sdk/0b14f8a/` and copied into `.horizon/sdk/`
(gitignored) for offline builds; it is never packed.

**Done in this order:** the retired layout was moved into
`../_shared/evidence/silentgear/retired-hnmod-0.1.0/` **before** the first build (the tool refuses
a root holding retired package paths), `src/runtime.rs` was copied with `cp` and proved with `cmp`
+ `sha256sum`, `cargo test` ran on the new crate with **no glue at all** (21 passed), and only then
was the SDK glue written — its own tests first on `todo!()` (red), then implemented (green).

### File map

| 0.1.0 (retired `.hnmod`) | 0.2.0 (flat SDK package) | Evidence / note |
|---|---|---|
| `mixins/silentgear/runtime.rs` (1,020 lines, also the crate lib) | `src/runtime.rs` — **byte-identical**, `pub mod runtime;` | `cmp` clean, sha256 `b65ff9249c14766df4f48d9c27e04642cba8b85aa88464bbe1e0c436d46d9f1c`; the packaged copy has the same hash |
| `mixins/silentgear/support.rs` (the `silentgear_state` module) + 5 hook helpers | `src/lib.rs`: one `impl Hooks`, one `ItemPart`, the component definition and the glue | helpers are gone; their bodies are functions in `src/lib.rs` |
| `mixins/silentgear/horizon-mixin.toml` (2 `[[module]]`, 5 `[[injection]]`) | no plan: `horizon-mod.toml` + typed `Hooks`/Part methods | `retired-hnmod-0.1.0/mixins/` |
| `mixins/silentgear/data/silentgear-content.hmod` + `embedded_content.rs` (AE2 `content_root` HEAD write-out to `.horizon-cache`) | **gone** | one package carries `assets/` + `data/`; nothing is embedded, written or appended to the dev list |
| `content/horizon-mod.toml` | merged into the root `horizon-mod.toml` (`id/name/version/description/authors/api/side/capabilities` + `[native]`) | `retired-hnmod-0.1.0/content-old/` |
| `content/assets/` (22 files) → `assets/` | package root, **byte-identical** | `diff -r` against the retired copy: identical |
| `content/data/` (13 files) → `data/` | package root, **byte-identical** | same `diff -r` |
| `content/PATCHES.md` | `PATCHES.md` at the package root | content provenance, kept |
| `content/silentgear.hmod` (24,569 B, 29 entries, content only) | not needed: content is inside the one package | `retired-hnmod-0.1.0/content-old/` |
| `silentgear.hnmod` (37,360 B, content embedded) | `silentgear.hmod` (**50,986 B**, 43 entries, native + content) | `retired-hnmod-0.1.0/silentgear.hnmod` |
| `compatibility.json`, `rust-toolchain.toml` | `[native] game/horizon/mixins` in the manifest; the pinned commit decides the toolchain | `retired-hnmod-0.1.0/` |
| `Cargo.toml` (`[lib] path = "mixins/…"`, `[workspace] members = ["tools/audit"]`) | `Cargo.toml` (`[lib] src/lib.rs`, one dependency: `horizon-mod-api` from `.horizon/sdk/`) | — |
| `tools/horizon.py`, `package.py`, `package.sh`, `notice.py`, `test_stage.py`, `test_template.py`, `audit/`, `hmod-load.sh`, `e2e-embed.sh`, `selftest-embed.sh`, `ladder-embed.sh` | **gone**: staging, `.hnmod` packaging, the notice injector, the plan tests and the embedded-content legs belong to the retired format | `retired-hnmod-0.1.0/tools/` |
| `AGENTS.md`, `PLAN.md` (the port's own: they instruct reading `compatibility.json` and running `tools/horizon.py`, and forbid a bare `cargo` — which the SDK ladder requires) | **retired** | `retired-hnmod-0.1.0/` |
| `Cargo.lock` | not kept: it is packed and changes the artifact | not kept (trap 5) |

**Kept and rewritten:** `README.md` (api 0.2, the SDK ladder, the missing in-game leg),
`tools/e2e.sh` (same A–E scenario, now a `GAME=` launcher-built game with `CONTROL_GAME=` and the
`SELFTEST=1` leg; the `EMBEDDED`/`.horizon-cache` legs are gone), `notes.md`, `VALIDATION.md`,
`FINDINGS.md`, `LICENSE`, `PATCHES.md`. **New:** `horizon-mod.toml`, `Cargo.toml`, `.gitignore`,
`src/lib.rs`, `LICENSE-NOTICE.md`, `silentgear.hmod`.

### Helper → hook table

| 0.1.0 injection (hook, API) | 0.2.0 |
|---|---|
| `[[module]] runtime` (the pure model, injected as `crate::game::silentgear`) | `src/runtime.rs` as an ordinary module (`pub mod runtime;`) — no injection, no planner |
| `[[module]] state` (`support.rs`, injected as `crate::game::silentgear_state`) | merged into `src/lib.rs`; the state was only functions, so no second module is needed |
| `embedded-content` (`content_root` HEAD, AE2 pattern) | **gone** — the flat `.hmod` carries its own `assets/`/`data/` |
| `component-types` (`component_types`, 65) | `Hooks::component_types` (`ComponentTypesEvent.types`) pushes `silentgear:gear` — same registration, before content loads |
| `register-commands` (`register_commands`, 8) | `Hooks::register_commands` pushes the same three usages with `Command::op(usage, 2)` |
| `perform-command` (`perform_command`, 8; raw line, `&mut bool ran`) | `Hooks::run_mod_command` returns `Flow`; the line is a typed `CommandInvocation` (`literals` + `arguments`), so `action_of` rebuilds the runtime's `Action` from named words instead of splitting text |
| `gear-tooltip` (`tooltip`, 12; a global `Hooks` hook in 0.1.0) | **`ItemPart::tooltip` on the pickaxe** — at 0.2 `tooltip` is a *scoped* hook (`scope = "item"`), not a `Hooks` method, so it is attached with `Registrar::item_part(r.item_key("silentgear:pickaxe"), GearTooltip)` |
| `component_types` + `native_set_component`/`native_component` (custom component id only) | a typed `Component` descriptor `GearTag`; `stack.set(&GearTag, tag)` / `stack.get(&GearTag)` |
| `game.held()` / `game.inventory` / `game.offhand` / `native_give_stack` | `LivingRef::hand_item(host, Hand::Main)`, `PlayerRef::inventory_slots(host)`, `PlayerRef::set_inventory_slot(host, slot, stack)`, `PlayerRef::give_stack(host, stack)` |
| `game.native_feedback(Text::literal(..))` | `host.commands().feedback(Text::literal(..))` |
| `NativeCommand::op(usage, 2)` | `Command::op(usage, 2)` |

### What changed in the glue (not in `runtime.rs`)

1. **The tooltip is an item Part, not a global hook.** It fires for stacks of
   `silentgear:pickaxe` only. That is the same set the 0.1.0 hook answered for, because assembly
   is the only path that writes the component.
2. **The command is typed.** `run_mod_command` no longer receives the raw line (`perform_command`
   is gone). `action_of` maps `literals` + named `word` arguments onto the runtime's `Action`, so
   the runtime's `parse` is still unit-tested but the live path uses the dispatcher's parse. The
   reply text and every refusal string are **byte-identical** to 0.1.0, so `tools/e2e.sh`'s
   `grep`s still match.
3. **A console invocation now answers.** 0.1.0 could only be reached from chat; a `CommandSource`
   that is not a player (console, command block, function) gets `This command needs a player.` and
   `Flow::Cancel` instead of a silent no-op.
4. **The inventory write is the engine's slot write.** Consuming a part is
   `split(1)` + `set_inventory_slot` (the off hand is slot 40, so no separate hand path), and the
   assembled stack goes back through `give_stack` — `/give`'s own path. **Deviation:** where the
   0.1.0 glue refused with "no room for the pickaxe (N left)." and refunded, `give_stack` throws
   the overflow at the player's feet, so nothing is lost; a *refused write* still refunds the three
   inputs. Recorded rather than reproduced.
5. **The stat block still cannot drive vanilla mining** (unchanged limitation, gap 1): the carried
   item is the `minecraft:iron_pickaxe` template and assembly refuses a combination the item
   cannot honour.
6. **No logger, and nothing needs one.** The retired `embedded_content.rs` reported an unwritable
   `.horizon-cache` through `log::warn!`; that path and its diagnostic are gone with the embedded
   content, and a flat package cannot fail to load its own `assets/`/`data/`. Every remaining
   diagnostic is a player-facing readout: the command's refusals and `This command needs a
   player.` Nothing is silently swallowed except a refused `set_inventory_slot`, which reports as
   the same "carry a … first." refusal the player already sees (recorded, not logged).

### The ladder (measured 2026-11-18 — every command inside a `build-slot.sh` lease)

`build-slot.sh` still speaks the retired staged tool, so each command runs **directly in the
port**; the lease supplies the slot, the thread sizing and `CARGO_INCREMENTAL=0` and nothing else.
`BUILD_LOCAL=1` is used because the brief's commands `cd ports/silentgear`, and the remote runner
already starts inside the port (a forwarded run fails at that `cd`). No `--target-dir`, no stage,
no mixins plan.

| Step | Command | Result |
|---|---|---|
| runtime only, **no glue** | `cargo test --offline` | **21 passed**, 0 failed — `sdk-test-runtime-only.log` |
| glue red | same, with `action_of`/`slot_holding`/`assemble_command` on `todo!()` | **25 passed, 4 failed** ("not yet implemented") — `sdk-test-red-glue-todo.log` |
| glue green | same | **29 passed**, 0 failed (21 `runtime::`, 8 `tests::`) — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` (**not** `--all`: that checks the fetched SDK) | `CARGOFMT_EXIT:0` — `sdk-fmt.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` | `SDK 0b14f8a … in ./.horizon/sdk`, `Built ./target/horizon-mod/silentgear.hmod` — `sdk-build.log` |
| registry check | `cargo horizon-mod check silentgear.hmod` | see the verbatim block below, **EXIT 0** — `sdk-check.log` |
| fits | `cargo horizon-mod fits silentgear.hmod --build nightly` | `Silent Gear:` / `0b14f8a  made for`, **EXIT 0** — `sdk-fits.log` |
| reproducible | a second `rm -f Cargo.lock && cargo horizon-mod build` | same 50,986 B, same SHA-256, `cmp` clean — `sdk-build-second.log`, `sdk-sha256.log` |
| runtime untouched | `cmp` against the retired file, and `unzip -p silentgear.hmod src/runtime.rs \| sha256sum` | `b65ff924…d9f1c` in all three places |

The three clippy failures the first lint run reported were mine, not the SDK's: an unusual hex
byte grouping (`0xFFAA_AA_AA`), and two `needless_borrow`s on event fields that are already
references. Fixed, then 0 warnings.

`check` output, verbatim:

```
silentgear 0.2.0 (native-mod, format native-1/0b14f8acfd97fa2c750e42795249dcc981178ca4/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)
  50986 bytes, SHA-256 c1bc5a29aef1b16184817a66a0aace9e661ea400d243aa1e0e916eadba9d1bb7, unsigned
  native source: unsandboxed; not executed by the registry check. Compile and test against the exact pinned Horizon and Mixins revisions before review.
```

`fits` output, verbatim:

```
Silent Gear:
0b14f8a  made for
```

### The package

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `silentgear.hmod` (native + content) | 50,986 B | `c1bc5a29aef1b16184817a66a0aace9e661ea400d243aa1e0e916eadba9d1bb7` | 43 |
| `silentgear.hnmod` (retired, 0.1.0) | 37,360 B | `474a5fd4a686c5b7111317c59109b465fbf98c215bb423fee70622e927cc0516` | 10 |

43 entries: `horizon-mod.toml`, `Cargo.toml`, `LICENSE`, `LICENSE-NOTICE.md`, `README.md`,
`src/lib.rs`, `src/runtime.rs`, `uses.json`, `assets/silentgear/**` (22) and `data/**` (13,
`silentgear/` and `c/`). **No `Cargo.lock`.** `notes.md`, `FINDINGS.md`, `PATCHES.md`,
`VALIDATION.md` and `tools/` are **not** packed (the packer takes the manifest, the root
documents it knows, `src/`, `assets/` and `data/`), so the content provenance a user needs travels
in `LICENSE-NOTICE.md`, which does ship.

`uses.json` (in the package, copied to `../_shared/evidence/silentgear/sdk-uses-from-package.json`)
has **179 surface entries**: **16 `hook:`** — the four this mod implements (`component_types`,
`register_commands`, `run_mod_command`, `tooltip`, with their event fields) plus the two the build
records as dependencies of the services it calls (`command` via `Commands::feedback`, `items` via
`ItemKey::id`); **18 `method:`** including `Hooks::{register, component_types, register_commands,
run_mod_command}`, `ItemPart::tooltip`, `Commands::feedback` and the three `Component` methods;
**2 `part:`** (item, entity); **2 `macro:`** (`horizon_mod`, `horizon_part`); **1
`capability:`** (`registries`); and 84 types / 39 handles / 15 traits /
1 assoc / 1 free function. Summary: `../_shared/evidence/silentgear/sdk-uses-summary.log`.

### Traps new to this port (each one cost a run here)

1. **`tooltip` is not a `Hooks` method at 0.2.** `impl Hooks { fn tooltip(..) }` fails with
   *"method `tooltip` is not a member of trait `Hooks`"*: a hook with `scope`/`key` is a **Part**
   method. The line needs `ItemPart::tooltip` and `Registrar::item_part(r.item_key(...), part)` —
   which also means a `register` hook and an item key declaration the 0.1.0 port never had.
2. **A body written with `todo!()` needs the `;` and an `allow`,** or the next statement is a
   parse error (`expected ';', found '#'`). The red run wants the stubs to *compile*, not to be a
   syntax error: a compile failure is not the fail-capability proof.
3. **`event.source` and `event.stack` are already references** — `&event.source` is a
   `needless_borrow` under `-D warnings`.
4. **`0xFFAA_AA_AA` is an `unusual_byte_groupings` error**, not a warning: write
   `0xFFAA_AAAA` (same value, equal-sized groups).
5. **`PlayerDataRefusal` has no `Display`.** Formatting a refused `give_stack` needs `{error:?}`;
   `{error}` does not compile.
6. **A `Component` descriptor is the typed route to a custom component** (`id`/`decode`/`encode`
   over `Tag`), and `ItemStack::get` reads only the stack's **patch** — no item defaults — which is
   what the 0.1.0 `native_component` read. `JavaString` is not exported: `"key".into()` infers it.
7. **`Slot` numbers, not hands, are the inventory API.** `player_inventory_slots` numbers 0..35
   main, 36..39 armour, 40 off hand, 41 body, 42 saddle; a part in an armour slot is *not* carried
   for assembly (the retired port's scan could not see one either), so the glue filters to
   `slot <= 35 || slot == 40` and takes the lowest number — which is exactly "main first, then off
   hand".
8. **`build-slot.sh` forwards `test`/`build` to the second machine, which already `cd`s into the
   port.** A forwarded command that starts `cd ports/silentgear` dies with
   *"No such file or directory"*. Either use `BUILD_LOCAL=1` (what this job did, like every
   reference SDK migration) or drop the `cd` for a forwarded run.
9. **`literals` is the matched literal path and a `word` argument keeps its registered name.**
   `silentgear assemble pickaxe iron wood` arrives as `literals = ["silentgear","assemble"]` and
   three `String` arguments named `gear`/`head`/`rod` — the same shape `framedblocks`' `/framedblocks
   camo` proves in game. A registered usage is executable at its prefixes, so a lone
   `["silentgear"]` is still handled (as help) rather than falling through.

### Changelog / supersede text (for the submission)

> **silentgear 0.2.0** — republished as a native `.hmod` with the SDK from the 2026-11-18 Nightly.
> Supersedes **#851** (`silentgear` 0.1.0, the retired `.hnmod`), closed by the format purge.
>
> What changed for `api = "0.2"`: the content and the code are **one package** — `assets/` and
> `data/` sit beside `src/` and `horizon-mod.toml`, so the AE2 embedded-content trick, its
> `content_root` injection and the `.horizon-cache` write-out are gone. The plan file, the four
> per-hook helper files and the `support` module are replaced by one `#[mod_api::horizon_mod] impl
> Hooks` (typed `component_types`, `register_commands`, `run_mod_command`) plus an `ItemPart`
> for the tooltip, which is a scoped item hook at this API. The custom `silentgear:gear` component
> is now a typed `Component` descriptor. `/silentgear assemble|stats|help` and the item tooltip
> behave as before, with byte-identical readouts; the pins are `0b14f8a…` / `e59da90…` and the
> version is the port's own **0.2.0**. `src/runtime.rs` is byte-identical to 0.1.0 (same SHA-256),
> and `cargo test` is 29 passed / 0 failed with clippy 0 warnings. **No in-game run for this
> version**: this machine has no `horizon-launcher`, so no game at the pinned SDK exists yet.


`cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` were
run before hand-back (see the table); `#[expect(..., reason)]` is used only
where the injected module would otherwise report dead code.

## Recut to pin `11cd443` (0.2.1, 2026-12-11)

Re-cut of the frozen 0.2.0 package (pin `0b14f8a…`, assets 404) at Horizon
**`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** via
`ports/tools/repin-port.sh silentgear --bump patch --apply` (dry-run saved first;
diff = manifest version `0.2.0` → `0.2.1` and `[native] horizon` only, plus the
per-port `.horizon/sdk` staged at the new pin). `Cargo.toml`'s package version was
raised to `0.2.1` to match the manifest (the repin script leaves that to the
agent; peers keep the two equal). **`src/runtime.rs` is byte-identical**
(sha256 `b65ff9249c14766df4f48d9c27e04642cba8b85aa88464bbe1e0c436d46d9f1c`, in the
tree and inside the package) and **no glue fix was forced**: the additive delta
compiled clean, including the launcher's native build. Evidence:
`ports/_shared/evidence/silentgear/repin-11cd443/`.

| Step | Result |
|---|---|
| unit | `cargo test --offline` — **29 passed, 0 failed**, EXIT:0 (`test2.log`) |
| clippy | `cargo clippy --all-targets --offline -- -D warnings` — EXIT:0, 0 warnings (`clippy.log`) |
| fmt | `cargo fmt --check` — EXIT:0 (`fmt.log`) |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build` twice — **byte-identical**, `cmp` clean, EXIT:0 (`build1b.log`, `build2b.log`) |
| check | `cargo horizon-mod check` — `silentgear 0.2.1 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, EXIT:0 (`check2.log`) |
| fits | `cargo horizon-mod fits --build 11cd4438…` with `HORIZON_SDK_BASE=…/sdk/11cd443/channel` — `11cd443  made for`, EXIT:0 (`fits2.log`) |
| verify | `python3 ports/tools/verify-sdk-package.py silentgear` — **1/1 verified**, EXIT:0 (`verify-sdk-final.log`; note it must run from the campaign root) |
| launcher build | `launcher-game.sh build silentgear` — `native-11cd443-c6a9559b9213 built`, silentgear 0.2.1, EXIT:0 (`native-build.log`) |

All compile steps ran in `build-slot.sh` leases (`BUILD_LOCAL=1`,
`CARGO_INCREMENTAL=0`); the in-game legs ran through
`launcher-game.sh run silentgear`, which leases `build-slot.sh --step e2e`.

### In-game run at `11cd443` (gap 0 closed)

Default leg (`e2e-default.log`, PASS + `EXIT:0`), parsed values verbatim:

- control game (same Nightly, no package): `give @s silentgear:pickaxe_blueprint 1`
  answers `Unknown item 'silentgear:pickaxe_blueprint'` and the count stays 0 —
  the ids come from the package;
- A: `refusal: carry a silentgear:pickaxe_head first.`
- B: `Assembled silentgear:pickaxe from iron and wood: durability=250/250
  harvest_speed=6 enchantment_value=14 tier=iron`; `/silentgear stats` reads back
  `durability=250/250 harvest_speed=6 enchantment_value=14 tier=iron`; the held
  stack carries `silentgear:gear` with `durability:250, enchantment_value:14,
  harvest_speed:6.0d, harvest_tier:"iron"`, parts iron `main` + wood `rod`;
- C: survival `ctl break` on stone → `ticks:8`, drops `{"minecraft:cobblestone":1}`,
  held damage 0 → 1 (`durability_left:249`, `max_damage:250`);
- D: a stick in the same 16-tick budget → timeout, block stays stone, no drop;
- E: `refusal: a silentgear:axe_head is not a silentgear:pickaxe_head.`

`SELFTEST=1` leg (`e2e-selftest.log`; the harness's `fail()` now dumps the game
log before its `FAIL:` line so the verdict stays in the log tail — `tools/` is
not packed, package unchanged): same assembly and break (`ticks:8`, damage
1) then `FAIL: the pickaxe's damage is 1, expected 2` + `EXIT:1` — the assertion
can fail. No screenshot was taken (headless `--offscreen` count/command
assertions only); no visual claim is made. Gaps 1–8 are **not** closed by this
run: only the iron combination is functional, and no trait, other-gear or
per-stack-stat behaviour is claimed.

### Package (0.2.1)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 50,982 | `02a6743dd2824f1975459368f92485882932cced2bbd3cd93019b30f3b8aafce` |

43 entries, no packed `Cargo.lock`. Publishable: **yes** by licence (MIT,
rank 0) and by the green ladder above; not published by this slice (the
orchestrator appends it to the retained MR).

### Stale logs

Two 0-byte evidence logs (`fmt.log`, `fmt-helper.log`, 2026-11-10) were
**rename-preserved** as `*.stale-0byte-2026-11-10` in the evidence dir,
disclosed here; they were not hand-edited. Fresh fmt evidence for 0.2.1 is
`repin-11cd443/fmt.log` (EXIT:0).

### Changelog (0.2.1)

Re-cut at pin `11cd443` (from retired `0b14f8a`): manifest and Cargo version
`0.2.1`, no behaviour change — `src/runtime.rs` byte-identical, glue unchanged,
iron pickaxe assembly/stats/mining re-proven in game on a launcher-built game
(default PASS, SELFTEST `EXIT:1`, control game refuses the ids).

## Per-stack tool stats (0.2.2, 2026-12-11)

Gap 1 re-measured at pin `11cd443` from the pin checkout and SDK surface, then
closed for the four stats. Evidence: `../_shared/evidence/silentgear/perstack/`
(`surface-verdicts.md` holds the full chain).

| Stat | Engine read at `11cd443` | Per-stack driver now |
|---|---|---|
| Mining speed | Item rule first (`items.rs:1401-1432`); stack `minecraft:tool` patch read before it (1410-1415) | **`player_break_speed` hook** (stamped, `surface.json` `hook:player_break_speed`): write-back honoured — dispatch copies `new_speed` back (`mod_api_generated.rs:18472`) and `hand.rs:555-570` feeds it to `destroy_progress`. Glue rescales by gear speed/6 (`runtime::rescaled_speed`) reading the held `silentgear:gear` component (event carries only the player entity id: server = acting/`server_players`, client = local player). Exact with no efficiency; proportional with one (documented deviation) |
| Correct-for-drops | Stack `minecraft:tool` patch first (`items.rs:1435-1462`, `as_bool` at `dynamic.rs:118-119`), else item rules | Assembly writes the patch (`runtime::tool_patch` via `ItemStack::apply_components`, pub at `item_stack.rs:341`): rule 0 `#minecraft:incorrect_for_<tier>_tool` false, rule 1 `#minecraft:mineable/pickaxe` true — vanilla's own per-tier template shape (26.3 `items.json`) |
| Wear per block | Stack patch `damage_per_block` (`items.rs:1497-1515`, default 1), else item | Patch writes `damage_per_block: 1` explicitly (every vanilla pickaxe and Silent Gear digger wears 1) |
| Max damage | Stack `minecraft:max_damage` patch first (`durability.rs:29-31`), else item (250) | Patch writes the folded durability; measured held `max_damage` 1561 on the diamond gear |

The fold re-derived from the jar's `silentgear_materials/*.json` (carry work):
diamond main 1561.0 / 8.0 / 10.0, tier diamond; wood rod carries traits only, so
diamond+wood folds to exactly **1561 / 8 / 10** (the runtime test already
asserted this). The patch's rule speed deliberately stays the item's 6.0f (see
the held components in the e2e log) so the hook's rescale never double-applies;
the engine's speed read therefore still comes from the item and the hook owns
the per-stack part — which the in-game isolation below proves.

Refusal rule now: any structurally valid fold assembles (missing/duplicate
part, non-gear material, zero durability, unknown material, wrong gear type
still refused). Enchantment value is the one remaining item-level stat
(14, iron; gap 7): the component's 10 on a diamond gear is a readout the
enchanting table does not honour yet, disclosed here rather than hidden.

In-game run at `11cd443` on the launcher-built 0.2.2 game (`e2e-default.log`,
PASS + `EXIT:0`; headless, no screenshot taken or claimed):

- control game refuses the ids (as 0.2.1);
- B/C iron legs re-proven: stats `250/250 harvest_speed=6 … tier=iron`, held
  components carry the new patch (`minecraft:max_damage:250`, tool rules with
  `incorrect_for_iron_tool`), survival stone break **`ticks:8`**, cobblestone
  drop, damage 0→1;
- D stick control breaks nothing in the same 16-tick budget; E axe head refused;
- F diamond: `Assembled … from diamond and wood: durability=1561/1561
  harvest_speed=8 enchantment_value=10 tier=diamond`; selected by its
  `durability:1561` component (hotbar slot 6); held `max_damage:1561`,
  `durability_left:1561`, components show `minecraft:max_damage:1561` and the
  diamond incorrect-tag rule with patch `speed:6.0f`; survival stone break
  **`ticks:6`** (strictly below iron's 8 — with patch speed 6.0f the 6 can
  only come from the hook's ×8/6), cobblestone drop, damage 0→1
  (`durability_left:1560`).

`SELFTEST=1` (`e2e-selftest.log`): phases A–E pass (iron re-proven at 8 in the
same run), then F inverts the tick expectation (8, the iron value) →
`FAIL: the diamond pickaxe's ticks are 6, expected 8 (iron: 8)` + `EXIT:1`.
Note the selftest meaning changed: it now inverts the diamond tick assertion
instead of the iron damage one; the damage-1 assertion is unflipped in both
gears and proven in the default leg.

Ladder (all in `build-slot.sh` leases, `CARGO_INCREMENTAL=0`; `BUILD_LOCAL=1`
only for the in-port compile steps, as prior slices required — the launcher
legs lease themselves): unit **33 passed** (was 29; red first:
`test-red.log` 14× E0425 + the diamond-acceptance assertion), clippy
`-D warnings` EXIT:0, `cargo fmt --check` EXIT:0, package ×2 byte-identical
(`cmp` clean), `check` EXIT:0, `fits` EXIT:0 (`11cd443  made for`),
`verify-sdk-package.py` 1/1 EXIT:0, launcher `native-11cd443-… built`
(silentgear 0.2.2) EXIT:0.

### Package (0.2.2)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 54,256 | `46d765c9e3d79d6c53035be6eb50c11a7306e95bd2c549fea7a9768fdc3a3723` |

43 entries, no packed `Cargo.lock`. Publishable: **yes** by licence (MIT,
rank 0) and by the green ladder + in-game run above; not published by this
slice (the orchestrator appends it to the retained MR).

### Changelog (0.2.2)

Per-stack tool stats at pin `11cd443`: `player_break_speed` hook rescales
destroy speed from the held gear component (diamond+wood: stone in 6 ticks vs
iron's 8, same harness), and assembly writes the stack's `minecraft:tool` /
`minecraft:max_damage` patch so correct-for-drops (per-tier incorrect-block
tags), wear 1 and folded durability (1561) are honoured by the engine. The
iron-only refusal is lifted for every structurally valid fold; enchantment
value stays the item's 14 (gap 7). Unit 29→33, red-first TDD.

## Tier-gated correct-for-drops proof (gap 1 remainder — evidence-only, 2026-12-11)

The tier gate itself is now break-proven in game on the delivered **0.2.2**
bytes. No product code changed and **no version was bumped**: the
`minecraft:tool` patch the 0.2.2 assembly writes produces exactly the gated
outcome, so per the evidence-only ruling this slice adds proof, not a
publication. Evidence: `../_shared/evidence/silentgear/obsidian/`
(`derivation.md`, `e2e-default.log`, `e2e-selftest.log`, ladder logs).

Derivation (stated before playing, in `derivation.md`, re-verified this
slice against the prepared 26.3 resources and the pin checkout): obsidian
hardness 50.0, `requires_tool: true`; obsidian ∈ `#minecraft:needs_diamond_tool`
⊂ `#minecraft:incorrect_for_iron_tool`, and ∉
`#minecraft:incorrect_for_diamond_tool` (empty); obsidian ∈
`#minecraft:mineable/pickaxe`. Engine: `destroy_progress = speed / hardness /
(harvest ? 30 : 100)` (`crates/horizon-items/src/mining.rs:74-78`), harvest
from the stack's `minecraft:tool` patch first (`items.rs:1401-1462`,
`hand.rs:527-570`). Expected: diamond (speed 8 via the hook over the 6.0
patch) ceil(50·30/8) = **188 ticks**, drop; iron (speed 6, incorrect →
÷100) ceil(50·100/6) = **834 ticks**, no drop in budget. Budget fixed before
playing and identical for both gears: `ctl break --timeout 12` (≈240 ticks).

In-game run at `11cd443` on the launcher-built 0.2.2 game (`e2e-default.log`,
PASS + `EXIT:0`; headless, no screenshot taken or claimed), parsed values:

- G iron half: held patch carries `#minecraft:incorrect_for_iron_tool`
  (correct:false) before `#minecraft:mineable/pickaxe`; survival dig times
  out at `ticks:240`, block still `minecraft:obsidian`, no drops, held
  damage **0** (834 needed — the pair can fail independently of H).
- C iron stone re-proven in the same run: **`ticks:8`**, cobblestone drop,
  damage 0→1. D stick: 16-tick timeout, stone intact. E axe head refused.
- F diamond stone re-proven: held `max_damage:1561`, patch rule
  `#minecraft:incorrect_for_diamond_tool`, break **`ticks:6`** (patch speed
  6.0f, so the 6 is the hook's ×8/6), cobblestone drop, damage 0→1.
- H diamond half (second, fresh diamond gear, damage 0 asserted before the
  dig): obsidian breaks at **`ticks:188`** exactly as derived, drops
  `{"minecraft:obsidian":1}` (on ground, parsed), damage 0→1.

`SELFTEST=1` (`e2e-selftest.log`) inverts the iron-timeout expectation at G
(expects the block broken) → `FAIL: SELFTEST inverted the iron-obsidian
timeout expectation: the block should be broken but is minecraft:obsidian
(iron needs 834 ticks for obsidian)` + `EXIT:1`. The assertion can fail.

Harness finding (not a product defect): the first two default runs read
188 on one leg and +5 on the next completed-break leg (11 vs 6 ticks stone,
193 vs 188 obsidian; `e2e-default-run1-aim11.txt`,
`e2e-default-run2-193.txt`). Root cause in the pin, not the gear:
`network/remote/mining.rs` sets a 5-tick destroy delay when a break
completes (line 206) and burns it only on continue-attack ticks (lines
51-54), so the *next* dig — however much wall time passes — starts 5 ticks
late; a timeout dig consumes the delay without setting a new one. The
harness now burns those 5 ticks with a sacrificial 0.75 s timeout dig on
the same obsidian before H (block intact, gear damage 0, both asserted;
15 ticks elapsed), after which H reads exactly 188. `tools/e2e.sh` is not
packed, so the package is unchanged.

Ladder (all in `build-slot.sh` leases, `CARGO_INCREMENTAL=0`; `BUILD_LOCAL=1`
only for the scoped in-port compile steps — test/clippy/fmt/package/check/
fits — as prior slices required; the launcher legs lease themselves):
unit **33 passed**, clippy `-D warnings` EXIT:0, `cargo fmt --check` EXIT:0,
package ×2 byte-identical to each other **and to the delivered 0.2.2 file**
(`cmp` clean), `check` EXIT:0, `fits` EXIT:0 (`11cd443  made for`),
`verify-sdk-package.py` 1/1 EXIT:0, launcher e2e legs above EXIT:0 /
SELFTEST EXIT:1. Package: `silentgear.hmod` **54,256 B**, sha256
`46d765c9e3d79d6c53035be6eb50c11a7306e95bd2c549fea7a9768fdc3a3723` —
unchanged from 0.2.2. Publishable: **yes** by licence (MIT, rank 0) and by
the green ladder + in-game proof; nothing new to publish (evidence-only —
the 0.2.2 record already stands; the orchestrator owns any append).

## Second gear: the axe (0.2.3, 2026-12-11)

Gap 2's second gear on the pickaxe drivers. Evidence:
`../_shared/evidence/silentgear/axe/` (`derivation.md`, stated before
playing; `test-red.log`, `test-green.log`, ladder logs, `e2e-default.log`,
`e2e-selftest.log`).

Derivation (jar + pin tag data, in `derivation.md`): gear type
`silentgear:axe`, part `silentgear:axe_head` (`main`) + `silentgear:rod`,
blueprint `silentgear:axe_blueprint`; folds identical to the pickaxe's
(iron 250/6/14/iron, diamond 1561/8/10/diamond — same material `main`
stats, wood rod traits only), and identical to vanilla's iron/diamond axe
components in 26.3. The hard-coded `#minecraft:mineable/pickaxe` string in
`tool_patch` was the only pickaxe-specific branching; it is now the gear's
mineable tag (`mineable/pickaxe` | `mineable/axe`), and `supported()`
accepts both gear types. Both items are declared from vanilla's iron
templates (patch speed 6.0), so the hook rescale base is unchanged. No new
hook was needed.

Gate verdict: the pin's `#minecraft:mineable/axe` ∩
`#minecraft:incorrect_for_iron_tool` (= `#minecraft:needs_diamond_tool`) is
**empty** (measured over the prepared 26.3 tag files), so no obsidian-class
incorrect-tag gate exists on the axe axis. The gate is the hardest axe
block by the speed window instead: `minecraft:creaking_heart` (hardness
10.0, ∈ `#minecraft:mineable/axe`): diamond ceil(10·30/8) = **38 ticks**,
iron ceil(10·30/6) = **50 ticks**, identical budget **44 ticks** (2.2 s;
renders 44–45 elapsed ticks). Oak log (hardness 2.0): diamond **8**, iron
**10** ticks. Every axe break leg burns the +5 destroy delay first (the
obsidian slice's pattern, here 0.25 s digs on the target), asserted
intact/unworn, exact-tick assertions kept.

In-game run at `11cd443` on the launcher-built 0.2.3 game (`e2e-default.log`,
PASS + `EXIT:0`; headless, no screenshot taken or claimed), parsed values:

- J: `Assembled silentgear:axe from iron and wood: durability=250/250
  harvest_speed=6 enchantment_value=14 tier=iron`; held patch carries
  `#minecraft:incorrect_for_iron_tool` + `#minecraft:mineable/axe`,
  `gear_type:"silentgear:axe"`.
- I: `refusal: a silentgear:pickaxe_head is not a silentgear:axe_head.` —
  the cross-gear matrix (E is the other half), count unchanged.
- J2 iron axe vs oak log: **`ticks:10`**, drop `{"minecraft:oak_log":1}`,
  damage 0→1.
- K iron axe vs creaking heart: timeout at the shared budget
  (`ticks:44`, error timed out), block intact, no drops, damage unchanged
  (1) — iron needs 50.
- L diamond axe: 1561/8/10, held `max_damage:1561`, patch
  `#minecraft:incorrect_for_diamond_tool` + `#minecraft:mineable/axe`.
- M diamond axe vs oak log: **`ticks:8`**, drop 1, damage 0→1.
- N diamond axe vs creaking heart (same gear): **`ticks:38`** exactly as
  derived, drops `{"minecraft:resin_clump":2}` (1–3 by loot), damage 1→2.
- Pickaxe legs green in the same run: iron stone 8, diamond stone 6,
  obsidian 188/timeout, stick control, E refusal.

`SELFTEST=1` (`e2e-selftest.log`): every pickaxe and axe leg passes through
M, then N expects the iron value 50 → `FAIL: the diamond axe's gate ticks
are 38, expected exactly 50 …` + `EXIT:1`.

Harness findings (not product defects): the launcher game cache was stale
(0.2.2) on the first two runs — `launcher-game.sh run` reused it until
`--rebuild`; preserved as `e2e-default-stale-0.2.2.txt`. Phase E's leftover
axe head and the full hotbar at L were cleared with the vanilla `clear`
command so consumption/refusal counts stay exact
(`e2e-default-run3-harness-count.txt`, `e2e-default-run4-hotbar.txt`).

Ladder (all in `build-slot.sh` leases, `CARGO_INCREMENTAL=0`; `BUILD_LOCAL=1`
only for the scoped in-port compile steps — test/clippy/fmt/package ×2/
check/fits — as prior slices required; the launcher legs lease themselves
with `BUILD_LOCAL` unset): unit **35 passed** (was 33; red first:
`test-red.log` 33 passed + the 2 axe assertions failing), clippy
`-D warnings` EXIT:0, `cargo fmt --check` EXIT:0, package ×2 byte-identical
(`cmp` clean), `check` EXIT:0 (`silentgear 0.2.3`), `fits` EXIT:0
(`11cd443  made for`), `verify-sdk-package.py` 1/1 EXIT:0, launcher legs
above EXIT:0 / SELFTEST EXIT:1.

### Package (0.2.3)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 57,257 | `317710a90671d4d2cfee35b90fa0fec2b02bf615c6fb77db55936cd22ae329f5` |

51 entries (was 43; +8 axe files), no packed `Cargo.lock`. Publishable:
**yes** by licence (MIT, rank 0) and by the green ladder + in-game run
above; not published by this slice (the orchestrator appends it to the
retained MR).

### Changelog (0.2.3)

Second gear: `silentgear:axe` assembles from `axe_blueprint` + `axe_head`
+ rod (iron 250/6/14 and diamond 1561/8/10 folds) on the existing
`player_break_speed` hook + per-tier patch drivers — the patch's mineable
rule now names the gear's tag (`#minecraft:mineable/axe` at patch speed
6.0f) and `supported()` accepts pickaxe and axe folds; cross-gear head
refusals both ways. Proven in game: diamond axe breaks an oak log in
exactly 8 ticks (iron 10) with drop + 1 damage, and breaks a creaking
heart in exactly 38 ticks inside the shared 44-tick budget where the iron
axe times out intact (needs 50). Unit 33→35, red-first TDD.

## Third gear: the shovel (0.2.4, 2026-12-11)

Gap 2's third gear on the pickaxe/axe drivers. Evidence:
`../_shared/evidence/silentgear/shovel/` (`derivation.md`, stated before
playing and amended with the measured gate-budget correction;
`test-red.log`, `test-green.log`, ladder logs, `e2e-default.log`,
`e2e-selftest.log`).

Derivation (jar + pin data, in `derivation.md`): gear type
`silentgear:shovel`, part `silentgear:shovel_head` (`main`) +
`silentgear:rod`, blueprint `silentgear:shovel_blueprint` (recipe
pattern `#`/`/`/`); folds identical to pickaxe/axe (iron 250/6/14/iron,
diamond 1561/8/10/diamond) and identical to vanilla's iron/diamond
shovel components in 26.3 (measured `items.json`: tool rules rule 0
`#minecraft:incorrect_for_<tier>_tool` false, rule 1
`#minecraft:mineable/shovel` true at speed 6.0/8.0; the iron template
also carries `minecraft:block_transformer: minecraft:shovel`, inherited
with the template and not exercised or claimed here).
`tool_patch`'s mineable tag is now the gear's
(`mineable/pickaxe` | `mineable/axe` | `mineable/shovel`), `supported()`
accepts all three, the tooltip Part attaches to the shovel too, and
`gear_spec`'s cross-gear refusal now names the first carried wrong head
from the gear's other-heads list. No new hook.

Tag census (measured over the prepared 26.3 tag files):
`#minecraft:mineable/shovel` closure = 36 blocks; its intersection with
**every** `#minecraft:incorrect_for_<tier>_tool` (wooden 108, stone 17,
iron 5, diamond 0, gold 108, netherite 0) is **empty**, so no
obsidian-class gate exists on the shovel axis either. The gate is the
hardest mineable/shovel block by the speed window:
**`minecraft:muddy_mangrove_roots`** (hardness 0.7, the maximum;
`requires_tool` false): diamond ceil(0.7·30/8) = **3 ticks**, iron
ceil(0.7·30/6) = **4 ticks**, identical budget **3 ticks** (0.15 s,
tick-synchronised start — see harness findings). Dirt-class leg:
**`minecraft:dirt`** (0.5): diamond **2**, iron **3** ticks. Every
shovel break leg burns the +5 destroy delay first where a completed
break set it (0.25 s on the target, asserted intact/unworn) — except
the diamond dirt leg, whose predecessor was a timeout dig (no delay
left to burn; a burn would mine the 2-tick dirt itself, run 3).

In-game run at `11cd443` on the launcher-built 0.2.4 game
(`e2e-default.log`, PASS + `EXIT:0`; headless, no screenshot taken or
claimed), parsed values:

- O: `a silentgear:pickaxe_head is not a silentgear:shovel_head.` and
  `a silentgear:axe_head is not a silentgear:shovel_head.` — both
  verbatim, counts unchanged (E/I are the other halves, green in the
  same run).
- P: `Assembled silentgear:shovel from iron and wood: durability=250/250
  harvest_speed=6 enchantment_value=14 tier=iron`; held patch carries
  `#minecraft:incorrect_for_iron_tool` + `#minecraft:mineable/shovel`,
  `gear_type:"silentgear:shovel"`.
- Q: iron shovel vs dirt **`ticks:3`**, drop `{"minecraft:dirt":1}`,
  damage 0→1.
- R: iron shovel vs muddy mangrove roots timeout at the shared budget
  (`ticks:3`, error timed out), block intact, no drops, damage
  unchanged (1) — iron needs 4.
- S: diamond shovel 1561/8/10, held `max_damage:1561`, patch
  `#minecraft:incorrect_for_diamond_tool` + `#minecraft:mineable/shovel`.
- T: diamond shovel vs dirt **`ticks:2`**, drop 1, damage 0→1.
- U: diamond shovel vs muddy mangrove roots **`ticks:3`** in the same
  budget, ground drop count 1 (asserted via `ctl entities` after a
  wait — see harness findings), damage 1→2.
- Pickaxe and axe legs green in the same run: stone 8/6, obsidian
  188/timeout-240, oak log 10/8, creaking heart 38/timeout-44, stick
  control, E/I refusals.

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through T, then U
expects the iron value 4 → `FAIL: the diamond shovel's gate ticks are
3, expected exactly 4 …` + `EXIT:1`. (The selftest point moved from the
axe gate N to the shovel gate U; N now always expects 38.)

Harness findings (not product defects; logs preserved in the evidence
dir): run 1 — the K leg's creaking heart occluded the R dig's ray
(cleared before R); run 2 — the first gate budget (0.175 s) let the
iron 4th tick land before the deadline (budget tightened to 0.15 s,
derivation amended); run 3 — T's burn dig mined the dirt itself
because R's timeout had already consumed the delay (burn removed at
T); run 4 — J2's oak-log drop merged with M's (`oak_log:2`; ground
items now cleared before the same-item repeat breaks F/M/T); run 5 —
U's break reply raced the deadline (`drops:{}`, stale damage snapshot;
drop/wear now asserted independently after a wait, both confirmed);
runs 6–7 — R's 4th tick beat the 0.15 s deadline at unfavourable tick
phase (a `wait 1` tick-sync before each gate dig fixed it; run 8 PASS).

Ladder (all in `build-slot.sh` leases, `CARGO_INCREMENTAL=0`;
`BUILD_LOCAL=1` only for the scoped in-port compile steps — one
combined lease for fmt-apply/test/clippy/fmt-check/package×2/check/
fits; the launcher legs lease themselves with `BUILD_LOCAL` unset):
unit **37 passed** (was 35; red first: `test-red.log` 35 passed + the 2
shovel assertions failing), clippy `-D warnings` EXIT:0,
`cargo fmt --check` EXIT:0, package ×2 byte-identical (`cmp` clean),
`check` EXIT:0 (`silentgear 0.2.4`), `fits` EXIT:0 (`11cd443  made
for`), `verify-sdk-package.py` 1/1 EXIT:0, launcher legs above EXIT:0 /
SELFTEST EXIT:1.

### Package (0.2.4)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 61,554 | `b1e5144faabf67b478e960bad30dcdfffad0ecb81efa7ff33489219e61347c3d` |

64 entries (was 51; +13 shovel files), no packed `Cargo.lock`.
Publishable: **yes** by licence (MIT, rank 0) and by the green ladder +
in-game run above; not published by this slice (the orchestrator
appends it to the retained MR).

### Changelog (0.2.4)

Third gear: `silentgear:shovel` assembles from `shovel_blueprint` +
`shovel_head` + rod (iron 250/6/14 and diamond 1561/8/10 folds) on the
existing `player_break_speed` hook + per-tier patch drivers — the
patch's mineable rule now names the gear's tag
(`#minecraft:mineable/shovel` at patch speed 6.0f), `supported()`
accepts pickaxe/axe/shovel, the tooltip attaches to the shovel, and
cross-gear head refusals name the first carried wrong head. Proven in
game: diamond shovel breaks dirt in exactly 2 ticks (iron 3) with drop
+ 1 damage, and breaks muddy mangrove roots (hardness 0.7, the hardest
`#minecraft:mineable/shovel` block) in exactly 3 ticks inside the
shared 3-tick budget where the iron shovel times out intact (needs
4). Unit 35→37, red-first TDD.

## Fourth gear: the hoe (0.2.5, 2026-12-11)

Gap 2's fourth gear on the pickaxe/axe/shovel drivers. Evidence:
`../_shared/evidence/silentgear/hoe/` (`derivation.md`, stated before
playing; `test-red.log`, `test-green.log`, ladder logs, `e2e-default.log`,
`e2e-selftest.log`, preserved harness-flake runs). The derivation, code,
content and the default in-game run were prepared by a predecessor
session that died with a lease queued; this slice inventoried that tree,
adopted the verified phases unchanged, re-ran the combined ladder fresh
(byte-identical package) and completed the missing SELFTEST leg.

Derivation (jar + pin data, in `derivation.md`): gear type
`silentgear:hoe`, part `silentgear:hoe_head` (`main`) + `silentgear:rod`,
blueprint `silentgear:hoe_blueprint` (recipe pattern `##`/` /`/` /`);
folds identical to pickaxe/axe/shovel (iron 250/6/14/iron, diamond
1561/8/10/diamond) and identical to vanilla's iron/diamond hoe
components in 26.3 (measured `items.json`: tool rules rule 0
`#minecraft:incorrect_for_<tier>_tool` false, rule 1
`#minecraft:mineable/hoe` true at speed 6.0/8.0; the iron template also
carries `minecraft:block_transformer: minecraft:hoe` (tilling),
inherited with the template and not exercised or claimed here).
`tool_patch`'s mineable tag is now the gear's (`mineable/pickaxe` |
`mineable/axe` | `mineable/shovel` | `mineable/hoe`), `supported()`
accepts all four, the tooltip Part attaches to the hoe too, and
`gear_spec`'s cross-gear refusal names the first carried wrong head
from the gear's other-heads list (now a slice over all three other
heads for the hoe). No new hook.

Tag census (measured over the prepared 26.3 tag files):
`#minecraft:mineable/hoe` closure = 33 blocks; its intersection with
**every** `#minecraft:incorrect_for_<tier>_tool` (wooden 108, stone 17,
iron 5, diamond 0, gold 108, netherite 0) is **empty**, so no
obsidian-class incorrect-tag gate exists on the hoe axis either. The
gate is the hardest mineable/hoe block by the speed window:
**`minecraft:sculk_catalyst`** (hardness 3.0, joint maximum with
sculk_shrieker; `requires_tool` false): diamond ceil(3.0·30/8) =
**12 ticks**, iron ceil(3.0·30/6) = **15 ticks**, identical budget
**13 ticks (0.65 s, the window midpoint)** with a tick-synchronised
start. Its loot drops itself only under `minecraft:tool/can_silk_touch`,
so the diamond gate leg asserts exactly that: `drops:{}` on a completed
break. Dirt-class leg: **`minecraft:hay_block`** (0.5, ∉ dirt itself
∉ `#minecraft:mineable/hoe`): diamond **2**, iron **3** ticks. Every
hoe break leg burns the +5 destroy delay first where a completed break
set it (0.25 s on the target, asserted intact/unworn) — except the
diamond hay leg, whose predecessor was the iron gate timeout (no delay
left; a burn would mine the 2-tick hay block itself, the shovel slice's
run-3 finding).

In-game run at `11cd443` on the launcher-built 0.2.5 game
(`e2e-default.log`, PASS + `EXIT:0`; headless, no screenshot taken or
claimed), parsed values:

- V: `a silentgear:pickaxe_head is not a silentgear:hoe_head.`,
  `a silentgear:axe_head is not a silentgear:hoe_head.` and
  `a silentgear:shovel_head is not a silentgear:hoe_head.` — all three
  verbatim, hoe count unchanged (E/I/O are the other halves, green in
  the same run).
- W: `Assembled silentgear:hoe from iron and wood: durability=250/250
  harvest_speed=6 enchantment_value=14 tier=iron`; held patch carries
  `#minecraft:incorrect_for_iron_tool` + `#minecraft:mineable/hoe`,
  `gear_type:"silentgear:hoe"`.
- X: iron hoe vs hay block **`ticks:3`**, drop `{"minecraft:hay_block":1}`,
  damage 0→1.
- Y: iron hoe vs sculk catalyst timeout at the shared budget
  (`ticks:13`, error timed out), block intact, no drops, damage
  unchanged (1) — iron needs 15.
- Z: diamond hoe 1561/8/10, held `max_damage:1561`, patch
  `#minecraft:incorrect_for_diamond_tool` + `#minecraft:mineable/hoe`.
- AA: diamond hoe vs hay block **`ticks:2`**, drop 1, damage 0→1.
- AB: diamond hoe vs sculk catalyst **`ticks:12`** in the same budget,
  `drops:{}` (silk-touch-only loot, as derived), damage 1→2.
- Pickaxe, axe and shovel legs green in the same run: stone 8/6,
  obsidian 188/timeout-240, oak log 10/8, creaking heart 38/timeout-44,
  dirt 3/2, muddy mangrove roots 3/timeout-3, stick control, E/I/O
  refusals.

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through AA, then AB
expects the iron value 15 → `FAIL: the diamond hoe's gate ticks are 12,
expected exactly 15 (hardness 3.0, speed 8, ÷30; iron needs 15)` +
`EXIT:1`. (The selftest point moved from the shovel gate U to the hoe
gate AB; U now always expects 3.)

Harness findings (not product defects; logs preserved in the evidence
dir): default run 1 — an obsidian block occluded the hay dig's ray;
run 2 — the hay block was out of reach from the dig position; run 3 —
the shovel gate R flaked (iron's 4th tick beat the 3-tick budget), as in
the shovel slice's runs 6–7; the rerun (run 4) PASSED as above. The
SELFTEST leg then flaked twice more at the same shovel gate R
(`e2e-selftest-run1-shovelgate.txt`, `e2e-selftest-run2-shovelgate.txt`)
before passing every leg through AA and failing at AB as designed
(run 3, preserved as `e2e-selftest.log`). The 0.15 s shovel budget's
one-tick window remains phase-sensitive under load despite the
tick-synchronised start; the assertion was never weakened.

Ladder (all in `build-slot.sh` leases, `CARGO_INCREMENTAL=0`;
`BUILD_LOCAL=1` only for the scoped in-port compile steps — one
combined lease for fmt-apply/test/clippy/fmt-check/package×2/check/
fits, re-run fresh by this slice over the predecessor's tree; the
launcher legs lease themselves with `BUILD_LOCAL` unset): unit **39
passed** (was 37; red first: `test-red.log` 37 passed + the 2 hoe
assertions failing), clippy `-D warnings` EXIT:0, `cargo fmt --check`
EXIT:0, package ×2 byte-identical (`cmp` clean), `check` EXIT:0
(`silentgear 0.2.5`), `fits` EXIT:0 (`11cd443  made for`),
`verify-sdk-package.py` 1/1 EXIT:0, launcher legs above EXIT:0 /
SELFTEST EXIT:1.

### Package (0.2.5)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 65,491 | `04abadeee733276917a81d6ee238d06a4dfcf643c2f6b0fda5b2c450890ddc7c` |

77 entries (was 64; +13 hoe files), no packed `Cargo.lock`.
Publishable: **yes** by licence (MIT, rank 0) and by the green ladder +
in-game run above; not published by this slice (the orchestrator
appends it to the retained MR).

### Changelog (0.2.5)

Fourth gear: `silentgear:hoe` assembles from `hoe_blueprint` +
`hoe_head` + rod (iron 250/6/14 and diamond 1561/8/10 folds) on the
existing `player_break_speed` hook + per-tier patch drivers — the
patch's mineable rule now names the gear's tag (`#minecraft:mineable/hoe`
at patch speed 6.0f), `supported()` accepts pickaxe/axe/shovel/hoe, the
tooltip attaches to the hoe, and cross-gear head refusals name the
first carried wrong head. Proven in game: diamond hoe breaks a hay
block in exactly 2 ticks (iron 3) with drop + 1 damage, and breaks a
sculk catalyst (hardness 3.0, the joint-hardest `#minecraft:mineable/hoe`
block) in exactly 12 ticks inside the shared 13-tick budget where the
iron hoe times out intact (needs 15), with no drop (silk-touch-only
loot). Unit 37→39, red-first TDD.

## Fifth gear: the sword (0.2.6, 2026-12-11)

Gap 2's fifth gear. Evidence: `../_shared/evidence/silentgear/sword/`
(`derivation.md`, stated before playing; `test-red.log`, `test-green.log`,
ladder logs, `e2e-default.log`, `e2e-selftest.log`). The derivation
overturned the brief's assumed shape: a sword is **not** a digger, so this
slice ships the sword on its own upstream semantics and records the
tier-window gate leg as blocked, rather than forcing the digger patch
shape onto it.

Derivation (jar + upstream source + pin data, in `derivation.md`): gear
type `silentgear:sword` (under `melee_weapon`, not `harvest_tool`), main
part item **`silentgear:sword_blade`** (`silentgear_parts/sword_blade.json`
— there is no `sword_head` item; that name is only the compound-part
recipe that makes the blade), blueprint `silentgear:sword_blueprint`
(recipe `#`/`#`/`/`); folds calculated identically to the other gears
(iron 250/6/14/iron, diamond 1561/8/10/diamond). But dig-speed semantics
are **template, not material-derived**: upstream
`GearSwordItem.createToolProperties` ignores harvest speed/tier and fixes
the rules (cobweb-via-`#silentgear:sword_high_efficient` at 15.0 correct,
`#minecraft:sword_instantly_mines` at MAX, `#minecraft:sword_efficient` at
1.5, `damage_per_block` 2), and vanilla 26.3 iron/diamond swords carry the
identical fixed speeds (measured `items.json`). There is no
`#minecraft:mineable/sword` tag in 26.3. Tag census (measured over the
prepared 26.3 tag files): every
`#minecraft:incorrect_for_<tier>_tool` (wooden 108, stone 17, iron 5,
diamond 0, gold 108, netherite 0) ∩ `<sword rule tags>` is **empty**, and no
sword rule references an incorrect tag — so no tier gate exists on the
sword axis in either direction. **Blocked for the brief's tier-window gate
leg:** `blocked(GearSwordItem.createToolProperties: fixed template rules
15/MAX/1.5, damage_per_block 2, no harvest_speed/harvest_tier read)`.

Surface verdicts: `silentgear:sword` is declared from `minecraft:iron_sword`
(the template carries the fixed tool rules; upstream names cobweb through
its one-block tag, vanilla names the block directly — same set, recorded
deviation). The sword branch of `tool_patch` writes **only**
`minecraft:max_damage` (the folded durability `BasicGearItem.getMaxDamage`
drives per stack for every gear) — no tier/mineable rules, no
`damage_per_block` 1 — and `speed_factor` returns 1.0 for a sword so the
break-speed hook never rescales its template speeds (a diamond rescale
would turn cobweb 15 into 20). `supported()` accepts the fifth gear, the
tooltip Part attaches to the sword, and `gear_spec`'s cross-gear refusal
names the first carried wrong head against `silentgear:sword_blade`. No
new hook. Attack damage/speed remain the iron template's (the runtime's
fold carries no attack for any gear; gap, not claimed) and enchantment
value stays the item's 14 (gap 7).

Tick derivation (engine
`destroy_progress = speed / hardness / (harvest ? 30 : 100)`, speeds fixed
for both tiers): **`minecraft:pumpkin`** (hardness 1.0, joint-hardest
`#sword_efficient`, `requires_tool` false): ceil(1.0·30/1.5) = **20 ticks**
both tiers, drop 1, damage +2. **`minecraft:cobweb`** (hardness 4.0,
`requires_tool` true but rule 0 correct-for-drops): ceil(4.0·30/15) =
**8 ticks** both tiers, string drop, damage +2 (a digger rescale to speed
20 would read 6 — the fail-capable differential). Every sword break leg
burns the +5 destroy delay first on its target (0.25 s digs, asserted
intact/unworn: 0.25 progress on pumpkin, 0.625 on cobweb).

In-game run at `11cd443` on the launcher-built 0.2.6 game
(`e2e-default.log`, PASS + `EXIT:0`; headless, no screenshot taken or
claimed), parsed values:

- AC: `a silentgear:pickaxe_head is not a silentgear:sword_blade.`,
  `a silentgear:axe_head is not a silentgear:sword_blade.`,
  `a silentgear:shovel_head is not a silentgear:sword_blade.` and
  `a silentgear:hoe_head is not a silentgear:sword_blade.` — all four
  verbatim, sword count unchanged (E/I/O/V are the other halves, green in
  the same run).
- AD: `Assembled silentgear:sword from iron and wood: durability=250/250
  harvest_speed=6 enchantment_value=14 tier=iron`; held patch is
  `minecraft:max_damage:250` + the gear component only (no incorrect-for
  or mineable/sword rule — asserted).
- AE: iron sword vs pumpkin **`ticks:20`**, drop `{"minecraft:pumpkin":1}`,
  damage 0→2.
- AF: iron sword vs cobweb **`ticks:8`**, drop `{"minecraft:string":1}`,
  damage 2→4.
- AG: diamond sword 1561/8/10, held `max_damage:1561`, patch still
  max_damage only.
- AH: diamond sword vs pumpkin **`ticks:20`** — the same as iron, not the
  digger speed-8 value (4) — drop 1, damage 0→2.
- AI: diamond sword vs cobweb **`ticks:8`** — the same as iron, not the
  hook-rescaled 6 — string drop, damage 2→4.
- Pickaxe, axe, shovel and hoe legs green in the same run: stone 8/6,
  obsidian 188/timeout-240, oak log 10/8, creaking heart 38/timeout-44,
  dirt 3/2, muddy mangrove roots 3/timeout-3, hay block 3/2, sculk
  catalyst 12/timeout-13, stick control, E/I/O/V refusals.

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through AH, then AI
expects the digger-rescaled value 6 → `FAIL: the diamond sword's cobweb
ticks are 8, expected exactly 6 (template speed 15, hardness 4.0, ÷30; a
digger hook rescale 15*8/6=20 would read 6)` + `EXIT:1`.
(The selftest point moved from the hoe gate AB to the sword cobweb AI;
AB now always expects 12.)

Ladder (all in `build-slot.sh` leases, `CARGO_INCREMENTAL=0`;
`BUILD_LOCAL=1` scoped only to the one combined in-port compile lease —
fmt-apply/test/clippy/fmt-check/package×2/check/fits; the launcher legs
lease themselves with `BUILD_LOCAL` unset): unit **42 passed** (was 39;
red first: `test-red.log` 39 passed + the 3 sword assertions failing —
sword refused, digger patch shape, speed rescaled), clippy `-D warnings`
EXIT:0, `cargo fmt --check` EXIT:0, package ×2 byte-identical (`cmp`
clean), `check` EXIT:0 (`silentgear 0.2.6`), `fits` EXIT:0 (`11cd443  made
for`), `verify-sdk-package.py` 1/1 EXIT:0, launcher legs above EXIT:0 /
SELFTEST EXIT:1.

### Package (0.2.6)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 70,865 | `f378148836f15b4b26b2fde1b9152d6668149e4a35144db5a42a0754fcab0cd0` |

90 entries (was 77; +13 sword files), no packed `Cargo.lock`. Publishable:
**yes** by licence (MIT, rank 0) and by the green ladder + in-game run
above; not published by this slice (the orchestrator appends it to the
retained MR).

### Changelog (0.2.6)

Fifth gear: `silentgear:sword` assembles from `sword_blueprint` +
`sword_blade` + rod (iron 250/6/14 and diamond 1561/8/10 calculated folds)
on its own upstream semantics — `GearSwordItem` mining is the item
template's fixed rules (cobweb 15, instantly-mines MAX, efficient 1.5,
wear 2), never the folded harvest speed/tier, so the sword patch writes
only the folded `minecraft:max_damage` and the break-speed hook does not
rescale it; `supported()` accepts the sword, the tooltip attaches to it,
and cross-gear head refusals name `silentgear:sword_blade`. Proven in
game: both tiers break a pumpkin in exactly 20 ticks and a cobweb in
exactly 8 ticks with drops and 2 damage per block (a digger-shaped sword
would read 4 and 6 for diamond). The brief's tier-window gate leg is
recorded `blocked(GearSwordItem.createToolProperties ...)` in the
derivation. Unit 39→42, red-first TDD.

## Sixth gear: the dagger (0.2.7, 2026-12-11)

Gap 2's sixth gear on the sword branch. Evidence:
`../_shared/evidence/silentgear/dagger/` (`derivation.md`, stated before
playing; `test-red.log`, `test-green.log`, ladder logs, `e2e-default.log`,
`e2e-selftest.log`). Upstream `GearDaggerItem extends GearSwordItem` and
overrides only `hurtEnemy`, so the dagger ships on the sword's semantics
(max_damage-only patch, no hook rescale) with that one override recorded
`blocked(...)`, rather than claimed.

Derivation (jar + upstream source + pin data, in `derivation.md`): gear
type `silentgear:dagger` (under `melee_weapon`, not `harvest_tool`), main
part item **`silentgear:dagger_blade`** (`silentgear_parts/dagger_blade.json`
— there is no `dagger_head` item; that name is only the compound-part
recipe that makes the blade; the blade's own properties are attack-only),
blueprint `silentgear:dagger_blueprint` (recipe pattern `#`/`/`); folds
calculated identically to the other gears (iron 250/6/14/iron, diamond
1561/8/10/diamond). Mining semantics are the sword's fixed template rules
verbatim: `GearDaggerItem` does not override `createToolProperties`, so
cobweb-via-`#silentgear:sword_high_efficient` at 15.0 correct,
`#minecraft:sword_instantly_mines` at MAX, `#minecraft:sword_efficient`
at 1.5, `damage_per_block` 2 — and 26.3 has no vanilla dagger item or
`#minecraft:mineable/sword` tag (measured). **Template verdict:**
`silentgear:dagger` is declared from `minecraft:iron_sword` (the sword
slice's decision, re-derived: the template carries exactly the inherited
rule set; a stick declaration with hand-copied rules would gain nothing),
with the recorded deviation that attack damage/speed/reach stay the iron
sword template's (upstream folds material attack + the blade's ADD
+2.0/−0.5 damage and +2.8 speed per stack; no gear's attack is driven in
this port). The dagger branch of `tool_patch` writes only
`minecraft:max_damage` and `speed_factor` returns 1.0, exactly as the
sword; `supported()` accepts the sixth gear, the tooltip Part attaches
to the dagger, `gear_spec`'s cross-gear refusal names the first carried
wrong head against `silentgear:dagger_blade`, and `dagger_blade` joins
every other gear's other-heads list. No new hook.

**`hurtEnemy` verdict: `blocked(Item.hurtEnemy post-hit
invulnerableTime write — no stamped hook at 11cd443 names a successful
weapon hit + held stack + target to cut its remaining window;
living_damage_post is listen-only)`** (full surface examination in
`derivation.md`): upstream cuts the target's *remaining*
`invulnerableTime` to 67% after a dagger hit lands;
`living_damage_post` is listen-only and cannot write the entity,
`entity_invulnerability_check` flips only a pre-hit bool, and
`living_incoming_damage`'s container setter defines only the ticks a
*fresh* hit leaves — none expresses the post-hit cut (notably on a
stronger hit inside the cooldown), and no campaign attack harness proves
one, so nothing is implemented or claimed for it.

Tick derivation (engine `destroy_progress = speed / hardness /
(harvest ? 30 : 100)`, speeds fixed for both tiers, as the sword):
**`minecraft:pumpkin`** (hardness 1.0, joint-hardest `#sword_efficient`):
ceil(1.0·30/1.5) = **20 ticks** both tiers, drop 1, damage +2.
**`minecraft:cobweb`** (hardness 4.0, rule-correct):
ceil(4.0·30/15) = **8 ticks** both tiers, string drop, damage +2 (a
digger rescale to speed 20 would read 6 — the fail-capable differential).
Every dagger break leg burns the +5 destroy delay first on its target
(0.25 s digs, asserted intact/unworn).

In-game run at `11cd443` on the launcher-built 0.2.7 game
(`e2e-default.log`, PASS + `EXIT:0`, first run; headless, no screenshot
taken or claimed), parsed values:

- AJ: `a silentgear:pickaxe_head is not a silentgear:dagger_blade.`,
  `a silentgear:axe_head is not a silentgear:dagger_blade.`,
  `a silentgear:shovel_head is not a silentgear:dagger_blade.`,
  `a silentgear:hoe_head is not a silentgear:dagger_blade.` and
  `a silentgear:sword_blade is not a silentgear:dagger_blade.` — all
  five verbatim, dagger count unchanged (E/I/O/V/AC are the other halves,
  green in the same run).
- AK: `Assembled silentgear:dagger from iron and wood: durability=250/250
  harvest_speed=6 enchantment_value=14 tier=iron`; held patch is
  `minecraft:max_damage:250` + the gear component only (no incorrect-for
  or mineable/sword rule — asserted).
- AL: iron dagger vs pumpkin **`ticks:20`**, drop `{"minecraft:pumpkin":1}`,
  damage 0→2.
- AM: iron dagger vs cobweb **`ticks:8`**, drop `{"minecraft:string":1}`,
  damage 2→4.
- AN: diamond dagger 1561/8/10, held `max_damage:1561`, patch still
  max_damage only.
- AO: diamond dagger vs pumpkin **`ticks:20`** — the same as iron —
  drop 1, damage 0→2.
- AP: diamond dagger vs cobweb **`ticks:8`** — the same as iron, not the
  hook-rescaled 6 — string drop, damage 2→4.
- Pickaxe, axe, shovel, hoe and sword legs green in the same run: stone
  8/6, obsidian 188/timeout-240, oak log 10/8, creaking heart
  38/timeout-44, dirt 3/2, muddy mangrove roots 3/timeout-3, hay block
  3/2, sculk catalyst 12/timeout-13, pumpkin 20/20, cobweb 8/8, stick
  control, E/I/O/V/AC refusals.

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through AO, then AP
expects the digger-rescaled value 6 → `FAIL: the diamond dagger's cobweb
ticks are 8, expected exactly 6 (template speed 15, hardness 4.0, ÷30; a
digger hook rescale 15*8/6=20 would read 6)` + `EXIT:1`.
(The selftest point moved from the sword cobweb AI to the dagger cobweb
AP; AI now always expects 8.)

Ladder (all in `build-slot.sh` leases, `CARGO_INCREMENTAL=0`;
`BUILD_LOCAL=1` scoped only to the one combined in-port compile lease —
fmt-apply/test/clippy/fmt-check/package×2/check/fits; the launcher legs
lease themselves with `BUILD_LOCAL` unset): unit **45 passed** (was 42;
red first: `test-red.log` 42 passed + the 3 dagger assertions failing —
dagger refused, digger patch shape, speed rescaled), clippy `-D warnings`
EXIT:0, `cargo fmt --check` EXIT:0, package ×2 byte-identical (`cmp`
clean), `check` EXIT:0 (`silentgear 0.2.7`), `fits` EXIT:0
(`11cd443  made for`), `verify-sdk-package.py` 1/1 EXIT:0, launcher legs
above EXIT:0 / SELFTEST EXIT:1.

### Package (0.2.7)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 75,385 | `47ab5d4f296feb6215f90d73c18a617f1b452b87fce3ad2fb808cc5393beb9de` |

103 entries (was 90; +13 dagger files), no packed `Cargo.lock`.
Publishable: **yes** by licence (MIT, rank 0) and by the green ladder +
in-game run above; not published by this slice (the orchestrator
appends it to the retained MR).

### Changelog (0.2.7)

Sixth gear: `silentgear:dagger` assembles from `dagger_blueprint` +
`dagger_blade` + rod (iron 250/6/14 and diamond 1561/8/10 calculated
folds) on the sword branch — `GearDaggerItem extends GearSwordItem`, so
its mining is the `minecraft:iron_sword` template's fixed rules (cobweb
15, instantly-mines MAX, efficient 1.5, wear 2), never the folded
harvest speed/tier, and the dagger patch writes only the folded
`minecraft:max_damage` with no break-speed rescale; `supported()`
accepts the dagger, the tooltip attaches to it, `dagger_blade` joins
every gear's cross-refusal list, and cross-gear refusals name
`silentgear:dagger_blade`. Proven in game: both tiers break a pumpkin in
exactly 20 ticks and a cobweb in exactly 8 ticks with drops and 2 damage
per block (a digger-shaped dagger would read 4 and 6 for diamond). The
`hurtEnemy` invulnerability-time cut is recorded
`blocked(Item.hurtEnemy post-hit invulnerableTime write ...)` in the
derivation — no attack assertion is made. Unit 42→45, red-first TDD.

## Seventh gear: the helmet (0.2.8, 2026-12-12)

Gap 2's first armour piece, on its own fold instead of the tool drivers.
Evidence: `../_shared/evidence/silentgear/helmet/` (`derivation.md`,
stated before playing with per-surface verdicts; `test-red.log`,
`test-green.log`, ladder logs, `e2e-default.log`, `e2e-selftest.log`,
preserved harness runs 1–3).

Derivation (jar + upstream source + pin data, in `derivation.md`): gear
type `silentgear:helmet` (under `armor`), main part item
**`silentgear:helmet_plates`** (`silentgear_parts/helmet_plates.json` —
there is no `helmet_head` item; the plates are a compound part of a
blueprint + 5 main materials), lining part **`silentgear:lining`**
(part type `silentgear:lining` under the `armor` parent; traits only in
this port's material table). Upstream has two gear recipes — plates
alone (`gear/helmet.json`) and plates + lining
(`gear/helmet_with_lining.json`); this slice's command follows the
with-lining recipe (recorded deviation: the plain recipe is not
modelled, and the 5-material compound fold collapses to the one
plates-material word, as every head's did). Blueprint
`silentgear:helmet_blueprint` (recipe pattern `###` / `# #`).

**Armour fold verdict:** `GearTypes.HELMET` takes durability stat
`ARMOR_DURABILITY` with multiplier **11** (`GearTypes.java:242-247`;
`GearType.getBaseDurability` rounds multiplier × folded value), and
`GearArmorItem.buildAttributes` writes worn rows from `armor/helmet`
(the property key's gear-type suffix) and the generic
`armor_toughness`. Jar `main` values fold to: **iron plates — max
damage round(11 × 15) = 165, armor 2, toughness 0** (identical to
vanilla's iron helmet); **diamond plates — round(11 × 33) = 363, armor
3, toughness 8** (the folded generic toughness; vanilla diamond is 2 —
the jar number is folded, not corrected). Those folds live in
`assemble_helmet` (new `armor`/`armor_toughness` fields on `GearStats`,
leather joins the material table for the lining word).

**Template/patch verdict:** `silentgear:helmet` is declared from
`minecraft:iron_helmet` (template carries the head `equippable` and the
iron rows). Assembly patches only `minecraft:max_damage` (folded
durability) and `minecraft:attribute_modifiers` (armor + toughness rows,
slot `head`, id `minecraft:armor.helmet`) — no `minecraft:tool` (a
helmet must not mine), and `speed_factor` is 1.0 for a helmet. The
stack-patch read is pin-proved (`default_attribute_modifiers` reads the
stack patch first, `items.rs` test
`attribute_modifiers_come_from_the_stack`). Recorded deviations: the
worn asset stays the iron template's (upstream rewrites equippable
asset + dyed colour per material, `GearArmorItem.java:50-71` — gap 6);
enchantable stays the item's 9 (gap 7).

**Blocked surfaces:**
- `blocked(SgAttributes.MAGIC_ARMOR custom attribute registration — no
  attribute-registration surface is used by this port)`: upstream adds
  folded magic armour (iron 6, diamond 4) onto its custom attribute;
  not applied, not claimed. Knockback resistance folds to 0 in the
  proved legs, so its branch never fires.
- `blocked(pinned equip_use double-apply — client prediction
  (remote/use_item.rs) and server (use_hand.rs) both swap, so an
  equipped stack is duplicated in the snapshot, count 2 after
  equipping)`: measured in game (runs 2–3). The worn slot-36 readback
  is proved; hand conservation after an equip is not asserted.

In-game run at `11cd443` on the launcher-built 0.2.8 game
(`e2e-default.log`, PASS + `EXIT:0`, headless, no screenshot taken or
claimed), parsed values:

- AQ: `a silentgear:pickaxe_head is not a silentgear:helmet_plates.`,
  `a silentgear:sword_blade is not a silentgear:helmet_plates.` and the
  mirror `a silentgear:helmet_plates is not a silentgear:pickaxe_head.`
  — verbatim, helmet count 0 (E/I/O/V/AC/AJ are the other halves, green
  in the same run).
- AR: `carry a silentgear:lining first.` (blueprint + plates carried,
  no lining), helmet count 0.
- AS0 differential: held vanilla `minecraft:iron_helmet` —
  `count:1, max_damage:165`, no `silentgear:gear`, no `armor.helmet`
  patch rows.
- AS: `Assembled silentgear:helmet from iron and leather:
  durability=165/165 armor=2 armor_toughness=0 enchantment_value=14
  tier=iron`; held patch rows `amount:2.0d` (armor) and `amount:0.0d`
  (toughness), both `slot:"head"`, `max_damage:165`, gear component with
  parts main iron + lining leather; no tool-patch keys; inputs consumed.
- AT: `ctl use-item` → worn `armor[0]` (internal slot 36, ctl slot 500)
  holds the iron helmet with the same 2.0d/0.0d rows + gear component;
  total count reads **2** (the pin duplication above, asserted as the
  documented shape, not hidden).
- AU: `Assembled silentgear:helmet from diamond and leather:
  durability=363/363 armor=3 armor_toughness=8 enchantment_value=10
  tier=diamond`; held rows `amount:3.0d` / `amount:8.0d`, `max_damage`
  363; vanilla `minecraft:diamond_helmet` held as differential (363, no
  gear component — its item-default toughness 2 is not in the patch
  snapshot, so the SG 8.0d patch row is the differential); equip →
  worn slot holds diamond (363, 8.0d row), count 3 total.
- Pickaxe, axe, shovel, hoe, sword and dagger legs green in the same
  run: stone 8/6, obsidian 188/timeout-240, oak log 10/8, creaking
  heart 38/timeout-44, dirt 3/2, muddy roots 3/timeout-3, hay 3/2,
  sculk catalyst 12/timeout-13, pumpkin 20/20, cobweb 8/8, stick
  control, E/I/O/V/AC/AJ refusals.

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through AT's
predecessors, then AS expects the diamond armor amount 3.0 →
`FAIL: the iron helmet's armor row amount is not amount:3.0d (iron folds
armor/helmet 2.0): …` + `EXIT:1`. (The selftest point moved from the
dagger cobweb AP to the helmet armor row AS; AP now always expects 8.)

Harness findings (not product defects; logs preserved): run 1 died
silently at AS0 — `ctl select minecraft:iron_helmet` failed when the
give landed outside a crowded hotbar (`set -e` exit, no FAIL line);
AQ now clears the whole inventory first and the vanilla legs select by
found hotbar slot. Run 2 measured the equip duplication (count 2);
run 3 confirmed it (asserted as the documented pin shape); run 4
passed after making the AU count relative (expected +1, not absolute).

Ladder (all in `build-slot.sh` leases, `CARGO_INCREMENTAL=0`;
`BUILD_LOCAL=1` scoped only to the in-port compile leases — the red
test lease and one combined lease for fmt-apply/test/clippy/
fmt-check/package×2/check/fits; the launcher legs lease themselves
with `BUILD_LOCAL` unset): unit **49 passed** (was 45; red first:
`test-red.log` TEST_EXIT:101, 6 errors missing `assemble_helmet` /
`PartType::Lining` / armour fields), clippy `-D warnings` EXIT:0
(first ladder run flagged one `needless_update` in the diamond literal,
fixed), `cargo fmt --check` EXIT:0, package ×2 byte-identical (`cmp`
clean), `check` EXIT:0 (`silentgear 0.2.8`), `fits` EXIT:0
(`11cd443  made for`), `verify-sdk-package.py` 1/1 EXIT:0, launcher
legs above EXIT:0 / SELFTEST EXIT:1.

### Package (0.2.8)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 83,077 | `38c0a0aba42eb5d7d64d364659579fd286a27e053f2c648da44812c42a29583d` |

120 entries (was 103; +17 helmet files), no packed `Cargo.lock`.
Publishable: **yes** by licence (MIT, rank 0) and by the green ladder +
in-game run above; not published by this slice (the orchestrator
appends it to the retained MR).

### Changelog (0.2.8)

First armour piece: `silentgear:helmet` assembles from
`helmet_blueprint` + `helmet_plates` + `lining` on the armour fold —
durability = 11 × folded `armor_durability` (iron 165, diamond 363),
worn `armor/helmet` + `armor_toughness` rows (iron 2/0, diamond 3/8)
patched per stack at slot head over the `minecraft:iron_helmet`
template, no tool patch, no break-speed rescale; the tooltip attaches
to the helmet and `helmet_plates` joins every gear's cross-refusal
list. Proven in game: held patch rows + gear component read back,
vanilla iron/diamond helmet differentials, and `ctl use-item` equip
with the worn slot-36 readback. Blocked: the custom magic-armour
attribute and the pin's equip double-apply (count 2 after equipping).
Unit 45→49, red-first TDD.

## Eighth gear: the chestplate (0.2.9, 2026-12-12)

Gap 2's second armour piece, on the helmet's armour fold. Evidence:
`../_shared/evidence/silentgear/chestplate/` (`derivation.md`, stated
before playing with per-piece verdicts; `test-red.log`,
`test-green.log`, ladder logs, `e2e-default.log`, `e2e-selftest.log`,
preserved harness run 1).

Derivation (jar + upstream source + pin data, in `derivation.md`):
gear type `silentgear:chestplate` (under `armor`), main part item
**`silentgear:chestplate_plates`** (`silentgear_parts/chestplate_plates.json`
— there is no `chestplate_head` item; the plates are a compound part
of a blueprint + 8 main materials), lining part
**`silentgear:lining`** (part type `silentgear:lining` under the
`armor` parent; traits only in this port's material table). Upstream
has two gear recipes — plates alone (`gear/chestplate.json`) and
plates + lining (`gear/chestplate_with_lining.json`); this slice's
command follows the with-lining recipe (recorded deviation: the plain
recipe is not modelled, and the 8-material compound fold collapses to
the one plates-material word, as every head's and the helmet plates'
did). Blueprint `silentgear:chestplate_blueprint` (recipe pattern
`# #` / `###` / `###`).

**Armour fold verdict:** `GearTypes.CHESTPLATE` takes durability stat
`ARMOR_DURABILITY` with multiplier **16** (`GearTypes.java:248-252`;
`GearType.getBaseDurability` rounds multiplier × folded value), and
`GearArmorItem.buildAttributes` writes worn rows from
`armor/chestplate` (the property key's gear-type suffix,
`PropertyKey.java:135-140`) and the generic `armor_toughness`. Jar
`main` values fold to: **iron plates — max damage round(16 × 15) =
240, armor 6, toughness 0** (identical to vanilla's iron
chestplate); **diamond plates — round(16 × 33) = 528, armor 8,
toughness 8** (the folded generic toughness; vanilla diamond is 2 —
the jar number is folded, not corrected). Those folds live in
`assemble_chestplate` on the shared `assemble_armour` helper (new
`armor_chestplate` fields on the material table, leather included as
for the helmet).

**Template/patch verdict:** `silentgear:chestplate` is declared from
`minecraft:iron_chestplate` (template carries the chest `equippable`
and the iron rows). Assembly patches only `minecraft:max_damage`
(folded durability) and `minecraft:attribute_modifiers` (armor +
toughness rows, slot `chest`, id `minecraft:armor.chestplate`) — no
`minecraft:tool` (a chestplate must not mine), and `speed_factor` is
1.0 for a chestplate. Recorded deviations: the worn asset stays the
iron template's (upstream rewrites equippable asset + dyed colour per
material, `GearArmorItem.java:50-71` — gap 6); enchantable stays the
item's 9 (gap 7).

**Blocked surfaces (kept from the helmet slice, re-verified):**
- `blocked(SgAttributes.MAGIC_ARMOR custom attribute registration — no
  attribute-registration surface is used by this port)`: upstream adds
  folded magic armour (iron 6, diamond 4) onto its custom attribute;
  not applied, not claimed. Knockback resistance folds to 0 in the
  proved legs, so its branch never fires.
- `blocked(pinned equip_use double-apply — client prediction
  (remote/use_item.rs) and server (use_hand.rs) both swap, so an
  equipped stack is duplicated in the snapshot, count 2 after
  equipping)`: re-measured in game at AY. The worn slot-37 readback
  is proved; hand conservation after an equip is not asserted (the
  count shape is asserted as the documented pin shape, not hidden).

In-game run at `11cd443` on the launcher-built 0.2.9 game
(`e2e-default.log`, PASS + `EXIT:0`, headless, no screenshot taken or
claimed), parsed values:

- AV: `a silentgear:pickaxe_head is not a silentgear:chestplate_plates.`,
  `a silentgear:sword_blade is not a silentgear:chestplate_plates.` and
  the mirror `a silentgear:chestplate_plates is not a
  silentgear:pickaxe_head.` — verbatim, chestplate count 0 (E/I/O/V/
  AC/AJ/AQ are the other halves, green in the same run).
- AW: `carry a silentgear:lining first.` (blueprint + plates carried,
  no lining), chestplate count 0.
- AX0 differential: held vanilla `minecraft:iron_chestplate` —
  `count:1, max_damage:240`, no `silentgear:gear`, no
  `armor.chestplate` patch rows.
- AX: `Assembled silentgear:chestplate from iron and leather:
  durability=240/240 armor=6 armor_toughness=0 enchantment_value=14
  tier=iron`; held patch rows `amount:6.0d` (armor) and `amount:0.0d`
  (toughness), both `slot:"chest"`, `max_damage:240`, gear component
  with parts main iron + lining leather; no tool-patch keys; inputs
  consumed.
- AY: `ctl use-item` → worn `armor[1]` (internal slot 37, ctl slot
  501) holds the iron chestplate with the same 6.0d/0.0d rows + gear
  component; total count reads **2** (the pin duplication above,
  asserted as the documented shape, not hidden).
- AZ: `Assembled silentgear:chestplate from diamond and leather:
  durability=528/528 armor=8 armor_toughness=8 enchantment_value=10
  tier=diamond`; held rows `amount:8.0d` / `amount:8.0d`, `max_damage`
  528; vanilla `minecraft:diamond_chestplate` held as differential
  (528, no gear component — its item-default toughness 2 is not in
  the patch snapshot, so the SG 8.0d patch row is the differential);
  equip → worn slot holds diamond (528, 8.0d row), count 3 total.
- Pickaxe, axe, shovel, hoe, sword, dagger and helmet legs green in
  the same run: stone 8/6, obsidian 188/timeout-240, oak log 10/8,
  creaking heart 38/timeout-44, dirt 3/2, muddy roots 3/timeout-3,
  hay 3/2, sculk catalyst 12/timeout-13, pumpkin 20/20, cobweb 8/8,
  stick control, E/I/O/V/AC/AJ/AQ refusals.

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through AY's
predecessors, then AX expects the diamond armor amount 8.0 →
`FAIL: the iron chestplate's armor row amount is not amount:8.0d
(iron folds armor/chestplate 6.0): …` + `EXIT:1`. (The selftest point
moved from the helmet armor row AS to the chestplate armor row AX;
AS now always expects 2.0.)

Harness findings (not product defects; logs preserved): run 1 died
at the shovel gate R — the iron 4th tick beat the shared 3-tick
budget (`e2e-default-run1-shovelgate.txt`), the documented
phase-sensitive flake from the shovel/hoe slices; the rerun (run 2,
preserved as `e2e-default.log`) PASSED with every leg green. The
assertion was never weakened.

Ladder (all in `build-slot.sh` leases, `CARGO_INCREMENTAL=0`;
`BUILD_LOCAL=1` scoped only to the in-port compile leases — the red
test lease and one combined lease for fmt-apply/test/clippy/
fmt-check/package×2/check/fits; the launcher legs lease themselves
with `BUILD_LOCAL` unset): unit **53 passed** (was 49; red first:
`test-red.log` TEST_EXIT:101, 2 errors missing `CHESTPLATE` /
`assemble_chestplate`), clippy `-D warnings` EXIT:0, `cargo fmt
--check` EXIT:0, package ×2 byte-identical (`cmp` clean), `check`
EXIT:0 (`silentgear 0.2.9`), `fits` EXIT:0 (`11cd443  made for`),
`verify-sdk-package.py` 1/1 EXIT:0, launcher legs above EXIT:0 /
SELFTEST EXIT:1.

### Package (0.2.9)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 88,011 | `49c58a0ce31cfc8c72a9f84274e6fa58bde0c080b5c84945da02ca4f1d028482` |

133 entries (was 120; +13 chestplate files), no packed `Cargo.lock`.
Publishable: **yes** by licence (MIT, rank 0) and by the green ladder +
in-game run above; not published by this slice (the orchestrator
appends it to the retained MR).

### Changelog (0.2.9)

Second armour piece: `silentgear:chestplate` assembles from
`chestplate_blueprint` + `chestplate_plates` + `lining` on the armour
fold — durability = 16 × folded `armor_durability` (iron 240, diamond
528), worn `armor/chestplate` + `armor_toughness` rows (iron 6/0,
diamond 8/8) patched per stack at slot chest over the
`minecraft:iron_chestplate` template, no tool patch, no break-speed
rescale; the tooltip attaches to the chestplate and
`chestplate_plates` joins every gear's cross-refusal list. Proven in
game: held patch rows + gear component read back, vanilla
iron/diamond chestplate differentials, and `ctl use-item` equip with
the worn armor[1]/slot-37 readback. Blocked: the custom magic-armour
attribute and the pin's equip double-apply (count 2 after equipping).
Unit 49→53, red-first TDD.

## Ninth gear: the leggings (0.2.10, 2026-12-12)

Gap 2's third armour piece, on the helmet/chestplate armour fold.
Evidence: `../_shared/evidence/silentgear/leggings/` (`derivation.md`,
stated before playing with per-piece verdicts; `test-red.log`,
`test-green.log`, ladder logs, `e2e-default.log`, `e2e-selftest.log`,
preserved harness run 1 of the selftest leg).

**Brief-name discrepancy, resolved from the jar:** the brief names the
main part `leggings_plates`; the jar's part item is
**`silentgear:legging_plates`** (singular: `silentgear_parts/legging_plates.json`,
the compound recipe `recipe/gear/legging_plates.json`, both gear recipes
and the lang key). The jar wins; this slice carries `legging_plates`.

Derivation (jar + upstream source + pin data, in `derivation.md`):
gear type `silentgear:leggings` (under `armor`), main part item
**`silentgear:legging_plates`** (`silentgear_parts/legging_plates.json`
— there is no `leggings_head` and no `leggings_plates` item; the plates
are a compound part of a blueprint + 7 main materials), lining part
**`silentgear:lining`** (part type `silentgear:lining` under the
`armor` parent; traits only in this port's material table). Upstream
has two gear recipes — plates alone (`gear/leggings.json`) and
plates + lining (`gear/leggings_with_lining.json`); this slice's
command follows the with-lining recipe (recorded deviation: the plain
recipe is not modelled, and the 7-material compound fold collapses to
the one plates-material word, as every head's and the other plates'
did). Blueprint `silentgear:leggings_blueprint` (recipe pattern
`###` / `# #` / `# #`).

**Armour fold verdict:** `GearTypes.LEGGINGS` takes durability stat
`ARMOR_DURABILITY` with multiplier **15** (`GearTypes.java:254-258`;
`GearType.getBaseDurability` rounds multiplier × folded value), and
`GearArmorItem.buildAttributes` writes worn rows from
`armor/leggings` (the property key's gear-type suffix,
`PropertyKey.java:135-140`) and the generic `armor_toughness`. Jar
`main` values fold to: **iron plates — max damage round(15 × 15) =
225, armor 5, toughness 0** (identical to vanilla's iron leggings);
**diamond plates — round(15 × 33) = 495, armor 6, toughness 8**
(the folded generic toughness; vanilla diamond is 2 — the jar number
is folded, not corrected). Those folds live in `assemble_leggings` on
the shared `assemble_armour` helper (new `armor_leggings` fields on
the material table).

**Template/patch verdict:** `silentgear:leggings` is declared from
`minecraft:iron_leggings` (measured 26.3 `items.json`: max_damage 225,
armor 5.0 + toughness 0.0 rows at slot `legs`, id
`minecraft:armor.leggings`, `equippable` slot `legs`). Assembly
patches only `minecraft:max_damage` (folded durability) and
`minecraft:attribute_modifiers` (armor + toughness rows, slot `legs`,
id `minecraft:armor.leggings`) — no `minecraft:tool` (leggings must
not mine), and `speed_factor` is 1.0 for leggings. Recorded
deviations: the worn asset stays the iron template's (upstream
rewrites equippable asset + dyed colour per material,
`GearArmorItem.java:50-71` — gap 6); enchantable stays the item's 9
(folded 14/10 is a readout — gap 7).

**Blocked surfaces (kept, re-verified):**
- `blocked(SgAttributes.MAGIC_ARMOR custom attribute registration — no
  attribute-registration surface is used by this port)`: upstream adds
  folded magic armour (iron 6, diamond 4) onto its custom attribute;
  not applied, not claimed. Knockback resistance folds to 0 in the
  proved legs, so its branch never fires.
- `blocked(pinned equip_use double-apply — client prediction
  (remote/use_item.rs) and server (use_hand.rs) both swap, so an
  equipped stack is duplicated in the snapshot, count 2 after
  equipping)`: re-measured in game at BD. The worn slot-38 readback
  is proved; hand conservation after an equip is not asserted (the
  count shape is asserted as the documented pin shape, not hidden).

In-game run at `11cd443` on the launcher-built 0.2.10 game
(`e2e-default.log`, PASS + `EXIT:0`, first run; headless, no
screenshot taken or claimed), parsed values:

- BA: `a silentgear:pickaxe_head is not a silentgear:legging_plates.`,
  `a silentgear:sword_blade is not a silentgear:legging_plates.` and
  the mirror `a silentgear:legging_plates is not a
  silentgear:pickaxe_head.` — verbatim, leggings count 0 (E/I/O/V/
  AC/AJ/AQ/AV are the other halves, green in the same run).
- BB: `carry a silentgear:lining first.` (blueprint + plates carried,
  no lining), leggings count 0.
- BC0 differential: held vanilla `minecraft:iron_leggings` —
  `count:1, max_damage:225`, no `silentgear:gear`, no
  `armor.leggings` patch rows.
- BC: `Assembled silentgear:leggings from iron and leather:
  durability=225/225 armor=5 armor_toughness=0 enchantment_value=14
  tier=iron`; held patch rows `amount:5.0d` (armor) and `amount:0.0d`
  (toughness), both `slot:"legs"`, `max_damage:225`, gear component
  with parts main iron + lining leather; no tool-patch keys; inputs
  consumed.
- BD: `ctl use-item` → worn `armor[2]` (internal slot 38, ctl slot
  502) holds the iron leggings with the same 5.0d/0.0d rows + gear
  component (`"part":"legs","slot":502` parsed); total count reads
  **2** (the pin duplication above, asserted as the documented
  shape, not hidden).
- BE: `Assembled silentgear:leggings from diamond and leather:
  durability=495/495 armor=6 armor_toughness=8 enchantment_value=10
  tier=diamond`; held rows `amount:6.0d` / `amount:8.0d`,
  `max_damage` 495; vanilla `minecraft:diamond_leggings` held as
  differential (495, no gear component — its item-default toughness
  2 is not in the patch snapshot, so the SG 8.0d patch row is the
  differential); equip → worn slot holds diamond (495, 8.0d row,
  slot 502), count 3 total.
- Pickaxe, axe, shovel, hoe, sword, dagger, helmet and chestplate
  legs green in the same run: stone 8/6, obsidian 188/timeout-240,
  oak log 10/8, creaking heart 38/timeout-44, dirt 3/2, muddy roots
  3/timeout-3, hay 3/2, sculk catalyst 12/timeout-13, pumpkin 20/20,
  cobweb 8/8, stick control, E/I/O/V/AC/AJ/AQ/AV refusals.

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through BD's
predecessors, then BC expects the diamond armor amount 6.0 →
`FAIL: the iron leggings' armor row amount is not amount:6.0d
(iron folds armor/leggings 5.0): …` + `EXIT:1`. (The selftest point
moved from the chestplate armor row AX to the leggings armor row BC;
AX now always expects 6.0.)

Harness findings (not product defects; logs preserved): selftest
run 1 failed at AX instead of BC — the chestplate phase still carried
its own SELFTEST inversion, which this slice removes (preserved as
`e2e-selftest-run1-chestplateax.txt`); run 2 failed at BC as designed.
The first ladder run also caught a build-time slip in this slice's
material-table edit (iron's `armor_chestplate` line replaced instead
of extended; the chestplate fold test failed 56 passed / 1 failed);
fixed and re-run green. Assertions were never weakened.

Ladder (all in `build-slot.sh` leases, `CARGO_INCREMENTAL=0`;
`BUILD_LOCAL=1` scoped only to the in-port compile leases — the red
test lease and one combined lease for fmt-apply/test/clippy/
fmt-check/package×2/check/fits; the launcher legs lease themselves
with `BUILD_LOCAL` unset): unit **57 passed** (was 53; red first:
`test-red.log` TEST_EXIT:101, 2 errors missing `LEGGINGS` /
`assemble_leggings`), clippy `-D warnings` EXIT:0, `cargo fmt
--check` EXIT:0, package ×2 byte-identical (`cmp` clean), `check`
EXIT:0 (`silentgear 0.2.10`), `fits` EXIT:0 (`11cd443  made for`),
`verify-sdk-package.py` 1/1 EXIT:0, launcher legs above EXIT:0 /
SELFTEST EXIT:1.

### Package (0.2.10)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 92,579 | `1e2542e6988f0aad7181d44f5ec86d565c372d304c98671ead7cd6ec9e2f8045` |

146 entries (was 133; +13 leggings files), no packed `Cargo.lock`.
Publishable: **yes** by licence (MIT, rank 0) and by the green ladder +
in-game run above; not published by this slice (the orchestrator
appends it to the retained MR).

### Changelog (0.2.10)

Third armour piece: `silentgear:leggings` assembles from
`leggings_blueprint` + `legging_plates` (the jar's singular part
item) + `lining` on the armour fold — durability = 15 × folded
`armor_durability` (iron 225, diamond 495), worn `armor/leggings` +
`armor_toughness` rows (iron 5/0, diamond 6/8) patched per stack at
slot legs over the `minecraft:iron_leggings` template, no tool
patch, no break-speed rescale; the tooltip attaches to the leggings
and `legging_plates` joins every gear's cross-refusal list. Proven
in game: held patch rows + gear component read back, vanilla
iron/diamond leggings differentials, and `ctl use-item` equip with
the worn armor[2]/slot-38 readback. Blocked: the custom magic-armour
attribute and the pin's equip double-apply (count 2 after equipping).
Unit 53→57, red-first TDD.

## Tenth gear: the boots (0.2.11, 2026-12-12)

Gap 2's fourth armour piece, on the helmet/chestplate/leggings armour
fold. Evidence: `../_shared/evidence/silentgear/boots/` (`derivation.md`,
stated before playing with per-piece verdicts; `test-red.log`,
`test-green.log`, ladder logs, `e2e-default.log`, `e2e-selftest.log`,
preserved harness run 1 of the default leg).

**Spelling verified from the jar (the brief name was correct):** the
main part item is **`silentgear:boot_plates`** (singular "boot":
`silentgear_parts/boot_plates.json`, the compound recipe
`recipe/gear/boot_plates.json`, both gear recipes and the lang key).
There is no `boots_plates` or `boots_head` item; the gear type/item
`silentgear:boots` is plural, as the brief says.

Derivation (jar + upstream source + pin data, in `derivation.md`):
gear type `silentgear:boots` (under `armor`), main part item
**`silentgear:boot_plates`** (`silentgear_parts/boot_plates.json`
— there is no `boots_head` item; the plates are a compound part
of a blueprint + 4 main materials), lining part
**`silentgear:lining`** (part type `silentgear:lining` under the
`armor` parent; traits only in this port's material table). Upstream
has two gear recipes — plates alone (`gear/boots.json`) and
plates + lining (`gear/boots_with_lining.json`); this slice's
command follows the with-lining recipe (recorded deviation: the plain
recipe is not modelled, and the 4-material compound fold collapses to
the one plates-material word, as every head's and the other plates'
did). Blueprint `silentgear:boots_blueprint` (recipe pattern
`# #` / `# #`).

**Armour fold verdict:** `GearTypes.BOOTS` takes durability stat
`ARMOR_DURABILITY` with multiplier **13** (`GearTypes.java:260-265`;
`GearType.getBaseDurability` rounds multiplier × folded value), and
`GearArmorItem.buildAttributes` writes worn rows from
`armor/boots` (the property key's gear-type suffix,
`PropertyKey.java:135-140`) and the generic `armor_toughness`. Jar
`main` values fold to: **iron plates — max damage round(13 × 15) =
195, armor 2, toughness 0** (identical to vanilla's iron boots);
**diamond plates — round(13 × 33) = 429, armor 3, toughness 8**
(the folded generic toughness; vanilla diamond boots are 2 — the jar
number is folded, not corrected). Those folds live in
`assemble_boots` on the shared `assemble_armour` helper (new
`armor_boots` fields on the material table, **extending** each
per-material line — the leggings slice's slip lesson; this slice's
first material edit duplicated wood's line and dropped flint's/leather's,
caught by reading the table back and fixed before the ladder).

**Template/patch verdict:** `silentgear:boots` is declared from
`minecraft:iron_boots` (measured 26.3 `items.json`: max_damage 195,
armor 2.0 + toughness 0.0 rows at slot `feet`, id
`minecraft:armor.boots`, `equippable` slot `feet`). Assembly
patches only `minecraft:max_damage` (folded durability) and
`minecraft:attribute_modifiers` (armor + toughness rows, slot `feet`,
id `minecraft:armor.boots`) — no `minecraft:tool` (boots must not
mine), and `speed_factor` is 1.0 for boots. Recorded deviations: the
worn asset stays the iron template's (upstream rewrites equippable
asset + dyed colour per material, `GearArmorItem.java:50-71` — gap 6);
enchantable stays the item's 9 (folded 14/10 is a readout — gap 7).

**Blocked surfaces (kept, re-verified):**
- `blocked(SgAttributes.MAGIC_ARMOR custom attribute registration — no
  attribute-registration surface is used by this port)`: upstream adds
  folded magic armour (iron 6, diamond 4) onto its custom attribute;
  not applied, not claimed. Knockback resistance folds to 0 in the
  proved legs, so its branch never fires.
- `blocked(pinned equip_use double-apply — client prediction
  (remote/use_item.rs) and server (use_hand.rs) both swap, so an
  equipped stack is duplicated in the snapshot, count 2 after
  equipping)`: re-measured in game at BI. The worn slot-39 readback
  is proved; hand conservation after an equip is not asserted (the
  count shape is asserted as the documented pin shape, not hidden).

In-game run at `11cd443` on the launcher-built 0.2.11 game
(`e2e-default.log`, PASS + `EXIT:0`, headless, no screenshot taken or
claimed), parsed values:

- BF: `a silentgear:pickaxe_head is not a silentgear:boot_plates.`,
  `a silentgear:sword_blade is not a silentgear:boot_plates.` and
  the mirror `a silentgear:boot_plates is not a
  silentgear:pickaxe_head.` — verbatim, boots count 0 (E/I/O/V/
  AC/AJ/AQ/AV/BA are the other halves, green in the same run).
- BG: `carry a silentgear:lining first.` (blueprint + plates carried,
  no lining), boots count 0.
- BH0 differential: held vanilla `minecraft:iron_boots` —
  `count:1, max_damage:195`, no `silentgear:gear`, no
  `armor.boots` patch rows.
- BH: `Assembled silentgear:boots from iron and leather:
  durability=195/195 armor=2 armor_toughness=0 enchantment_value=14
  tier=iron`; held patch rows `amount:2.0d` (armor) and `amount:0.0d`
  (toughness), both `slot:"feet"`, `max_damage:195`, gear component
  with parts main iron + lining leather; no tool-patch keys; inputs
  consumed.
- BI: `ctl use-item` → worn `armor[3]` (internal slot 39, ctl slot
  503) holds the iron boots with the same 2.0d/0.0d rows + gear
  component (`"part":"feet","slot":503` parsed); total count reads
  **2** (the pin duplication above, asserted as the documented
  shape, not hidden).
- BJ: `Assembled silentgear:boots from diamond and leather:
  durability=429/429 armor=3 armor_toughness=8 enchantment_value=10
  tier=diamond`; held rows `amount:3.0d` / `amount:8.0d`,
  `max_damage` 429; vanilla `minecraft:diamond_boots` held as
  differential (429, no gear component — its item-default toughness
  2 is not in the patch snapshot, so the SG 8.0d patch row is the
  differential); equip → worn slot holds diamond (429, 8.0d row,
  slot 503), count 3 total.
- Pickaxe, axe, shovel, hoe, sword, dagger, helmet, chestplate and
  leggings legs green in the same run: stone 8/6, obsidian
  188/timeout-240, oak log 10/8, creaking heart 38/timeout-44, dirt
  3/2, muddy roots 3/timeout-3, hay 3/2, sculk catalyst 12/timeout-13,
  pumpkin 20/20, cobweb 8/8, stick control, E/I/O/V/AC/AJ/AQ/AV/BA
  refusals.

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through BI's
predecessors, then BH expects the diamond armor amount 3.0 →
`FAIL: the iron boots' armor row amount is not amount:3.0d
(iron folds armor/boots 2.0): …` + `EXIT:1`. (The selftest point
moved from the leggings armor row BC to the boots armor row BH;
BC now always expects 5.0.)

Harness findings (not product defects; logs preserved): default
run 1 died at the shovel gate R — the iron 4th tick beat the shared
3-tick budget (`e2e-default-run1-shovelgate.txt`), the documented
phase-sensitive flake from the shovel/hoe slices; the rerun (run 2,
preserved as `e2e-default.log`) PASSED with every leg green. The
assertion was never weakened.

Ladder (all in `build-slot.sh` leases, `CARGO_INCREMENTAL=0`;
`BUILD_LOCAL=1` scoped only to the in-port compile leases — the red
test lease and one combined lease for fmt-apply/test/clippy/
fmt-check/package×2/check/fits; the launcher legs lease themselves
with `BUILD_LOCAL` unset): unit **61 passed** (was 57; red first:
`test-red.log` TEST_EXIT:101, 2 errors missing `BOOTS` /
`assemble_boots`), clippy `-D warnings` EXIT:0, `cargo fmt
--check` EXIT:0, package ×2 byte-identical (`cmp` clean), `check`
EXIT:0 (`silentgear 0.2.11`), `fits` EXIT:0 (`11cd443  made for`),
`verify-sdk-package.py` 1/1 EXIT:0, launcher legs above EXIT:0 /
SELFTEST EXIT:1.

### Package (0.2.11)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 96,943 | `ed82e49c1c599d2d3947c20c2735c24090e6b1510f75184a6782f7732302484f` |

159 entries (was 146; +13 boots files), no packed `Cargo.lock`.
Publishable: **yes** by licence (MIT, rank 0) and by the green ladder +
in-game run above; not published by this slice (the orchestrator
appends it to the retained MR).

### Changelog (0.2.11)

Fourth armour piece: `silentgear:boots` assembles from
`boots_blueprint` + `boot_plates` + `lining` on the armour fold —
durability = 13 x folded `armor_durability` (iron 195, diamond 429),
worn `armor/boots` + `armor_toughness` rows (iron 2/0, diamond 3/8)
patched per stack at slot feet over the `minecraft:iron_boots`
template, no tool patch, no break-speed rescale; the tooltip attaches
to the boots and `boot_plates` joins every gear's cross-refusal list.
Proven in game: held patch rows + gear component read back, vanilla
iron/diamond boots differentials, and `ctl use-item` equip with the
worn armor[3]/slot-39 readback. Blocked: the custom magic-armour
attribute and the pin's equip double-apply (count 2 after equipping).
Unit 57-61, red-first TDD.

## Eleventh gear: the elytra (0.2.12, 2026-12-12)

Gap 2's fifth armour piece, on its own fold instead of the shared
armour fold. Evidence: `../_shared/evidence/silentgear/elytra/`
(`derivation.md`, stated before playing with per-piece verdicts;
`test-red.log`, `test-green.log`, ladder logs, `e2e-default.log`,
`e2e-selftest.log`, preserved harness run 1 of the default leg).

**Brief-name discrepancy, resolved from the jar:** the brief names a
`elytra_wings` + lining assembly; upstream's only elytra gear recipe
(`recipe/gear/elytra.json`) is wings + a `silentgear:binding` part
(`GearElytraItem.java:41-44,88-91` required parts MAIN + BINDING).
There is no with-lining and no wings-only recipe. This slice's command
therefore consumes `silentgear:binding` as its second part
(`PartType::Binding`, refusal `carry a silentgear:binding first.`),
record-only in this port's material table (no table material carries
a `silentgear:binding` section in the jar), exactly as the lining word
is for the other four pieces. The jar wins over the brief.

Derivation (jar + upstream source + pin data, in `derivation.md`):
gear type `silentgear:elytra` (under `armor`), main part item
**`silentgear:elytra_wings`** (`silentgear_parts/elytra_wings.json`;
the wings are a compound part of a blueprint + **6 main materials** —
verified by counting the `silentgear:material` ingredients in
`recipe/gear/elytra_wings.json`; this port collapses the compound fold
to the one wings-material word, as every head's and the other plates'
did). Blueprint `silentgear:elytra_blueprint` (recipe pattern
`/e/` / `p#p` / `p p`; the `#c:ingots/gold` convention tag is declared
by this port, as 26.3 ships no `c:` tags).

**Worn-row key gate — answered explicitly:** no material in the jar
carries an `armor/elytra` key, and the elytra item is not
`GearArmorItem`: `GearElytraItem.buildAttributes`
(`GearElytraItem.java:76-86`) reads the folded **generic** `ARMOR`
property and, when it is > 0, writes **one** row — attribute
`minecraft:armor`, id **`minecraft:armor.chestplate`** (ArmorType
CHESTPLATE), slot group **chest**. No toughness, knockback or magic
row exists for this piece upstream.

**Armour fold verdict:** `GearTypes.ELYTRA` takes durability stat
`ARMOR_DURABILITY` with multiplier **25** (`GearTypes.java:266-271`);
durability = 25 × folded generic `armor_durability` (no
`armor_durability/elytra` key exists for this port's materials).
The worn armor folds the generic `armor` main value with the wings
part's own armor modifiers (`MULTIPLY_BASE -0.65`, `ADD -3.5` in
`elytra_wings.json`, folded in `NumberProperty.compute` order):
**iron — max damage 25 × 15 = 375, armor 15 × 0.35 − 3.5 = 1.75**;
**diamond — 25 × 33 = 825, armor 20 × 0.35 − 3.5 = 3.5**. Those folds
live in `assemble_elytra` (the runtime material table gains the
generic `armor` field per material, **extending** each existing
per-material line — iron 15, wood 7, stone 5, diamond 20, gold 11,
flint 4, leather 7).

**Template/patch verdict:** `silentgear:elytra` is declared from
`minecraft:elytra` (measured 26.3 `items.json`: `attribute_modifiers`
empty, `equippable` slot `chest` asset `minecraft:elytra`
`damage_on_hurt: false`, `glider` component present, `max_damage`
432). The template carries exactly the per-stack defaults upstream
writes (`GearElytraItem.java:59-73`), and the pin's glide read is
item-based (`glider_and_slot` in `item_sync.rs`: item `glider` flag +
equippable slot, patch aware), so the declared item glides with no
per-stack flight write. Assembly patches only `minecraft:max_damage`
(folded durability) and `minecraft:attribute_modifiers` (**one** armor
row, slot `chest`, id `minecraft:armor.chestplate`; empty list when
the fold is ≤ 0, mirroring upstream's `armor > 0` guard) — no
`minecraft:tool`, no toughness row, and `speed_factor` is 1.0 for the
elytra. Recorded deviations: (a) the template's `glider` is
unconditional — upstream removes it only on a permanently-broken gear
(config-gated state this port models for no gear); (b) the worn asset
stays the template's `minecraft:elytra`, which is also upstream's
asset (its per-stack rewrite only re-states these defaults plus the
material equip sound — gap 6); (c) `enchantable` stays the item's
(folded 14/10 is a readout — gap 7); (d) the gear component's shared
codec encodes `armor_toughness: 0.0` for the elytra (the applied stat
is 0 — no toughness row is written; the stats readout omits toughness
for this piece).

**Blocked surfaces (kept, re-verified):**
- `blocked(SgAttributes.MAGIC_ARMOR custom attribute registration — no
  attribute-registration surface is used by this port)`: from the
  `GearArmorItem` pieces; the elytra writes no such row upstream at
  all (`GearElytraItem.buildAttributes` has no magic branch), so there
  is not even a folded value being dropped on this piece.
- `blocked(pinned equip_use double-apply — client prediction
  (remote/use_item.rs) and server (use_hand.rs) both swap, so an
  equipped stack is duplicated in the snapshot, count 2 after
  equipping)`: re-measured in game at BN. The worn slot-37 readback
  is proved; hand conservation after an equip is not asserted (the
  count shape is asserted as the documented pin shape, not hidden).

In-game run at `11cd443` on the launcher-built 0.2.12 game
(`e2e-default.log`, PASS + `EXIT:0`, headless, no screenshot taken or
claimed), parsed values:

- BK: `a silentgear:pickaxe_head is not a silentgear:elytra_wings.`,
  `a silentgear:sword_blade is not a silentgear:elytra_wings.` and
  the mirror `a silentgear:elytra_wings is not a
  silentgear:pickaxe_head.` — verbatim, elytra count 0 (E/I/O/V/
  AC/AJ/AQ/AV/BA/BF are the other halves, green in the same run).
- BL: `carry a silentgear:binding first.` (blueprint + wings carried,
  no binding), elytra count 0.
- BM0 differential: held vanilla `minecraft:elytra` —
  `count:1, max_damage:432`, no `silentgear:gear`, no
  `armor.chestplate` patch rows.
- BM: `Assembled silentgear:elytra from iron and leather:
  durability=375/375 armor=1.75 enchantment_value=14 tier=iron`;
  held patch is one row `amount:1.75d` (armor) at slot `chest` id
  `minecraft:armor.chestplate`, `max_damage:375`, gear component with
  parts main iron + binding leather; no toughness row type and no
  tool-patch keys; inputs consumed.
- BN: `ctl use-item` → worn `armor[1]` (internal slot 37, ctl slot
  501) holds the iron elytra with the same 1.75d row + gear component
  (`"part":"chest","slot":501` parsed); total count reads **2** (the
  pin duplication above, asserted as the documented shape, not hidden).
- BO: `Assembled silentgear:elytra from diamond and leather:
  durability=825/825 armor=3.5 enchantment_value=10 tier=diamond`;
  held row `amount:3.5d`, single row, `max_damage` 825; equip → worn
  slot holds diamond (825, 3.5d row, slot 501), count 3 total.
- Pickaxe, axe, shovel, hoe, sword, dagger, helmet, chestplate,
  leggings and boots legs green in the same run: stone 8/6, obsidian
  188/timeout-240, oak log 10/8, creaking heart 38/timeout-44, dirt
  3/2, muddy roots 3/timeout-3, hay 3/2, sculk catalyst 12/timeout-13,
  pumpkin 20/20, cobweb 8/8, stick control, E/I/O/V/AC/AJ/AQ/AV/BA/BF
  refusals.

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through BN's
predecessors, then BM expects the diamond armor amount 3.5 →
`FAIL: the iron elytra's armor row amount is not amount:3.5d
(iron folds generic armor 15 through the wings modifiers to 1.75): …`
+ `EXIT:1`. (The selftest point moved from the boots armor row BH to
the elytra armor row BM; BH now always expects 2.0.)

Harness findings (not product defects; log preserved): default run 1
failed at BM — the held components carried the gear component's own
codec field `armor_toughness:0.0d`, which the run's absence assertion
matched, while the patch itself was already exactly one row
(`e2e-default-run1-toughness-assert.txt`). The assertion now names
the toughness **row type** (`type:"minecraft:armor_toughness"`),
which is what upstream never writes; run 2 passed every leg. The
assertion was not weakened to the component field — the one-row pin
is also unit-tested (`rows.len() == 1`).

Ladder (all in `build-slot.sh` leases, `CARGO_INCREMENTAL=0`;
`BUILD_LOCAL=1` scoped only to the in-port compile leases — the red
test lease and one combined lease for fmt-apply/test/clippy/
fmt-check/package×2/check/fits; the launcher legs lease themselves
with `BUILD_LOCAL` unset): unit **65 passed** (was 61; red first:
`test-red.log` TEST_EXIT:101, 3 errors missing `ELYTRA` /
`assemble_elytra` / `PartType::Binding`), clippy `-D warnings` EXIT:0,
`cargo fmt --check` EXIT:0, package ×2 byte-identical (`cmp`
clean), `check` EXIT:0 (`silentgear 0.2.12`), `fits` EXIT:0
(`11cd443  made for`), `verify-sdk-package.py` 1/1 EXIT:0, launcher
legs above EXIT:0 / SELFTEST EXIT:1.

### Package (0.2.12)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 103,747 | `ef4953d50e1afb08cfb26972fb52b87cf9dac01ad35fde0247342b99481aaf1a` |

177 entries (was 159; +18 elytra files: elytra/elytra_wings/binding/
elytra_blueprint declarations, item definitions, models, elytra
textures ×2, blueprint_elytra texture, part/binding texture,
elytra_blueprint recipe, `c:ingots/gold` tag), no packed `Cargo.lock`.
Publishable: **yes** by licence (MIT, rank 0) and by the green ladder +
in-game run above; not published by this slice (the orchestrator
appends it to the retained MR).

### Changelog (0.2.12)

Fifth armour piece: `silentgear:elytra` assembles from
`elytra_blueprint` + `elytra_wings` + `binding` (the jar's only elytra
recipe — binding, not lining) on its own fold — durability = 25 x
folded `armor_durability` (iron 375, diamond 825), worn generic
`armor` folded with the wings part's own modifiers (iron 1.75,
diamond 3.5) written as one chest row at id `minecraft:armor.chestplate`
with no toughness row, patched per stack over the `minecraft:elytra`
template (glider + chest equippable from the template), no tool patch,
no break-speed rescale; the tooltip attaches to the elytra and
`elytra_wings` joins every gear's cross-refusal list. Proven in game:
held patch row + gear component read back, vanilla elytra
differential, and `ctl use-item` equip with the worn armor[1]/slot-37
readback. Blocked: the custom magic-armour attribute and the pin's
equip double-apply (count 2 after equipping).
Unit 61-65, red-first TDD.

## Twelfth gear: the hammer (0.2.13, 2026-12-12)

Gap 2's seventh tool family, on the digger drivers plus the area-break
rules. Evidence: `../_shared/evidence/silentgear/hammer/`
(`derivation.md`, stated before playing with per-leg verdicts;
`test-red.log`, `test-green.log`, ladder logs, `e2e-default.log`,
`e2e-selftest.log`, preserved harness run 1).

**Brief fold corrected from the jar:** the brief's "iron fold 250/6/14"
is the pickaxe fold and is wrong for the hammer. The jar's
`hammer_head.json` own properties (appended to the material modifiers
upstream, `CoreGearPart.getPropertyModifiers`) are durability
MULTIPLY_BASE 1.0, harvest_speed MULTIPLY_BASE -0.5 and
enchantment_value MULTIPLY_BASE -0.5 — no other digger head carries
any of the three. Folds: **iron 500/3/7/iron, diamond 3122/4/5/diamond**
(`assemble_hammer`; the material table is not touched).

Derivation (jar + upstream source + pin data, in `derivation.md`):
gear type `silentgear:hammer` (under `pickaxe` in `harvest_tool`,
`GearTypes.java:122-125`), main part item **`silentgear:hammer_head`**
(compound recipe `recipe/gear/hammer_head.json` = blueprint + 6 main
materials, counted; this port collapses the compound fold to the one
head-material word, as every prior head's). Gear recipe
`recipe/gear/hammer.json` = hammer_head + rod part_type. Blueprint
`silentgear:hammer_blueprint` (recipe pattern `###`/`###`/` / `).

**Sword-tier-window precedent check (explicit):** the sword's blocked
tier gate does **not** carry to the hammer. `GearHammerItem extends
GearPickaxeItem` (a `GearDiggerTool`) and neither overrides
`createToolProperties`, so the hammer mines on the folded harvest
speed/tier exactly like the pickaxe: incorrect-tag rule first, then
`#minecraft:mineable/pickaxe` at the folded speed, wear 1. Template:
`minecraft:iron_pickaxe`; the patch is the pickaxe digger shape (patch
speed 6.0f, hook rescale fold/6 = 0.5 iron / 2/3 diamond), no new
incorrect-tag gate exists on this axis beyond the pickaxe's own
(already proven: obsidian 188/with-timeout).

**Area-break verdict: expressible, implemented.** `GearHammerItem
implements IAoeTool`: 3x3 plane perpendicular to the hit face (radius
1 + widen trait, gap 3), similar+effective neighbours only, an
isolated effective block digs x1.5 faster, a plane dig runs at the
hardest neighbour's pace, and every extra block wears the tool once.
At the pin: `player_break_speed` applies the digger rescale times the
area factor (runtime `aoe_break_speed`); the plane is captured in
`break_block` (before removal — run 1 measured that
`player_destroyed_block` alone finds no plane, the pick ray already
passing through the hole; preserved as `e2e-default-run1-wall.txt`)
and broken in `player_destroyed_block` as the acting player's own
breaks under a thread-local guard. Recorded deviations: the face comes
from the player's pick at `break_block` and must hit the dug block
(upstream ray-traces the POV hit); ore-vs-ore STRICT similarity is not
modelled (the MODERATE level rule is implemented — no ore tag surface
is used); widen/spoon traits stay gap 3. Attack folds (the head's
ADD 4.0/0.8) are not driven, as for every gear; enchantable stays the
item's 14 (gap 7). The armour-scope blocked rows
(`SgAttributes.MAGIC_ARMOR`, equip double-apply) do not apply to this
tool piece and stand unchanged for the armour set.

In-game run at `11cd443` on the launcher-built 0.2.13 game
(`e2e-default.log`, PASS + `EXIT:0`, headless, no screenshot taken or
claimed), parsed values:

- BP: `a silentgear:pickaxe_head is not a silentgear:hammer_head.`,
  `a silentgear:sword_blade is not a silentgear:hammer_head.` and
  the mirror `a silentgear:hammer_head is not a
  silentgear:pickaxe_head.` — verbatim, hammer count 0 (E/I/O/V/AC/
  AJ/AQ/AV/BA/BF and BK are the other halves, green in the same run).
- BQ0: `carry a silentgear:rod first.` (blueprint + head carried, no
  rod), hammer count 0.
- BQ0d differential: held vanilla `minecraft:iron_pickaxe` —
  `count:1, max_damage:250`, no `silentgear:gear`.
- BQ: `Assembled silentgear:hammer from iron and wood:
  durability=500/500 harvest_speed=3 enchantment_value=7 tier=iron`;
  held `max_damage:500`, patch carries
  `#minecraft:incorrect_for_iron_tool` + `#minecraft:mineable/pickaxe`,
  gear component with `durability:500`, `harvest_speed:3.0d`, parts
  main iron + rod wood; inputs consumed.
- BR: iron hammer vs isolated stone **`ticks:10`**, drop
  `{"minecraft:cobblestone":1}`, damage 0->1 (fold 3 x1.5 boost = 4.5,
  hardness 1.5; without the boost it would read 15).
- BS: iron hammer vs 3x3 stone wall: centre **`ticks:15`**, all 9
  cells air after, damage 1->10 (centre + 8 extras), 9 cobblestone
  on the ground (entities-summed).
- BT: iron hammer vs stone-in-cobble wall: centre **`ticks:20`**
  (3 x 1.5/2.0 hardness ratio = 2.25), all 9 cells air, damage
  10->19, 9 cobblestone on the ground.
- BU: `Assembled silentgear:hammer from diamond and wood:
  durability=3122/3122 harvest_speed=4 enchantment_value=5
  tier=diamond`; held `max_damage:3122`, diamond incorrect rule.
- BV: diamond hammer vs isolated stone **`ticks:8`** (4 x1.5 = 6),
  drop 1, damage 0->1.
- BW: diamond hammer vs 3x3 stone wall: centre **`ticks:12`**, all
  9 cells air, damage 1->10, 9 cobblestone on the ground.
- Pickaxe, axe, shovel, hoe, sword, dagger, helmet, chestplate,
  leggings, boots and elytra legs green in the same run: stone 8/6,
  obsidian 188/timeout-240, oak log 10/8, creaking heart
  38/timeout-44, dirt 3/2, muddy roots 3/timeout-3, hay 3/2, sculk
  catalyst 12/timeout-13, pumpkin 20/20, cobweb 8/8, stick control,
  all refusal halves incl. elytra BK, armour equips incl. pin counts.

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through BP/BQ0/
BQ0d, then BQ expects the pickaxe fold's harvest_speed 6 ->
`FAIL: the iron hammer stat block read back wrong (expected
durability=500/500 harvest_speed=6 enchantment_value=7 tier=iron: the
hammer head halves harvest speed, it does not fold to the pickaxe's
6)` + `EXIT:1`. (The selftest point moved from the elytra armor row
BM to the hammer fold BQ; BM now always expects 1.75.)

Harness finding (not a product defect in run 2's terms; log preserved
as `e2e-default-run1-wall.txt`): run 1 dug the wall centre in exactly
15 ticks but broke no extras (held damage 2) — `player_destroyed_block`
fires after removal, so its pick misses the centre. The plane is now
captured in `break_block` and consumed in `player_destroyed_block`
(see the verdict above); run 2 passes every leg, assertions untouched.

Ladder (all in `build-slot.sh` leases, `CARGO_INCREMENTAL=0`;
`BUILD_LOCAL=1` scoped only to the in-port compile leases — the red
test lease and combined leases for fmt-apply/test/clippy/
fmt-check/package x2/check/fits; the launcher legs lease themselves
with `BUILD_LOCAL` unset): unit **69 passed** (was 65; red first:
`test-red.log` TEST_EXIT:101, 18 errors missing `HAMMER` /
`assemble_hammer` / the aoe rules), clippy `-D warnings` EXIT:0
(two `type_complexity` findings fixed with named types), `cargo fmt
--check` EXIT:0, package x2 byte-identical (`cmp` clean), `check`
EXIT:0 (`silentgear 0.2.13`), `fits` EXIT:0 (`11cd443  made for`),
`verify-sdk-package.py` 1/1 EXIT:0, launcher legs above EXIT:0 /
SELFTEST EXIT:1.

### Package (0.2.13)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 115,144 | `e01d42451e9b2aaa2e78f9b4e00673bce1befd52bd30a4092ba0282fb1dca764` |

190 entries (was 177; +13 hammer files), no packed `Cargo.lock`.
Publishable: **yes** by licence (MIT, rank 0) and by the green ladder +
in-game run above; not published by this slice (the orchestrator
appends it to the retained MR).

### Changelog (0.2.13)

Seventh tool family: `silentgear:hammer` assembles from
`hammer_blueprint` + `hammer_head` + rod on the digger drivers with
the head part's own fold modifiers — durability MULTIPLY_BASE 1.0,
harvest speed and enchantment MULTIPLY_BASE -0.5 (iron 500/3/7,
diamond 3122/4/5, not the pickaxe fold) — over the
`minecraft:iron_pickaxe` template, plus `IAoeTool` area mining: the
break-speed hook applies the isolated-block x1.5 boost or the
hardest-neighbour hardness ratio, and the 3x3 plane's similar,
effective neighbours break as the player's own breaks (1 wear each).
Proven in game: an isolated stone in exactly 10 ticks (iron) / 8
(diamond), a 3x3 stone wall in exactly 15 / 12 ticks with all 9
blocks broken, 9 drops and 9 wear, and a stone-in-cobble wall in
exactly 20 ticks (hardness ratio). Unit 65-69, red-first TDD.

## Thirteenth gear: the excavator (0.2.14, 2026-12-12)

Gap 2's eighth tool family, on the shovel digger drivers plus the
hammer's area-break rules generalized to the shovel axis. Evidence:
`../_shared/evidence/silentgear/excavator/` (`derivation.md`, stated
before playing with per-leg verdicts, read from the jar itself;
`test-red.log`, `test-green.log`, ladder logs, `e2e-default.log`,
`e2e-selftest.log`).

**Fold verdict: the brief's provisional 500/3/7 is verified from the
jar** (the hammer brief's fold was wrong; this one holds). The jar's
`excavator_head.json` own properties, identical in value and operation
to the hammer head's three, are durability MULTIPLY_BASE 1.0,
harvest_speed MULTIPLY_BASE -0.5 and enchantment_value MULTIPLY_BASE
-0.5 (attack ADD 2.0/1.0 differs from the hammer's 4.0/0.8 and, like
every gear's attack, is not driven). Folds: **iron 500/3/7/iron,
diamond 3122/4/5/diamond** (`assemble_excavator` over the shared
`assemble_area_digger` fold; the material table is not touched).

Derivation (jar + upstream source + pin data, in `derivation.md`):
gear type `silentgear:excavator` (under `shovel` in `harvest_tool`,
`GearTypes.java:126-129`), main part item
**`silentgear:excavator_head`** (compound recipe
`recipe/gear/excavator_head.json` = blueprint + **5** main materials,
counted in the jar; this port collapses the compound fold to the one
head-material word, as every prior head's). Gear recipe
`recipe/gear/excavator.json` = excavator_head + rod part_type.
Blueprint `silentgear:excavator_blueprint` (recipe pattern
`# #`/`###`/` / `).

**Sword-tier-window precedent check (explicit):** does not carry to
the excavator, as with the hammer. `GearExcavatorItem extends
GearShovelItem` (a `GearDiggerTool`) and neither overrides
`createToolProperties`, so the excavator mines on the folded harvest
speed/tier exactly like the shovel: incorrect-tag rule first, then
`getToolBlockSet` = `#minecraft:mineable/shovel` at the folded speed,
wear 1. Template: `minecraft:iron_shovel`; the patch is the shovel
digger shape (patch speed 6.0f, hook rescale fold/6 = 0.5 iron / 2/3
diamond). No incorrect-tag gate exists on this axis beyond the
shovel's own (empty intersection, already proven by the shovel
slice's muddy-roots legs in this same run).

**Area-break verdict: expressible, implemented on the hammer route.**
`GearExcavatorItem implements IAoeTool` and overrides only
`rayTraceBlocks`. Upstream's plane is built from the hit *face's axis*
(`IAoeTool.getExtraBlocks`), tool-agnostic — so the shovel-axis
capture route is identical to the hammer's: `break_block` captures
the plane pre-removal, `player_destroyed_block` breaks the similar,
effective extras under the area guard, and `player_break_speed`
applies the digger rescale times the area factor. The one
generalization is the effectiveness tag (`mineable/shovel` here,
`mineable/pickaxe` for the hammer, selected by gear type in
`aoe_analysis`; both hooks gate on `runtime::is_area_tool`). Recorded
deviations carried from the hammer slice: pick-face capture must hit
the dug block; ore STRICT similarity is not modelled (MODERATE level
rule implemented); widen trait stays gap 3. Attack folds not driven;
enchantable stays the item's 14 (gap 7). The armour-scope blocked
rows (`SgAttributes.MAGIC_ARMOR`, equip double-apply) do not apply to
this tool piece and stand unchanged for the armour set.

In-game run at `11cd443` on the launcher-built 0.2.14 game
(`e2e-default.log`, PASS + `EXIT:0`, first run, headless, no
screenshot taken or claimed), parsed values:

- BX: `a silentgear:pickaxe_head is not a silentgear:excavator_head.`,
  `a silentgear:shovel_head is not a silentgear:excavator_head.` and
  the mirror `a silentgear:excavator_head is not a
  silentgear:shovel_head.` — verbatim, excavator and shovel counts 0
  (E/I/O/V/AC/AJ/AQ/AV/BA/BF/BK/BP are the other halves, green in the
  same run).
- BY: `carry a silentgear:rod first.` (blueprint + head carried, no
  rod), excavator count 0.
- BY0 differential: held vanilla `minecraft:iron_shovel` —
  `count:1, max_damage:250`, no `silentgear:gear`.
- BZ: `Assembled silentgear:excavator from iron and wood:
  durability=500/500 harvest_speed=3 enchantment_value=7 tier=iron`;
  held `max_damage:500`, patch carries
  `#minecraft:incorrect_for_iron_tool` + `#minecraft:mineable/shovel`
  (patch speed 6.0f), gear component with `durability:500`,
  `harvest_speed:3.0d`, parts main iron + rod wood; inputs consumed.
- CA: iron excavator vs isolated dirt **`ticks:4`**, drop
  `{"minecraft:dirt":1}`, damage 0->1 (fold 3 x1.5 boost = 4.5,
  hardness 0.5; without the boost it would read 5).
- CB: iron excavator vs 3x3 dirt wall: centre **`ticks:5`**, all 9
  cells air after, damage 1->10, 9 dirt on the ground
  (entities-summed).
- CC: `Assembled silentgear:excavator from diamond and wood:
  durability=3122/3122 harvest_speed=4 enchantment_value=5
  tier=diamond`; held `max_damage:3122`, diamond incorrect rule +
  mineable/shovel.
- CD: diamond excavator vs isolated dirt **`ticks:3`** (4 x1.5 = 6),
  drop 1, damage 0->1.
- CE: diamond excavator vs 3x3 dirt wall: centre **`ticks:4`**, all
  9 cells air, damage 1->10, 9 dirt on the ground.
- CF: diamond excavator vs dirt centre in a muddy-mangrove-roots
  ring: centre **`ticks:6`** (4 x 0.5/0.7 hardness ratio ≈ 2.857),
  all 9 cells air, damage 10->19, 8 muddy mangrove roots on the
  ground.
- Pickaxe, axe, shovel, hoe, sword, dagger, helmet, chestplate,
  leggings, boots, elytra and hammer legs green in the same run:
  stone 8/6, obsidian 188/timeout-240, oak log 10/8, creaking heart
  38/timeout-44, dirt 3/2, muddy roots 3/timeout-3, hay 3/2, sculk
  catalyst 12/timeout-13, pumpkin 20/20, cobweb 8/8, stick control,
  all refusal halves incl. hammer BP, armour equips incl. pin counts,
  hammer area legs (stone 10/15/20/8/12).

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through BY0, then
BZ expects the shovel fold's harvest_speed 6 ->
`FAIL: the iron excavator stat block read back wrong (expected
durability=500/500 harvest_speed=6 enchantment_value=7 tier=iron: the
excavator head halves harvest speed, it does not fold to the shovel's
6)` + `EXIT:1`. (The selftest point moved from the hammer fold BQ to
the excavator fold BZ; BQ now always expects 3.)

Harness finding (not a product defect; log preserved as
`e2e-selftest-run1-hammerground.txt`): SELFTEST run 1 failed at the
pre-existing hammer BW — the diamond wall left 8 cobblestone drops
countable on the ground because the player picked 1 up first (the
break reply's `picked_up`); the rerun passed every leg through BY0
and failed at BZ as designed. The assertion was never weakened.

Ladder (all in `build-slot.sh` leases, `CARGO_INCREMENTAL=0`;
`BUILD_LOCAL=1` scoped only to the in-port compile leases — the red
test lease and combined leases for fmt-apply/test/clippy/
fmt-check/package x2/check/fits; the launcher legs lease themselves
with `BUILD_LOCAL` unset): unit **74 passed** (was 69; red first:
`test-red.log` TEST_EXIT:101, 12 missing-feature errors
`EXCAVATOR`/`assemble_excavator`/`is_area_tool`), clippy `-D warnings`
EXIT:0, `cargo fmt --check` EXIT:0, package x2 byte-identical (`cmp`
clean), `check` EXIT:0 (`silentgear 0.2.14`), `fits` EXIT:0
(`11cd443  made for`), `verify-sdk-package.py` 1/1 EXIT:0, launcher
legs above EXIT:0 / SELFTEST EXIT:1.

### Package (0.2.14)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 120,951 | `96b17def82dc077593ee64b28b29543aa9be9348443eba97055f82a0a6b2f47c` |

203 entries (was 190; +13 excavator files), no packed `Cargo.lock`.
Publishable: **yes** by licence (MIT, rank 0) and by the green ladder +
in-game run above; not published by this slice (the orchestrator
appends it to the retained MR).

### Changelog (0.2.14)

Eighth tool family: `silentgear:excavator` assembles from
`excavator_blueprint` + `excavator_head` + rod on the shovel digger
drivers with the head part's own fold modifiers — durability
MULTIPLY_BASE 1.0, harvest speed and enchantment MULTIPLY_BASE -0.5
(iron 500/3/7, diamond 3122/4/5, verified from the jar — not the
shovel fold) — over the `minecraft:iron_shovel` template, plus the
`IAoeTool` area mining shared with the hammer (break-speed boost /
hardest-block ratio, 3x3 plane broken as the player's own breaks,
effectiveness on the shovel tag). Proven in game: isolated dirt in
exactly 4 ticks (iron) / 3 (diamond), a 3x3 dirt wall in exactly 5 /
4 ticks with all 9 blocks broken, 9 drops and 9 wear, and a
dirt-in-muddy-roots wall in exactly 6 ticks (hardness ratio 0.5/0.7).
Unit 69-74, red-first TDD.

## Fourteenth gear: the sickle (0.2.15, 2026-12-12)

Gap 2's ninth tool family, on the digger drivers over this mod's own
sickle tag, with the jar's horizontal plant-break plane (not
`IAoeTool`). Evidence: `../_shared/evidence/silentgear/sickle/`
(`derivation.md`, stated before playing; `test-red.log`,
`test-green.log`, ladder logs, `e2e-default.log`, `e2e-selftest.log`).

**Fold verdict: NO blade modifiers — the plain fold, derived from the
jar.** `sickle_blade.json`'s own properties are attack ADD 1.0/2.2
(not driven, as every gear) and `repair_efficiency` 1.0 (readout
only); there is no durability/harvest_speed/enchantment_value
modifier, unlike the hammer/excavator heads. Folds: **iron
250/6/14/iron, diamond 1561/8/10/diamond** (`assemble_sickle`
delegating to the plain `assemble`; the material table is untouched).
Verified from the jar for this slice, not inherited from the
excavator's 500/3/7.

Derivation (jar + `javap` on the jar classes + upstream source, in
`derivation.md`): gear type `silentgear:sickle` (directly under
`harvest_tool`), main part item **`silentgear:sickle_blade`**
(compound recipe `recipe/gear/sickle_head.json` = blueprint + **3**
main materials, counted in the jar; collapsed to the one
blade-material word as every prior slice — gap 4). Gear recipe
`recipe/gear/sickle.json` = sickle_blade + rod part_type. Blueprint
`silentgear:sickle_blueprint` (recipe pattern ` #`/`##`/`/ ` — the
jar's, differing from the excavator's).

**Sword-tier-window precedent check (explicit):** does not carry.
Jar `GearSickleItem extends GearDiggerItem implements
BreakEventHandler`, `GearDiggerItem implements GearDiggerTool`, and
neither overrides `createToolProperties` (jar bytecode: tier
incorrect rule first, then the gear's block set at the folded speed,
`damage_per_block` 1). The block set is this mod's own tag
`silentgear:mineable/sickle` (`GearSickleItem.getToolBlockSet`), now
declared in the package from the jar's tag definition minus the two
mod-own wild plants (gap 8). Template: `minecraft:iron_hoe` (26.3 has
no sickle template — closest harvest template; the assembly patch
replaces its tool rules; deviation stated in `PATCHES.md` row 19).

**Area-break verdict: expressible, different route than the hammer.**
The sickle is **not** `IAoeTool`: upstream `BreakEventHandler.
breakPlantsInRange` (jar `BREAK_RANGE` 4) breaks same-state neighbours
in the horizontal 9×9 plane. Implemented in `player_destroyed_block`
on the removed `state`: neighbours in the sickle tag with the same
block id break as the player's own breaks under the area guard
(recorded deviation: same-block, not same-block-state). No speed
boost on the centre (plain digger rescale only). The right-click
area harvest (`GearSickleItem.useOn`, radius 2) is
`blocked(loot-table sampling for an arbitrary block state from an
item use hook)` — the pin has no loot-sampling host helper; recorded
in `derivation.md`. Armour-scope `blocked(...)` rows do not apply to
this tool piece and stand unchanged.

In-game run at `11cd443` on the launcher-built 0.2.15 game
(`e2e-default.log`, PASS + `EXIT:0`, headless, no screenshot taken or
claimed), parsed values:

- CG: `a silentgear:excavator_head is not a silentgear:sickle_blade.`,
  `a silentgear:shovel_head is not a silentgear:sickle_blade.` and the
  mirrors `a silentgear:sickle_blade is not a
  silentgear:excavator_head.` / `...shovel_head.` — verbatim, sickle,
  excavator and shovel counts 0 (all prior refusal halves green in the
  same run).
- CH: `carry a silentgear:rod first.`, sickle count 0.
- CH0 differential: held vanilla `minecraft:iron_hoe` — `count:1,
  max_damage:250`, no `silentgear:gear` (the chosen template).
- CI: `Assembled silentgear:sickle from iron and wood:
  durability=250/250 harvest_speed=6 enchantment_value=14 tier=iron`;
  held `max_damage:250`, patch carries
  `#minecraft:incorrect_for_iron_tool` +
  `#silentgear:mineable/sickle` (patch speed 6.0f), gear component
  with `durability:250`, `harvest_speed:6.0d`; inputs consumed.
- CJ: iron sickle vs isolated glow lichen (hardness 0.2) **`ticks:1`**,
  wear 0->1, no drop (26.3 glow-lichen loot wants a shear-capable
  tool — asserted empty, not missing).
- CK: iron sickle vs stone (off-tag) timeout intact in the 16-tick
  budget, no drop, damage unchanged (hand speed; needs 45 ticks).
- CL: iron sickle vs a horizontal row of 9 glow lichen: centre
  **`ticks:1`**, all 9 cells air, damage 1->10.
- CM: `Assembled silentgear:sickle from diamond and wood:
  durability=1561/1561 harvest_speed=8 enchantment_value=10
  tier=diamond`; held `max_damage:1561`, diamond incorrect rule +
  sickle tag.
- CN: diamond sickle isolated glow lichen **`ticks:1`**, wear 0->1;
  area row centre **`ticks:1`**, all air, damage 1->10.
- Pickaxe, axe, shovel, hoe, sword, dagger, helmet, chestplate,
  leggings, boots, elytra, hammer and excavator legs green in the
  same run (incl. hammer area legs stone 10/15/20/8/12 and excavator
  CB/CE/CF).

Harness findings (not product defects; logs preserved in the evidence
dir): hanging roots drops nothing in 26.3 (`tool/can_shear` loot
gate — run 1), a hardness-0 dandelion wears no tool (run with damage
0), and the area-row centre must sit within ctl reach (shifted to
x=3). Several pre-existing legs flaked on ground-count/tick races
across reruns (shovel gate, hammer burn/ticks, excavator and hammer
ground counts — the known classes from prior slices); assertions were
never weakened.

Ladder (all in `build-slot.sh` leases, `CARGO_INCREMENTAL=0`;
`BUILD_LOCAL=1` scoped only to the in-port compile leases — the red
test lease and combined leases for fmt-apply/test/clippy/
fmt-check/package x2/check/fits; the launcher legs lease themselves
with `BUILD_LOCAL` unset): unit **80 passed** (was 74; red first:
`test-red.log`, 13 missing-feature errors
`SICKLE`/`assemble_sickle`/`sickle_extra_is_target`), clippy
`-D warnings` EXIT:0, `cargo fmt --check` EXIT:0, package x2
byte-identical (`cmp` clean), `check` EXIT:0 (`silentgear 0.2.15`),
`fits` EXIT:0 (`11cd443  made for`), `verify-sdk-package.py` 1/1
EXIT:0, launcher legs above EXIT:0 / SELFTEST EXIT:1.

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through CH0, then
CI expects the excavator fold's harvest_speed 3 ->
`FAIL: the iron sickle stat block read back wrong (expected
durability=250/250 harvest_speed=3 enchantment_value=14 tier=iron: the
sickle blade carries no fold modifiers, so it folds to the plain 6,
not the excavator's 3)` + `EXIT:1`. (The selftest point moved from the
excavator fold BZ to the sickle fold CI; BZ now always expects 3.)
Selftest run 1 flaked at the pre-existing hammer ground count
(preserved as `e2e-selftest-run1-hammerground.txt`); run 2 failed at
CI as designed. No assertion was weakened.

### Package (0.2.15)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 127,472 | `88b8c1ee295a2cba1d43211f40e25a300e4b02048f0a278b4c527e85929cd260` |

217 entries (was 203; +14 sickle files), no packed `Cargo.lock`.
Publishable: **yes** by licence (MIT, rank 0) and by the green ladder +
in-game run above; not published by this slice (the orchestrator
appends it to the retained MR).

### Changelog (0.2.15)

Ninth tool family: `silentgear:sickle` assembles from
`sickle_blueprint` + `sickle_blade` + rod on the digger drivers over
this mod's own `#silentgear:mineable/sickle` tag with the plain fold
(iron 250/6/14, diamond 1561/8/10 — the jar blade carries no fold
modifiers, verified from the jar, not the excavator's 500/3/7) over
the `minecraft:iron_hoe` template (26.3 has no sickle template), plus
the `BreakEventHandler` horizontal plant plane (same-block neighbours
within ±4 break with the dig; not an `IAoeTool`). Proven in game:
isolated glow lichen in exactly 1 tick with wear at both tiers
(26.3 loot denies the drop to a non-shear tool), off-tag stone times
out intact at hand speed, and a 9-plant row breaks all 9 from its
centre in 1 tick with 9 wear. The right-click area harvest is
recorded `blocked(loot-table sampling ...)`. Unit 74-80, red-first
TDD.

## Fifteenth gear: the shears (0.2.16, 2026-12-12)

Gap 2's tenth tool family, on its own shears-branch drivers (neither
the digger route, nor the sword branch, nor either area route).
Evidence: `../_shared/evidence/silentgear/shears/` (`derivation.md`,
stated before playing; `test-red.log`, `test-green.log`, ladder logs,
`e2e-default.log`, `e2e-selftest.log`, plus preserved harness-failure
runs).

**Fold verdict: a fourth shape — durability MULTIPLY_BASE −0.048
only, derived from the jar.** `shear_blades.json`'s own properties
are attack ADD 4.0 (not driven, as every gear), `repair_efficiency`
1.25 (readout only) and durability MULTIPLY_BASE −0.048; there is no
harvest_speed or enchantment_value modifier. Unlike the hammer and
excavator heads (1.0/−0.5/−0.5) and the sickle blade (none), the
blades carry only the durability one. Folds: **iron 238/6/14/iron,
diamond 1486/8/10/diamond** (`assemble_shears` appending only that
modifier; the material table is untouched). Iron 238 is exactly
vanilla shears' durability.

Derivation (jar + `javap` on the jar classes + upstream source, in
`derivation.md`): gear type `silentgear:shears` (directly under
`harvest_tool`), main part item **`silentgear:shear_blades`**
(compound recipe `recipe/gear/shears_head.json` = blueprint + **2**
main materials, counted in the jar; collapsed to the one
blades-material word as every prior slice — gap 4). Gear recipe
`recipe/gear/shears.json` = shear_blades + rod part_type. Blueprint
`silentgear:shears_blueprint` (recipe pattern ` #`/`#/` — the jar's,
unlike every prior blueprint).

**Drivers verdict: the shears' own rules, no area, no tier gate.**
Jar `GearShearsItem extends ShearsItem implements GearTool` — not a
`GearDiggerTool`, so no incorrect-blocks rule and no mineable tag;
not `IAoeTool` and not `BreakEventHandler`, so single blocks only.
Its `createToolProperties` (jar bytecode, upstream lines 51-67)
mimics vanilla shears scaled by folded/6: cobweb mines-and-drops at
15×adj, leaves override at 15×adj, wool at 5×adj, vine+glow lichen
at 2×adj, default mining speed 1.0, wear 1. Template:
`minecraft:shears` (26.3's shears item; there is no
`minecraft:iron_shears` id — its own components are max_damage 238
and the same four rules unscaled). The assembly patch replaces
`minecraft:max_damage` and `minecraft:tool` with those scaled rules
(26.3's `shears_*_breaking_speed` tags name the same sets);
`default_mining_speed` 1.0 is written unscaled, and `speed_factor`
returns 1.0 for the shears so the hook never rescales them (a
digger-style rescale would double-apply on ruled blocks and wrongly
scale the off-rule default). Enchantable stays the template's
(absent — gap 7). Recorded deviation: wear is patch-fixed at 1;
upstream's fire-tag refinement (`getDamageOnBlockBreak` → the
`GearTool` default, wear 0 on fire-tag leaves) is not modelled.

**Shear-gated loot: `blocked(minecraft:tool/can_shear exact
minecraft:shears match_tool for silentgear:shears)`.** 26.3's
`can_shear` predicate matches the exact item id `minecraft:shears`,
which a `silentgear:shears` stack never satisfies at this pin, and
the SDK has no per-item loot-predicate surface to widen it. So glow
lichen and vine drop nothing, cobweb drops string (the loot table's
non-shear alternative, not the cobweb item) and leaves fall to the
sapling/stick pools; the legs assert those alternatives as correct,
never as missing. Sheep shearing (`interactLivingEntity`) rides the
same blocked row and is not exercised. Armour-scope `blocked(...)`
rows do not apply to this tool piece and stand unchanged.

In-game run at `11cd443` on the launcher-built 0.2.16 game
(`e2e-default.log`, PASS + `EXIT:0`, headless, no screenshot taken or
claimed), parsed values:

- CO: `a silentgear:sickle_blade is not a silentgear:shear_blades.`,
  `a silentgear:excavator_head is not a silentgear:shear_blades.` and
  the mirrors `a silentgear:shear_blades is not a
  silentgear:sickle_blade.` / `...excavator_head.` — verbatim,
  shears, sickle and excavator counts 0 (all prior refusal halves
  green in the same run).
- CP: `carry a silentgear:rod first.`, shears count 0.
- CQ differential: held vanilla `minecraft:shears` — `count:1,
  max_damage:238`, no `silentgear:gear` (the chosen template).
- CR: `Assembled silentgear:shears from iron and wood:
  durability=238/238 harvest_speed=6 enchantment_value=14 tier=iron`;
  held `max_damage:238`, patch carries cobweb (correct, 15.0f),
  `#minecraft:shears_extreme_breaking_speed` (15.0f),
  `#minecraft:shears_major_breaking_speed` (5.0f) and
  `#minecraft:shears_minor_breaking_speed` (2.0f), gear component
  with `durability:238`, `harvest_speed:6.0d`; inputs consumed.
- CS: iron shears vs cobweb **`ticks:8`**, wear 0->1, drop
  `{"minecraft:string":1}` (the can_shear alternative — asserted
  as the pin-correct outcome, not the cobweb item).
- CT: iron shears vs white wool **`ticks:5`**, wear 1->2, drop
  `{"minecraft:white_wool":1}`.
- CU: iron shears vs isolated glow lichen **`ticks:3`**, wear 2->3,
  no drop; then a glow-lichen row: centre **`ticks:3`**, centre air,
  neighbours at x=2/x=4 intact, damage 3->4 (no plant plane).
- CV: iron shears vs stone (off-rule) timeout intact in the 16-tick
  budget at the unscaled default speed 1.0, no drop, damage
  unchanged at 4.
- CW: `Assembled silentgear:shears from diamond and wood:
  durability=1486/1486 harvest_speed=8 enchantment_value=10
  tier=diamond`; held `max_damage:1486`, patch speeds
  20.0/20.0/6.666667 (x4/3).
- CX: diamond shears cobweb **`ticks:6`** + string, wool
  **`ticks:4`** + wool, glow lichen **`ticks:3`** no drop, wear
  0->1->2->3.
- Pickaxe, axe, shovel, hoe, sword, dagger, helmet, chestplate,
  leggings, boots, elytra, hammer, excavator and sickle legs green
  in the same run (incl. hammer area legs stone 10/15/20/8/12,
  excavator CB/CE/CF and sickle CL/CN).

Harness findings (not product defects; logs preserved in the
evidence dir, assertions never weakened): runs 1/2 played a stale
launcher game (run without `--rebuild` reuses the previous build —
probe preserved as `probe-stalegame.txt`); run 3 read the wool in
10 ticks because the sacrificial-stone burn at (5,101,0) is occluded
by the pickaxe legs' leftover obsidian at (2,101,0) and consumed no
destroy delay (the shears legs now burn on the visible stone at
(3,101,3), the sword legs' proven burn cell); runs 4/6 died at game
launch under box contention (load 16, exit 3/no FAIL) and runs 1/5/7
flaked on the known pre-existing shovel-gate and excavator
ground-count tick races.

Ladder (all in `build-slot.sh` leases, `CARGO_INCREMENTAL=0`;
`BUILD_LOCAL=1` scoped only to the in-port compile leases — the red
test lease and combined leases for fmt-apply/test/clippy/
fmt-check/package x2/check/fits; the launcher legs lease themselves
with `BUILD_LOCAL` unset): unit **85 passed** (was 80; red first:
`test-red.log`, 8 missing-feature errors
`SHEARS`/`SHEAR_BLADES`/`SHEARS_BLUEPRINT`/`assemble_shears`),
clippy `-D warnings` EXIT:0, `cargo fmt --check` EXIT:0, package x2
byte-identical (`cmp` clean), `check` EXIT:0 (`silentgear 0.2.16`),
`fits` EXIT:0 (`11cd443  made for`), `verify-sdk-package.py` 1/1
EXIT:0, launcher legs above EXIT:0 / SELFTEST EXIT:1.

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through CQ,
then CR expects the plain fold's durability 250 ->
`FAIL: the iron shears stat block read back wrong (expected
durability=250/250 harvest_speed=6 enchantment_value=14 tier=iron:
the shear blades carry durability MULTIPLY_BASE -0.048 only, so iron
folds to 238, not the plain 250)` + `EXIT:1`. (The selftest point
moved from the sickle fold CI to the shears fold CR; CI now always
expects 6.)

### Package (0.2.16)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 134,078 | `e1ba6b24370499324a23ad914fa550e50b5bf34f2a16deda51d0e043fd1cbfb1` |

230 entries (was 217; +13 shears files), no packed `Cargo.lock`.
Publishable: **yes** by licence (MIT, rank 0) and by the green ladder +
in-game run above; not published by this slice (the orchestrator
appends it to the retained PR).

### Changelog (0.2.16)

Tenth tool family: `silentgear:shears` assembles from
`shears_blueprint` + `shear_blades` + rod on its own shears-branch
drivers (the vanilla shears rules scaled by folded/6, carried by the
assembly patch itself; no digger tier rule, no area) with the blades
part's own durability modifier only (MULTIPLY_BASE -0.048: iron
238/6/14, diamond 1486/8/10 — a fourth fold shape, verified from the
jar, neither the hammer fold nor the plain fold) over the
`minecraft:shears` template. Proven in game: cobweb in exactly 8
ticks (iron) / 6 (diamond) with the string drop, white wool in
exactly 5 / 4 ticks with its drop, glow lichen in exactly 3 / 3
ticks with no drop and no plant plane (a row keeps its neighbours),
and off-rule stone timing out intact at the unscaled default speed.
The shear-gated loot (`can_shear` exact-id match) is recorded
`blocked(...)`. Unit 80-85, red-first TDD.

## Sixteenth gear: the bow (0.2.17, 2026-12-13)

Gap 2's eleventh tool family, the first ranged gear, on drivers no
prior family had. Evidence: `../_shared/evidence/silentgear/bow/`
(`derivation.md`, stated before playing with per-driver pin surface
verdicts and measured-run amendments; `test-red.log`, `test-green.log`,
ladder logs, `e2e-default.log`, `e2e-selftest.log`, plus preserved
harness-failure runs 1–9).

**Shape verdict: three parts, not head + rod.** Jar gear recipe
`recipe/gear/bow.json` = `silentgear:bow_limbs` + rod part_type +
cord part_type (upstream `GearRangedWeapon.REQUIRED_PARTS = [MAIN,
ROD, CORD]`); compound recipe `bow_main.json` = blueprint + **3**
main materials, collapsed to the one limbs-material word as every
prior slice (gap 4). The cord is its own compound part
(`recipe/part/cord.json`) whose jar materials (string, flax, sinew,
vine, fine_silk, fluffy_string) are none of them in this port's
table; this slice adds **`string`** as a cord-only material (jar
cord section: draw_speed MULTIPLY_BASE 0.1; no `main` section, so it
can never be limbs) and the command takes a third, optional material
word (`assemble bow <limbs> <rod> <cord>`; a second four-word usage
is registered beside the three-word one, and every prior gear's
legs stay green in the same run, proving the dispatch). Blueprint
`silentgear:bow_blueprint` (recipe pattern ` #/`/`# /`/` #/`).

**Fold verdict: a fifth shape.** `bow_limbs.json` carries
enchantment_value MULTIPLY_BASE **−0.45** only on the harvest set
(iron round(14×0.55)=8, diamond round(10×0.55)=6), **no** durability
or harvest_speed modifier, plus draw_speed ADD **1.0** and
ranged_damage ADD **1.0** on the ranged set the harvest gears never
carried. With wood rod + string cord: **iron 250/6/8/iron,
draw 1.11** (0.1 avg + 0.01 cord-base + 1.0 ADD), **ranged 2.0**;
**diamond 1561/8/6/diamond, draw 0.78** (−0.2 − 0.02 + 1.0), **ranged
3.0** (`assemble_bow`; the material table gains the jar's
draw/ranged averages per material and the string cord entry).
`GearStats` gains `draw_speed`/`ranged_damage` (0 for every non-bow
gear; absent keys decode as 0, recorded rows unaffected).

**Drivers verdict: `GearBowItem extends BowItem implements
GearRangedWeapon` — ranged, not digger, not sword-branch.** No tool
rules, no harvest read (folded harvest speed/tier are readout only).
Draw delay `clamp(20/draw_speed, 10, 100)` (iron 18.02, diamond
25.64 ticks); arrow velocity factor `(f²+2f)/3` capped 1 at
`f = charge/delay`; arrow base damage `1.0 (vanilla ammo) + folded
ranged_damage` replacing the arrow's base (iron 3.0, diamond 4.0);
wear 1 per shot. Template: `minecraft:bow` (26.3 measured:
max_damage 384, enchantable 1, no tool) with a **max_damage-only**
patch (the sword branch's shape, for the bow's own reason);
`speed_factor` 1.0. Enchantable stays the template's 1 (gap 7).

**Pin surface verdicts:** the vanilla bow paths match the exact id
`minecraft:bow` only (`using_item.rs:256` release, `item_use.rs:136`
duration/animation), so a templated mod bow never shoots through
them; `spawn_projectile_from_rotation` refuses `minecraft:arrow`
(thrown kinds only) —
`blocked(spawn_projectile_from_rotation for minecraft:arrow —
thrown kinds only)` as a route. The shot instead rides the mod
route the theurgy rod proved at this pin: an `ItemPart` on the bow
with `use_duration` 72000 (drawn until let go) and `release_using`
computing the shot from the folded component ([`bow_shot`]), then
`summon`ing one `minecraft:arrow` (Motion + Owner NBT) at the eyes
with the folded base damage set through the projectile handle, the
full-power crit flag set at velocity factor ≥ 1.0, one wear (the
stack breaks at its folded durability) and one arrow consumed in
survival. Recorded deviations: spectral/tipped/gear arrows are not
exercised (only `minecraft:arrow` is accepted as ammo, at the
vanilla 1.0 contribution); the shooter's own motion is not inherited
by the summoned arrow (vanilla adds it — a swinging shooter differs,
a standing one does not); the vanilla pull-frame models are not
carried (gap 6, the generated model stands).

In-game run at `11cd443` on the launcher-built 0.2.17 game
(`e2e-default.log`, PASS + `EXIT:0`, headless, no screenshot taken or
claimed), parsed values:

- CY: `a silentgear:shear_blades is not a silentgear:bow_limbs.`,
  `a silentgear:sickle_blade is not a silentgear:bow_limbs.` and the
  mirrors `a silentgear:bow_limbs is not a
  silentgear:shear_blades.` / `...sickle_blade.` — verbatim, bow,
  shears and sickle counts 0 (all prior refusal halves green in the
  same run).
- CZ: `carry a silentgear:cord first.`, bow count 0.
- DA differential: held vanilla `minecraft:bow` — `count:1,
  max_damage:384`, no `silentgear:gear` (the chosen template).
- DB: `Assembled silentgear:bow from iron and wood:
  durability=250/250 harvest_speed=6 enchantment_value=8 tier=iron
  draw_speed=1.11 ranged_damage=2`; held `max_damage:250`, patch is
  `minecraft:max_damage:250` only (no `minecraft:tool` key — asserted),
  gear component with `draw_speed:1.1100000143051147d` (the f32 fold
  widened in print), `ranged_damage:2.0d`, parts main iron + rod
  wood + cord string; all four inputs consumed.
- DC iron wall shot (1.2 s hold, survival): the stuck arrow's
  `data get entity` line reads `damage: 3.0d` (1.0 ammo + 2.0 folded
  ranged — exact), `inGround: 1b`, `inBlockState:
  "minecraft:stone"`, Pos z=-4.95 at the wall face; bow wear 0→1,
  arrows 8→7.
- DD iron golem shot: penned golem health **100.0 → 91.0 (drop 9 =
  ceil(3.0 velocity × 3.0 base))**, wear 1→2, one arrow spent.
- DE: `Assembled silentgear:bow from diamond and wood:
  durability=1561/1561 harvest_speed=8 enchantment_value=6
  tier=diamond draw_speed=0.78 ranged_damage=3`; held
  `max_damage:1561`, component `draw_speed:0.7799999713897705d`,
  `ranged_damage:3.0d`, damage 0.
- DF diamond golem shot: fresh golem **100.0 → 89.0 (drop 11 =
  ceil(2.75 velocity × 4.0 base), vf (0.936²+2×0.936)/3 ≈ 0.916 at
  the same 1.2 s hold)**, wear 0→1, one arrow spent — a different
  parsed drop from iron's 9 at the same hold.
- Pickaxe, axe, shovel, hoe, sword, dagger, helmet, chestplate,
  leggings, boots, elytra, hammer, excavator, sickle and shears
  legs green in the same run (incl. the four-word usage dispatch
  leaving every three-word assembly untouched).

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through DD,
then DF expects the iron drop → `FAIL: SELFTEST inverted the
diamond-drop expectation: the diamond bow's golem drop is 11,
expected exactly the iron bow's 13 (folded ranged_damage 3.0 vs 2.0,
draw 0.78 vs 1.11 at the same 1.2s hold)` + `EXIT:1`. (The selftest
point moved from the shears fold CR to the diamond drop DF; CR now
always expects 238. The iron drop read 13 in that run — full-power
crit at the measured charge — against 9 in the default run; the
assertion is the tier inequality, so charge-tick jitter between
runs does not flake it.)

Harness findings (not product defects; logs preserved in the
evidence dir, assertions never weakened): runs 1/5 flaked on the
known pre-existing shovel gate, run 2 on the hammer ground count;
run 3 read the component's f32-widened draw print
(`1.1100000143051147d` — assertions now pin the widened prefixes,
the stats line already pins the exact fold); run 4 shot an arrow
the assertions could not see (`ctl entities` lists mobs/items/orbs,
never projectiles — the wall leg now reads `data get entity`, the
evilcraft bow-leg pattern); runs 6–7 were that line's Pos regex
(space before the negative z; the z is now parsed numerically);
runs 8–9 one-shot a 10 HP cow (impact damage is
ceil(velocity × base) ≈ 9–18, and `health_boost` raises only the
maximum at this pin) — the target is a penned 100 HP iron golem; a
`NoAI` target was never usable (a frozen mob takes no projectile
damage at this pin).

Ladder (all in `build-slot.sh` leases, `CARGO_INCREMENTAL=0`;
`BUILD_LOCAL=1` scoped only to the in-port compile leases — the red
test lease and combined leases for fmt-apply/test/clippy/
fmt-check/package x2/check/fits; the launcher legs lease themselves
with `BUILD_LOCAL` unset): unit **91 passed** (was 85; red first:
`test-red.log`, 22 missing-feature errors `BOW`/`BOW_LIMBS`/
`assemble_bow`/`bow_shot`/`PartType::Cord`; the red log was
overwritten by a reused script and restored from the session
transcript with a disclosure header, the green output preserved as
`test-green-run1.log`), clippy `-D warnings`
EXIT:0, `cargo fmt --check` EXIT:0, package x2 byte-identical
(`cmp` clean), `check` EXIT:0 (`silentgear 0.2.17`), `fits` EXIT:0
(`11cd443  made for`), `verify-sdk-package.py` 1/1 EXIT:0, launcher
legs above EXIT:0 / SELFTEST EXIT:1.

### Package (0.2.17)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 145,834 | `5064bb4c9ad11e702305f4fb87cf5189ac96b387e8d8a23874b88e9c1c59f5c7` |

247 entries (was 230; +17 bow files: 4 declarations, 4 item
definitions, 4 models, 4 textures, blueprint recipe), no packed
`Cargo.lock`. Publishable: **yes** by licence (MIT, rank 0) and by
the green ladder + in-game run above; not published by this slice
(the orchestrator appends it to the retained PR).

### Changelog (0.2.17)

Eleventh tool family: `silentgear:bow` assembles from
`bow_blueprint` + `bow_limbs` + rod + cord (the jar's only
three-part recipe; the cord material word is new — `string`, a
cord-only table entry) with the limbs part's own fold modifiers
only (enchantment MULTIPLY_BASE -0.45, draw_speed/ranged_damage ADD
1.0 — a fifth fold shape, verified from the jar: iron 250/6/8
draw 1.11 ranged 2.0, diamond 1561/8/6 draw 0.78 ranged 3.0) over
the `minecraft:bow` template with a max_damage-only patch. Because
the pin's vanilla bow release matches the exact vanilla id, the bow
shoots through its own release part: a 72000-tick draw, and on
release one summoned arrow whose base damage is the folded
1.0 + ranged pair, one wear, one arrow spent. Proven in game: the
stuck arrow's entity data reads damage 3.0d lodged in the wall,
and at the same 1.2 s hold an iron bow drops a penned golem's
health by 9 (ceil(3.0 x 3.0)) where a diamond bow drops it by 11
(ceil(2.75 x 4.0)). Unit 85→91, red-first TDD.

## Seventeenth gear: the crossbow (0.2.18, 2026-12-13)

Gap 2's twelfth tool family, the second ranged gear, on charged-shot
drivers no prior family had. Evidence:
`../_shared/evidence/silentgear/crossbow/` (`derivation.md`, stated
before playing with per-driver pin surface verdicts and measured-run
amendments; `test-red.log`, `test-green.log`, ladder logs,
`e2e-default.log`, `e2e-selftest.log`, `probe.log`/`probe2.log`/
`probe3.log` isolation probes, plus preserved harness-failure runs
1–11).

**Shape verdict: three parts, verified not inherited.** Jar gear
recipe `recipe/gear/crossbow.json` = `silentgear:crossbow_limbs` +
rod part_type + cord part_type (the bow's shape, its own limbs);
compound recipe `crossbow_main.json` = blueprint + **3** main
materials, collapsed to the one limbs-material word as every prior
slice (gap 4). The cord material word is `string`, already in the
table from the bow slice. Blueprint
`silentgear:crossbow_blueprint` (recipe pattern `/#/`/`###`/` / `).

**Fold verdict: the bow fold with exactly one number changed.**
`crossbow_limbs.json` carries enchantment_value MULTIPLY_BASE
**−0.45** and draw_speed ADD **1.0** like the bow limbs, but
ranged_damage ADD **2.0** where the bow's is 1.0 (verified from the
jar; inherited, iron would fold ranged 2.0 instead of 3.0). With
wood rod + string cord: **iron 250/6/8/iron, draw 1.11, ranged
3.0**; **diamond 1561/8/6/diamond, draw 0.78, ranged 4.0**
(`assemble_crossbow`, sharing the ranged fold with the limbs' own
ranged ADD as a parameter).

**Drivers verdict: `GearCrossbowItem extends CrossbowItem implements
GearRangedWeapon` — charged-shot, not draw-and-release.** No tool
rules, no harvest read. Charge time is the jar class's own
`getChargeTime`: `round(clamp(25/draw_speed, 5, 50))` ticks — iron
**23**, diamond **32** (a non-positive speed counts as 1). Stated
plainly in the derivation: upstream never wires that helper (its
only jar caller is `DebugOverlay`; the clone's successor helper
says *"This isn't actually used anywhere"*), so upstream's runtime
charge is vanilla's flat 25 ticks; this port drives the charge
with the jar's defined formula and records the unwired runtime as
the deviation. Shot: fixed power **3.15**, critical; arrow base
damage `super.getBaseDamage() − 1 + folded ranged_damage` =
**1.0 + ranged_damage** for a vanilla arrow (iron **4.0**, diamond
**5.0**), replacing the arrow's base; wear 1 per shot. Template:
`minecraft:crossbow` (26.3 measured: max_damage 465, enchantable
1, `charged_projectiles` []) with a **max_damage-only** patch;
`speed_factor` 1.0. Enchantable stays the template's 1 (gap 7).

**Pin surface verdicts:** every vanilla crossbow gate matches the
exact id `minecraft:crossbow` only (`use_crossbow`
`crossbow.rs:261`, charge tick `using_item.rs:152`, release
`using_item.rs:255`, duration/animation `item_use.rs:136`/`:62`),
and would shoot at vanilla base damage 2.0 besides — recorded
`blocked(exact-id minecraft:crossbow use/tick/release path for
silentgear:crossbow)` as a route; `spawn_projectile_from_rotation`
refuses arrows (thrown kinds only) —
`blocked(spawn_projectile_from_rotation for minecraft:arrow —
thrown kinds only)` as a route, as for the bow. The charged shot
instead rides the bow's release-part route (the brief's route
decision): an `ItemPart` on the crossbow with `use_duration` 72000
and `release_using` computing the shot from the folded component
([`crossbow_shot`]), then `summon`ing one `minecraft:arrow` at the
eyes with the folded base damage and the critical flag set, one
wear (breaks at folded durability) and one arrow consumed in
survival. Recorded deviations: only `minecraft:arrow` accepted as
ammo (spectral/tipped/gear arrows, firework rockets at wear 3,
Multishot and Quick Charge not exercised); the shooter's motion is
not inherited (bow deviation); no charged/pull-frame models
(gap 6); and **shoot-on-release, not shoot-on-second-click** —
upstream charges during the hold (ammo into
`charged_projectiles`), lets go loaded, and shoots on the next
click, but the pin's exact-id path cannot be driven for a mod id
and no stamped surface exposes a mod-owned persistent charged
state, so the release ending a ≥charge-ticks hold shoots. Totals
per shot (one arrow, one wear) match upstream; the missing middle
step and loading sounds are the deviation.

In-game run at `11cd443` on the launcher-built 0.2.18 game
(`e2e-default.log`, PASS + `EXIT:0`, headless, no screenshot taken
or claimed), parsed values:

- DG: `a silentgear:bow_limbs is not a silentgear:crossbow_limbs.`
  and `a silentgear:crossbow_limbs is not a
  silentgear:bow_limbs.` — verbatim, crossbow and bow counts 0,
  the refused part's count still 1 in both directions (all prior
  refusal halves green in the same run).
- DH: `carry a silentgear:cord first.`, crossbow count 0, limbs
  count unchanged 1.
- DI differential: held vanilla `minecraft:crossbow` —
  `count:1, max_damage:465`, no `silentgear:gear` (the chosen
  template).
- DJ: `Assembled silentgear:crossbow from iron and wood:
  durability=250/250 harvest_speed=6 enchantment_value=8 tier=iron
  draw_speed=1.11 ranged_damage=3`; held `max_damage:250`, patch
  is `minecraft:max_damage:250` only (no `minecraft:tool` key —
  asserted), gear component with `draw_speed:1.1100000143051147d`,
  `ranged_damage:3.0d`, parts main iron + rod wood + cord string;
  all four inputs consumed.
- DK iron wall charged shot (4.0 s hold, survival): the stuck
  arrow's `data get entity` line reads `damage: 4.0d` (1.0 ammo +
  3.0 folded ranged — exact), `inGround: 1b`, `inBlockState:
  "minecraft:stone"`, Pos z=-4.95 at the wall face; wear 0→1,
  arrows 8→7.
- DL iron golem charged shot: penned golem health **100.0 → 80.0
  (drop 20)**, wear 1→2, one arrow spent. (A critical crossbow
  arrow's drop is `ceil(speed × base)` plus the pin's uniform
  critical bonus draw — iron exact range [13, 20] for base 4.0 at
  power 3.15; the wall leg's `damage:` field is the exact
  per-tier carrier, as derived.)
- DM: `Assembled silentgear:crossbow from diamond and wood:
  durability=1561/1561 harvest_speed=8 enchantment_value=6
  tier=diamond draw_speed=0.78 ranged_damage=4`; held
  `max_damage:1561`, component `draw_speed:0.7799999713897705d`,
  `ranged_damage:4.0d`, damage 0.
- DN diamond sub-threshold (1.2 s hold < its 32-tick charge):
  penned golem health **100.0 → 100.0 (unchanged)**, crossbow
  damage 0, arrows unchanged — no shot.
- DO diamond wall charged shot: stuck arrow `damage: 5.0d`
  (1.0 + 4.0 — exact), inGround, wear 0→1, one arrow spent.
- DP diamond golem charged shot: fresh golem **100.0 → 80.0 (drop
  20; exact range [16, 25] for base 5.0)**, wear 1→2, one arrow
  spent.
- Pickaxe, axe, shovel, hoe, sword, dagger, helmet, chestplate,
  leggings, boots, elytra, hammer, excavator, sickle, shears and
  bow legs green in the same run.

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through DN,
then DO expects the iron fold's 4.0d → `FAIL: SELFTEST inverted
the diamond wall-damage expectation: the diamond crossbow's stuck
arrow damage is not the iron fold's 4.0d` (the line reads
`damage: 5.0d`) + `EXIT:1`. (The selftest point moved from the
bow's DF drop to DO's wall damage; DF now asserts its inequality
unconditionally. The iron bow's crit-bonus collision at DF —
both drops 11 — flaked runs 8/11, as the bow slice's own
range allowed; see harness findings.)

Harness findings (not product defects; logs preserved in the
evidence dir, assertions never weakened): runs 1/9/10 the known
excavator/shovel ground/timing flakes, runs 8/11 the DF bow-drop
crit collision (both drops 11); run 2 used the stale 0.2.17
launcher export (`run` only rebuilds when the export is missing —
`--rebuild` after a package change), failing silently at DG's
first give; runs 3/5/6 DK produced no stuck arrow — root-caused
by isolation probes (`probe.log`/`probe2.log`/`probe3.log`: the
same sequence fires in a fresh world, `damage: 4.0d` lodged) and
run 7's diagnostics (wear 0→1, arrows 8→7: the shot fired) to the
DF bow golem, never killed by the bow slice, standing penned on
the DK aim line and eating the arrow — DG now kills leftover
golems/arrows. The wall-clock `--hold` (ctl holds by
`Instant::now() + Duration`, not ticks) starved the 23-tick iron
charge under full machine load at 2.0 s in the early runs; charged
holds are 4.0 s now (the 1.2 s diamond sub-threshold leg is
load-safe by construction: ≤24 ticks at any TPS ≤ 20 < 32). The
stuck arrow's printed `crit` field reads `0b` even after
`set_critical(true)` through the projectile handle, while DL's
drop 20 = 13 + the maximum bonus shows the critical draw applied
at impact — the asserted ranges cover both readings.

Ladder (build-slot leases, `CARGO_INCREMENTAL=0`; forwarded first
per step with `BUILD_LOCAL` unset — test/clippy/fmt-check/build/
check/fits all ran forwarded green; the one scoped-local lease was
the fmt-apply, whose forwarded fmt-check failure is logged in
`fmt-check-forwarded.log` and whose 3-hunk rustfmt diff was then
applied by hand after the local lease queued 15m40 behind 12 jobs
— disposition in `fmt-apply.log`; the launcher e2e legs lease
themselves with `BUILD_LOCAL` unset): unit **97 passed** (was 91;
red first: `test-red.log`, 19 missing-feature errors `CROSSBOW`/
`CROSSBOW_LIMBS`/`assemble_crossbow`/`crossbow_charge_ticks`/
`crossbow_shot`), clippy `-D warnings` EXIT:0, forwarded
`cargo fmt --check` EXIT:0, package x2 byte-identical (`cmp`
clean), `check` EXIT:0 (`silentgear 0.2.18`), `fits` EXIT:0
(`11cd443  made for`), `verify-sdk-package.py` 1/1 EXIT:0,
launcher legs above EXIT:0 / SELFTEST EXIT:1.

### Package (0.2.18)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 152,552 | `ae064c9f2ad6cb3bf8bdaf056523cf435975396a4481fcbbe7f0ad6f84d28413` |

260 entries (was 247; +13 crossbow files: 3 declarations, 3 item
definitions, 3 models, 3 textures, blueprint recipe), no packed
`Cargo.lock`. Publishable: **yes** by licence (MIT, rank 0) and by
the green ladder + in-game run above; not published by this slice
(the orchestrator appends it to the retained PR).

### Changelog (0.2.18)

Twelfth tool family: `silentgear:crossbow` assembles from
`crossbow_blueprint` + `crossbow_limbs` + rod + cord (the jar's
three-part recipe) with the limbs part's own fold modifiers only
(enchantment MULTIPLY_BASE -0.45, draw_speed ADD 1.0,
ranged_damage ADD 2.0 — not the bow's 1.0, verified from the jar:
iron 250/6/8 draw 1.11 ranged 3.0, diamond 1561/8/6 draw 0.78
ranged 4.0) over the `minecraft:crossbow` template with a
max_damage-only patch. Because the pin's vanilla crossbow paths
match the exact vanilla id, the charged shot rides the bow's
release-part route: a hold of at least the folded charge time
(`round(clamp(25/draw,5,50))` — iron 23 ticks, diamond 32) fires
one critical summoned arrow at fixed power 3.15 whose base damage
is the folded 1.0 + ranged pair (iron 4.0, diamond 5.0), one wear,
one arrow spent. Proven in game: both stuck wall arrows read
their exact folded damage (4.0d / 5.0d), penned-golem drops land
in their exact critical ranges (iron 20 in [13,20], diamond 20
in [16,25]), and a 1.2s diamond hold shoots nothing at all. Unit
91→97, red-first TDD.

## Eighteenth gear: the shield (0.2.19, 2026-12-13)

Gap 2's thirteenth tool family, on drivers no prior family had
(blocking, not mining or shooting). Evidence:
`../_shared/evidence/silentgear/shield/` (`derivation.md`, stated
before playing with per-driver pin surface verdicts and measured-run
amendments; `test-red.log`, `test-green.log`, ladder logs,
`e2e-default.log`, `e2e-selftest.log`, plus preserved harness-failure
runs 1–3 of the default leg and runs 1–2 of the selftest leg).

**Shape verdict: two parts, singular plate, verified from the jar.**
Gear recipe `recipe/gear/shield.json` = `silentgear:shield_plate`
(singular — the brief's `shield_plates` spelling does not exist in
the jar; `silentgear_parts/shield_plate.json`: gear_type shield,
part_type main, ingredient item `shield_plate`) + rod part_type;
compound recipe `shield_plate.json` = blueprint + **2** main
materials, collapsed to the one plate-material word as every prior
slice (gap 4). Blueprint `silentgear:shield_blueprint` (recipe
pattern `#@#`/`///`/` # ` — the only blueprint recipe needing an
ingot; this port declares `c:ingots/iron` with `minecraft:iron_ingot`,
as the elytra slice declared `c:ingots/gold`).

**Fold verdict: no part fold modifiers at all.** The jar plate's own
properties are exactly `repair_efficiency: 1.0` — unlike the elytra
wings, hammer/excavator heads, bow/crossbow limbs or shear blades, it
appends nothing to any folded stat. The shield durability stat is
`ARMOR_DURABILITY` at multiplier **22.466667f = 337/15** (jar
`GearTypes.SHIELD` javap `ldc 22.466667f`; the clone spells it
`337f / 15f`): durability = round((337/15) x folded
armor_durability) — **iron 337, diamond 741** (round(741.4)), with
enchantment/harvest folding plain (iron 14/6, diamond 10/8) as
readout only (`assemble_shield`).

**Drivers verdict: `GearShieldItem extends ShieldItem` (the jar) —
vanilla blocking, durability-only fold.** The jar class declares no
raise/block override: max damage is the fold above
(`getMaxDamage` javap-verified), worn rows and tool rules are absent,
and harvest speed/tier are never read. In 26.3 the blocking lives in
the `minecraft:blocks_attacks` component, and the declared
`minecraft:shield` template carries exactly vanilla's values (delay
0.25 s, item damage threshold 3 / base 1 / factor 1,
`bypasses_shield`, shield sounds; no `damage_reductions` field, which
the pin codec defaults to the one 90-degree base-0 factor-1.0
reduction — the same values the upstream clone's newer
`GearShieldItem.onRecalculatePost` writes explicitly per stack).
Assembly therefore patches **only** `minecraft:max_damage`
(337/741); `speed_factor` is 1.0. Enchantable stays the template's
(gap 7).

**Pin surface verdict: the raise path is generic, so no mod Part and
no `blocked(...)` for blocking.** Unlike the bow/crossbow exact-id
paths, `raise_shield`/`blocks_attacks(stack)`
(`game/items/shield.rs:62-96`) resolves the component from the stack
or its item (`BlocksAttacks::of_stack`, `horizon-items/items.rs:371`),
use duration 72000 comes from `stack_carries_blocks_attacks`
(`item_use.rs:148`), and the using-tick holds a raised item
generically (`using_item.rs:138`) — the elytra's template-carried
`glider` precedent. The raise leg below is the proof burden for the
inheritance, and it passed: the mod shield raised and blocked with
no Part attached. Recorded deviations: enchantable stays the
template's; a permanently-broken shield keeps the template component
until vanilla break handling (upstream strips it on break — no gear
models broken state); banner application and the blocking-model
variant are not modelled (gap 6); axe-disable rides the same
component but is not exercised.

In-game run at `11cd443` on the launcher-built 0.2.19 game
(`e2e-default.log`, PASS + `EXIT:0`, headless, no screenshot taken or
claimed), parsed values:

- DQ: `a silentgear:elytra_wings is not a silentgear:shield_plate.`
  and `a silentgear:shield_plate is not a silentgear:elytra_wings.`
  — verbatim, shield and elytra counts 0, the refused part's count
  still 1 both ways (all prior refusal halves green in the same run).
- DR: `carry a silentgear:rod first.`, shield count 0, plate
  count unchanged 1.
- DS differential: held vanilla `minecraft:shield` — `count:1,
  max_damage:336`, no `silentgear:gear` (the chosen template).
- DT: `Assembled silentgear:shield from iron and wood:
  durability=337/337 harvest_speed=6 enchantment_value=14 tier=iron`;
  held `max_damage:337`, patch is `minecraft:max_damage:337` only
  (no `minecraft:tool` and no `attribute_modifiers` key — both
  asserted), gear component parts main iron + rod wood; all three
  inputs consumed.
- DU raise-and-block (6.0 s `ctl use-item --hold`, husk penned at
  (0.5, 101, -3.5), player facing it): player health **20.0 -> 20.0
  unchanged exact**, shield wear **0 -> 24** — six landed 3.0 husk
  hits at the template item-damage function
  (`floor(1 + 3.0) = 4` each; a shield that never raised would read
  health down and wear 0).
- DV differential (healed, stick in hand, same husk, same facing):
  player health **20.0 -> 8.166666984558105** (drop ~11.83 over the
  unblocked wait) — the husk lands hits in this geometry, so DU's
  zero drop is the shield.
- Pickaxe, axe, shovel, hoe, sword, dagger, helmet, chestplate,
  leggings, boots, elytra, hammer, excavator, sickle, shears, bow
  and crossbow legs green in the same run.

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through DT, then
DU expects one unblocked 3.0 hit of damage -> `FAIL: SELFTEST
inverted the raised-health expectation: the blocked player's health
is not one unblocked 3.0 hit below the start: 20.0 -> 20.0` +
`EXIT:1` (wear again 24). (The selftest point moved from the
crossbow's DO wall damage to DU's raised health; DO now asserts its
5.0d unconditionally.)

Harness findings (not product defects; logs preserved in the
evidence dir, assertions never weakened): default run 1 DP — the
penned diamond-crossbow golem wandered east off the aim line during
the 4.0 s hold (pos x 0.5 -> 3.93) and the shot missed (drop 0);
run 2 the DF bow-drop crit collision (both drops 11); run 3 the
known diamond-hammer ground-count flake (8 cobblestone entities
counted, expected 9); run 4 PASS (crossbow drops iron 18 in
[13, 20], diamond 24 in [16, 25]; DU wear 24). The final default run
after the selftest-point move also PASSes with DU wear 24 and DV
health 20.0 -> 8.166666984558105. Selftest run 1 still inverted at
the old DO point (the move had not been applied when it started —
preserved as `e2e-selftest-run1-oldpoint.txt`); run 2 hit the DF
bow-drop flake; run 3 failed at DU as derived.

Ladder (build-slot leases, `CARGO_INCREMENTAL=0`; forwarded first
per step with `BUILD_LOCAL` unset — test/clippy/fmt-check/build/
check/fits all ran forwarded green; the one scoped-local lease was
fmt-apply with `BUILD_LOCAL=1`, whose failure is logged in
`fmt-apply.log` (the local lease runs in the campaign root, where
`cargo fmt` finds no manifest — exit 1 there), so the two rustfmt
hunks from the forwarded fmt-check diff were applied by hand exactly
as printed and the forwarded fmt-check re-verified EXIT:0; the
launcher e2e legs lease themselves with `BUILD_LOCAL` unset): unit
**102 passed** (was 97; red first: `test-red.log`, 8 missing-feature
errors `SHIELD`/`SHIELD_PLATE`/`SHIELD_BLUEPRINT`/`assemble_shield`),
clippy `-D warnings` EXIT:0, forwarded `cargo fmt --check` EXIT:0,
package x2 byte-identical (`cmp` clean), `check` EXIT:0
(`silentgear 0.2.19`), `fits` EXIT:0 (`11cd443  made for`),
`verify-sdk-package.py` 1/1 EXIT:0, launcher legs above EXIT:0 /
SELFTEST EXIT:1.

### Package (0.2.19)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 158,327 | `1ea64cbd5c69afb79027245c64bd9c91ff06e8fd2494d3b5c8ece10ba8543bed` |

274 entries (was 260; +14 shield files: 3 declarations, 3 item
definitions, 3 models, 3 textures, blueprint recipe, `c:ingots/iron`
tag), no packed `Cargo.lock`. Publishable: **yes** by licence (MIT,
rank 0) and by the green ladder + in-game run above; not published by
this slice (the orchestrator appends it to the retained PR).

### Changelog (0.2.19)

Thirteenth tool family: `silentgear:shield` assembles from
`shield_blueprint` + `shield_plate` (singular in the jar) + rod on
its own fold — durability = round((337/15) x folded
armor_durability), the jar plate carrying no fold modifiers at all
(iron 337, diamond 741) — over the `minecraft:shield` template with
a max_damage-only patch. Because the pin's raise/blocks-attacks
path is generic over the component (unlike the bow/crossbow
exact-id paths), the template's own `blocks_attacks` carries the
blocking with no mod Part: a raised shield stopped a penned husk's
hits exactly (player health 20.0 unchanged, 24 wear = six landed
3.0 hits at 4 wear each) while the same husk dropped a
stick-holding player to 8.17 health. Also fixes a missing comma in
`en_us.json` after `item.silentgear.bow_blueprint` (present since
the bow slice) so the lang file parses. Unit 97->102, red-first TDD.

## Nineteenth gear: the fishing rod (0.2.20, 2026-12-13)

Gap 2's fourteenth tool family, on drivers no prior family had
(casting, not mining, shooting or blocking). Evidence:
`../_shared/evidence/silentgear/fishingrod/` (`derivation.md`, stated
before playing with per-driver pin surface verdicts, probe
amendments and the blocked surfaces; `test-red.log`,
`test-green.log`, ladder logs, `e2e-default.log`,
`e2e-selftest.log`, the preserved run-1 axe-budget and run-2
cast-surface default failures, selftest runs 1–2 flake logs, and
cast probes 1–10).

**Shape verdict: three parts, reel + rod + cord, verified from the
jar.** Gear recipe `recipe/gear/fishing_rod.json` =
`silentgear:fishing_reel_and_hook` item + `silentgear:rod` part_type
+ `silentgear:cord` part_type; jar `getRequiredParts` = MAIN + ROD +
CORD agrees. Compound recipe `fishing_rod_main.json` = blueprint +
**2** main materials, collapsed to the one reel-material word as
every prior slice (gap 4). Blueprint
`silentgear:fishing_rod_blueprint` (recipe pattern `"  /"` /
`" /#"` / `"/ #"`; both tags already declared).

**Fold verdict: the reel part's own MULTIPLY_BASE modifiers.**
`fishing_reel_and_hook.json` carries durability MULTIPLY_BASE -0.5
and enchantment MULTIPLY_BASE -0.75 (attack-speed ADD 4.0 and repair
efficiency 1.25 not driven, as for every gear). The durability stat
is the plain `DURABILITY` — jar `GearTypes.FISHING_ROD` sets no
durability stat or multiplier: iron 250 x 0.5 = **125** (enchantment
14 x 0.25 = 3.5 -> 4), diamond 1561 x 0.5 = 780.5 -> **781**
(enchantment 10 x 0.25 = 2.5 -> 3), harvest readout plain
(`assemble_fishing_rod`, the bow's three-part fold shape with the
reel's modifiers appended — a sixth fold shape).

**Drivers verdict: `GearFishingRodItem extends FishingRodItem`
(jar) — vanilla cast/retrieve; folded stats drive durability
only.** The jar's `use` casts/retrieves vanilla-style (retrieve
damage via `hurtAndBreak`; cast spawns a vanilla `FishingHook`
whose luck and lure time come from enchantments alone — no folded
stat drives cast behaviour, and folded harvest speed/tier are
never read). Max damage is the folded durability above; assembly
patches **only** `minecraft:max_damage` (125/781) over the declared
`minecraft:fishing_rod` template (26.3 max_damage 64, enchantable
1); `speed_factor` is 1.0. Enchantable stays the template's
(gap 7); the reel's attack-speed ADD is not driven (upstream's rod
also hits for 0 — recorded deviation).

**Pin surface verdict: the cast path is generic over the template,
so no mod Part — but the local player's hook has no client presence
surface in integrated mode.** `use_fishing_rod` gates on
`is_rod` = `i.is("minecraft:fishing_rod")` (template-aware,
`fishing.rs:536-547`), reached from `use_hand` at
`use_hand.rs:501`; the pin's own test casts a content rod
(`ruby:rod`) through it (`item_use.rs:1548-1595`). Probes 1–10
(preserved) measured the rest: the cast happens (a second press
reels and wears — vanilla rod in the unmodded shared game likewise,
probe 3 control), but `ctl state` `.fishing`, `projectiles`,
`ctl entities` and `execute if entity
@e[type=minecraft:fishing_bobber]` never surface the local player's
server-resident hook in this integrated harness (the pin's
lan_e2e surfaces it only in its LAN topology). Bobber presence is
therefore parsed on an oak pressure-plate field the resting bobber
presses (the pin's own lan_e2e plate check). Recorded
`blocked(...)` surfaces, stated in `derivation.md`:
`blocked(deterministic catch surface — bite timing
(time_until_hooked) and the fishing loot roll are RNG; no hook to
force a bite or fix the roll)` for the catch, and
`blocked(exact wear delta for a resting ground-hook reel — server
retrieve damage alternates 0/2 with the onGround phase at the reel
tick)` for ground-reel wear. The exact wear delta that does exist
— a pre-bite water reel (a bite cannot occur before ~100 ticks,
`lure_wait` min 100) wears exactly 0 — is asserted. The exact-id
`fishing_rod_cast` loot-ability query (`item_abilities.rs:17`) is
recorded as a deviation (ability-gated loot contexts only; the
cast path itself is template-generic).

In-game run at `11cd443` on the launcher-built 0.2.20 game
(`e2e-default.log`, PASS + `EXIT:0`, headless, no screenshot taken
or claimed), parsed values:

- DW: `a silentgear:shield_plate is not a silentgear:fishing_reel_and_hook.`
  and `a silentgear:fishing_reel_and_hook is not a silentgear:shield_plate.`
  — verbatim, fishing rod and shield counts 0, the refused part's
  count still 1 both ways (all prior refusal halves green in the
  same run).
- DX: `carry a silentgear:cord first.`, fishing rod count 0, reel
  count unchanged 1.
- DY differential: held vanilla `minecraft:fishing_rod` — `count:1,
  max_damage:64`, no `silentgear:gear` (the chosen template).
- DZ: `Assembled silentgear:fishing_rod from iron and wood:
  durability=125/125 harvest_speed=6 enchantment_value=4 tier=iron`;
  held `max_damage:125`, patch is `minecraft:max_damage:125` only
  (no `minecraft:tool` and no `attribute_modifiers` key — both
  asserted), gear component parts main iron + rod wood + cord
  string; all four inputs consumed.
- EA plate cast: plates powered **0 -> 2** after the cast (resting
  bobber parsed present), reel -> **0** (absent), ground-reel wear
  delta 0 on this run (the alternating {0, 2} set asserted, value
  logged — see the blocked surface above).
- EA2 water reel: damage **0 -> 0 exactly** on the pre-bite reel
  (hook age ~20 ticks; a bite cannot occur before ~100).
- EB differential: a plain stick on the same plate field powered
  **0** plates.
- DU/DV re-proven unconditionally in the same run: raised shield
  health 20.0 -> 20.0 with wear 24; stick differential health drop
  to 8.166667938232422. Pickaxe … shield legs green.

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through DZ,
then EA expects no plate powered after the cast -> `FAIL: SELFTEST
inverted the bobber-presence expectation: the cast bobber pressed
1 plate(s), expected 0` + `EXIT:1` (the pressed count varies 1–2
with the landing cell; the inversion fails on any positive count).
(The selftest point moved from DU's raised health to EA's plate
presence; DU asserts its exact health unconditionally now.)

Harness findings (not product defects; logs preserved, assertions
never weakened; detail in `derivation.md` amendments): default
run 1 the known iron-axe budget flake (43-tick timeout read against
the 44-tick budget with burn damage carried); run 2 the original
EA cast-surface failure that started the probe series (state
`.fishing` null — the hook is server-resident); run 3 PASS.
Selftest run 1 the known DF bow-drop crit collision (both 11);
run 2 the crossbow golem wander (drop 0); run 3 failed at EA
exactly as derived.

Ladder (build-slot leases, `CARGO_INCREMENTAL=0`; `BUILD_LOCAL`
unset forwarded FIRST per step — test (red and green, plus a
post-fmt re-run), clippy (twice), package builds, check and fits
all forwarded green; the forwarded fmt-check first failed in the
campaign root with no manifest (`fmt-check-forwarded.log`,
FMT_EXIT:1), so the one scoped-local lease was fmt-apply
(`BUILD_LOCAL=1`, step `fmt-apply`, run inside `ports/silentgear`
— EXIT:0), after which the forwarded fmt-check (invoked from the
port dir) re-verified EXIT:0 (`fmt.log`); the launcher e2e legs
lease themselves with `BUILD_LOCAL` unset): unit **107 passed**
(was 102; red first: `test-red.log`, 8 missing-feature errors
`FISHING_ROD`/`FISHING_REEL_AND_HOOK`/`FISHING_ROD_BLUEPRINT`/
`assemble_fishing_rod`), clippy `-D warnings` EXIT:0, forwarded
`cargo fmt --check` EXIT:0, package builds byte-identical (`cmp`
clean), `check` EXIT:0 (`silentgear 0.2.20`), `fits` EXIT:0
(`11cd443  made for`), `verify-sdk-package.py` 1/1 EXIT:0,
launcher legs above EXIT:0 / SELFTEST EXIT:1.

### Package (0.2.20)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 163,864 | `c598aeb3a9b8da722981ae2c862c4bee6ab996c9f688398829e9c5347ab4c909` |

287 entries (was 274; +13 fishing-rod files: 3 declarations, 3
item definitions, 3 models, 3 textures, blueprint recipe),
no packed `Cargo.lock`. Publishable: **yes** by licence (MIT,
rank 0) and by the green ladder + in-game run above; not published
by this slice (the orchestrator appends it to the retained PR).

### Changelog (0.2.20)

Fourteenth tool family: `silentgear:fishing_rod` assembles from
`fishing_reel_and_hook` + rod + `cord` (the jar's three-part
recipe) on the reel part's own fold — durability MULTIPLY_BASE
-0.5 (iron 125, diamond 781) and enchantment MULTIPLY_BASE -0.75
(4/3) — over the `minecraft:fishing_rod` template with a
max_damage-only patch. Because the pin's rod path is generic over
the template (unlike the bow/crossbow exact-id paths), the
template carries casting with no mod Part; in the integrated
harness the local player's server-resident hook surfaces on no
client readout, so bobber presence is parsed on a pressure-plate
field the resting bobber powers (0 -> 2 -> 0 across cast/reel,
0 for a stick), and a pre-bite water reel wears the rod by
exactly 0. The catch itself is `blocked(...)` (bite timing and
fishing loot are RNG with no forcing surface). Unit 102->107,
red-first TDD.

## Twentieth gear: the trident (0.2.21, 2026-12-13)

Gap 2's fifteenth tool family, on throw drivers no prior family had.
Evidence: `../_shared/evidence/silentgear/trident/` (`derivation.md`,
stated before playing: jar spellings, part folds, `GearTridentItem`
drivers with javap file:line, pin route citations, and the
measurability probe before any throw code; `probe-forwarded2.log`,
`test-red*.log`, `test-green*.log`, ladder logs, `e2e-default.log`,
`e2e-selftest.log`, preserved default runs 1–4 and selftest run 1).

**Shape verdict: two parts, prongs + rod, verified from the jar.**
Gear recipe `recipe/gear/trident.json` = `silentgear:trident_prongs`
item + `silentgear:rod` part_type (no cord — unlike the bow/crossbow/
fishing rod). Compound recipe `trident_head.json` = blueprint + **3**
main materials, collapsed to the one prongs-material word (gap 4);
`trident_head` is only that recipe's name — the part item is
`trident_prongs`. Blueprint `silentgear:trident_blueprint` (jar
pattern `"#H#"`/`"#T#"`/`" # "`, heart of the sea over a vanilla
trident; both tags already declared).

**Fold verdict: plain harvest fold, prongs throw-set ADDs beside it.**
`trident_prongs.json` carries **no** durability, harvest-speed or
enchantment modifiers (attack_damage ADD 4.0, attack_speed ADD 1.1,
draw_speed ADD 1.0, ranged_damage ADD 1.0, repair_efficiency 1.0), and
`GearTypes.TRIDENT` (HYBRID_WEAPON) sets no durability stat or
multiplier — so iron folds 250/6/14/iron and diamond 1561/8/10/diamond
on the harvest set by the plain fold, and the throw set folds draw
1.1/0.8, ranged 2.0/3.0, attack 6.0/7.0, projectile_speed 1.0/0.9
(iron/diamond; `assemble_trident`, new `attack_damage`/
`projectile_speed` properties on the material table, jar-verified
for every material that carries them).

**Drivers verdict: `GearTridentItem extends TridentItem` (jar;
`javap-geartridentitem.txt`) — throw time, velocity and projectile
damage are folded, harvest speed/tier are never read.** Throw time
`floor(10/draw)` (iron 9, diamond 12 ticks), velocity
`clamp(2.5 × projectile_speed, 0, 4)`, projectile damage
`attack × (1 + (ranged−1)/4)` (iron **7.5**, diamond **10.5**), wear 1
with the held stack becoming the thrown copy, loyalty from the
stack's enchantments. Max damage is the folded durability; assembly
patches **only** `minecraft:max_damage` (250/1561) over the declared
`minecraft:trident` template (26.3: max_damage 250, enchantable 1,
attack rows +8.0/−2.9 kept — melee attack folds are not driven for
any gear, recorded deviation); `speed_factor` is 1.0.

**Pin route verdict: exact-id only — a mod release Part carries the
throw; presence/wear/damage-8 are deterministic, folded damage is
not.** `use_trident`, the use tick and the release all match the
literal `minecraft:trident` id (`trident.rs:70-73`,
`using_item.rs:158-161,258`), so the template alone is inert and
`TridentRelease` (the bow's route) summons the thrown trident
carrying the worn stack, wearing/removing it as upstream does. The
pre-code probe measured the surface first (`probe-forwarded2.log`):
a vanilla throw parses on `data get entity` (entity present, item
damage 1), drops a penned golem **exactly 8**, pickup wear **exactly
1**; a stick drops 0. But a player's thrown damage is pinned at that
fixed 8.0 (`evaluate_weapon_damage(..., 8.0)`, `trident.rs:776-782`;
"a trident's is fixed", `native_projectile_refs.rs:326`) and
`projectile_set_base_damage` refuses non-arrows (SDK
`host/projectiles.rs`, hooks notes) — so the folded 7.5/10.5 cannot
be driven. Recorded surfaces, stated in `derivation.md`:
`blocked(projectile base-damage surface for a player's trident —
pin fixes thrown trident damage at 8.0 and set_base_damage refuses
non-arrows)` and riptide spin not driven (a riptide hold releases to
nothing on this Part; upstream spin-attacks). Enchantable stays the
template's 1 (gap 7). Harness finding from default run 4 (preserved):
`Owner` must be a vanilla UUID **int array** — a tag list parses
ownerless and the summoned trident vanishes (run 4: inventory −1,
drop 0, no entity); fixed, run 5 parses `Owner: [I; …]`.

In-game run at `11cd443` on the launcher-built 0.2.21 game
(`e2e-default.log`, PASS + `EXIT:0`, headless, no screenshot taken
or claimed), parsed values:

- EC: `a silentgear:shield_plate is not a silentgear:trident_prongs.`
  and `a silentgear:trident_prongs is not a silentgear:shield_plate.`
  — verbatim, trident and shield counts 0, refused part counts still
  1 both ways (all prior refusal halves green in the same run).
- ED differential: held vanilla `minecraft:trident` — `count:1,
  max_damage:250`, no `silentgear:gear` (the chosen template).
- EE: `Assembled silentgear:trident from iron and wood:
  durability=250/250 harvest_speed=6 enchantment_value=14 tier=iron
  draw_speed=1.1 ranged_damage=2 attack_damage=6 projectile_speed=1`;
  held `max_damage:250`, patch is `minecraft:max_damage:250` only (no
  `minecraft:tool`, no `attribute_modifiers` — both asserted), gear
  component parts main iron + rod wood; all three inputs consumed.
- EF throw: golem health **100.0 -> 92.0 (drop exactly 8)**; entity
  data parses carrying `id: "silentgear:trident"` with
  `"minecraft:damage": 1` and `Owner: [I; …]`, `DealtDamage: 1b`;
  survival inventory count 0 after the throw; pickup returns the
  trident at **damage exactly 1**.
- Fishing-rod plate cast/reel, shield DU/DV and all eighteen prior
  gear legs green in the same run.

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through EE, then
EF expects a 0 drop instead of the measured 8 -> `FAIL: SELFTEST
inverted the throw-drop expectation: the golem dropped 8 health,
expected 0` + `EXIT:1`. (The selftest point moved from EA's plate
presence to EF's throw drop; EA asserts its presence unconditionally
now.)

Harness findings (not product defects; logs preserved, assertions
never weakened): default run 1 a harness double-give of the trident
blueprint (count 2 at EE — fixed by clearing first in `tools/`);
run 2 the known DF bow-drop crit collision (both 11); run 3 the
shovel gate-budget tick flake; run 4 the Owner int-array defect
above; run 5 PASS. Selftest run 1 the excavator mixed-wall
drop-count flake (7 vs 8 drops on the ground); run 2 failed at EF
exactly as derived.

Ladder (build-slot leases, `CARGO_INCREMENTAL=0`; `BUILD_LOCAL`
unset forwarded FIRST per step — test (red, red-2 and green, plus
final re-runs), clippy, package builds x2 (byte-identical, `cmp`
clean), check and fits all forwarded green; the forwarded fmt-check
failed first on three real diffs (`fmt-check-forwarded.log`); the
scoped-local fmt-apply lease was killed while waiting in the local
queue, so its three hunks were applied by hand inside the port
(transcribed from the forwarded diff) and the forwarded fmt-check
re-verified EXIT:0 (`fmt.log`) — say-which: forwarded =
test/clippy/fmt-check/build/check/fits; scoped-local = the killed
fmt-apply attempt only, hunks applied in-port; the launcher e2e legs
lease themselves with `BUILD_LOCAL` unset): unit **113 passed**
(was 107; reds first: 4 missing-feature errors, then the throw-driver
errors), clippy `-D warnings` EXIT:0, forwarded `cargo fmt --check`
EXIT:0, `check` EXIT:0 (`silentgear 0.2.21`), `fits` EXIT:0
(`11cd443  made for`), `verify-sdk-package.py` 1/1 EXIT:0, launcher
legs above EXIT:0 / SELFTEST EXIT:1.

### Package (0.2.21)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 171,747 | `d6a999b4780cdff8648ea223ee34b2bd35dd213d127c71d0e0665901c29b8e33` |

300 entries (was 287; +13 trident files: 3 declarations, 3 item
definitions, 3 models, 3 textures, blueprint recipe; the creative tab
gained the three ids), no packed `Cargo.lock`. Publishable: **yes**
by licence (MIT, rank 0) and by the green ladder + in-game run above;
not published by this slice (the orchestrator appends it to the
retained PR).

### Changelog (0.2.21)

Fifteenth tool family: `silentgear:trident` assembles from
`trident_prongs` + rod (the jar's two-part recipe) on the plain fold
(iron 250/6/14, diamond 1561/8/10 — the prongs carry no
durability/harvest/enchantment modifiers) with the prongs' throw-set
ADDs folded beside it (iron draw 1.1, ranged 2, attack 6, projectile
speed 1), over the `minecraft:trident` template with a
max_damage-only patch. Because the pin's trident paths are exact-id
only, a release Part carries the throw (charge `floor(10/draw)`,
folded velocity, summoning the worn stack, survival removal,
creative copy kept, pickup wear exactly 1 — all probe-measured
before code: presence on `data get`, drop exactly 8 against a
stick's 0). The folded projectile damage (iron 7.5, diamond 10.5) is
`blocked(...)`: a player's thrown trident damage is fixed at 8.0 at
this pin with no setter. Unit 107->113, red-first TDD (two reds).

## Twenty-first gear: the arrow (0.2.22, 2026-12-14)

Gap 2's sixteenth tool family, the first ammo gear, on projectile
drivers no prior family had. Evidence:
`../_shared/evidence/silentgear/arrow/` (`derivation.md`, stated before
playing: jar spellings, part folds, `GearArrowItem` drivers with javap
file:line, pin route citations, and the forwarded measurability probe
before any ammo code; `probe-forwarded1.log`, `test-red.log`,
`test-green*.log`, ladder logs, `e2e-default.log`, `e2e-selftest.log`,
preserved default runs 1-5).

**Shape verdict: three parts, heads + rod + fletching, verified from
the jar.** Gear recipe `recipe/gear/arrow.json` = `silentgear:arrow_heads`
item + `silentgear:rod` part_type + `silentgear:fletching` part_type
(no cord — fletching takes the third slot; upstream
`GearArrowItem.REQUIRED_PARTS = [MAIN, ROD, FLETCHING]`). Compound
recipe `arrow_head.json` = blueprint + **1** main material, collapsed
to the one heads-material word (gap 4); `arrow_head` is only that
recipe's name — the part item is `arrow_heads`. Blueprint
`silentgear:arrow_blueprint` (jar pattern `"#"`/`"/"`/`"@"` — blueprint
paper over a wooden rod over a feather; the `#c:feathers` tag is
declared by this port, as 26.3 ships no `c:` tags).

**Fold verdict: the heads' enchantment MULTIPLY_TOTAL 0.0 (a no-op) is
the only part modifier.** `arrow_heads.json` carries
enchantment_value MULTIPLY_TOTAL 0.0 only (the running total is
multiplied by 1 + 0.0); the fletching part carries no properties at
all, and `GearTypes.ARROW` sets no durability stat or multiplier. The
material table gains **`feather`** (jar fletching section: accuracy
1.1 / speed 0.9; its main durability is 0, so as a heads material it
refuses with no durability) and the `main` projectile_accuracy values
per material. Folds (`assemble_arrow`): **iron — durability 250 (stack
count round(250/32.5) = 8), ranged_damage 1.0, projectile_speed 0.9508
(weighted average of the heads' 1.0 and feather's 0.9), accuracy 1.1,
harvest readout 6/14/iron; diamond — 1561 (48), ranged 2.0, speed 0.9,
accuracy 1.1, 8/10/diamond**. The jar's other fletching materials
(`leaves`, `paper`) are not in the table this slice — their words
refuse as unknown materials (recorded scope).

**Drivers verdict: `GearArrowItem extends ArrowItem` (jar `javap`;
upstream `GearArrowItem.java:66-79`) — folded durability sets the
assembled stack count, folded ranged_damage is the ammo's base damage,
folded speed/accuracy shape the flight.** `construct` makes
`clamp(round(durability/32.5), 1, 64)` arrows (iron 8, diamond 48);
`createArrow` sets the arrow entity's base damage to the ammo's folded
`RANGED_DAMAGE`; `GearArrowEntity.shootFromRotation` multiplies the
shot velocity by the folded `PROJECTILE_SPEED` and divides inaccuracy
by the folded `PROJECTILE_ACCURACY`, and carries the ammo stack as its
pickup. The weapons overwrite that base: `GearRangedWeapon.
getArrowDamage` (gear ammo -> its folded ranged_damage, else 1.0)
plus the bow's/crossbow's own folded ranged_damage
(`GearBowItem.java:62-70`, `GearCrossbowItem.java:46-54`). Harvest
speed/tier and enchantment are folded readout upstream never reads for
arrows. Template: `minecraft:arrow` (26.3 measured: max_stack_size 64,
no max_damage/tool/enchantable), so assembly patches **nothing** —
the folded block lives only in the gear component and its durability
drives the stack count, never a damageable stack (`tool_patch` empty
for an arrow; `speed_factor` 1.0).

**Pin route verdict: the item is template-carried; the shot rides the
existing bow/crossbow release Parts, extended for gear ammo — and
arrows (unlike a player's trident) are `set_base_damage`-settable.**
The vanilla weapon paths match the literal ids (`using_item.rs:148`,
`:152-153`, `:254-256`), so `fire_ranged_shot` (now behind a
`RangedShot` struct) gains a gear-first ammo search: a carried
`silentgear:arrow` gear stack contributes its folded ranged_damage and
its speed multiplier, is consumed by exactly one from its stack, and
is carried as the summoned arrow's pickup item (parsed in game:
`item: {components: {"silentgear:gear": {...}}, count: 1, id:
"silentgear:arrow"}` — the pickup carry surface measured present, no
`blocked(...)` needed). The pre-code forwarded probe
(`probe-forwarded1.log`, shared unmodded game) measured the vanilla
baseline first: stuck arrow `damage: 2.0d`, presence/inGround parsed,
consumption exactly 1, a no-ammo bow firing nothing. Recorded
deviations: ammo precedence is gear-first, not upstream's tag-ordered
search (the e2e carries one ammo kind per leg); projectile accuracy is
folded and read out but not applied (this port's parts model no
inaccuracy spread for any ammo); the jar's `#minecraft:arrows` entry
is declared (the pin's `is_arrow` is tag-based, `crossbow.rs:37-39`)
but a *vanilla* bow/crossbow shooting a gear arrow is not exercised or
claimed — the proved consumption route is the mod Parts above.

In-game run at `11cd443` on the launcher-built 0.2.22 game
(`e2e-default.log`, PASS + `EXIT:0`, headless, no screenshot taken or
claimed), parsed values:

- EG: `a silentgear:trident_prongs is not a silentgear:arrow_heads.`
  and `a silentgear:arrow_heads is not a silentgear:trident_prongs.`
  — verbatim, arrow/trident counts 0, refused part counts still 1 both
  ways; `carry a silentgear:fletching first.` with heads count
  unchanged (all prior refusal halves green in the same run).
- EH differential: held vanilla `minecraft:arrow` — `count:1`, no
  `silentgear:gear` (the chosen template).
- EI: `Assembled silentgear:arrow from iron and wood: durability=250/250
  harvest_speed=6 enchantment_value=14 tier=iron ranged_damage=1
  projectile_speed=0.9508 projectile_accuracy=1.1`; held stack **count
  8**, gear component with ranged_damage:1.0d, projectile_speed
  0.9508…, parts main iron + rod wood + fletching feather; **no
  max_damage and no tool patch keys** (both asserted); all four inputs
  consumed.
- EJ iron bow + iron gear arrow (1.2 s hold, survival, zero vanilla
  arrows carried): stuck arrow `damage: 3.0d` (1.0 gear contribution +
  2.0 bow ranged — exact), item field carrying the gear stack, gear
  arrows **8 -> 7**, vanilla count still 0, bow damage 0 -> 1.
- EJ2 the same bow with vanilla arrows: stuck `damage: 3.0d` again
  (the iron differential is exactly zero — iron's folded ranged 1.0 is
  the vanilla contribution), vanilla 8 -> 7, bow damage 1 -> 2.
- EK: `Assembled silentgear:arrow from diamond and wood:
  durability=1561/1561 harvest_speed=8 enchantment_value=10
  tier=diamond ranged_damage=2 projectile_speed=0.9
  projectile_accuracy=1.1` — stack count **48**; shot from the same
  iron bow: stuck `damage: 4.0d` (2.0 + 2.0 — the **+1.0 folded
  differential** over EJ2's vanilla 3.0d, parsed exact), gear arrows
  48 -> 47, bow damage 2 -> 3.
- EL: iron crossbow + diamond gear arrow (4.0 s charged hold): stuck
  `damage: 5.0d` (2.0 + 3.0), gear arrows 47 -> 46, crossbow damage
  0 -> 1.
- Pickaxe … trident legs green in the same run (incl. trident EF throw
  drop exactly 8 + pickup wear 1, fishing-rod EA/EA2, shield DU/DV
  asserted unconditionally).

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through EJ2, then
EK expects the vanilla-differential 3.0d -> `FAIL: SELFTEST inverted
the diamond-arrow damage expectation: the stuck diamond gear arrow's
damage is not the vanilla-differential 3.0d: … damage: 4.0d …` +
`EXIT:1`. (The selftest point moved from EF's throw drop to EK's
stuck-arrow damage; EF now asserts its exact 8 unconditionally.)

Harness findings (not product defects; logs preserved, assertions
never weakened): default run 1 the known DF bow-drop crit collision
(both 11); run 2 the hammer wall ground-count flake (player picked up
1 of 9 drops); run 3 the iron-axe 44-tick budget flake (timeout read
43); run 4 the DF collision again; run 5 reached EJ with damage 3.0d
and the pickup item carrying the gear component parsed — the run's
own grep wanted `gear_type:"silentgear:arrow"` where the entity-data
print writes `gear_type: "silentgear:arrow"` (space); fixed in
`tools/` (not packed); run 6 PASS as above. The SELFTEST leg failed
at EK on its first run, as derived.

Ladder (build-slot leases, `CARGO_INCREMENTAL=0`; `BUILD_LOCAL` unset
forwarded FIRST per step — test (red, green, green2 with one spec-list
fix, and a final re-run over the clippy refactor), clippy (first
forwarded run flagged `too_many_arguments` on `fire_ranged_shot`,
fixed by bundling the shot triple into `RangedShot`), package builds
x2 (byte-identical, `cmp` clean), check and fits all forwarded green;
the forwarded fmt-check first failed on four real diffs
(`fmt-check-forwarded.log`); those four hunks were applied by hand
inside the port (transcribed from the forwarded diff) and the
forwarded fmt-check re-verified EXIT:0 (`fmt.log`) — say-which:
forwarded = test/clippy/fmt-check/build/check/fits; scoped-local =
none (no local fmt lease was needed; the hunks were hand-applied in
the port after the logged forwarded failure, the trident precedent
without the killed lease); the launcher e2e legs lease themselves
with `BUILD_LOCAL` unset): unit **118 passed** (was 113; red first:
`test-red.log` TEST_EXIT:101, 19 missing-feature errors
`ARROW`/`ARROW_HEADS`/`ARROW_BLUEPRINT`/`FLETCHING`/
`PartType::Fletching`/`assemble_arrow`/`arrow_stack_count`/
`arrow_speed_multiplier`/`projectile_accuracy`), clippy `-D warnings`
EXIT:0, forwarded `cargo fmt --check` EXIT:0, package x2
byte-identical, `check` EXIT:0 (`silentgear 0.2.22`), `fits` EXIT:0
(`11cd443  made for`), `verify-sdk-package.py` 1/1 EXIT:0, launcher
legs above EXIT:0 / SELFTEST EXIT:1.

### Package (0.2.22)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 181,339 | `a5fc09ae0589eedc12dad8b53e55b6dfdc2c85f473183fb1ed832fbe0a3d8ad3` |

319 entries (was 300; +19 arrow files: 4 declarations, 4 item
definitions, 4 models, 4 textures, blueprint recipe, `c:feathers` and
`minecraft:arrows` tags; creative tab +4 ids), no packed `Cargo.lock`.
Publishable: **yes** by licence (MIT, rank 0) and by the green ladder +
in-game proof; not published by this slice (the orchestrator appends
it to the retained PR).

### Changelog (0.2.22)

Sixteenth tool family: `silentgear:arrow` assembles from
`arrow_blueprint` + `arrow_heads` + rod + `fletching` (the jar's
three-part projectile recipe; `arrow_head` is only the compound
recipe's name) on the projectile fold — the heads part's enchantment
MULTIPLY_TOTAL 0.0 (a no-op) is its only part modifier, and the new
`feather` fletching material folds accuracy 1.1 / speed 0.9 (iron:
durability 250, ranged_damage 1.0, projectile_speed 0.9508; diamond:
1561, 2.0, 0.9) — over the `minecraft:arrow` template with **no**
vanilla patch (the folded durability sets the assembled stack count:
8 iron, 48 diamond). The bow/crossbow release parts now accept gear
arrows as ammo: a gear arrow contributes its folded ranged_damage and
speed multiplier, is consumed by one, and is carried as the summoned
arrow's pickup stack. Proven in game (probe-measured first: vanilla
stuck damage 2.0d): iron bow + iron gear arrow sticks at exactly 3.0d
(gear 8->7, wear 1) where the same bow with vanilla arrows reads the
same 3.0d (iron differential zero); diamond gear arrow + iron bow
sticks at 4.0d (+1.0 folded differential, 48->47); iron crossbow +
diamond gear arrow sticks at 5.0d (47->46). Unit 113->118, red-first
TDD.

## Curios gate: bracelet/necklace blocked (audit-only, 2026-12-14)

Gap 2's curios family, derivation-first then gated at pin `11cd443` BEFORE
any code. Evidence: `../_shared/evidence/silentgear/curios/`
(`derivation.md`, stated before playing, with jar + upstream `file:line`
and the pin probe chain; `pin-gate-probe.log`, `pin-hook-ids.log`, ladder
logs, `e2e-default.log`, `e2e-selftest.log`, preserved default run 1).
No production code changed and **no version was bumped** (0.2.23 verified
unused: no match in this port's manifests or
`ports/_shared/horizon-mods/ready/silentgear.toml`); the delivered 0.2.22
package is byte-unchanged.

Derivation (jar + upstream source, full citations in `derivation.md`):
the slots are owned by the **Curios library**, not by Silent Gear — jar
`curios/slots/bracelet.json` and `necklace.json` are size 1 (necklace
carries the `curios:tag` validator), bound by the item tags
`curios:item/bracelet` / `curios:item/necklace` (generated upstream at
`ModItemTagsProvider.java:405-407`; slot strings at
`GearItemSets.java:61-62`, unstackable). `GearCurioItem` requires
MAIN + SETTING parts (`GearCurioItem.java:24-27`), is undamageable
(`getMaxDamage` 0, lines 67-69), and says so in its own tooltip when
Curios is absent (red `curiosNotInstalled`, lines 55-57). Equip rules are
Curios `ICurio` rules (`CurioGearItemCapability.java`):
`canEquipFromUse` true (122-124), drop rule ALWAYS_KEEP (117-119).
Effects upstream are **trait-only**: worn modifiers come solely from
`TraitHelper.addAttributeModifiersFromTraits` (88-96) and the tick from
`GearHelper.inventoryTick` (81-85) — traits are gap 3 here, so the
derived effect is **none**. Construction folds through the shipped gear
component as readout only: band/chain carry no part properties and the
setting part folds no numbers (jar `silentgear_parts/*.json`:
`properties: {}`), while `GearTypes.CURIO` (`GearTypes.java:80-86`)
marks SPECIAL the only relevant group, so the main material's
durability/harvest block drives nothing worn (max damage stays 0). The
four jar recipes per piece (main-only compound, plain, with-gem, quick —
`ModRecipesProvider.java:1564-1586`) collapse to the one material word
in this port's command model, as every head's did.

Gate verdicts at `11cd443` (probed before code; logs in the evidence dir):

| Part | Verdict |
|---|---|
| bracelet | `blocked(no mod-slot registration/storage/readback surface at 11cd443 for slot "bracelet" — hook:mod_slot_will_change is an owner-called notification only (surface doc: "the game does not know these slots"); no slot registrar trait in surface.json; player_inventory_slots ends at 42 saddle (host/players.rs:468-474))` |
| necklace | `blocked(no mod-slot registration/storage/readback surface at 11cd443 for slot "necklace" — same surface as bracelet; the jar curios:tag validator has no pin counterpart, and NamedSlotGroup modifiers do not evaluate (item/types.rs:346-347))` |
| effects/attributes | none — trait-only upstream (gap 3) and named-group modifiers are storage, not behaviour, at this pin |

The pin's `mod_slot_*` hooks only dispatch notifications for a slot owner
to call from its own transaction (pin impl is a pure forwarder,
`mod_slot_events.rs:7-20`); there is no registrar, no get/set storage, no
inventory index beyond slot 42, no named-slot equip validation
(`hook:can_equip` names vanilla slots only), no engine tick for mod
slots, and `NamedSlotGroup` modifiers do not apply ("Equipment
evaluators only match vanilla group names today"). The Curios library
itself remains `not-needed` (planned accessory slots, ledger row), so
there is no owner surface to bind to; a private attachment-backed slot
inside this port would be a second invisible system, recorded as a gap
rather than faked.

In-game run at `11cd443` on the launcher-built 0.2.22 game
(`e2e-default.log`, PASS + `EXIT:0`; headless, no screenshot taken or
claimed), parsed values:

- EM (new gate phase): `give bracelet: Unknown item
  'silentgear:bracelet'; count: 0` and the necklace mirror — both ids
  refused parsed, so the phase fails the moment the items ever ship
  without slots behind them.
- EF/EG/EI/EJ/EK/EL green in the same run: trident throw drop exactly 8
  with pickup wear 1; cross-refusals both ways, counts unchanged; iron
  arrow assembled (250 -> stack 8, ranged 1, speed 0.9508); iron bow +
  gear arrow stuck 3.0d (gear 8 -> 7, wear 1) and the same bow with
  vanilla arrows 3.0d; diamond gear arrow stuck 4.0d (48 -> 47); iron
  crossbow + diamond gear arrow stuck 5.0d (47 -> 46, wear 1). The
  prior 16 tool families and 5 armour pieces are green in the same run
  (their exact-tick legs all asserted before PASS).

`SELFTEST=1` (`e2e-selftest.log`): unchanged inversion point at EK ->
`FAIL: SELFTEST inverted the diamond-arrow damage expectation ... damage:
4.0d ...` + `EXIT:1`.

Harness finding (not a product defect; run preserved as
`e2e-default-run1-em-sete.txt`): the first EM draft used `ctl give`,
whose error reply exits non-zero under `set -e` and killed the run
before its assertion; EM now uses the console `give @s` path the
control leg already uses. `tools/e2e.sh` is not packed, so the package
is unchanged.

Ladder (build-slot leases, `CARGO_INCREMENTAL=0`; `BUILD_LOCAL` unset
forwarded FIRST per step — fmt-check, test, clippy, package builds x2,
check and fits all forwarded green on the first attempt, so no scoped-
local step and no hand-applied fmt hunks were needed; the launcher legs
lease themselves with `BUILD_LOCAL` unset): unit **118 passed** (was
118; no code changed, TDD red-first does not apply to a gate verdict —
no test was written because no behaviour was added), clippy
`-D warnings` EXIT:0, forwarded `cargo fmt --check` EXIT:0, package x2
byte-identical (and identical to the delivered file, `cmp` clean),
`check` EXIT:0 (`silentgear 0.2.22`), `fits` EXIT:0 (`11cd443  made
for`), `verify-sdk-package.py` 1/1 EXIT:0, launcher legs above EXIT:0 /
SELFTEST EXIT:1, `check-e2e-logs.py silentgear --strict` EXIT:0
(51 ok).

### Package (unchanged 0.2.22)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 181,339 | `a5fc09ae0589eedc12dad8b53e55b6dfdc2c85f473183fb1ed832fbe0a3d8ad3` |

319 entries, no packed `Cargo.lock`. Publishable: **yes** — and already
published at PR #2088 chain; this slice adds no version, so there is
nothing new for the publisher to append.

### Coverage (curios slice)

| Family | Status |
|---|---|
| bracelet item + main/setting fold (readout) | blocked(no mod-slot surface at 11cd443 — see gate table) |
| necklace item + main/setting fold (readout) | blocked(no mod-slot surface at 11cd443 — see gate table) |
| worn-slot equip/unequip + wrong-slot refusal | blocked(same surface; EM phase parses the ids as unknown, count 0) |
| worn effects/attributes | none upstream beyond traits (gap 3); named-group modifiers do not evaluate at this pin |
| prior 16 tool families + 5 armour pieces | tested (same run, default PASS EXIT:0) |

## Traits: carry + aggregation + harvest number-property family (0.2.23, 2026-12-14)

Gap 3's first landed slice, derivation-first then gated at pin `11cd443`
BEFORE any code. Evidence: `../_shared/evidence/silentgear/traits/`
(`derivation.md` stated before playing: full jar inventory, upstream
file+line per effect, per-family gate verdicts with pin citations;
`material-trait-inventory.log`, `trait-family-table.log`,
`supported-reachable.log`, `pin-surface-gate.log`, `pin-hook-fields.log`;
`test-red.log`/`test-green*.log`, ladder logs, `e2e-default.log`,
`e2e-selftest.log`, preserved lock-failed run 0).

Derivation (jar + upstream, citations in `derivation.md`): 75 trait
definitions in the jar's `silentgear_traits/*.json` (77 upstream generated;
`oxidized`/`polished` are upstream-only, absent from the pack jar), 53 of
them appearing in the 132 `silentgear_materials/*.json` files. Effects are
19 effect classes (`gear/trait/effect/*`, `TraitEffectTypes.java:18-132`),
dispatched per effect method; trait aggregation is
`TraitListProperty.computeTraits` (levels summed, divided by
`min(total/2, matsWithTrait)`, rounded, clamped to max) with definition +
instance conditions filtered by `TraitInstance.conditionsMatch`
(gear_type / material_count / material_ratio / and-or-not). Only 13
traits reach a used section (main/rod/lining/binding/cord/fletching) on
this port's 10-material table: malleable, flexible, brittle, bending,
soft, jagged, crushing, ancient, lustrous, brilliant, flammable,
snow_walker, flutter. No prior e2e leg assembles a gold/flint/stone/
wood-main gear (iron/diamond mains only), verified by grep.

**Landed (0.2.23):** the trait carry for those 13 traits (per-section
levels + instance conditions from the jar files, definition max-levels +
conditions), the aggregation + condition filter over the record's parts,
the generic `number_property_bonus` for all eleven jar
`number_property_modifier` traits (properties this port folds;
`attack_speed`/`magic_damage` entries have no folded property here), and
its dynamic application to harvest speed in the existing
`player_break_speed` hook: effective = folded + Σ bonuses at
damageRatio = damage/folded durability (`GearData.java:262`; bonus =
multiplier × level × ratio × base, `NumberPropertyModifierTraitEffect.java:125-133`).
`/silentgear stats` gains a second line `traits: <id>=<level>, ...` and
the tooltip the same list; the stat line itself is unchanged, so every
prior leg's anchored readout still matches. Gears with no harvest number
trait (every prior leg) dig bit-identically.

**Per-family verdicts** (full table in `derivation.md`): 
number_property_modifier × harvest_speed **tested** (EN/EO/EP below);
durability (5 traits) gated PRESENT (`player_destroyed_block` +
`ItemStack::set_damage` + `LevelRef::with_random`) but **deferred** —
chance wear negation/extra would RNG-ify ~100 prior exact-wear assertions;
lustrous gated PRESENT (same hook + `LevelRef::brightness`) but deferred —
+4·level·light/15 would re-derive every diamond-main harvest leg;
ancient gated PRESENT (mutable `hook:break_block.exp_to_drop`) but
deferred (minimum subset); attribute
`blocked(no reachable instance: bastion is diamond setting-section — no
setting part/curios at this pin; flutter is feather main-section while
feather is the fletching material here; all others absent from the table)`;
wielder_effect/self_repair/item_magnet/cancel_effects blocked on absent
materials (surfaces `hook:inventory_tick` etc present);
extra_damage/target_effect/wind_blast
`blocked(hook:attack_entity mutable damage write-back — no damage field)`;
block_mining_speed/block_placer/block_filler/bonus_drops/enchantment/
negate_damage/fireproof/synergy_multiplier/magmatic blocked on absent
materials or absent parts (per-row citations in `derivation.md`);
flammable `blocked(hook:furnace_fuel_burn_time absent)`;
brilliant `blocked(no makesPiglinsNeutral surface)`;
snow_walker `blocked(no powder-snow walk override surface)`;
widen/spoon `blocked(no material instance — upgrade parts only, gap 5)`;
oxidation `blocked(not in jar 4.2.1.1)`.
Grades: `blocked(compound-part crafting surface — gap 4)`; synergy base
is 1.0 per part in this port's one-material parts (the identity every
prior fold already matches), synergy_multiplier traits blocked on absent
materials. Curios rows stay `blocked(no mod-slot surface)` — untouched.

In-game run at `11cd443` on the launcher-built 0.2.23 game
(`e2e-default.log`, PASS + `EXIT:0`, headless, no screenshot taken or
claimed), parsed values:

- EN: `Assembled silentgear:pickaxe from gold and wood: durability=32/32
  harvest_speed=12 enchantment_value=22 tier=gold`; stats line exact;
  traits line `traits: malleable=1, soft=3, flexible=2` (brilliant
  filtered: material_ratio 0.5 < 0.7); held patch
  `#minecraft:incorrect_for_gold_tool` + `#minecraft:mineable/pickaxe`,
  `max_damage:32`; pristine stone (after an obsidian burn dig, intact/
  unworn asserted) **`ticks:4`**, cobblestone drop, damage 0->1.
- EO: 15 wear breaks to damage **16** exact (1/block asserted each);
  obsidian burn asserted intact at damage 16; worn stone **`ticks:5`**
  (ratio 0.5, soft bonus -2.7, speed 9.3), drop, damage 16->17.
- EP condition-off: `Assembled silentgear:helmet from gold and leather:
  durability=77/77 armor=2 armor_toughness=0 enchantment_value=22
  tier=gold`; traits line `traits: malleable=1, flexible=4` — **no soft**
  (definition condition `gear_type=tool` fails for armor) parsed exact.
- EF-EK/EL arrow legs and all prior gear legs green in the same run
  (iron stone still exactly 8, diamond exactly 6 — no harvest number
  trait on iron/diamond gears).

`SELFTEST=1` (`e2e-selftest.log`): every leg passes through EN, then EO
expects the pristine 4 ticks → `FAIL: the worn gold pickaxe's ticks are
5, expected exactly 4 (damage 16/32 ratio 0.5, soft bonus
-0.15*3*0.5*12 = -2.7, speed 9.3; pristine was 4)` + `EXIT:1`. (The
selftest point moved from EK's arrow damage to EO; EK now asserts its
4.0d unconditionally.)

Harness finding (not a product defect; preserved as
`e2e-default-run0-lock.txt`): the first launcher run failed before any
game code (another job's native-build lock, `EXIT:10`); the retry passed
every leg. The 0.25s burn helper cannot precede a gold stone dig (gold
breaks stone in 4 ticks = 0.2s inside it), so EN/EO burn the destroy
delay on obsidian instead (0.75s, asserted intact/unworn).

Ladder (build-slot leases, `CARGO_INCREMENTAL=0`; `BUILD_LOCAL` unset
forwarded FIRST per step — test (red and green, plus a post-clippy-fix
re-run), clippy, package builds, check and fits all forwarded green; the
forwarded fmt-check first failed on 29 real diffs
(`fmt-check-forwarded.log`); the one scoped-local lease was fmt-apply
for that exact step (`BUILD_LOCAL=1`, step `fmt`, `--manifest-path`
in-port — EXIT:0, `fmt-apply.log`), after which the forwarded fmt-check
re-verified EXIT:0 (`fmt.log`); say-which: forwarded =
test/clippy/fmt-check/build/check/fits, scoped-local = fmt-apply only;
the launcher e2e legs lease themselves with `BUILD_LOCAL` unset): unit
**122 passed** (was 118; red first: `test-red.log` TEST_EXIT:101, 17
missing-feature errors), clippy `-D warnings` EXIT:0 (first run flagged
`only_used_in_recursion` on the condition evaluator's trait-id parameter;
removed), forwarded `cargo fmt --check` EXIT:0, package x2 byte-identical
(`cmp` clean), `check` EXIT:0 (`silentgear 0.2.23`), `fits` EXIT:0
(`11cd443  made for`), `verify-sdk-package.py` 1/1 EXIT:0, launcher legs
above EXIT:0 / SELFTEST EXIT:1.

### Package (0.2.23)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 187,626 | `f73e69f92416f575440bea73e0999c776b4ea9ae0fe4686b01bd52f58d3b7711` |

319 entries (unchanged count — code-only slice, no content added), no
packed `Cargo.lock`. Publishable: **yes** by licence (MIT, rank 0) and by
the green ladder + in-game run above; not published by this slice (the
orchestrator appends it to the retained MR).

### Changelog (0.2.23)

Traits first slice: the trait carry (13 traits on this port's materials,
per-section levels + instance conditions from the jar), upstream trait
aggregation and condition filtering (`TraitListProperty.computeTraits`),
and the `number_property_modifier` family applied dynamically — the
break-speed hook now digs at folded harvest speed plus each carried
trait's bonus at the current damage ratio. `/silentgear stats` and the
tooltip list the aggregated traits. Proven in game: a gold pickaxe
(soft=3, brilliant ratio-gated off) breaks pristine stone in exactly
4 ticks and, worn to half durability (soft bonus -2.7), in exactly
5 ticks; a gold helmet carries no soft (gear_type=tool condition off).
Every other trait family is gated in the derivation evidence and recorded
tested/blocked/deferred per surface in notes. Unit 118-122, red-first TDD.

### Coverage (traits slice)

| Family | Status |
|---|---|
| number_property_modifier (harvest_speed surface) | tested (EN pristine 4 ticks, EO worn 5 ticks at ratio 0.5, EP condition-off readout; EF-EK/EL + prior legs green same run) |
| number_property_modifier (armor/ranged/attack/enchantment/draw surfaces) | blocked(no dynamic worn-stat recalc surface at assembly — bonuses are ratio-dynamic upstream and this port's patches are static; pure mechanism carried + unit-tested) |
| durability | tested in 0.2.25 (damage_item hook; every prior exact-wear leg re-derived to deterministic bounds — see the durability section) |
| lustrous (hardcoded break speed) | tested in 0.2.24 (EQ lit 4 ticks / dark 6 parsed, ER sword traits-line lustrous-absent; every diamond-main harvest leg re-derived, see the lustrous section) |
| ancient (hardcoded XP) | gated PRESENT (hook:break_block.exp_to_drop), deferred |
| attribute | blocked(no reachable instance — bastion setting-section/curios, flutter feather-main vs fletching, others absent from table) |
| wielder_effect, self_repair, item_magnet, cancel_effects | blocked(no material instance in port table; hook:inventory_tick present) |
| extra_damage, target_effect, wind_blast | blocked(hook:attack_entity mutable damage write-back — no damage field at 11cd443) |
| block_mining_speed, block_placer, block_filler, bonus_drops, enchantment, negate_damage, magmatic | blocked(no material instance in port table) |
| fireproof | blocked(no coating part in this port; other materials absent) |
| attach_data_components (yummy) | blocked(no material instance in jar materials) |
| synergy_multiplier + grades | blocked(no material instance in port table; grades blocked(compound-part crafting surface, gap 4)) |
| flammable / brilliant / snow_walker / widen / spoon / oxidation / confetti / indestructible / jabberwocky / multi_break / red_card / turtle / void_ward | blocked(per-row symbols in derivation.md: hook:furnace_fuel_burn_time absent, makesPiglinsNeutral absent, no powder-snow override, upgrade parts only (gap 5), not in jar, 0 used-section instances) |
| curios bracelet/necklace | blocked(no mod-slot surface) — unchanged, not retried |

## Lustrous: the hardcoded break-speed trait (0.2.24, 2026-12-14)

Gap 3's second landed family. Evidence:
`../_shared/evidence/silentgear/lustrous/gate.md` (gate logged before
any code) plus the ladder and e2e logs in that directory. This slice
finished a predecessor session that died on a provider outage after
building the package: gate, runtime, glue and package were adopted
after re-verification from the logs and tree (runtime and lib bytes in
the delivered package are identical to the tree; fresh forwarded
test/clippy/fmt/build x2/check/fits/verify all reproduce the same
package digest). The CX harness pattern, the EQ rig preconditions,
these notes and the slice report were redone (below).

### Gate (pin `11cd443`, surface re-read)

- Upstream (`GearEvents.java:194-220`, logged in gate.md from the
  upstream clone at derivation time; the clone is since deleted):
  `onBreakSpeed` fires only for a `GearItem` whose tool is correct for
  drops; `level = getTraitLevel(LUSTROUS)`; `light =
  getLightForLustrousTrait(player.level(), player.blockPosition())`
  (the player's block position, not the dug block's) =
  `max(skyLight, blockLight * 3 / 4)` in integer arithmetic; bonus =
  `4 * level * light / 15` (integer division), added to
  `getNewSpeed()` to compose with other speed changes.
- Jar (`silentgear_traits/lustrous.json`, re-read this slice): empty
  effects, `max_level` 5, definition condition
  `gear_type = silentgear:harvest_tool`. Diamond main carries lustrous
  1 under `or(material_count >= 3, material_ratio >= 0.5)`; diamond
  rod carries lustrous 4 under `material_ratio >= 0.5`. Aggregation
  landed in 0.2.23 already puts lustrous=1 on a diamond-main+wood-rod
  pickaxe and filters it off a diamond sword.
- Pin surface: `LevelRef::brightness(host, LightLayer, pos)` (stored
  light of one layer, `None` when unloaded — no bonus then),
  `PlayerRef::level(host)`, `EntityRef::block_position(host)`, and
  `BlockStates::is_correct_tool_for_drops(state, stack)`. The hook
  already writes `new_speed` back.
- Composition (source-measured, gate.md): the number-property bonus
  lands inside the final harvest property first (`GearData.java`),
  the AoE handler then multiplies `getNewSpeed()`, lustrous adds last.
  Port order in the one hook: effective-harvest rescale, AoE factor,
  then `+ 4*level*light/15` when correct-for-drops and the current
  speed is positive and finite. The AoE-vs-lustrous handler order is
  not pinned upstream (both default priority) — a deviation risk
  confined to diamond hammer/excavator at light > 0; non-AoE gears are
  identical under either order. Their re-derived ticks below are
  stated under the port's order.

Verdict: gated PRESENT and expressible. Proceeded TDD-first
(forwarded test red: 27 missing-function errors, `test-red.log`;
green: 125 passed, was 122).

### Landed scope

- Runtime (`src/runtime.rs`): `lustrous_level`, `lustrous_light`
  (clamp + `max(sky, block*3/4)`), `lustrous_speed_bonus`
  (`4*level*light/15`), `speed_with_lustrous` (adds only when
  correct-for-drops, both light layers readable, speed positive and
  finite). 3 new tests.
- Glue (`src/lib.rs`): after the rescale/AoE drivers in
  `player_break_speed`, when `lustrous_level > 0`, read correct-for-
  drops at `event.pos` and both light layers at the player's block
  position, then apply `speed_with_lustrous`. No component or readout
  change (the traits line already listed lustrous since 0.2.23).

### Re-derived diamond-main legs (blast radius, all green same run)

Every diamond-main harvest leg digs with the player in the open arena
cell (stored sky 15), so each gains +4 (level 1). Ticks =
ceil(hardness*30 / final speed). Changed legs, reason "speed 8 -> 12
(folded 8 + lustrous 4)" unless stated:

| Leg | Was | Now |
|---|---|---|
| F diamond pickaxe stone | 6 @8 | 4 @12 |
| G/H diamond obsidian (iron timeout window narrows to >125) | 188 @8 | 125 @12 |
| M diamond axe oak log | 8 @8 | 5 @12 |
| N diamond axe creaking heart | 38 @8 | 25 @12 |
| U diamond shovel muddy roots | 3 @8 | 2 @12 |
| AB diamond hoe sculk catalyst | 12 @8 | 8 @12 |
| BV diamond hammer isolated stone | 8 (4x1.5) | 5 (4x1.5+4=10) |
| BW diamond hammer stone wall | 12 (4) | 6 (4+4=8) |
| CD diamond excavator isolated dirt | 3 (4x1.5) | 2 (4x1.5+4=10) |
| CE diamond excavator dirt wall | 4 (4) | 2 (4+4=8) |
| CF diamond excavator mixed wall | 6 (4x0.5/0.7) | 3 (4x0.5/0.7+4) |
| CX diamond shears cobweb | 6 @20 | 5 @24 (rule 20 + 4; wool/glow-lichen unchanged, not correct-for-drops) |

Unchanged: T dirt 2, AA hay 2, CN sickle 1 (same ceil at 12), sword/
dagger legs (lustrous level 0), EN/EO gold, EP, EF-EK/EL. No assertion
was weakened; iron-side expectations are untouched throughout.

### Harness findings (CX/EQ rigs, measured)

The CX cobweb dig read 6 ticks in three full runs (stone burn 0.25s,
stone burn 0.75s + sync_tick, obsidian burn) while an isolated fresh
dig read 5 (`probe2.log` dig1). Root cause, measured not assumed: the
CL/CN/CU lichen rows leave a stone ceiling at y103
(`fill -1 103 0 7 103 0 minecraft:stone`) directly over the player
cell (0,101,0), never cleared, so stored sky light there is occluded
and lustrous read <15 (any bonus <=3 gives 6 ticks at this boundary).
Clearing the ceiling parsed sky `f` but block `6` — the glow_lichen
row at y102 in the same cells emits block light 7. CX now clears both
rows and asserts the parsed player-cell light (sky `f`, block `0`)
before digging; EQ re-clears both rows before its lit rig (the CX
lichen leg re-places a lichen at (2,102,0)). The obsidian-burn variant
also errored on aim at CX (`no face of block [5, 101, 0] is visible`,
run5 log) — recorded, not used. SELFTEST point moved EO -> EQ.

### In-game proof (0.2.24, launcher-built, headless — no screenshot)

`lustrous/e2e-default.log` PASS + `EXIT:0`, one run: EQ diamond
pickaxe traits `brittle=2, lustrous=1, flexible=2`; lit rig parsed
sky `f`/block `0` at the player cell, stone in exactly **4 ticks**
(drop, damage 0->1); sealed darkness box parsed sky `0`/block `0`,
same gear stone in exactly **6 ticks** (drop, damage 1->2); ER diamond
sword traits parsed exact `traits: brittle=2, flexible=2` (lustrous
absent). EN/EO/EP gold legs and EF-EK/EL green in the same run.
`lustrous/e2e-selftest.log`: FAIL at EQ (`ticks are 4, expected
exactly 6`) + `EXIT:1`. Control game refuses the ids (run head). The
CX cobweb read 5 in both the default and SELFTEST runs.

Pin note: the campaign pin moved to `7ec3f5b` during this slice; per
the 2026-12-14 ruling in-flight `11cd443` slices finish as briefed.
This package is therefore still an `11cd443` package; the re-cut at
`7ec3f5b` is future work (next slice below), not part of 0.2.24.

### Package (0.2.24)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 189,665 | `3e0ac35489f263bd5174bf4ec23095cbc2fb346319bdea3882bda89171d77e5b` |

319 entries (code-only slice), no packed `Cargo.lock`. Rebuilt twice
byte-identical (forwarded; first build2 attempt's trailing evidence
copy failed on the remote after the build itself succeeded at the same
digest — re-run clean, `build2.log`). Publishable: **yes** by licence
(MIT, rank 0) and by the green ladder + in-game run; not published by
this slice (the orchestrator appends it via the publisher).

### Changelog (0.2.24)

Lustrous trait: the hardcoded break-speed bonus from upstream
(`+4*level*light/15`, light at the player's block position =
max(sky, block*3/4), correct-for-drops only) now applies in the
break-speed hook on top of the rescaled/AoE speed. A diamond pickaxe
breaks stone in exactly 4 ticks at sky 15 and exactly 6 in darkness
(parsed in game); a diamond sword carries no lustrous. Every
diamond-main harvest leg was re-derived at +4 and re-proven in the
same run (pickaxe stone 4, obsidian 125, axe log 5 / heart 25, shovel
roots 2, hoe sculk 8, hammer 5/6, excavator 2/2/3, shears cobweb 5).
Unit 122 -> 125, red-first TDD. Curios rows unchanged
(blocked(no mod-slot surface)).

### Coverage (lustrous slice)

| Family | Status |
|---|---|
| lustrous (hardcoded break speed) | tested (EQ lit 4 / dark 6 ticks parsed with player-cell light parsed both rigs; ER sword traits-line lustrous-absent parsed; CX shears cobweb 5 at rule 20+4; SELFTEST inverts EQ, EXIT:1) |
| durability | tested in 0.2.25 (see the durability section) | ancient tested in 0.2.26 (see the ancient section) |
| all other Gap 3 families | unchanged (blocked per the traits coverage table) |
| curios bracelet/necklace | blocked(no mod-slot surface) — unchanged, not retried |

## Durability: the wear-modification trait family + recut to 7ec3f5b (0.2.25, 2026-12-14)

Gap 3's third landed family, and the standing pin obligation this slice
started with. Evidence: `../_shared/evidence/silentgear/durability/`
(`gate.md` logged before any code: upstream semantics, pin gate, curios
re-probe; `pin-gate-probe.log`, recut/ladder logs, `e2e-default.log`,
`e2e-selftest.log`, `probe-cobweb*.log`).

### Recut 11cd443 -> 7ec3f5b (before any new behaviour)

Manifest `[native] horizon` `11cd4438…` -> `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`
(recorded in `version-check.log`: before 0.2.24 @11cd443, 189,665 B,
`3e0ac354…`; 0.2.25 verified unused). At the new pin with no code change
the forwarded unit suite passed **125/125** (`recut-test2.log`) and the
package rebuilt (`98068566…` recut-only candidate) — the additive delta
forced **zero glue adaptations**. Forwarded-first per step; the one
exceptions are recorded in the slice report (fresh `cargo-horizon-mod`
built from the pin after the stale binary's `calls` refusal, local
`.horizon/sdk` population for the forwarded test sync, fits in a local
slot lease as it is not a forwarded step kind).

### Curios re-probe at 7ec3f5b — all five surfaces still absent

Re-probed per part before other work (`pin-gate-probe.log`): (1) no
slot-type registration trait (244 traits contain no slot/accessory
registrar); (2) `mod_slot_will_change`/`mod_slot_changed` are still
owner-called notifications only ("the game does not know these slots",
`ModSlotsServerHost` exposes only the two dispatch calls); (3) no engine
storage/readback — `player_inventory_slots` numbering still ends at 42
saddle; (4) `can_equip` slot names are still the vanilla `EquipmentSlot`
set; (5) `inventory_tick` slot numbers are still `Inventory`'s
(0-35, armour 100-103, off hand -106); named-group modifiers still do
not evaluate. No `curio`/`accessory` hook id exists in the 854-hook
surface. Verdicts unchanged per part: bracelet and necklace both
`blocked(no mod-slot registration/storage/readback surface at 7ec3f5b
for slot "<slot>")`. No curios code written.

### Durability gate (before code)

Upstream (`DurabilityTraitEffect.java:53-69`, `Trait.java:170-176`,
`TraitHelper.java:52-72`, `GearHelper.java:342-365`, jar params re-read):
chance = activation_chance × aggregated level per damage event, fixed
scale ±1 on activation, applied sequentially in trait-list order
threading the running amount, never rolled once the running amount
reaches 0 (`damageTaken != 0` guard per effect). Jar params: malleable
0.1/−1, flexible 0.075/−1, brittle 0.1/+1, bending 0.075/+1, sturdy
0.175/−1 (sturdy has no used-section instance on this port's table —
carried in the params table, never fires here).

Pin surface re-verified at `7ec3f5b`: **`hook:damage_item`** (also
present at 11cd443) — the pin's mirror of upstream's `Item.damageItem`
override: ItemPart-scoped, server, mutable `amount`, asked once per wear
on every `hurtAndBreak` path (mining incl. area extras and the sword
template's `damage_per_block` 2, melee hits, armour hurt, shield
blocks, fishing reels, elytra falls), after Unbreaking;
`ItemStack::damage`/`set_damage`, `LevelRef::with_random` +
`LegacyRandom::next_float` present. `hook:armor_hurt` sits before
Unbreaking in the same engine path and is deliberately not also hooked
(that would double-apply).

Recorded deviations: (a) RNG stream — upstream draws from Silent Gear's
own `RandomSource`; the pin's only redraw surface is the level stream,
so trait draws move it where upstream's do not (per-event distribution
identical). (b) Order vs Unbreaking — the pin applies Unbreaking
before `damage_item`, upstream traits first; identical for unenchanted
gear (every harness leg), different for enchanted gear. (c) Upstream's
`maxDamage − damage − 1` broken-state clamp is not reproduced: at this
pin gears break vanilla-style at max damage, as in every prior slice;
negation near max simply extends life. (d) This port's own manual wear
writes (ranged release, trident throw) roll traits in the glue at the
write site, where upstream's `hurtAndBreak` would roll them in
`damageItem` — same distribution, recorded.

### Landed scope

- Runtime (`src/runtime.rs`): `DurabilityMod` + `durability_mods` (the
  five jar param rows), `durability_roll_count` (rolls one wear event
  may consume, trait-list order), `durability_adjusted_wear` (pure
  sequential roll over the aggregated traits, draws injected; zero
  guard, strict `<`, missing draw never fires, non-positive amount
  untouched). 8 new tests (125 -> 133, red first: 38 missing-function
  errors forwarded).
- Glue (`src/lib.rs`): `GearDurabilityWear` ItemPart attached to all 21
  gear items in `register` (now one loop over the gear item ids);
  `damage_item` writes the adjusted amount back. The two manual wear
  writes (`fire_ranged_shot`, `trident_release`) roll through
  `adjusted_wear_for_level` (level-stream draws, provisioned at exactly
  `durability_roll_count`; no level / no trait => amount untouched, no
  draw consumed).
- Bump 0.2.25 in `horizon-mod.toml` + `Cargo.toml` (verified unused).

### Blast radius: every prior exact-wear leg re-derived (all green same run)

Wear per break is now stochastic within deterministic bounds, by gear
family (amount = engine base wear for the break):

| Family | Per-break bound | Legs re-derived |
|---|---|---|
| iron/gold neg-only (malleable+flexible), amount 1 | 0..1 | C, J, Q, X, BR/BS/BT (cum 0..1/0..10/0..19), CA/CB, CJ/CL, CS/CU/glow/row shears (cum 0..1..0..4), EN pristine, CY/DF/EJ/EK bow shots (cum 0..1..0..3), DG iron crossbow, EL |
| iron neg-only, amount 2 (sword/dagger template) | 0..2 (cum 0..4) | AE/AF, AL/AM |
| diamond brittle2+flexible2, amount 1 | 0..2 | F, H, M, N (cum ≤4), T, U (cum ≤4), AA, AB (cum ≤4), BV/BW (cum ≤20), CD/CE/CF (cum ≤20/≤38), CN/CX diamond shears (cum ≤2/≤4/≤6), diamond bow/crossbow manual shots |
| diamond brittle2+flexible2, amount 2 | 1..3 (cum 2..6) | AH/AI, AO/AP |
| gold (malleable1+flexible2) | 0..1 | EN [0,1]; EO reworked to a parsed target: break until damage == 13 exactly (increments ≤1), ticks 5 at ratio 13/32 (speed 9.81), final damage [13,14] |
| no durability trait (stone+leather, ancient only) | exact | ET (new): == 20 over 20 breaks |
| burn/timeout digs (no break completes) | exact unchanged | every burn/timeout assert now compares against the previous leg's captured damage (no wear event fires without a completed wear) |
| fishing pre-bite water reel (amount-0 phase) | exact 0 | EA2 unchanged (zero guard passes amount 0 through) |
| shield blocks (amount ≈4/hit engine) | ≥1/hit deterministic | DU assert unchanged in substance (wear > 0; negations can remove at most 2 of a 4-point hit) |

Exact parsed values from the 0.2.25 run are in `e2e-default.log`
(`damage check` lines and the ES/ET/EU totals below); no assertion was
weakened beyond these stated bounds — tick and drop assertions are
byte-identical.

### In-game proof (0.2.25, launcher-built at 7ec3f5b, headless — no screenshot)

`durability/e2e-default.log` PASS + `EXIT:0`, one run (control game
refuses the ids): ES iron pickaxe traits parsed exact
`traits: malleable=3, flexible=2`, **wear 13** over 20 stone breaks
(bound ≤19, expectation 11.9); ET stone+leather traits parsed exact
`traits: ancient=2`, **wear exactly 20** over 20 breaks; EU
diamond+diamond traits parsed exact `traits: brittle=4, lustrous=3`,
**wear 55** over 40 breaks (bound >40, expectation 56). EO gold:
pristine damage bound held, 19 wear breaks to parsed damage **13**,
worn stone exactly **5 ticks**, final damage **14**. EQ diamond
pickaxe: lit stone exactly **4 ticks** (damage 1), dark stone exactly
**6 ticks** (damage 2); ER diamond sword traits exact
`traits: brittle=2, flexible=2`. EN/EO/EP and EF-EK/EL green in the
same run; shield DU wear parsed 22 (>0 asserted). `e2e-selftest.log`:
FAIL at ES (`iron wear after 20 stone breaks is 11, expected >= 20`
inverted) + `EXIT:1`, after every prior leg passed.

Harness findings (not product defects; runs preserved): run 1 failed
at AF (iron sword cobweb `drops:{}`); a vanilla-vs-silentgear probe
(`probe-cobweb-local.log`) drops string with both swords at this pin,
and the rerun passed AF — recorded flake, no harness change for it.
Run 2 failed at CE ground-drop counting (player picked up 2/9 dirt
before the snapshot; preserved as `e2e-default-run2-ce.txt`): the six
wall ground-count sites (BS/BT/BW/CB/CE/CF) now account
ground + inventory delta. The ES/ET/EU loops clear drops per break
(run 1 of SELFTEST merged a ground cobble, `drops:2`; preserved as
`e2e-selftest-run1-dropmerge.txt`).

Launcher route: released launcher 0.2.109 refuses the pin SDK
(`calls.json: unknown asset kind "calls"`, exit 10 — campaign blocker,
HANDOVER repin section). The e2e legs ran with a launcher built from
the pin checkout in a slot (forwarded build after installing
`libfontconfig1-dev` + `libxkbcommon-dev`/`libxcb1-dev` on the remote;
local build blocked by a stalled crates.io fetch), driven through a
patched copy of `launcher-game.sh` kept in the evidence dir
(`launcher-game-pin.sh`, pin-built binary sha256 `e74fe449…`; the
561 MB binary copy was removed after the legs — the remote pin target
retains its build). Shared tooling and the shared launcher dir were
not modified.

### Package (0.2.25)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 193,654 | `7add5a9a69aec22500bb1bdd6bd5e6da205bafd336aaeee9db9b60d4c4e9e98e` |

319 entries (code-only slice), no packed `Cargo.lock`. Publishable:
**yes** by licence (MIT, rank 0) and by the green ladder + in-game run;
not published by this slice (the orchestrator appends it via the
publisher; registry entry untouched). The recut-only candidate at
0.2.24 (`98068566…`, pin-only change, 125 tests green before new
behaviour) is superseded by this 0.2.25 — publishable had durability
landed nowhere, as a pin recut with zero behaviour change.

### Changelog (0.2.25)

Recut at pin `7ec3f5b` (from `11cd443`, zero glue adaptations, 125
tests green before new behaviour) and the durability trait family:
malleable/flexible negate wear and brittle/bending add wear, rolled
sequentially per wear event in trait-list order in the pin's
`damage_item` hook (and at this port's own ranged/trident wear writes),
upstream's `Item.damageItem` point. An iron pickaxe (malleable=3,
flexible=2) breaks stone 20 times for strictly under 20 wear (parsed);
a stone+leather control with no durability trait wears exactly 20; a
diamond+diamond pickaxe (brittle=4) wears over 40 over 40 breaks.
Every prior exact-wear leg re-derived to deterministic bounds. Curios
bracelet/necklace re-probed at `7ec3f5b`: all five slot surfaces still
absent, rows stay blocked(no mod-slot surface). Unit 125 -> 133,
red-first TDD.

### Coverage (durability slice)

| Family | Status |
|---|---|
| durability negation (malleable, flexible) | tested (ES parsed <20/20, per-leg bounds same run) |
| durability extra wear (brittle, bending) | tested for brittle (EU parsed >40/40; diamond legs bounds same run); bending carried + unit-tested, no in-game gear carries it on this table (gold rod) — same bounds code path as brittle, opposite sign |
| sturdy | blocked(no used-section instance on this port's material table — carried params + unit table test only) |
| no-durability-trait control | tested exact (ET ==20/20 parsed) |
| curios bracelet/necklace | blocked(no mod-slot surface at 7ec3f5b — re-probed, unchanged) |
| all other Gap 3 families | unchanged (blocked/deferred per the traits coverage table) |

## Ancient XP: the hardcoded XP trait (0.2.26, 2026-12-14)

Gap 3's fourth landed family. Evidence:
`../_shared/evidence/silentgear/ancientxp/` (`gate.md` logged before
any code, `pin-gate-probe.log`, ladder logs, `e2e-default.log`,
`e2e-selftest.log`, `probe-xp.log`, preserved failed runs 1-4).

Formula (upstream `GearEvents.java:248-258` + `onXpDrop` 225-236,
`Const.java:285` rate 0.25f, jar `ancient.json` empty effects,
definition condition `gear_type = tool`, max level 5): bonus =
`(int)(base * 0.25 * level)` float-truncated, uncapped, added to the
drop. Block arm base = the event's dropped (sampled,
enchantment-adjusted) experience; mob arm base = ORIGINAL experience.
Stone main carries ancient L1: stone+wood pickaxe aggregates
**ancient=1** (iron control: malleable=3, flexible=2, no ancient).
A stone sword also carries ancient upstream (sword → melee_weapon →
weapon → tool) — unit-pinned; armour does not.

Pin surface (re-verified at `7ec3f5b`): the block arm belongs in
**`hook:block_drops`** (`experience: u32`, the sampled amount silk
touch already zeroes — upstream's exact `onBlockDrops` moment matched
by `breaker.is_some()` + tool record), refining the traits slice's
`break_block.exp_to_drop` citation (that field is the pre-sample
override, None unless a block part supplies it). Mob arm:
`hook:living_experience_drop` (`original`/`amount` mutable,
attacker resolved by uuid → main hand).

Landed: runtime `ancient_level`, `ancient_bonus_xp`,
`xp_with_ancient` + 3 tests (133 -> 136, red first forwarded);
glue arms in `block_drops` and `living_experience_drop`; bump 0.2.26
(verified unused). No other leg's behaviour changes: gears without
ancient pass experience through untouched (every prior leg green in
the same run), and the wear paths are unchanged.

In-game proof (0.2.26, pin-built launcher override, headless — no
screenshot): EW stone pickaxe traits parsed exact
`traits: ancient=1, flexible=2`, iron control
`traits: malleable=3, flexible=2`; 120 lapis ore breaks each in
survival (lapis is stone-tier mineable — diamond ore needs iron tier,
which a stone-main gear lacks; run 3 preserved the tier error) with
player XP totals (`ctl state` `.player.xp.total` deltas — orb entity
reads race pickup, probe-xp.log): **control 396, ancient 478**
(expectations 420 vs 480; bonus int(sample/4), sample uniform 2..5).
EX: zombie (fixed 5 XP) killed with the stone pickaxe gave **6**,
iron control **5** (deltas parsed exact). ES wear 7/20, ET 20 exact,
EU 54/40, EQ lit 2/dark 2 in bounds, EN/EO/EP and EF-EK/EL green same
run. `e2e-selftest.log`: FAIL at EW (`SELFTEST inverted the ancient XP
comparison: ancient total 459 is not below control total 424`) +
`EXIT:1`, after every prior leg passed (ES live bound held in both runs).

Harness findings (not product defects; runs preserved): run1 orb
entity readback found nothing (orbs are picked up within ctl roundtrip
latency even from 3.5 blocks — readback moved to player XP totals,
probe-xp.log); run2 DL golem wandered (drop 0, pre-existing flake
class); run3 EW diamond-ore tier error (above); run4 EX capture
polluted by unredirected `ctl wait` stdout (fixed redirections).
Launcher route as in the durability slice: forwarded shared-launcher
attempt logged EXIT:10 (`calls` refusal), proof legs via
`HORIZON_LAUNCHER_OVERRIDE` pin-built launcher (shared tooling now
supports the override; durability slice's evidence-copy pattern not
needed).

### Package (0.2.26)

| File | Bytes | SHA-256 |
|---|---:|---|
| `silentgear.hmod` | 196,712 | `0cd38e2ef2821101792dfa20b69226afe1072cc726fc8112ed7d0b14e540fb01` |

319 entries, no packed `Cargo.lock`. Publishable: **yes** by licence
(MIT, rank 0) and by the green ladder + in-game run; not published by
this slice (the orchestrator appends it via the publisher).

### Changelog (0.2.26)

Ancient trait: block-break experience gains `(int)(sampledXP * 0.25 *
level)` in the pin's `block_drops` hook and mob-kill experience gains
the same bonus cut from the original XP in
`living_experience_drop`, mirroring upstream's two hardcoded handlers.
A stone pickaxe (ancient=1) totals 478 XP over 120 lapis ore breaks
against an iron control's 396 (parsed player XP deltas), and a zombie
killed with it drops exactly 6 XP vs the control's 5. Durability
ES/ET/EU, lustrous EQ/ER and all prior legs green in the same run.
Unit 133 -> 136, red-first TDD.

### Coverage (ancient slice)

| Family | Status |
|---|---|
| ancient (block XP) | tested (EW parsed totals 478 vs 396 same run) |
| ancient (mob XP) | tested (EX parsed deltas 6 vs 5 exact) |
| durability, lustrous | tested (unchanged in 0.2.26; ES/ET/EU + EQ/ER green same run) |
| all other Gap 3 families | unchanged (blocked/deferred per the traits coverage table) |
| curios bracelet/necklace | blocked(no mod-slot surface) — unchanged, not retried |

## Material expansion: five materials carried (0.2.27, 2026-12-15)

Gap 3 remainder, derivation first. Evidence:
`../_shared/evidence/silentgear/materialexpansion/` (`derivation.md`
logged before code, `material-inventory.log`, `material-analysis.log`,
ladder logs, `e2e-default.log`, `e2e-selftest.log`, `probe-ey.log`,
`probe-ey2.log`, preserved failed runs 1-20).

Jar inventory complete: `silentgear_materials/*.json` = **132 files,
115 distinct ids** (subdir sandstone/stone/terracotta/wood/wool
variants inherit parents). The port's 10 materials are all in the jar;
105 further ids were missing. Newly-carried set, chosen in derivation
order — self-contained (`parent = silentgear:empty`), plain main fold,
harvest tier already in the runtime enum with a vanilla incorrect-tag,
and a gated-family instance in a used section:

| Material | Main fold (dur/spd/ench/tier) | Gated instances | Carried traits (pickaxe + wood rod) |
|---|---|---|---|
| invar | 640 / 7 / 13 / iron | adamant L2 main, or(count>=3, ratio>=0.35) | malleable=3, adamant=2, flexible=2 |
| lead | 260 / 4 / 15 / iron | aquatic L2 main, same condition | malleable=2, aquatic=2, flexible=2 |
| nickel | 380 / 7 / 12 / iron | adamant L1 main, same condition | malleable=3, adamant=1, flexible=2 |
| refined_iron | 512 / 7 / 15 / iron | stellar L1 main | malleable=4, stellar=1, flexible=2 |
| barrier | 1337 / 5 / 5 / wood | adamant L5 + holy L5 main | adamant=5, flexible=2 (holy filtered off tools: definition condition gear_type=weapon; unit-pinned on for a sword) |

Rod sections carried as their jar MULTIPLY_TOTAL modifiers (invar
dur 0.3/atk 0.1, lead dur 0.1/spd -0.1, nickel dur 0.2/atk 0.1,
refined_iron dur 0.15/ranged 0.1; barrier has no rod section).
Deferred with reasons (derivation.md): amethyst (renew ratio-gated
off a 2-part gear; tier variant + mod-namespaced incorrect tag),
blaze_gold/crimson_steel/azure_*/quartz (non-enum tiers + tags),
glowstone (additive, no fold), prismarine (no sections),
phantom_membrane (durability 0), copper (plain fold, later slice),
all parent-inheriting variants (parent-merge semantics first).

Family verdicts for the carried set (pin surfaces re-probed at
`7ec3f5b`): **wielder_effect** — surface present
(`hook:inventory_tick` + `LivingRef::add_effect` + tick-count
handles) but deferred: armour-set counting/refresh semantics and a
4-piece proof rig are their own slice; instances now exist
(invar/nickel/barrier adamant, lead aquatic, refined_iron stellar).
**self_repair** — surface present (inventory_tick stack write-back)
but deferred: at level 1 the 2%/level/second roll cannot be proven
deterministically in a bounded leg. **item_magnet** —
`blocked(no carried instance — blaze_gold tier variant + tag work;
magnetic has 0 jar material instances)`. **attribute** —
`blocked(no instance in carried set)`. **extra_damage** (all three
new traits carry it) — `blocked(hook:attack_entity mutable damage
write-back — no damage field at 7ec3f5b)`. Curios: no newly-carried
material needs a mod-slot surface (no bracelet/necklace/setting
sections) — no re-probe this slice; rows stay
`blocked(no mod-slot surface)` per the durability-slice re-probe.

Landed: runtime `MATERIALS` 10 -> 15 (full jar main folds incl.
armor values, rod MULTIPLY_TOTAL modifiers), trait defs
adamant/aquatic/stellar/holy, per-material trait instances,
4 new tests (136 -> 140: folds exact vs jar, pickaxe traits exact,
record round-trip, invar break-speed rescale pin 6.0 -> 7.0), bump
0.2.27 (verified unused). No glue change: the fold, aggregation,
command words and break-speed rescale are generic over the table.

In-game proof (0.2.27, pin-built launcher override, headless — no
screenshot claim; forwarded attempt logged EXIT:10 `calls` refusal
under launcher 0.2.109, then override legs; SELFTEST later re-issued
forwarded per orchestrator placement correction — far-side exact-tick
legs failed fresh (F ticks 6, C ticks 9; runs preserved), so the
SELFTEST leg went scoped-local on those logged exact-leg failures):
EY invar pickaxe assembled (`Assembled silentgear:pickaxe from invar
and wood: durability=640/640 harvest_speed=7 enchantment_value=13
tier=iron`), stats parsed exact, traits parsed
`traits: malleable=3, adamant=2, flexible=2`; unknown material word
refused by name (`unknown material unobtanium.`, no pickaxe added);
stone broken at folded speed with cobblestone drop (fastest dig
exactly **7 ticks**, ceil(45/7); damage 1 in [0,1]); iron-tier burn
dig on obsidian left it intact and unworn. Same run: ES iron wear 15
(bound <=19), ET stone+leather wear exactly 20, EU diamond wear 57
(>40), EW lapis totals control 416 vs ancient 458, EX zombie deltas
iron exactly 5 / stone exactly 6. SELFTEST=1 inverts EY's tick
expectation to iron's 8: FAIL at EY naming observed fastest 7
(`digs: 7`), EXIT:1, after every prior leg passed.

Harness findings (recorded, probe-evidenced): dig-start phase vs the
tick boundary can only add ticks (invar digs read 7 clean, 8 and 12
phase-lost; `probe-ey.log`). In the warmed main world (after EW's
240 ore breaks) EY's digs lost a deterministic +5 (12,12,12,12,
run17) while the identical leg in a fresh session reads 7 on dig 1
(`probe-ey2.log`); EY therefore launches its own fresh world and
asserts the fastest of up to four digs. Package
**0.2.27, 198,138 B, sha256
`a8da9104a9a03c29ac26e2cd84bb35f311e42d99ebcbe4f03a1bfa5b54b80522`**
(builds x2 identical after the final test pin; check/fits/verify
EXIT:0 at 7ec3f5b). Pre-existing flakes preserved in the evidence
dir: DL/DF golem wander, EX give/assemble race and zombie-death,
EF trident pickup walk, shovel-gate phase, shared-instance launcher
selection races (run10-14; `--pin-isolated` + export reuse adopted).

Coverage: invar/lead/nickel/refined_iron/barrier folds+traits —
`tested` (unit exact + EY in game for invar; folds/traits of the
other four unit-pinned exact vs jar); adamant/aquatic/stellar
instances — carried, effects `blocked`/deferred per verdicts above;
holy — carried, definition-filtered (unit-pinned).

## Next slice
Gap 3 remainder — **wielder_effect family** (instances landed in
0.2.27: invar/nickel/barrier adamant, lead aquatic, refined_iron
stellar; surface `hook:inventory_tick` + `LivingRef::add_effect`
re-verified at `7ec3f5b`). Family: armour-set-gated potion effects
per upstream `WielderEffectTraitEffect` (piece-count/full-set
counting over worn armour carrying the trait, refresh every 10
ticks). Concrete in-game assertion: assemble a 4-piece invar armour
set (helmet/chestplate/leggings/boots, adamant=2 aggregated per piece
or set-wide per upstream counting — read first), equip all four,
wait past two refresh ticks, and assert the parsed resistance effect
is active (probe the readable surface first: `ctl state` player
effects or entity data; 3-piece differential asserts the lower
piece-count level), with a SELFTEST inverting the piece-count level.
Tier `deep`. After it: self_repair (needs a deterministic proof
design — renew via amethyst tier-variant carry, or a higher-level
stellar instance), then item_magnet (blaze_gold tier variant).

## Skills

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` were run before
hand-back (see the ladder above); `#[expect(…, reason = "…")]` is used only where the injected
module would otherwise report dead code.

## Gaps (next slices)

0. **Closed at `11cd443` (0.2.1).** The launcher-built in-game run prescribed
   here was executed: default leg PASS + `EXIT:0` (control game refuses the
   ids, iron stats parsed, stone breaks in 8 ticks with its drop and 1 damage,
   stick control breaks nothing), `SELFTEST=1` leg `EXIT:1`. Evidence:
   `../_shared/evidence/silentgear/repin-11cd443/e2e-default.log` and
   `e2e-selftest.log`; see the recut section above. The 0.1.0 transcripts remain
   historical.
1. **Per-stack tool stats — closed for the four stats at `11cd443` (0.2.2)**,
   see *Per-stack tool stats* above: speed via the stamped
   `player_break_speed` hook write-back, correct-for-drops/wear/max-damage via
   the stack's `minecraft:tool`/`minecraft:max_damage` patch the engine reads
   before the item. Diamond+wood proven in game (6 ticks vs iron's 8, held
   `max_damage` 1561, damage 1, drops). The tier gate itself is break-proven
   (`tested`, evidence-only on 0.2.2 — see *Tier-gated correct-for-drops
   proof* above): diamond drops obsidian in exactly 188 ticks, iron times
   out intact in the same 12 s budget, `SELFTEST=1` inverts the iron leg →
   `EXIT:1`. (Historical text:
   at the old pins the stats were item-level — `items.rs:1135/1156`,
   `game.rs:6531/14312`, `game.rs:9118` — and `break_speed` was pending,
   `native_hooks.rs:2768`.)
2. **Other gear.** Pickaxe tested; axe tested (0.2.3); shovel tested
   (0.2.4); hoe tested (0.2.5); sword tested (0.2.6, above — template
   mining semantics, tier-window gate `blocked(...)` there); dagger
   tested (0.2.7, above — sword branch; `hurtEnemy` invulnerability-time
   cut `blocked(Item.hurtEnemy post-hit invulnerableTime write ...)`
   there); helmet tested (0.2.8, above — armour fold, worn rows patched
   per stack; `blocked(SgAttributes.MAGIC_ARMOR custom attribute
   registration ...)` and the pin's equip double-apply `blocked(...)`
   there); chestplate tested (0.2.9, above — armour fold at multiplier
   16, worn rows patched per stack; the same two `blocked(...)`
   surfaces there); leggings tested (0.2.10, above — armour fold at
   multiplier 15 over `legging_plates`, worn rows patched per stack;
   the same two `blocked(...)` surfaces there); boots tested (0.2.11,
   above — armour fold at multiplier 13 over `boot_plates`, worn rows
   patched per stack; the same two `blocked(...)` surfaces there);
   elytra tested (0.2.12, above — its own fold at multiplier 25 over
   `elytra_wings` + `binding`, one generic-armor row at
   `minecraft:armor.chestplate` over the `minecraft:elytra` template;
   the same two `blocked(...)` surfaces there, MAGIC_ARMOR having no
   elytra branch upstream at all); hammer tested (0.2.13, above —
   digger drivers with the head's own halving fold modifiers, plus
   `IAoeTool` 3x3 area mining proven in game; ore STRICT similarity
   and the widen/spoon traits are recorded deviations/gap 3 there);
   excavator tested (0.2.14, above — shovel digger drivers with the
   head's own halving fold modifiers verified from the jar, plus the
   shared `IAoeTool` 3x3 area mining on the shovel axis proven in
   game; the hammer slice's area deviations/gap 3 ride along there);
   sickle tested (0.2.15, above — digger drivers on this mod's own
   `#silentgear:mineable/sickle` tag with the plain fold (no blade
   modifiers, verified from the jar), plus the `BreakEventHandler`
   horizontal ±4 plant plane proven in game; the right-click area
   harvest is `blocked(loot-table sampling for an arbitrary block
   state from an item use hook)` there);
   shears tested (0.2.16, above — its own shears-branch drivers on
   the `minecraft:shears` template with the blades' durability-only
   fold modifier, verified from the jar; `blocked(minecraft:tool/
   can_shear exact minecraft:shears match_tool for
   silentgear:shears)` for shear-gated drops there);
   bow tested (0.2.17, above — the ranged drivers on the
   `minecraft:bow` template with the limbs' own enchantment/draw/
   ranged fold modifiers and the string cord, verified from the jar;
   the shot rides the mod's release part with a summoned arrow
   because the pin's vanilla bow release is exact-id only, and
   `spawn_projectile_from_rotation` refuses arrows —
   `blocked(spawn_projectile_from_rotation for minecraft:arrow —
   thrown kinds only)` as a route there);
   crossbow tested (0.2.18, above — the charged-shot drivers on
   the `minecraft:crossbow` template with the limbs' own
   enchantment/draw/ranged fold modifiers (ranged ADD 2.0, not
   the bow's 1.0) and the string cord, verified from the jar;
   the shot rides the mod's release part with a summoned arrow
   because the pin's vanilla crossbow use/tick/release paths are
   exact-id only —
   `blocked(exact-id minecraft:crossbow use/tick/release path for
   silentgear:crossbow)` and
   `blocked(spawn_projectile_from_rotation for minecraft:arrow —
   thrown kinds only)` as routes there);
   shield tested (0.2.19, above — its own armor-durability fold at
   (337/15) x `armor_durability` over `shield_plate` + rod, the jar
   plate carrying no fold modifiers, max_damage-only patch over the
   `minecraft:shield` template whose `blocks_attacks` component
   carries the raised blocking through the pin's generic raise path —
   no `blocked(...)` for blocking there);
   fishing rod tested (0.2.20, above — the reel part's own
   durability MULTIPLY_BASE -0.5 / enchantment -0.75 fold over
   `fishing_reel_and_hook` + rod + cord, max_damage-only patch over
   the `minecraft:fishing_rod` template whose generic cast path
   carries the casting with no mod Part; bobber presence parsed on
   a pressure-plate field, pre-bite water reel wear exactly 0;
   `blocked(deterministic catch surface — bite timing
   (time_until_hooked) and the fishing loot roll are RNG; no hook
   to force a bite or fix the roll)` and
   `blocked(exact wear delta for a resting ground-hook reel —
   server retrieve damage alternates 0/2 with the onGround phase
   at the reel tick)` there).
   trident tested (0.2.21, above — the plain fold over
   `trident_prongs` + rod with the prongs' throw-set ADDs, max_damage-only
   patch over the `minecraft:trident` template; the throw rides a
   release Part at the pin's fixed 8.0 damage with pickup wear exactly
   1; `blocked(projectile base-damage surface for a player's trident —
   pin fixes thrown trident damage at 8.0 and set_base_damage refuses
   non-arrows)` and riptide spin not driven there);
   arrow tested (0.2.22, above — the projectile fold over
   `arrow_heads` + rod + `fletching` (feather), no vanilla patch over
   the `minecraft:arrow` template, stack count from folded durability
   (iron 8, diamond 48); the bow/crossbow release parts consume gear
   arrows (folded ranged contribution + speed multiplier, pickup stack
   carried) with the folded base-damage differential parsed in game
   (diamond gear arrow + iron bow 4.0d vs vanilla 3.0d); accuracy
   folded but not applied and the vanilla-weapon tag route unclaimed,
   recorded deviations there).
   The armour set is complete.
   Remaining:
   curios — probed derivation-first and recorded `blocked(...)` per part
   (audit-only slice above; the gate table names the five absent pin
   surfaces: no mod-slot registrar, storage, readback index, named-slot
   equip validation/tick, or named-group modifier evaluation at
   `11cd443`). Attack damage/speed folds (every gear, incl.
   the sword's and dagger's blade ADDs) are not driven — the items keep
   their iron templates' attack components (see the sword and dagger
   sections).
3. **Traits, grades and synergy — partially resolved (0.2.23).** The trait
   carry (13 traits on this port's materials), upstream aggregation and
   condition filtering, and the `number_property_modifier` harvest-speed
   bonus (dynamic at the damage ratio) are landed and proven in game (see
   *Traits: carry + aggregation + harvest number-property family* above).
   Remaining per family, with gate symbols in that section's coverage
   table: lustrous landed in 0.2.24 (see its section), durability and
   ancient tested in 0.2.26, five materials carried in 0.2.27 (see its
   section: wielder/self-repair surfaces present, effects deferred with
   proof-design reasons); attribute/magnet/cancel/extra-damage/
   target-effect/wind-blast/block-mining-speed/block-placer/
   block-filler/bonus-drops/enchantment/fireproof/negate/synergy/attach
   blocked per absent material, absent part, or absent hook field as
   itemised there. Grades
   `blocked(compound-part crafting surface)` (gap 4); synergy base is
   1.0 per one-material part in this port.
4. **Compound parts and the custom recipe types.** `silentgear:gear_crafting`,
   `compound_part`, the `blueprint`/`material`/`part_type` ingredient types and
   `silentgear:material` recipes need a recipe-type API; slice 1 uses the
   command and the vanilla blueprint recipe.
5. **Salvage, repair, the blueprint book, upgrade parts** (`red_card`,
   `wide_plate`, …), the stone anvil/alloy forge/stellar refractor machines.
6. **The client renderer.** Upstream's `silentgear:gear` item model (material
   tinting, broken overlay, part markers) is replaced by a generated model with
   upstream's textures; no `item_model_property`/material tint, no traits on the
   tooltip.
7. **Enchanting at the assembled value.** The item's `enchantable` is 14 (iron);
   per-stack enchantability has no stack-level read at `11cd443` (gap 1's four
   stats are driven, this one is not) — the component's folded value is a
   readout only since 0.2.2.
8. **The full content carry.** 63 blocks, worldgen (12 files), 363 kept
   recipes, 76 traits, advancements and curios integration stay out of the
   slice's package.

## Provenance (upstream analysis)

Repository `https://github.com/SilentChaos512/Silent-Gear`, branch `1.21.x`,
commit `1dc29c7` (4.1.6.1; the pack's 4.2.1.1 is the same 1.21.x line). Areas
read: `api/item/GearItem`, `GearDiggerTool`, `item/gear/BasicGearItem`,
`GearPickaxeItem`; `api/property/NumberProperty`, `GearProperty`, `GearType`;
`gear/part/PartInstance`, `CoreGearPart`, `PartList`; `setup/gear/GearTypes`,
`GearProperties`; `util/GearData`; `crafting/recipe/ShapelessGearRecipe`; plus
the jar's `silentgear_materials/*.json`, `silentgear_parts/*.json`, recipes,
models and lang. Full extraction and the pin comparison live in
[`FINDINGS.md`](FINDINGS.md). This is a clean-room rewrite: no Java was copied
or translated, and no jar was decompiled.
