#!/usr/bin/env bash
# In-game check for Silent Gear slice 1: the assembled pickaxe and its stats.
#
# An Overworld arena at y=100 (stone floor, clear air), creative launch, then:
#
#  A. an unassembled blueprint alone: `/silentgear assemble pickaxe iron wood`
#     is refused and no pickaxe appears;
#  B. blueprint + pickaxe head + rod: the assembly gives one
#     `silentgear:pickaxe` and consumes the three inputs; `/silentgear stats`
#     prints the iron stat block from the stack's `silentgear:gear` component;
#  C. in survival, the pickaxe breaks stone in <= 12 ticks and drops
#     cobblestone, and the held stack's damage goes 0 -> 1 (the same run's
#     durability proof);
#  D. a stick on the same block in the same 16-tick budget breaks nothing and
#     drops nothing (the differential: the drop and the speed are the gear's);
#  E. a wrong part (`axe_head` instead of a pickaxe head) is refused and adds
#     no second pickaxe;
#  F. a diamond head + wood rod (folded 1561/8/10) assembles — refused before
#     0.2.2 — and in survival breaks stone in 6 ticks (strictly below iron's
#     8), drops cobblestone, takes 1 damage, and its held `max_damage` reads
#     the folded 1561 from the stack's component patch.
#  G. tier-gated correct-for-drops, iron half: the fresh iron gear (damage 0)
#     mines obsidian in the SAME 12s budget as phase H and times out: the
#     block is still obsidian, no drop, damage still 0 (obsidian is in
#     #minecraft:incorrect_for_iron_tool, so ÷100 at speed 6 needs 834 ticks).
#     G runs before C so the iron gear is undamaged for this leg.
#  H. tier-gated correct-for-drops, diamond half: in F the diamond gear
#     first re-proves stone (6 ticks, damage 1, the proven 0.2.2 context);
#     a second, fresh diamond gear then breaks obsidian in exactly 188
#     ticks (hardness 50, ÷30 at speed 8), drops minecraft:obsidian,
#     damage 0->1. (Mining the stone leg right after a completed obsidian
#     break read 11 ticks instead of 6 in the first run of this slice —
#     e2e-default-run1-aim11.txt — so the legs use separate gears.)
#     A completed break leaves the engine's 5-tick destroy delay set
#     (pin `network/remote/mining.rs`: delay 5 on completion, burned only
#     by continue-attack ticks), which otherwise lands on the next dig
#     (+5 ticks: 193 measured, obsidian/e2e-default-run2-193.txt). A
#     sacrificial 0.75s timeout dig on the same obsidian burns those 5
#     ticks first (block intact, damage 0 asserted) so the measured leg
#     reads the pure destroy progress.
#     Derivation: ports/_shared/evidence/silentgear/obsidian/derivation.md.
#  I. cross-gear refusal, axe half: a pickaxe head on the axe blueprint is
#     refused by name and adds no axe (E is the pickaxe half).
#  J. iron axe: axe blueprint + axe head + rod assembles `silentgear:axe`
#     (250/6/14/iron); in survival it breaks an oak log in exactly 10 ticks
#     (hardness 2.0, ÷30 at speed 6), drops the log, takes 1 damage.
#  K. axe-axis gate, iron half: the same iron axe on a creaking heart
#     (hardness 10.0, #minecraft:mineable/axe; needs 50 ticks) times out
#     intact in the shared 44-tick budget (2.2 s), no drop, no damage.
#  L. diamond axe: assembles 1561/8/10/diamond, held max_damage 1561, patch
#     carries #minecraft:mineable/axe.
#  M. diamond axe breaks an oak log in exactly 8 ticks (÷30 at speed 8),
#     drop + 1 damage.
#  N. axe-axis gate, diamond half: a fresh burn dig, then the same 44-tick
#     budget breaks the creaking heart in exactly 38 ticks (derived),
#     resin drop, +1 damage. Derivation: evidence/silentgear/axe/derivation.md
#     (the pin's mineable/axe ∩ incorrect_for_iron_tool is empty, so the
#     gate is the hardest axe block by the speed window, not an obsidian
#     analogue). Every completed break above leaves the 5-tick destroy
#     delay set, so each measured axe dig is preceded by a 0.25 s burn dig
#     on its target (asserted intact/unworn).
#
# SELFTEST=1 inverts the diamond gate tick expectation (phase N expects
# 50, the iron value), so the run must exit 1 at phase N, after every
# pickaxe leg has passed; that proves the axe tick assertion can fail.
#
# STATUS (2026-11-18): this scenario needs a game built by the launcher with this
# flat SDK package, because a native mod is compiled into `horizon-client`:
#
#   horizon-launcher native-build ports/silentgear --instance <i> --trust-native-code
#
# and `GAME=` that binary. `horizon-launcher` is not installed on this machine and
# no game at the pinned SDK (`0b14f8a`) exists, so **this script has NOT been run
# for 0.2.0**: the 0.1.0 runs below are historical and belong to the retired
# `.hnmod` (`ports/_shared/evidence/silentgear/e2e*.log`). The missing run is a
# recorded gap in `notes.md`.
#
# The flat package carries `assets/` and `data/` inside itself, so there is no
# `--dev-mod` and no embedded copy any more. CONTROL_GAME= a second game built
# *without* this package runs the content half of the control (the ids must be
# unknown while the native command still answers); leave it unset to skip it.
set -euo pipefail
export LC_ALL=C

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/silentgear
# The campaign keeps one control binary per pin under ports/_shared/bin/; this pin's
# shared pair is `horizon-11cd443/` (`ports/tools/shared-bin.sh env`), so CTL defaults
# to its `horizon-ctl`. Point CTL elsewhere only at one built from the same build as GAME.
CTL=${CTL:-${HORIZON_CTL:-$CLONE/ports/_shared/bin/horizon-11cd443/horizon-ctl}}
GAME=${GAME:-$PORT/target/horizon-cargo/fast/horizon-client}
CONTROL_GAME=${CONTROL_GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SOCK=${SOCK:-/tmp/opencode/silentgear-e2e.sock}
SELFTEST=${SELFTEST:-0}
KEEP=${KEEP:-0}
WORLD=SilentGearE2E
CONTROL_WORLD=SilentGearControl

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -x "$GAME" ] || { echo "missing launcher-built horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }
[ -f "$PORT/horizon-mod.toml" ] || { echo "missing package manifest: $PORT/horizon-mod.toml" >&2; exit 1; }
if [ -n "$CONTROL_GAME" ] && [ ! -x "$CONTROL_GAME" ]; then
    echo "missing CONTROL_GAME binary: $CONTROL_GAME" >&2; exit 1
fi

SCRATCH=$(mktemp -d /tmp/opencode/silentgear-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
say() { ctl chat "/$1" >/dev/null; ctl wait 6 >/dev/null; }
fail() { ctl logs --lines 80 >&2 || true; echo "FAIL: $*" >&2; exit 1; }

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    if [ "$KEEP" = 1 ]; then
        echo "kept scratch: $SCRATCH" >&2
    else
        rm -rf "$SCRATCH" 2>/dev/null || true
    fi
    # Last line of every run: `check-e2e-logs.py` reads it as the verdict.
    echo "EXIT:$status"
}
trap cleanup EXIT

launch() { # launch [WORLD] [GAME]
    local world=${1:-$WORLD}
    local game=${2:-$GAME}
    rm -f "$SOCK"
    cd "$SCRATCH"
    # No --dev-mod: a launcher-built game carries the package (content and code).
    "$CTL" --socket "$SOCK" launch --game "$game" --world "$world" --seed 20261105 \
        --creative --offscreen --wait --resources "$RES" >/dev/null
    ctl wait-ready 120
    ctl wait 40
}

# A stone floor at y=100 and a clear volume above it in the Overworld.
arena() {
    ctl command "execute in minecraft:overworld run tp @s 0.5 101 -4.5"
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5
        if [ "$(ctl block 0 100 -8 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the Overworld arena chunk never loaded"
    ctl command "execute in minecraft:overworld run fill -8 100 -12 24 100 4 minecraft:stone"
    ctl command "execute in minecraft:overworld run fill -8 101 -12 24 112 4 minecraft:air"
    ctl command "execute in minecraft:overworld run kill @e[type=!player]"
    ctl command "execute in minecraft:overworld run tp @s 0.5 101 0.5"
    ctl wait 20
}

count() { ctl inventory | jq -r --arg item "$1" '.counts[$item] // 0'; }
held() { ctl inventory | jq -c '.held'; }
stone() { # stone X Y Z -> set one stone block
    ctl command "execute in minecraft:overworld run setblock $1 $2 $3 minecraft:stone" >/dev/null
    ctl wait 4
}
obsidian() { # obsidian X Y Z -> set one obsidian block
    ctl command "execute in minecraft:overworld run setblock $1 $2 $3 minecraft:obsidian" >/dev/null
    ctl wait 4
}
oak_log() { # oak_log X Y Z -> set one oak log block
    ctl command "execute in minecraft:overworld run setblock $1 $2 $3 minecraft:oak_log" >/dev/null
    ctl wait 4
}
creaking_heart() { # creaking_heart X Y Z -> set one creaking heart block
    ctl command "execute in minecraft:overworld run setblock $1 $2 $3 minecraft:creaking_heart" >/dev/null
    ctl wait 4
}
# burn X Y Z — a 0.25s timeout dig that consumes the 5-tick destroy delay a
# completed break left set (see the header); the dig itself cannot finish
# any target used here and must not wear the gear (callers assert damage).
burn() {
    ctl break "$1" "$2" "$3" --timeout 0.25 >/tmp/opencode/silentgear-burn.json || true
    echo "  destroy-delay burn dig ($1 $2 $3): $(cat /tmp/opencode/silentgear-burn.json)"
}
block_name() { ctl block "$1" "$2" "$3" | jq -r '.block // ""'; }

# CONTROL_GAME= a game built without this package (same source, no native build):
# every item id must then be unknown while the native command still answers, so
# the run distinguishes "the ids came from the package" from "the assertions were
# vacuous".
control_leg() {
    echo "== control: a game built without the package =="
    launch "$CONTROL_WORLD" "$CONTROL_GAME"
    arena
    ctl command "give @s silentgear:pickaxe_blueprint 1" >/dev/null || true
    ctl wait 4 >/dev/null
    gave=$(ctl messages 8 | jq -r '.chat[]' | tr '\n' '|')
    echo "  give: $gave"
    case "$gave" in
        *"Unknown item 'silentgear:pickaxe_blueprint'"*) ;;
        *) fail "the control game knows the blueprint item: $gave" ;;
    esac
    [ "$(count silentgear:pickaxe_blueprint)" = 0 ] \
        || fail "the control game holds a blueprint, so the items did not come from the package"
    # The native half is in the binary only when the package is built in: without
    # it nothing answers, which is exactly what this leg must show.
    say "silentgear help"
    refusal=$(ctl messages 10 | jq -r '.chat[]' | grep -iE "Unknown command|silentgear" | head -1 || true)
    echo "  native command: ${refusal:-no answer, as expected for a game without the package}"
    [ -f "$PORT/horizon-mod.toml" ] || fail "the package manifest disappeared"
    ctl quit >/dev/null 2>&1 || true
    sleep 2
}

