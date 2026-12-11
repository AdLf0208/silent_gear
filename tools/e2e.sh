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
#
# SELFTEST=1 corrupts the expected diamond tick count (8, the iron value,
# not 6), so the run must exit 1 at phase F after the iron legs pass; that
# proves the tick assertion can fail.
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
jq -e '.item == "silentgear:pickaxe" and (.components // "" | contains("durability:1561") and contains("harvest_speed:8.0d") and contains("silentgear:diamond"))' <<<"$held_diamond" >/dev/null \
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
want_ticks=6
[ "$SELFTEST" = 1 ] && want_ticks=8
jq -e --argjson want "$want_ticks" '.ticks == $want' <<<"$dbrk" >/dev/null || fail "the diamond pickaxe's ticks are $(jq -r '.ticks' <<<"$dbrk"), expected $want_ticks (iron: 8)"
ddamage=$(held | jq -r '.damage // 0')
echo "  held damage after one block (diamond): $ddamage"
[ "$ddamage" = 1 ] || fail "the diamond pickaxe's damage is $ddamage, expected 1"

echo "PASS: the unassembled blueprint built nothing; blueprint + head + rod gave one silentgear:pickaxe whose component reads durability=250 harvest_speed=6 enchantment_value=14 tier=iron; in survival it broke stone in exactly 8 ticks with its cobblestone drop and took 1 damage; a stick in the same budget broke nothing and dropped nothing; an axe head was refused; a diamond head + wood rod assembled (1561/8/10, held max_damage 1561) and broke stone in 6 ticks (strictly below iron's 8) with its cobblestone drop and 1 damage"