if [ -n "$CONTROL_GAME" ]; then control_leg; fi

echo "== launch (Overworld arena, the launcher-built game carries the package) =="
launch
arena
[ "$(block_name 0 100 0)" = "minecraft:stone" ] || fail "the arena floor is not stone"

echo "== A. an unassembled blueprint builds nothing =="
ctl give silentgear:pickaxe_blueprint 1 >/dev/null
ctl wait 4
[ "$(count silentgear:pickaxe_blueprint)" -ge 1 ] || fail "the blueprint item did not register/give"
say "silentgear assemble pickaxe iron wood"
refusal=$(ctl messages 10 | jq -r '.chat[]' | grep -i "carry a silentgear:pickaxe_head" | head -1 || true)
echo "  refusal: $refusal"
[ -n "$refusal" ] || fail "the assembly without parts was not refused"
[ "$(count silentgear:pickaxe)" = 0 ] || fail "an unassembled blueprint produced a pickaxe"

echo "== B. blueprint + head + rod assemble the pickaxe =="
ctl give silentgear:pickaxe_head 1 >/dev/null
ctl give silentgear:rod 1 >/dev/null
ctl wait 4
say "silentgear assemble pickaxe iron wood"
built=$(ctl messages 10 | jq -r '.chat[]' | grep -E "^Assembled silentgear:pickaxe " | head -1 || true)
echo "  $built"
[ -n "$built" ] || fail "the assembly gave no line"
[ "$(count silentgear:pickaxe)" = 1 ] || fail "the assembly did not give exactly one pickaxe"
[ "$(count silentgear:pickaxe_head)" = 0 ] || fail "the pickaxe head was not consumed"
[ "$(count silentgear:rod)" = 0 ] || fail "the rod was not consumed"
[ "$(count silentgear:pickaxe_blueprint)" = 0 ] || fail "the blueprint was not consumed"

ctl select silentgear:pickaxe >/dev/null
ctl wait 4
say "silentgear stats"
line=$(ctl messages 10 | jq -r '.chat[]' | grep -E "^durability=250/250 harvest_speed=6 enchantment_value=14 tier=iron$" | head -1 || true)
echo "  stats: $line"
[ -n "$line" ] || fail "the stat block read back wrong"
held_stack=$(held)
echo "  held: $held_stack"
jq -e '.item == "silentgear:pickaxe" and (.components // "" | contains("silentgear:gear"))' <<<"$held_stack" >/dev/null \
    || fail "the pickaxe's gear component is missing: $held_stack"

echo "== G. tier gate, iron half: obsidian times out intact in the shared 12s budget =="
# The held patch must carry the iron tier rule before we mine with it.
jq -e '(.components // "" | contains("#minecraft:incorrect_for_iron_tool") and contains("#minecraft:mineable/pickaxe"))' <<<"$held_stack" >/dev/null \
    || fail "the iron gear's tool patch lacks its tier rules: $held_stack"
ctl command "gamemode survival" >/dev/null
ctl wait 4
ctl select silentgear:pickaxe >/dev/null
obsidian 2 101 0
ctl break 2 101 0 --timeout 12 >/tmp/opencode/silentgear-obsidian-iron.json || true
iobrk=$(cat /tmp/opencode/silentgear-obsidian-iron.json)
echo "  iron obsidian break: $iobrk"
jq -e '.error == "timed out before the block broke"' <<<"$iobrk" >/dev/null \
    || fail "the iron pickaxe broke obsidian inside the shared budget (it needs 834 ticks): $iobrk"
jq -e '.ticks > 188 and .ticks < 834' <<<"$iobrk" >/dev/null \
    || fail "the iron obsidian dig stopped outside the budget window (188..834 ticks): $iobrk"
[ "$(block_name 2 101 0)" = "minecraft:obsidian" ] \
    || fail "the iron dig left the block as $(block_name 2 101 0), expected minecraft:obsidian intact"
jq -e '(.drops // {}) == {}' <<<"$iobrk" >/dev/null \
    || fail "the iron dig produced a drop: $iobrk"
iodamage=$(held | jq -r '.damage // 0')
echo "  held damage after the iron obsidian timeout: $iodamage"
[ "$iodamage" = 0 ] || fail "the iron pickaxe's damage is $iodamage after a timeout, expected 0"

echo "== C. the pickaxe mines stone: a drop, its speed, one durability =="
ctl command "gamemode survival" >/dev/null
ctl wait 4
ctl select silentgear:pickaxe >/dev/null
stone 1 101 0
ctl break 1 101 0 --timeout 0.8 >/tmp/opencode/silentgear-break.json || true
brk=$(cat /tmp/opencode/silentgear-break.json)
echo "  break: $brk"
jq -e '.block == "minecraft:air"' <<<"$brk" >/dev/null || fail "the pickaxe did not break the stone in 16 ticks: $brk"
jq -e '.drops["minecraft:cobblestone"] == 1' <<<"$brk" >/dev/null || fail "the pickaxe broke stone without its cobblestone drop: $brk"
jq -e '.ticks == 8' <<<"$brk" >/dev/null || fail "the iron pickaxe did not break stone in exactly 8 ticks: $brk"
damage=$(held | jq -r '.damage // 0')
echo "  held damage after one block: $damage"
[ "$damage" = 1 ] || fail "the pickaxe's damage is $damage, expected 1"

echo "== D. control: a stick in the same budget breaks nothing =="
ctl give minecraft:stick 1 >/dev/null
ctl wait 4
ctl select minecraft:stick >/dev/null
stone 1 101 2
ctl break 1 101 2 --timeout 0.8 >/tmp/opencode/silentgear-stick.json || true
stick=$(cat /tmp/opencode/silentgear-stick.json)
echo "  stick break: $stick"
[ "$(block_name 1 101 2)" = "minecraft:stone" ] || fail "a stick broke stone within 16 ticks (it cannot)"
jq -e '(.drops // {}) == {}' <<<"$stick" >/dev/null || fail "a stick produced a drop: $stick"

echo "== E. control: a wrong part is refused =="
ctl give silentgear:pickaxe_blueprint 1 >/dev/null
ctl give silentgear:axe_head 1 >/dev/null
ctl give silentgear:rod 1 >/dev/null
ctl wait 4
say "silentgear assemble pickaxe iron wood"
wrong=$(ctl messages 10 | jq -r '.chat[]' | grep -i "is not a silentgear:pickaxe_head" | head -1 || true)
echo "  refusal: $wrong"
[ -n "$wrong" ] || fail "an axe head was not refused as a pickaxe head"
[ "$(count silentgear:pickaxe)" = 1 ] || fail "the wrong-part assembly added a pickaxe"

echo "== F. a diamond head assembles and mines stone faster than iron =="
ctl give silentgear:pickaxe_blueprint 1 >/dev/null
ctl give silentgear:pickaxe_head 1 >/dev/null
ctl give silentgear:rod 1 >/dev/null
ctl wait 4
say "silentgear assemble pickaxe diamond wood"
built_diamond=$(ctl messages 10 | jq -r '.chat[]' | grep -E "^Assembled silentgear:pickaxe from diamond and wood: durability=1561/1561 harvest_speed=8 enchantment_value=10 tier=diamond$" | head -1 || true)
echo "  $built_diamond"
[ -n "$built_diamond" ] || fail "the diamond assembly gave no line (refused?)"
[ "$(count silentgear:pickaxe)" = 2 ] || fail "the diamond assembly did not give a second pickaxe"
[ "$(count silentgear:pickaxe_head)" = 0 ] || fail "the diamond pickaxe head was not consumed"

# Two stacks share the item id; select the diamond one by its component
# (durability:1561) in the hotbar, never by item id alone.
inv=$(ctl inventory)
dslot=$(jq -r '[.hotbar[] | select(.item == "silentgear:pickaxe") | select((.components // "") | contains("durability:1561")) | .slot][0] // empty' <<<"$inv")
echo "  diamond hotbar slot: ${dslot:-none}"
[ -n "$dslot" ] || fail "the diamond pickaxe is not in the hotbar: $inv"
ctl select $((dslot + 1)) >/dev/null
ctl wait 4
say "silentgear stats"
dline=$(ctl messages 10 | jq -r '.chat[]' | grep -E "^durability=1561/1561 harvest_speed=8 enchantment_value=10 tier=diamond$" | head -1 || true)
echo "  stats: $dline"
[ -n "$dline" ] || fail "the diamond stat block read back wrong"
held_diamond=$(held)
echo "  held (diamond): $held_diamond"
jq -e '.item == "silentgear:pickaxe" and (.components // "" | contains("durability:1561") and contains("harvest_speed:8.0d") and contains("silentgear:diamond") and contains("#minecraft:incorrect_for_diamond_tool") and contains("#minecraft:mineable/pickaxe"))' <<<"$held_diamond" >/dev/null \
    || fail "the diamond gear component is wrong: $held_diamond"
dmax=$(jq -r '.max_damage // 0' <<<"$held_diamond")
echo "  held max_damage (diamond): $dmax"
[ "$dmax" = 1561 ] || fail "the diamond pickaxe's max_damage is $dmax, expected the folded 1561"

ctl command "gamemode survival" >/dev/null
ctl wait 4
ctl select $((dslot + 1)) >/dev/null
stone 1 101 3
ctl break 1 101 3 --timeout 0.8 >/tmp/opencode/silentgear-break-diamond.json || true
dbrk=$(cat /tmp/opencode/silentgear-break-diamond.json)
echo "  diamond break: $dbrk"
jq -e '.block == "minecraft:air"' <<<"$dbrk" >/dev/null || fail "the diamond pickaxe did not break the stone: $dbrk"
jq -e '.drops["minecraft:cobblestone"] == 1' <<<"$dbrk" >/dev/null || fail "the diamond pickaxe broke stone without its cobblestone drop: $dbrk"
jq -e '.ticks == 6' <<<"$dbrk" >/dev/null || fail "the diamond pickaxe's ticks are $(jq -r '.ticks' <<<"$dbrk"), expected 6 (iron: 8)"
ddamage=$(held | jq -r '.damage // 0')
echo "  held damage after one block (diamond): $ddamage"
[ "$ddamage" = 1 ] || fail "the diamond pickaxe's damage is $ddamage, expected 1"

echo "== H. tier gate, diamond half: a fresh diamond gear breaks obsidian in 188 ticks in the same 12s budget =="
ctl give silentgear:pickaxe_blueprint 1 >/dev/null
ctl give silentgear:pickaxe_head 1 >/dev/null
ctl give silentgear:rod 1 >/dev/null
ctl wait 4
say "silentgear assemble pickaxe diamond wood"
built_diamond2=$(ctl messages 10 | jq -r '.chat[]' | grep -E "^Assembled silentgear:pickaxe from diamond and wood: durability=1561/1561 harvest_speed=8 enchantment_value=10 tier=diamond$" | head -1 || true)
echo "  $built_diamond2"
[ -n "$built_diamond2" ] || fail "the second diamond assembly gave no line (refused?)"
[ "$(count silentgear:pickaxe)" = 3 ] || fail "the second diamond assembly did not give a third pickaxe"

# Select the fresh diamond stack (damage 0) by its component, never by id:
# the used diamond from F carries damage 1, the fresh one carries none.
inv=$(ctl inventory)
fslot=$(jq -r '[.hotbar[] | select(.item == "silentgear:pickaxe") | select((.components // "") | contains("durability:1561")) | select((.damage // 0) == 0) | .slot][0] // empty' <<<"$inv")
echo "  fresh diamond hotbar slot: ${fslot:-none}"
[ -n "$fslot" ] || fail "the fresh diamond pickaxe is not in the hotbar: $inv"
ctl select $((fslot + 1)) >/dev/null
ctl wait 4
say "silentgear stats"
fline=$(ctl messages 10 | jq -r '.chat[]' | grep -E "^durability=1561/1561 harvest_speed=8 enchantment_value=10 tier=diamond$" | head -1 || true)
echo "  stats (fresh diamond): $fline"
[ -n "$fline" ] || fail "the fresh diamond stat block read back wrong"
held_fresh=$(held)
echo "  held (fresh diamond): $held_fresh"
fdamage0=$(jq -r '.damage // 0' <<<"$held_fresh")
[ "$fdamage0" = 0 ] || fail "the selected diamond pickaxe is not fresh (damage $fdamage0): $held_fresh"
jq -e '(.components // "" | contains("#minecraft:incorrect_for_diamond_tool") and contains("#minecraft:mineable/pickaxe")) and (.durability_left == 1561)' <<<"$held_fresh" >/dev/null \
    || fail "the fresh diamond gear's tool patch or durability_left is wrong: $held_fresh"

ctl select $((fslot + 1)) >/dev/null
obsidian 2 101 4
# Burn the 5-tick destroy delay the F stone completion left set (see the
# header): a short timeout dig on this same obsidian. It cannot break the
# block (0.75s = 15 ticks, of which 5 burn the delay) and must not wear
# the gear; both are asserted before the measured leg.
ctl break 2 101 4 --timeout 0.75 >/tmp/opencode/silentgear-obsidian-burn.json || true
burn=$(cat /tmp/opencode/silentgear-obsidian-burn.json)
echo "  destroy-delay burn dig: $burn"
[ "$(block_name 2 101 4)" = "minecraft:obsidian" ] \
    || fail "the destroy-delay burn dig broke the obsidian early: $burn"
pre_damage=$(held | jq -r '.damage // 0')
[ "$pre_damage" = 0 ] || fail "the destroy-delay burn dig wore the fresh gear (damage $pre_damage): $burn"
ctl break 2 101 4 --timeout 12 >/tmp/opencode/silentgear-obsidian-diamond.json || true
dobrk=$(cat /tmp/opencode/silentgear-obsidian-diamond.json)
echo "  diamond obsidian break: $dobrk"
jq -e '.block == "minecraft:air"' <<<"$dobrk" >/dev/null || fail "the diamond pickaxe did not break the obsidian in the shared budget: $dobrk"
jq -e '.drops["minecraft:obsidian"] == 1' <<<"$dobrk" >/dev/null || fail "the diamond pickaxe broke obsidian without its obsidian drop: $dobrk"
jq -e '.ticks == 188' <<<"$dobrk" >/dev/null || fail "the diamond pickaxe's obsidian ticks are $(jq -r '.ticks // -1' <<<"$dobrk"), expected exactly 188 (hardness 50, speed 8, ÷30)"
dodamage=$(held | jq -r '.damage // 0')
echo "  held damage after obsidian (fresh diamond): $dodamage"
[ "$dodamage" = 1 ] || fail "the diamond pickaxe's damage is $dodamage after obsidian, expected 1"

echo "== J. an axe head + rod assemble on the axe blueprint =="
# Phase E left its axe head carried (the refusal consumed nothing); clear it
# so the consumption and cross-refusal counts below are exact.
ctl command "clear @s silentgear:axe_head" >/dev/null
ctl wait 4
ctl give silentgear:axe_blueprint 1
ctl give silentgear:axe_head 1
ctl give silentgear:rod 1
ctl wait 4
echo "  counts before assembly: axe_blueprint=$(count silentgear:axe_blueprint) axe_head=$(count silentgear:axe_head) rod=$(count silentgear:rod)"
[ "$(count silentgear:axe_head)" = 1 ] || fail "the axe head give did not land exactly one (clear of the phase-E leftover failed?)"
say "silentgear assemble axe iron wood"
built_axe=$(ctl messages 10 | jq -r '.chat[]' | grep -E "^Assembled silentgear:axe from iron and wood: durability=250/250 harvest_speed=6 enchantment_value=14 tier=iron$" | head -1 || true)
echo "  $built_axe"
[ -n "$built_axe" ] || fail "the iron axe assembly gave no line (refused?)"
[ "$(count silentgear:axe)" = 1 ] || fail "the iron axe assembly did not give exactly one axe"
[ "$(count silentgear:axe_head)" = 0 ] || fail "the axe head was not consumed"
[ "$(count silentgear:axe_blueprint)" = 0 ] || fail "the axe blueprint was not consumed"

ctl select silentgear:axe >/dev/null
ctl wait 4
say "silentgear stats"
aline=$(ctl messages 10 | jq -r '.chat[]' | grep -E "^durability=250/250 harvest_speed=6 enchantment_value=14 tier=iron$" | head -1 || true)
echo "  stats (iron axe): $aline"
[ -n "$aline" ] || fail "the iron axe stat block read back wrong"
held_axe=$(held)
echo "  held (iron axe): $held_axe"
jq -e '.item == "silentgear:axe" and ((.components // "") | contains("silentgear:axe") and contains("#minecraft:mineable/axe") and contains("#minecraft:incorrect_for_iron_tool"))' <<<"$held_axe" >/dev/null \
    || fail "the iron axe's gear component or tool patch is wrong: $held_axe"

echo "== I. control: a pickaxe head is refused for the axe =="
ctl give silentgear:axe_blueprint 1 >/dev/null
ctl give silentgear:pickaxe_head 1 >/dev/null
ctl give silentgear:rod 1 >/dev/null
ctl wait 4
say "silentgear assemble axe iron wood"
wrong_head=$(ctl messages 10 | jq -r '.chat[]' | grep -i "is not a silentgear:axe_head" | head -1 || true)
echo "  refusal: $wrong_head"
[ -n "$wrong_head" ] || fail "a pickaxe head was not refused as an axe head"
[ "$(count silentgear:axe)" = 1 ] || fail "the wrong-head assembly added an axe"

echo "== J2. the iron axe mines an oak log in exactly 10 ticks =="
ctl command "gamemode survival" >/dev/null
ctl wait 4
ctl select silentgear:axe >/dev/null
oak_log 3 101 0
burn 3 101 0
[ "$(block_name 3 101 0)" = "minecraft:oak_log" ] || fail "the destroy-delay burn dig broke the oak log early"
[ "$(held | jq -r '.damage // 0')" = 0 ] || fail "the destroy-delay burn dig wore the iron axe"
ctl break 3 101 0 --timeout 2 >/tmp/opencode/silentgear-axe-log-iron.json || true
albrk=$(cat /tmp/opencode/silentgear-axe-log-iron.json)
echo "  iron axe log break: $albrk"
jq -e '.block == "minecraft:air"' <<<"$albrk" >/dev/null || fail "the iron axe did not break the oak log: $albrk"
jq -e '.drops["minecraft:oak_log"] == 1' <<<"$albrk" >/dev/null || fail "the iron axe broke the log without its oak_log drop: $albrk"
jq -e '.ticks == 10' <<<"$albrk" >/dev/null || fail "the iron axe's log ticks are $(jq -r '.ticks // -1' <<<"$albrk"), expected exactly 10 (hardness 2, speed 6, ÷30)"
adamage=$(held | jq -r '.damage // 0')
echo "  held damage after the oak log (iron axe): $adamage"
[ "$adamage" = 1 ] || fail "the iron axe's damage is $adamage, expected 1"

echo "== K. axe-axis gate, iron half: the creaking heart times out intact in the shared 44-tick budget =="
ctl select silentgear:axe >/dev/null
creaking_heart 3 101 2
burn 3 101 2
[ "$(block_name 3 101 2)" = "minecraft:creaking_heart" ] || fail "the destroy-delay burn dig broke the creaking heart early"
[ "$(held | jq -r '.damage // 0')" = 1 ] || fail "the destroy-delay burn dig wore the iron axe"
chk=$(held)
jq -e '((.components // "") | contains("#minecraft:mineable/axe") and contains("#minecraft:incorrect_for_iron_tool"))' <<<"$chk" >/dev/null \
    || fail "the iron axe's held tool patch lacks its tier rules before the gate dig: $chk"
ctl break 3 101 2 --timeout 2.2 >/tmp/opencode/silentgear-axe-gate-iron.json || true
agbrk=$(cat /tmp/opencode/silentgear-axe-gate-iron.json)
echo "  iron axe gate break: $agbrk"
# The 2.2s wall-time budget renders 44-45 elapsed ticks (measured both);
# the proof is that the budget elapsed with the block intact, 5+ ticks
# short of the iron gear's derived 50.
jq -e '.error == "timed out before the block broke" and .ticks >= 44 and .ticks <= 45' <<<"$agbrk" >/dev/null \
    || fail "the iron axe did not time out at the shared 44-tick budget on the creaking heart (it needs 50 ticks): $agbrk"
[ "$(block_name 3 101 2)" = "minecraft:creaking_heart" ] \
    || fail "the iron gate dig left the block as $(block_name 3 101 2), expected minecraft:creaking_heart intact"
jq -e '(.drops // {}) == {}' <<<"$agbrk" >/dev/null \
    || fail "the iron gate dig produced a drop: $agbrk"
gdamage=$(held | jq -r '.damage // 0')
echo "  held damage after the iron gate timeout: $gdamage"
[ "$gdamage" = 1 ] || fail "the iron axe's damage is $gdamage after the gate timeout, expected 1 (unchanged)"

echo "== L. a diamond axe head assembles the axe (1561/8/10) =="
# The I refusal left its blueprints in the hotbar (slots 3 and 8); with the
# hotbar full the assembled axe lands in the main inventory, where
# `ctl select` cannot reach it. Clear the leftovers first.
ctl command "clear @s silentgear:pickaxe_blueprint" >/dev/null
ctl command "clear @s silentgear:axe_blueprint" >/dev/null
ctl wait 4
ctl give silentgear:axe_blueprint 1 >/dev/null
ctl give silentgear:axe_head 1 >/dev/null
ctl give silentgear:rod 1 >/dev/null
ctl wait 4
say "silentgear assemble axe diamond wood"
built_daxe=$(ctl messages 10 | jq -r '.chat[]' | grep -E "^Assembled silentgear:axe from diamond and wood: durability=1561/1561 harvest_speed=8 enchantment_value=10 tier=diamond$" | head -1 || true)
echo "  $built_daxe"
[ -n "$built_daxe" ] || fail "the diamond axe assembly gave no line (refused?)"
[ "$(count silentgear:axe)" = 2 ] || fail "the diamond axe assembly did not give a second axe"

inv=$(ctl inventory)
daslot=$(jq -r '[.hotbar[] | select(.item == "silentgear:axe") | select((.components // "") | contains("durability:1561")) | .slot][0] // empty' <<<"$inv")
echo "  diamond axe hotbar slot: ${daslot:-none}"
[ -n "$daslot" ] || fail "the diamond axe is not in the hotbar: $inv"
ctl select $((daslot + 1)) >/dev/null
ctl wait 4
say "silentgear stats"
daline=$(ctl messages 10 | jq -r '.chat[]' | grep -E "^durability=1561/1561 harvest_speed=8 enchantment_value=10 tier=diamond$" | head -1 || true)
echo "  stats (diamond axe): $daline"
[ -n "$daline" ] || fail "the diamond axe stat block read back wrong"
held_daxe=$(held)
echo "  held (diamond axe): $held_daxe"
jq -e '.item == "silentgear:axe" and ((.components // "") | contains("durability:1561") and contains("harvest_speed:8.0d") and contains("silentgear:axe") and contains("#minecraft:incorrect_for_diamond_tool") and contains("#minecraft:mineable/axe"))' <<<"$held_daxe" >/dev/null \
    || fail "the diamond axe's gear component or tool patch is wrong: $held_daxe"
damax=$(jq -r '.max_damage // 0' <<<"$held_daxe")
echo "  held max_damage (diamond axe): $damax"
[ "$damax" = 1561 ] || fail "the diamond axe's max_damage is $damax, expected the folded 1561"
[ "$(jq -r '.damage // 0' <<<"$held_daxe")" = 0 ] || fail "the selected diamond axe is not fresh: $held_daxe"

echo "== M. the diamond axe mines an oak log in exactly 8 ticks =="
ctl command "gamemode survival" >/dev/null
ctl wait 4
ctl select $((daslot + 1)) >/dev/null
oak_log 4 101 0
burn 4 101 0
[ "$(block_name 4 101 0)" = "minecraft:oak_log" ] || fail "the destroy-delay burn dig broke the oak log early (diamond)"
[ "$(held | jq -r '.damage // 0')" = 0 ] || fail "the destroy-delay burn dig wore the diamond axe"
ctl break 4 101 0 --timeout 2 >/tmp/opencode/silentgear-axe-log-diamond.json || true
dlbrk=$(cat /tmp/opencode/silentgear-axe-log-diamond.json)
echo "  diamond axe log break: $dlbrk"
jq -e '.block == "minecraft:air"' <<<"$dlbrk" >/dev/null || fail "the diamond axe did not break the oak log: $dlbrk"
jq -e '.drops["minecraft:oak_log"] == 1' <<<"$dlbrk" >/dev/null || fail "the diamond axe broke the log without its oak_log drop: $dlbrk"
jq -e '.ticks == 8' <<<"$dlbrk" >/dev/null || fail "the diamond axe's log ticks are $(jq -r '.ticks // -1' <<<"$dlbrk"), expected exactly 8 (hardness 2, speed 8, ÷30; iron: 10)"
ddamage=$(held | jq -r '.damage // 0')
echo "  held damage after the oak log (diamond axe): $ddamage"
[ "$ddamage" = 1 ] || fail "the diamond axe's damage is $ddamage, expected 1"

echo "== N. axe-axis gate, diamond half: the creaking heart breaks in exactly 38 ticks in the same 44-tick budget =="
ctl select $((daslot + 1)) >/dev/null
creaking_heart 4 101 2
burn 4 101 2
[ "$(block_name 4 101 2)" = "minecraft:creaking_heart" ] || fail "the destroy-delay burn dig broke the creaking heart early (diamond gate)"
[ "$(held | jq -r '.damage // 0')" = 1 ] || fail "the destroy-delay burn dig wore the diamond axe (gate)"
ctl break 4 101 2 --timeout 2.2 >/tmp/opencode/silentgear-axe-gate-diamond.json || true
dgbrk=$(cat /tmp/opencode/silentgear-axe-gate-diamond.json)
echo "  diamond axe gate break: $dgbrk"
expected_gate_ticks=38
if [ "$SELFTEST" = 1 ]; then expected_gate_ticks=50; fi
jq -e '.block == "minecraft:air"' <<<"$dgbrk" >/dev/null || fail "the diamond axe did not break the creaking heart in the shared budget: $dgbrk"
jq -e ".ticks == $expected_gate_ticks" <<<"$dgbrk" >/dev/null \
    || fail "the diamond axe's gate ticks are $(jq -r '.ticks // -1' <<<"$dgbrk"), expected exactly $expected_gate_ticks (hardness 10, speed 8, ÷30; iron needs 50)"
jq -e '(.drops["minecraft:resin_clump"] // 0) >= 1' <<<"$dgbrk" >/dev/null \
    || fail "the diamond axe broke the creaking heart without a resin_clump drop: $dgbrk"
gdmg=$(held | jq -r '.damage // 0')
echo "  held damage after the diamond gate break: $gdmg"
[ "$gdmg" = 2 ] || fail "the diamond axe's damage is $gdmg after the gate break, expected 2 (1 from the log leg)"

echo "PASS: the unassembled blueprint built nothing; blueprint + head + rod gave one silentgear:pickaxe whose component reads durability=250 harvest_speed=6 enchantment_value=14 tier=iron; in survival the iron gear timed out on obsidian in the shared 12s budget (block intact, no drop, damage 0) and broke stone in exactly 8 ticks with its cobblestone drop and 1 damage; a stick in the same budget broke nothing and dropped nothing; an axe head was refused; a diamond head + wood rod assembled (1561/8/10, held max_damage 1561) and broke stone in 6 ticks (strictly below iron's 8) with its cobblestone drop and 1 damage; a second fresh diamond gear broke obsidian in exactly 188 ticks with its obsidian drop and 1 damage; an axe head + rod assembled silentgear:axe (250/6/14/iron, mineable/axe patch) and broke an oak log in exactly 10 ticks with its drop and 1 damage; a pickaxe head was refused for the axe; the iron axe timed out intact on a creaking heart in the shared 44-tick budget (needs 50); a diamond axe assembled (1561/8/10, held max_damage 1561), broke an oak log in exactly 8 ticks with its drop and 1 damage, and broke the creaking heart in exactly 38 ticks in the same 44-tick budget with its resin drop and +1 damage"
