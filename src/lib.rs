//! Silent Gear for Horizon — gears assembled from parts with material stats (pickaxe, axe, shovel, hoe, sword, dagger, helmet, chestplate, leggings, boots, elytra, hammer, excavator, sickle, shears, bow, crossbow, shield, fishing rod, trident).
//!
//! Upstream assembles a gear from a blueprint, a head and a rod, folds the parts' material
//! properties into one stat block and stores it on the assembled stack. This package does the
//! same at the SDK: [`runtime`] holds the pure model (the material table, Silent Gear's
//! `NumberProperty` fold, the gear record and its codec — byte-identical to the retired
//! bundle's `runtime.rs`), and this file is the glue:
//!
//! | Retired `.hnmod` injection (API) | here |
//! |---|---|
//! | `component-types` (`component_types`, 65) | [`Mod::component_types`] declares `silentgear:gear` |
//! | `register-commands` (`register_commands`, 8) | [`Mod::register_commands`] |
//! | `perform-command` (`perform_command`, 8) | [`Mod::run_mod_command`], typed `CommandInvocation` |
//! | `gear-tooltip` (`tooltip`, 12) | [`GearTooltip`], an `ItemPart` on the pickaxe, axe, shovel, hoe, sword, dagger, helmet, chestplate, leggings, boots, elytra, hammer, excavator, sickle, shears, bow, crossbow, shield, fishing rod, trident and arrow (`tooltip` is a scoped hook, not a `Hooks` method) |
//! | `durability-trait-wear` (`damage_item`, scoped) | [`GearDurabilityWear`], an `ItemPart` on every gear item: rolls the gear's aggregated durability traits (malleable/flat negations, brittle/bending extra wear) sequentially against the wear amount, upstream's `Item.damageItem` point |
//! | `self-repair` (`inventory_tick`, scoped) | [`GearSelfRepair`], an `ItemPart` on every gear item: on every 20th level tick in survival, rolls the gear's self-repair effects (stellar 0.02/level, renew 0.018/level) and writes the restored damage back to the ticked stack's inventory slot, upstream's `SelfRepairTraitEffect.inventoryTick` point (`game_time % 20`; the pin refuses `tick_count` for players) |
//! | `item-magnet` (`inventory_tick`, scoped) | [`GearMagnet`], an `ItemPart` on every gear item: while a magnet-carrying gear is equipped, pulls eligible dropped items inside each effect's range toward the player (`ItemMagnetTraitEffect.inventoryTick`) |
//! | `block-placer` (`use_on`, scoped) | [`GearBlockPlacer`], an `ItemPart` on every gear item: a refractive gear places `silentgear:phantom_light` on the clicked face and wears its `damage_on_use` (`BlockPlacerTraitEffect.onItemUse`) |
//! | `ancient-block-xp` (`block_drops`) | [`Mod::block_drops`]: an ancient gear holder's sampled block-break experience gains `(int)(experience * 0.25 * level)` (`GearEvents.onBlockDrops`) |
//! | `ancient-mob-xp` (`living_experience_drop`) | [`Mod::living_experience_drop`]: the same bonus cut from the ORIGINAL mob experience and added to the drop (`GearEvents.onXpDrop`) |
//! | `fall-bounce` (`living_fall`) | [`Mod::living_fall`]: a worn bounce gear cancels the fall handling (upstream `GearEvents.onLivingFall`; the cancel is the damage nullification) when the fall is over 3 blocks, not sneaking and not elytra-flying. The bounce push, the feet wear and the slime sound are `blocked(no Host in living_fall ...)` |
//! | `bow-release` / `crossbow-release` (`release_using`, scoped) | [`BowRelease`] / [`CrossbowRelease`], `ItemPart`s on the bow / crossbow: `use_duration` 72000 plus the shot on release (the engine's own bow path also runs for the templated bow at this pin, so [`Mod::arrow_loose`] cancels it; the crossbow path is exact-id) |
//! | `player-destroyed-block` (area break) | [`Mod::player_destroyed_block`] breaks a hammer's or excavator's extra plane blocks, and a sickle's same-block plant neighbours, as the player's own breaks |
//! | `embedded-content` (`content_root` HEAD, AE2 pattern) | gone: one flat `.hmod` carries `assets/` and `data/` |
//!
//! Per-stack tool stats at pin `11cd443` (gap 1, closed for the four stats below): the items are
//! still declared from vanilla's iron templates (`iron_pickaxe`/`iron_axe`/`iron_shovel`/`iron_hoe`/`iron_sword`), but assembly writes the folded
//! `minecraft:tool`/`minecraft:max_damage` patch onto the stack — the reads the engine makes
//! for correct-for-drops, wear and max damage consult the stack's patch before the item
//! (`Items::correct_for_drops`/`mining_damage`, `stack_max_damage`) — and the stamped
//! `player_break_speed` hook rescales destroy speed by the gear component's folded harvest
//! speed over the item's. The folded enchantment value rides the same patch as
//! `minecraft:enchantable` (gap 7, 0.2.42): the pin's enchanting menu reads a stack's
//! component before the item default (`Enchantments::enchantable_of`). A sword — and a dagger on the sword branch — is the exception
//! upstream forces: its mining speeds are the template's fixed rules (never the folded
//! harvest speed), so its patch is `minecraft:max_damage` only and the hook does not
//! rescale it. A hammer — and an excavator on the shovel axis — takes the
//! digger branch (its folded speed is halved by the head part's own
//! modifiers) plus `IAoeTool`'s area rules:
//! the break-speed hook applies the isolated-block boost / hardest-block
//! ratio, and `player_destroyed_block` breaks the plane's similar,
//! effective neighbours as the player's own breaks. A sickle takes the
//! digger branch on this mod's own `#silentgear:mineable/sickle` tag with
//! the plain fold (its blade carries no fold modifiers), no `IAoeTool`
//! boost, and `player_destroyed_block` breaking its same-block plant
//! neighbours in the horizontal ±4 plane (upstream `BreakEventHandler`).
//! The shears take a third branch (`GearShearsItem extends ShearsItem`):
//! their patch carries the vanilla shears rules scaled by folded/6
//! themselves, so the hook does not rescale them, and they break single
//! blocks (neither `IAoeTool` nor `BreakEventHandler`). The bow takes
//! no mining branch at all (`GearBowItem extends BowItem`): its patch
//! is `minecraft:max_damage` only, and its draw/ranged drivers are
//! folded by [`runtime::assemble_bow`] and driven on release by
//! [`BowRelease`] — the pin's engine bow release also runs for the
//! templated bow ([`ItemInfo::is`] matches the template), so
//! [`Mod::arrow_loose`] cancels it and the port's release is the one
//! shot. The crossbow takes the same shape (`GearCrossbowItem
//! extends CrossbowItem`): max_damage-only patch, folded by
//! [`runtime::assemble_crossbow`] (ranged ADD 2.0, not the bow's 1.0),
//! charged shot driven on release by [`CrossbowRelease`] against the
//! jar's charge-time formula — the pin's crossbow use/tick/release
//! paths match the exact id `minecraft:crossbow` only. The shield
//! takes the max_damage-only shape too (`GearShieldItem extends
//! ShieldItem` in the jar): folded by [`runtime::assemble_shield`]
//! (armor_durability x 337/15, the plate carries no fold modifiers),
//! and its blocking needs no part — the pin's raise/blocks-attacks
//! path is generic over the component, which the declared
//! `minecraft:shield` template carries. The fishing rod takes the
//! max_damage-only shape too (`GearFishingRodItem extends
//! FishingRodItem` in the jar): folded by [`runtime::assemble_fishing_rod`]
//! (the reel part's durability x0.5 / enchantment x0.25 fold), and its
//! cast/retrieve needs no part — the pin's rod path is generic over
//! `minecraft:fishing_rod`-templated items, which the declared
//! `minecraft:fishing_rod` template carries. The trident takes the
//! max_damage-only shape too (`GearTridentItem extends TridentItem` in
//! the jar): folded by [`runtime::assemble_trident`] (the plain fold —
//! the prongs carry no durability/harvest/enchantment modifiers, the
//! prongs' throw-set ADDs folded beside it), and its throw is driven
//! by [`TridentRelease`] — the pin's vanilla trident paths match the
//! exact id `minecraft:trident` only, so the part summons the thrown
//! trident itself. Deviation: a player's thrown trident damage is
//! fixed at 8.0 at this pin (the folded projectile damage has no
//! per-stack surface) and riptide spin is not driven — see `notes.md`.
//! The arrow takes no patch at all (`GearArrowItem extends ArrowItem`):
//! its folded durability sets the assembled stack count, and a gear
//! arrow carried as ammo contributes its folded ranged damage (and
//! velocity multiplier) to the bow/crossbow release parts above.
//! Enchantment value is the stack's folded `minecraft:enchantable` (gap 7 closed
//! in 0.2.42), except the arrow, which takes no patch. See `notes.md`.
use std::sync::{Mutex, OnceLock};

use mod_api::{
    self, ActiveEffect, ArrowLooseEvent, BlockDropsEvent, BlockFace, BlockState, BlockUpdateFlags,
    BreakBlockEvent, ClientHost, Command, CommandArgument, CommandArgumentValue, CommandSource,
    Component, ComponentTypesEvent, Compound, CraftingGrid, CraftingRecipeCodec,
    CraftingRecipeKind, DamageItemEvent, EffectKey, EntityUuid, EquipmentSlot, Flow, Hand, Hooks,
    Host, HostBlockStates, HostSide, Identifier, InteractionResult, InventoryTickEvent, ItemKey,
    ItemPart, ItemStack, LevelHost, LevelRandomHost, LevelRef, LightLayer,
    LivingExperienceDropEvent, LivingFallEvent, LivingIncomingDamageEvent, LoopContext,
    PlayerBreakSpeedEvent, PlayerDestroyedBlockEvent, PlayerRef, PlayerTickPostEvent, RandomSource,
    RegisterCommandsEvent, Registrar, RegistrationContext, ReleaseUsingEvent, RunModCommandEvent,
    ServerHost, SoundSource, Tag, Text, TooltipEvent, UseDurationEvent, UseOnEvent,
};

pub mod runtime;

use runtime::{
    ARROW, ARROW_BLUEPRINT, ARROW_HEADS, AXE, AXE_BLUEPRINT, AXE_HEAD, Action, BINDING, BLUEPRINT,
    BOOT_PLATES, BOOTS, BOOTS_BLUEPRINT, BOW, BOW_BLUEPRINT, BOW_LIMBS, CHESTPLATE,
    CHESTPLATE_BLUEPRINT, CHESTPLATE_PLATES, COMPONENT, CORD, CROSSBOW, CROSSBOW_BLUEPRINT,
    CROSSBOW_LIMBS, DAGGER, DAGGER_BLADE, DAGGER_BLUEPRINT, ELYTRA, ELYTRA_BLUEPRINT, ELYTRA_WINGS,
    EXCAVATOR, EXCAVATOR_BLUEPRINT, EXCAVATOR_HEAD, FISHING_REEL_AND_HOOK, FISHING_ROD,
    FISHING_ROD_BLUEPRINT, FLETCHING, GearRecord, HAMMER, HAMMER_BLUEPRINT, HAMMER_HEAD, HEAD,
    HELMET, HELMET_BLUEPRINT, HELMET_PLATES, HOE, HOE_BLUEPRINT, HOE_HEAD, LEGGING_PLATES,
    LEGGINGS, LEGGINGS_BLUEPRINT, LINING, PICKAXE, PartType, ROD, SHEAR_BLADES, SHEARS,
    SHEARS_BLUEPRINT, SHIELD, SHIELD_BLUEPRINT, SHIELD_PLATE, SHOVEL, SHOVEL_BLUEPRINT,
    SHOVEL_HEAD, SICKLE, SICKLE_BLADE, SICKLE_BLUEPRINT, SICKLE_BREAK_RANGE, SWORD, SWORD_BLADE,
    SWORD_BLUEPRINT, TRIDENT, TRIDENT_BLUEPRINT, TRIDENT_PRONGS, Value, ancient_bonus_xp,
    ancient_level, aoe_break_speed_with_harvest, aoe_effective, aoe_similar,
    arrow_speed_multiplier, arrow_stack_count, assemble_for_gear, block_mining_speed_modifier,
    block_placement_target, block_placer_can_use, block_placer_effects, bow_shot, crossbow_shot,
    damage_type_in_tag, durability_adjusted_wear, durability_roll_count, effective_harvest_speed,
    fall_cancelled, help_lines, is_area_tool, lustrous_level, magnet_can_pull, magnet_effects,
    magnet_in_range, magnet_pull, magnet_pull_disabled, magnet_velocity_after, material,
    negate_damage_after, negate_damage_mods, record_traits, rescaled_speed_with_harvest,
    self_repair_damage_after, self_repair_due, self_repair_roll_count, sickle_extra_is_target,
    speed_with_block_mining, speed_with_lustrous, stats_line_with_damage, supported, tool_patch,
    traits_readout, trident_shot, wielder_applications, wielder_refresh_due, wielder_refresh_tick,
    worn_bounce_level, xp_with_ancient,
};
use runtime::{
    GridItem, PartData, StationIngredient, StationKind, StationRecipe, attack_attribute_rows,
    compound_part, decode_station_recipe, is_attacking_gear, match_recipe, station_gear,
};

/// The tooltip colour of the stat line, in the HUD's `0xAABBGGRR` packing (`rgba(170, 170, 170,
/// 255)`, vanilla's secondary tooltip grey).
const STAT_COLOR: u32 = 0xFFAA_AAAA;

/// The last slot of the player's main inventory (`Inventory`: 0 to 35, the hotbar 0 to 8).
const MAIN_INVENTORY_END: u32 = 35;

/// The off-hand slot number (`Inventory` 40, what `player_inventory_slots` reports).
const OFF_HAND: u32 = 40;

/// Answered when a usage that needs an acting player comes from the console.
const NEEDS_PLAYER: &str = "This command needs a player.";

/// The block tag whose members a hammer breaks effectively and in area
/// (`GearDiggerTool.getToolBlockSet` without the spoon trait — gap 3).
const MINEABLE_PICKAXE: &str = "minecraft:mineable/pickaxe";

/// The block tag whose members an excavator breaks effectively and in
/// area (`GearShovelItem.getToolBlockSet` — traits likewise gap 3).
const MINEABLE_SHOVEL: &str = "minecraft:mineable/shovel";

/// This mod's own block tag whose members a sickle breaks effectively
/// and in its plant plane (`GearSickleItem.getToolBlockSet`).
const MINEABLE_SICKLE: &str = "silentgear:mineable/sickle";

/// The `needs_*_tool` block tags `IAoeTool`'s harvest-level guess reads,
/// hardest first (levels 4..1; anything else is level 0).
const HARVEST_LEVEL_TAGS: [(&str, u8); 4] = [
    ("minecraft:needs_netherite_tool", 4),
    ("minecraft:needs_diamond_tool", 3),
    ("minecraft:needs_iron_tool", 2),
    ("minecraft:needs_stone_tool", 1),
];

/// The captured area plane: the dug block's position and its extras.
type AreaStash = Option<([i32; 3], Vec<[i32; 3]>)>;

thread_local! {
    /// Reentrancy guard for the area tools' area breaks: each extra block
    /// broken through `PlayerRef::destroy_block` re-enters
    /// `player_destroyed_block`, and only the dig's own block may open a
    /// plane (the `extended_industrialization` 3x3 pattern).
    static AREA_BREAK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The plane an area dig captured at `break_block` (before the
    /// block is removed and the player's pick ray passes through the
    /// hole), consumed by the matching `player_destroyed_block`. A new
    /// break or a mismatched position discards it.
    static AREA_STASH: std::cell::RefCell<AreaStash> = const { std::cell::RefCell::new(None) };
}

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Attaches the tooltip Part to the assembled gear's item. `tooltip` is a scoped hook, so it
    /// is a Part method: the game asks it only for this item's stacks.
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        // Every assembled gear item hears the tooltip and the durability
        // wear rolls (both are scoped item hooks). Bound first:
        // `registrar.item_part(registrar.item_key(id), part)` is a double `&mut`.
        for id in [
            PICKAXE,
            AXE,
            SHOVEL,
            HOE,
            SWORD,
            DAGGER,
            HELMET,
            CHESTPLATE,
            LEGGINGS,
            BOOTS,
            ELYTRA,
            HAMMER,
            EXCAVATOR,
            SICKLE,
            SHEARS,
            BOW,
            CROSSBOW,
            SHIELD,
            FISHING_ROD,
            TRIDENT,
            ARROW,
        ] {
            let tooltip_key = r.item_key(id);
            r.item_part(tooltip_key, GearTooltip);
            let wear_key = r.item_key(id);
            r.item_part(wear_key, GearDurabilityWear);
            let repair_key = r.item_key(id);
            r.item_part(repair_key, GearSelfRepair);
            let magnet_key = r.item_key(id);
            r.item_part(magnet_key, GearMagnet);
            let placer_key = r.item_key(id);
            r.item_part(placer_key, GearBlockPlacer);
        }
        // Wielder-effect keys (vanilla ids resolved through the
        // registrar, as rootsclassic resolves `minecraft:blindness`)
        // and the part on the four armour items: their worn set
        // drives the armour-keyed wielder effects.
        let _ = RESISTANCE_KEY.set(r.effect_key("minecraft:resistance"));
        let _ = WATER_BREATHING_KEY.set(r.effect_key("minecraft:water_breathing"));
        let _ = SPEED_KEY.set(r.effect_key("minecraft:speed"));
        let _ = JUMP_BOOST_KEY.set(r.effect_key("minecraft:jump_boost"));
        for id in [HELMET, CHESTPLATE, LEGGINGS, BOOTS] {
            let wielder_key = r.item_key(id);
            r.item_part(wielder_key, GearWielderEffect);
        }
        let bow_release = r.item_key(BOW);
        r.item_part(bow_release, BowRelease);
        let crossbow_release = r.item_key(CROSSBOW);
        r.item_part(crossbow_release, CrossbowRelease);
        let trident_release = r.item_key(TRIDENT);
        r.item_part(trident_release, TridentRelease);
        // The crafting-station recipe types (gap 4): the jar's
        // `silentgear:gear_crafting` and `silentgear:compound_part` are crafting
        // serializers, read at a vanilla crafting table. Every item id the
        // callbacks may meet is captured here: a crafting callback has no host
        // or registrar to resolve one.
        let station_keys = StationKeys {
            ids: STATION_ITEMS
                .iter()
                .map(|id| (r.item_key(id), *id))
                .collect(),
        };
        r.register_crafting_recipe_serializer(
            "silentgear:gear_crafting",
            StationSerializer {
                kind: StationKind::GearCrafting,
                keys: station_keys.clone(),
            },
        );
        r.register_crafting_recipe_serializer(
            "silentgear:compound_part",
            StationSerializer {
                kind: StationKind::CompoundPart,
                keys: station_keys,
            },
        );
    }

    /// Registers the item components an assembled gear and a crafted part carry, before content
    /// (and so the items' stack codecs) loads — `RegisterEvent`, as the retired
    /// `component_types` hook did.
    fn component_types(&self, _context: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        event.types.push(COMPONENT.to_owned());
        event.types.push(PART_COMPONENT.to_owned());
    }

    /// Cancels the engine's own bow release for a Silent Gear bow.
    ///
    /// At this pin [`ItemInfo::is`] also matches a content item copied from a
    /// vanilla template, so `BowItem.releaseUsing` runs for `silentgear:bow`
    /// (declared from `minecraft:bow`) exactly as for vanilla's bow. This
    /// port's own [`BowRelease`] part is the release, so the engine's shot is
    /// cancelled here: `arrow_loose` does not skip the mod release, unlike
    /// `living_entity_use_item_stop`, so the gear still shoots once.
    fn arrow_loose(&self, _host: &mut dyn ServerHost, event: &mut ArrowLooseEvent<'_>) -> Flow {
        if gear_record(event.stack).is_some_and(|record| record.gear_type == BOW) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    /// `/silentgear assemble|stats|help`, at operator level 2 as the retired port declared them.
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in [
            "silentgear assemble <gear:word> <head:word> <rod:word>",
            "silentgear assemble <gear:word> <head:word> <rod:word> <cord:word>",
            "silentgear stats",
            "silentgear help",
        ] {
            event.commands.push(Command::op(usage, 2));
        }
    }

    /// Runs one of the usages above. The readouts are byte-for-byte the retired port's, so the
    /// scenario in `tools/e2e.sh` asserts the same text it always did.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if event.cancelled {
            return Flow::Continue;
        }
        let action = action_of(&event.command.literals, &event.command.arguments);
        if action == Action::Unknown {
            return Flow::Continue;
        }
        let Some(player) = command_player(event.source) else {
            let _ = host.commands().feedback(Text::literal(NEEDS_PLAYER));
            return Flow::Cancel;
        };
        let lines: Vec<String> = match action {
            Action::Help => help_lines().into_iter().map(str::to_owned).collect(),
            Action::Stats => {
                let mut lines = vec![stats_text(&*host, player)];
                if let Some(held) = held_item(&*host, player)
                    && let Some(record) = gear_record(&held)
                {
                    lines.push(traits_readout(&record));
                }
                lines
            }
            Action::Assemble {
                gear,
                head,
                rod,
                cord,
            } => vec![
                assemble_command(host, player, &gear, &head, &rod, cord.as_deref())
                    .unwrap_or_else(|line| line),
            ],
            Action::Unknown => return Flow::Continue,
        };
        for line in lines {
            let _ = host.commands().feedback(Text::literal(line));
        }
        Flow::Cancel
    }

    /// `PlayerEvent.BreakSpeed`: the held gear's folded harvest speed drives destroy
    /// speed. The event carries the player's entity id, so the held stack is resolved
    /// from it (acting/server player on the server, the local player on the client)
    /// and its `silentgear:gear` component rescales the engine's speed by
    /// gear-speed/6 — exact without efficiency, proportional with it. The dig is
    /// never cancelled here.
    fn player_break_speed(&self, host: HostSide<'_>, event: &mut PlayerBreakSpeedEvent) -> Flow {
        if event.cancelled {
            return Flow::Continue;
        }
        if let Some((player, stack, record)) = held_gear(&host, event.player) {
            // Trait number-property bonuses land inside the final harvest
            // property at the current damage ratio (upstream `GearData`):
            // a pristine gear digs at its folded speed, a worn one at its
            // trait-adjusted effective speed. Gears without a harvest
            // number trait are unchanged.
            let harvest_speed = effective_harvest_speed(&record, stack.damage());
            let base: &dyn Host = match &host {
                HostSide::Server(server) => &**server,
                HostSide::Client(client) => &**client,
            };
            if is_area_tool(&record.gear_type) {
                // `IAoeTool`'s BreakSpeed handler on top of the digger
                // rescale: isolated effective block x1.5, a plane dig at
                // the hardest neighbour's pace. Unreadable world facts
                // fall back to the plain digger rescale.
                match aoe_analysis(base, player, &stack, &record, event.pos) {
                    Some(analysis) => {
                        event.new_speed = aoe_break_speed_with_harvest(
                            &record,
                            event.new_speed,
                            analysis.effective,
                            analysis.target_hardness,
                            &analysis.extra_hardnesses,
                            harvest_speed,
                        );
                    }
                    None => {
                        event.new_speed =
                            rescaled_speed_with_harvest(&record, event.new_speed, harvest_speed);
                    }
                }
            } else {
                event.new_speed =
                    rescaled_speed_with_harvest(&record, event.new_speed, harvest_speed);
            }
            // Greedy's block-mining-speed half (`BlockMiningSpeedTraitEffect`):
            // upstream `GearHelper.getDestroySpeed` applies it only when the
            // tool is correct for drops, adding `level * 0.2` for blocks in the
            // effect's declared tag (`c:ores`). An unreadable block or tag
            // leaves the speed unchanged.
            if let Some(level) = player.level(base)
                && let Some(state) = level.block_state(base, event.pos)
                && base
                    .block_states()
                    .is_correct_tool_for_drops(state, &stack)
                    .unwrap_or(false)
            {
                let modifier = block_mining_speed_modifier(
                    &record,
                    block_in_tag(base, state.block(), "c:ores"),
                );
                event.new_speed = speed_with_block_mining(event.new_speed, modifier);
            }
            // Lustrous (`GearEvents.onBreakSpeed`): on top of the speed
            // computed so far, only on a correct-for-drops dig, reading the
            // stored light at the player's block position (upstream samples
            // the player, not the dug block). No trait level, no read.
            if lustrous_level(&record) > 0 {
                let (correct, block_light, sky_light) =
                    match (player.level(base), entity_block_pos(base, player)) {
                        (Some(level), Some(pos)) => (
                            level.block_state(base, event.pos).is_some_and(|state| {
                                base.block_states()
                                    .is_correct_tool_for_drops(state, &stack)
                                    .unwrap_or(false)
                            }),
                            level.brightness(base, LightLayer::Block, pos),
                            level.brightness(base, LightLayer::Sky, pos),
                        ),
                        _ => (false, None, None),
                    };
                event.new_speed =
                    speed_with_lustrous(&record, event.new_speed, correct, block_light, sky_light);
            }
        }
        Flow::Continue
    }

    /// Capture an area dig's plane before the block is removed:
    /// `BlockEvent.BlockDropsEvent` (`GearEvents.onBlockDrops`): the ancient
    /// trait's XP bonus on a player's block break. The event's
    /// `experience` is the sampled, enchantment-adjusted amount about to
    /// be awarded; an ancient gear adds `(int)(experience * 0.25 * level)`
    /// on top, truncating. Level-side breaks (no player breaker) earn
    /// nothing, as upstream's `getBreaker() != null` gate requires.
    fn block_drops(&self, _level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        if event.cancelled || event.breaker.is_none() {
            return Flow::Continue;
        }
        let Some(tool) = event.tool else {
            return Flow::Continue;
        };
        let Some(record) = gear_record(tool) else {
            return Flow::Continue;
        };
        if ancient_level(&record) == 0 {
            return Flow::Continue;
        }
        event.experience = xp_with_ancient(&record, event.experience);
        Flow::Continue
    }

    /// `LivingExperienceDropEvent` (`GearEvents.onXpDrop`): the ancient
    /// trait's XP bonus on a mob kill. The bonus is cut from the
    /// ORIGINAL experience (upstream's base) and added to the amount
    /// about to drop, when the attacking player's main hand is an
    /// ancient gear.
    fn living_experience_drop(
        &self,
        host: &mut dyn ServerHost,
        event: &mut LivingExperienceDropEvent,
    ) -> Flow {
        if event.cancelled || event.original <= 0 {
            return Flow::Continue;
        }
        let Some(attacker) = event.attacking_player else {
            return Flow::Continue;
        };
        let Some(entity) = host.entity_by_uuid(EntityUuid(attacker)) else {
            return Flow::Continue;
        };
        let Some(living) = host.living(entity) else {
            return Flow::Continue;
        };
        let base: &dyn Host = &*host;
        let Some(stack) = living.hand_item(base, Hand::Main) else {
            return Flow::Continue;
        };
        let Some(record) = gear_record(&stack) else {
            return Flow::Continue;
        };
        let level = ancient_level(&record);
        if level == 0 {
            return Flow::Continue;
        }
        event.amount += ancient_bonus_xp(event.original as u32, level) as i32;
        Flow::Continue
    }

    /// `player_destroyed_block` fires after the removal, when the
    /// player's pick ray already passes through the hole, so the plane
    /// (face from the pick) is read here, at `destroyBlock`'s start, and
    /// stashed for the matching destroyed-block hook. Extra blocks
    /// broken under the area guard never overwrite the stash.
    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        if AREA_BREAK.with(|flag| flag.get()) {
            return Flow::Continue;
        }
        AREA_STASH.with(|stash| {
            let _ = stash.take();
        });
        let Some(player) = host.players().acting_player() else {
            return Flow::Continue;
        };
        let base: &dyn Host = host;
        let Some(living) = host.living(player.entity()) else {
            return Flow::Continue;
        };
        let Some(stack) = living.hand_item(base, Hand::Main) else {
            return Flow::Continue;
        };
        let Some(record) = gear_record(&stack) else {
            return Flow::Continue;
        };
        if !is_area_tool(&record.gear_type) {
            return Flow::Continue;
        }
        if let Some(analysis) = aoe_analysis(base, player, &stack, &record, event.pos)
            && !analysis.extra_positions.is_empty()
        {
            AREA_STASH.with(|stash| {
                *stash.borrow_mut() = Some((event.pos, analysis.extra_positions));
            });
        }
        Flow::Continue
    }

    /// `BlockEvent.BreakEvent` for an area tool (`IAoeTool.BreakHandler`): the
    /// dug block is already removed, so break the plane's similar,
    /// effective neighbours as the acting player's own breaks (each wears
    /// the held tool once, as upstream's per-extra `mineBlock` does),
    /// under the area guard so an extra's own break opens no second plane.
    /// The plane itself was captured at `break_block` (above); a break
    /// that never passed that hook falls back to reading it here.
    fn player_destroyed_block(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerDestroyedBlockEvent,
    ) {
        if AREA_BREAK.with(|flag| flag.get()) {
            return;
        }
        let Some(player) = host.players().acting_player() else {
            return;
        };
        let base: &dyn Host = host;
        let Some(living) = host.living(player.entity()) else {
            return;
        };
        let Some(stack) = living.hand_item(base, Hand::Main) else {
            return;
        };
        let Some(record) = gear_record(&stack) else {
            return;
        };
        if record.gear_type == SICKLE {
            // `BreakEventHandler.breakPlantsInRange` (jar): the dug
            // block is already removed, so break its same-block
            // neighbours in the horizontal ±BREAK_RANGE plane that are
            // in the sickle tag, as the player's own breaks under the
            // area guard. No face capture and no speed boost: the
            // plane is axis-fixed horizontal (see `notes.md`).
            let base: &dyn Host = host;
            let Some(level) = player.level(base) else {
                return;
            };
            let centre_block = event.state.block();
            let centre_id = centre_block.id(base);
            let centre_in_tag = base.block_in_tag(centre_block, MINEABLE_SICKLE) == Some(true);
            if !centre_in_tag {
                return;
            }
            let mut positions = Vec::new();
            for dx in -SICKLE_BREAK_RANGE..=SICKLE_BREAK_RANGE {
                for dz in -SICKLE_BREAK_RANGE..=SICKLE_BREAK_RANGE {
                    if dx == 0 && dz == 0 {
                        continue;
                    }
                    let pos = [event.pos[0] + dx, event.pos[1], event.pos[2] + dz];
                    let Some(block) = level.block(base, pos) else {
                        continue;
                    };
                    let neighbour_in_tag = base.block_in_tag(block, MINEABLE_SICKLE) == Some(true);
                    if sickle_extra_is_target(
                        centre_in_tag,
                        neighbour_in_tag,
                        block.id(base) == centre_id,
                    ) {
                        positions.push(pos);
                    }
                }
            }
            if positions.is_empty() {
                return;
            }
            AREA_BREAK.with(|flag| flag.set(true));
            for pos in positions {
                let _ = player.destroy_block(host, pos, false);
            }
            AREA_BREAK.with(|flag| flag.set(false));
            return;
        }
        if !is_area_tool(&record.gear_type) {
            return;
        }
        let stashed = AREA_STASH.with(|stash| stash.take());
        let positions = match stashed {
            Some((pos, extras)) if pos == event.pos => extras,
            _ => match aoe_analysis(base, player, &stack, &record, event.pos) {
                Some(analysis) => analysis.extra_positions,
                None => Vec::new(),
            },
        };
        if positions.is_empty() {
            return;
        }
        AREA_BREAK.with(|flag| flag.set(true));
        for pos in positions {
            let _ = player.destroy_block(host, pos, false);
        }
        AREA_BREAK.with(|flag| flag.set(false));
    }

    /// `LivingIncomingDamageEvent`: a worn slime lining's `bounce` negates
    /// 20% of the hit's ORIGINAL damage per level per armour piece off
    /// `silentgear:bounce_protects` (upstream
    /// `NegateDamageTraitEffect.onEntityIncomingDamage`, applied once per
    /// worn `GearArmor` piece). The worn levels come from
    /// [`cache_worn_negate`] because this hook carries no Host; the amount
    /// is the container's mutable `new_damage`.
    fn living_incoming_damage(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        if event.cancelled {
            return Flow::Continue;
        }
        let Ok(entity) = u32::try_from(event.entity) else {
            return Flow::Continue;
        };
        let effects = worn_negate_of(entity);
        if effects.is_empty() {
            return Flow::Continue;
        }
        let damage_type = event.source.damage_type;
        let applications: Vec<(f32, u32)> = effects
            .iter()
            .filter(|effect| damage_type_in_tag(effect.tag, damage_type))
            .map(|effect| (effect.scale, effect.level))
            .collect();
        if applications.is_empty() {
            return Flow::Continue;
        }
        let amount = event.container.new_damage();
        let original = event.container.original();
        let after = negate_damage_after(amount, original, &applications);
        event.container.set_new_damage(after);
        // Upstream cancels a fully negated hit (`< 0.0001`); four level-1
        // pieces reach 3.2, not 0, but the rule is kept honest.
        if after < 0.0001 && original > 0.0 {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    /// `LivingFallEvent`: a worn bounce gear cancels the fall handling
    /// (upstream `GearEvents.onLivingFall` - the cancel is the damage
    /// nullification). The bounce push, the feet wear and the slime sound
    /// have no write surface here: the hook takes no Host. The worn bounce
    /// level and the sneak/glide flags come from [`cache_worn_state`].
    fn living_fall(&self, _context: &dyn LoopContext, event: &mut LivingFallEvent<'_>) -> Flow {
        if event.cancelled || event.kind != "minecraft:player" {
            return Flow::Continue;
        }
        let worn = worn_state_of(event.entity);
        if fall_cancelled(
            worn.bounce_level,
            event.distance,
            worn.suppressing_bounce,
            worn.fall_flying,
        ) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    /// `PlayerTickEvent.Post`: refresh the worn `negate_damage` effects and
    /// fall facts the host-less hooks read (see [`cache_worn_state`]).
    fn player_tick_post(&self, host: HostSide<'_>, event: &mut PlayerTickPostEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        cache_worn_state(host, event.player);
    }
}

/// `Item.appendHoverText`: the assembled gear's stat line, read from the component on the stack.
struct GearTooltip;

#[mod_api::horizon_part]
impl ItemPart for GearTooltip {
    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let Some(record) = gear_record(event.stack) else {
            return;
        };
        event.lines.push((
            Text::literal(stats_line_with_damage(&record, event.stack.damage())),
            STAT_COLOR,
        ));
        event
            .lines
            .push((Text::literal(traits_readout(&record)), STAT_COLOR));
    }
}

/// Rolls a gear's durability traits against one wear event and returns the
/// wear to apply. Draws come from the wearing level's own stream
/// (`LevelRef::with_random`, in vanilla's order — upstream draws from its
/// own stream instead, recorded in `notes.md`); a gear with no durability
/// trait, a non-positive amount, or no readable level consumes no draw and
/// the amount passes through untouched.
fn adjusted_wear_for_level(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    record: &GearRecord,
    amount: i32,
) -> i32 {
    if amount <= 0 {
        return amount;
    }
    let rolls = durability_roll_count(record);
    if rolls == 0 {
        return amount;
    }
    let Some(level) = level else {
        return amount;
    };
    let draws = level.with_random(&mut *host, |random| {
        (0..rolls)
            .map(|_| random.next_float())
            .collect::<Vec<f32>>()
    });
    match draws {
        Some(draws) => durability_adjusted_wear(record, amount, &draws),
        None => amount,
    }
}

/// The wear-modification trait rolls (`DurabilityTraitEffect` upstream):
/// `hook:damage_item` is the pin's mirror of upstream's `Item.damageItem`
/// override, asked once per wear on every engine path (mining — including
/// area extras and the sword template's per-block wear — melee hits,
/// armour hurt, shield blocks, fishing reels, elytra falls), after
/// Unbreaking. The aggregated traits roll sequentially in trait-list order
/// against the running amount; the result is written back to `amount`.
struct GearDurabilityWear;

#[mod_api::horizon_part]
impl ItemPart for GearDurabilityWear {
    fn damage_item(&self, host: &mut dyn ServerHost, event: &mut DamageItemEvent<'_>) -> Flow {
        let Some(record) = gear_record(event.stack) else {
            return Flow::Continue;
        };
        if durability_roll_count(&record) == 0 {
            return Flow::Continue;
        }
        let level = event
            .entity
            .and_then(|living| living.entity().level(&*host));
        event.amount = adjusted_wear_for_level(host, level, &record, event.amount);
        Flow::Continue
    }
}

/// The block-placer trait family (`BlockPlacerTraitEffect.onItemUse`
/// upstream): using a gear on a block places the effect's block on the
/// clicked face (or into the clicked cell when it is replaceable), plays the
/// effect's sound and wears the gear by its `damage_on_use`, rolled through
/// the gear's durability traits at this write site as the ranged release does.
struct GearBlockPlacer;

#[mod_api::horizon_part]
impl ItemPart for GearBlockPlacer {
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let record = gear_record(event.stack)?;
        let effect = block_placer_effects(&record).first().copied()?;
        let player = host.player(event.player)?;
        let level = player.level(&*host)?;
        let clicked = level.block_state(&*host, event.pos)?;
        let replaceable = host.block_states().replaceable(clicked)?;
        let target = block_placement_target(event.pos, event.face, replaceable);
        let target_state = level.block_state(&*host, target)?;
        if !host
            .block_states()
            .replaceable(target_state)
            .unwrap_or(false)
        {
            return None;
        }
        // Upstream's gate: a gear too worn for the effect consumes the use
        // without placing anything (its particles are not carried).
        if !block_placer_can_use(
            event.stack.damage(),
            record.stats.durability,
            effect.damage_on_use,
        ) {
            return Some(InteractionResult::Success);
        }
        let state = host.block_state_id(effect.block)?;
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        if !matches!(level.set_block(host, target, state, flags), Ok(true)) {
            return None;
        }
        let at = [
            f64::from(event.pos[0]) + 0.5,
            f64::from(event.pos[1]) + 0.5,
            f64::from(event.pos[2]) + 0.5,
        ];
        let _ = level.play_sound(
            host,
            effect.sound,
            at,
            SoundSource::Blocks,
            effect.volume,
            effect.pitch,
        );
        if !player.is_creative(&*host).unwrap_or(false) && effect.damage_on_use > 0 {
            let wear = adjusted_wear_for_level(host, Some(level), &record, effect.damage_on_use);
            wear_held_gear(host, player, event.stack, &record, wear);
        }
        Some(InteractionResult::Success)
    }
}

/// Applies `wear` to the held gear's carried stack (the ranged release's slot
/// write): the stack is found by item and components, damaged, and removed
/// when the wear reaches the folded durability.
fn wear_held_gear(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    held: &ItemStack,
    record: &GearRecord,
    wear: i32,
) {
    if wear <= 0 {
        return;
    }
    let Some(slots) = player.inventory_slots(&*host) else {
        return;
    };
    for (slot, carried) in slots {
        if carried.same_item(held) && carried.same_components(held) {
            let damage = carried.damage() + wear as u32;
            let next = if damage >= record.stats.durability {
                None
            } else {
                let mut stack = carried.clone();
                stack.set_damage(damage);
                Some(stack)
            };
            let _ = player.set_inventory_slot(&mut *host, slot, next);
            break;
        }
    }
}

/// The self-repair renewal (`SelfRepairTraitEffect.inventoryTick`
/// upstream): on every 20th player tick, a survival player's carried
/// gear carrying a self-repair effect (stellar, or renew where an
/// instance exists) rolls once per effect and restores the rolled
/// damage in place. The cadence reads the level's game time:
/// upstream's `player.tickCount % 20` has no equivalent at this pin
/// because `EntityRef::tick_count` refuses players (it answers for
/// mobs, item entities, experience orbs and minecarts only;
/// `native_entity_state.rs` and its own test
/// `assert_eq!(player.tick_count(game), None)`), so `game_time % 20`
/// gives the same once-per-second period, phase-shifted. Draws come
/// from the player's level stream, as for the durability rolls
/// (upstream draws from its own stream — recorded deviation in
/// `notes.md`); off cadence, in creative (upstream's instabuild early
/// return in `attemptDamage`) and for a gear with no self-repair
/// trait, no draw is consumed and the stack is untouched. The
/// write-back goes through the inventory slot write the assembly and
/// ranged-wear paths already prove in game, matching the ticked stack
/// by item, components and current damage (identical stacks are
/// interchangeable, so the first match is the ticked one).
struct GearSelfRepair;

#[mod_api::horizon_part]
impl ItemPart for GearSelfRepair {
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let Some(record) = gear_record(event.stack) else {
            return;
        };
        let rolls = self_repair_roll_count(&record);
        if rolls == 0 {
            return;
        }
        let Some(player) = host.players().acting_player() else {
            return;
        };
        let creative = player.is_creative(&*host).unwrap_or(false);
        if creative {
            return;
        }
        let Some(level) = player.level(&*host) else {
            return;
        };
        let Some(game_time) = level.game_time(&*host) else {
            return;
        };
        let tick = game_time.rem_euclid(20) as i32;
        if !self_repair_due(tick) {
            return;
        }
        let damage = event.stack.damage();
        if damage == 0 {
            return;
        }
        let draws = level.with_random(&mut *host, |random| {
            (0..rolls)
                .map(|_| random.next_float())
                .collect::<Vec<f32>>()
        });
        let Some(draws) = draws else {
            return;
        };
        let repaired = self_repair_damage_after(&record, damage, tick, creative, &draws);
        if repaired == damage {
            return;
        }
        for (slot, carried) in player.inventory_slots(&*host).unwrap_or_default() {
            if carried.same_item(event.stack)
                && carried.same_components(event.stack)
                && carried.damage() == damage
            {
                let mut stack = carried.clone();
                stack.set_damage(repaired);
                let _ = player.set_inventory_slot(&mut *host, slot, Some(stack));
                break;
            }
        }
    }
}

/// The item-magnet pull (`ItemMagnetTraitEffect.inventoryTick` upstream):
/// while a magnet-carrying gear is equipped, each magnet effect on it
/// queries the dropped items in a box around the player, keeps the ones
/// strictly inside the effect's range (`distanceToSqr < range * range`),
/// and adds the effect's pull vector to the velocity of every eligible
/// item (no pickup delay, item filter). Crouching disables it
/// (`magnetPullDisabledOnCrouch` default true). Recorded deviations in
/// `notes.md`: pushes apply per part instead of upstream's per-tick
/// max-force dedup (`MagnetPullTracker` needs an end-of-level-tick hook
/// this pin does not have), and the `PreventRemoteMovement`
/// persistent-data flag is not read.
struct GearMagnet;

#[mod_api::horizon_part]
impl ItemPart for GearMagnet {
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let Some(record) = gear_record(event.stack) else {
            return;
        };
        let effects = magnet_effects(&record);
        if effects.is_empty() {
            return;
        }
        // Upstream's isEquipped (the stack occupies an equipment slot):
        // the held slot (`selected`), the off hand (-106), or a worn
        // armour slot in every numbering the pin exposes them under
        // (the same ranges as `GearWielderEffect`). A stack carried in a
        // non-selected hotbar slot or the main inventory is not equipped.
        let equipped = event.selected
            || event.slot == -106
            || (100..=103).contains(&event.slot)
            || (36..=39).contains(&event.slot)
            || (500..=503).contains(&event.slot);
        if !equipped {
            return;
        }
        let Some(player) = host.players().acting_player() else {
            return;
        };
        let crouching = player.entity().is_crouching(&*host).unwrap_or(false);
        if magnet_pull_disabled(crouching) {
            return;
        }
        let Some(player_pos) = player.entity().position(&*host) else {
            return;
        };
        let Some(level) = player.level(&*host) else {
            return;
        };
        for effect in effects {
            let range = f64::from(effect.range);
            // Upstream's AABB: player ± range, one block wider on the
            // positive side; the range itself is filtered below.
            let min = [
                player_pos[0] - range,
                player_pos[1] - range,
                player_pos[2] - range,
            ];
            let max = [
                player_pos[0] + range + 1.0,
                player_pos[1] + range + 1.0,
                player_pos[2] + range + 1.0,
            ];
            let Some(entities) = level.entities_in(&*host, min, max) else {
                continue;
            };
            for entity in entities {
                let Some(item) = host.item_entity(entity) else {
                    continue;
                };
                let Some(item_pos) = entity.position(&*host) else {
                    continue;
                };
                if !magnet_in_range(item_pos, player_pos, effect.range) {
                    continue;
                }
                let Some(delay) = item.pickup_delay(&*host) else {
                    continue;
                };
                let Some(stack) = item.stack(&*host) else {
                    continue;
                };
                let affected = effect
                    .affected_tag
                    .is_none_or(|tag| item_in_tag(&*host, stack.item(), tag));
                if !magnet_can_pull(delay, affected) {
                    continue;
                }
                let Some(current) = entity.velocity(&*host) else {
                    continue;
                };
                let pull = magnet_pull(item_pos, player_pos, effect.pull_strength);
                let _ = entity.set_velocity(&mut *host, magnet_velocity_after(current, pull));
            }
        }
    }
}

/// Whether `item` is in the server's merged item tag `tag` (the
/// bibliocraft pattern; unknown tags answer false).
fn item_in_tag(host: &dyn Host, item: mod_api::ItemKey, tag: &str) -> bool {
    let Ok(tag_id) = Identifier::parse(tag) else {
        return false;
    };
    let Some(key) = host.tags().key(&tag_id) else {
        return false;
    };
    host.tags().is_in_tag(item, key).unwrap_or(false)
}

/// Whether `block` is in the server's merged block tag `tag` (the same
/// pattern as [`item_in_tag`]: the tag's member list is read, since the
/// pin's `Tags` has no block-membership query; unknown tags answer false).
fn block_in_tag(host: &dyn Host, block: mod_api::BlockKey, tag: &str) -> bool {
    let Ok(tag_id) = Identifier::parse(tag) else {
        return false;
    };
    let Some(key) = host.tags().key(&tag_id) else {
        return false;
    };
    host.tags()
        .blocks(key)
        .is_some_and(|members| members.contains(&block))
}

/// One worn `negate_damage` application: the damage-type tag it protects
/// against, its scale and the aggregated trait level of the piece carrying
/// it.
#[derive(Clone, Copy)]
struct WornNegate {
    tag: &'static str,
    scale: f32,
    level: u32,
}

/// One player's worn state, read once per tick: the `negate_damage`
/// applications and the fall facts `living_fall` needs (that hook carries no
/// Host either).
#[derive(Clone, Default)]
struct WornState {
    negates: Vec<WornNegate>,
    bounce_level: u32,
    suppressing_bounce: bool,
    fall_flying: bool,
}

/// The worn state per entity id, refreshed on the player tick.
/// `living_incoming_damage` and `living_fall` carry no Host (`LevelRandomHost`
/// has no entity access; the fall hook gets only a loop context), so neither
/// can read the victim's armour itself - the `extended_industrialization`
/// quantum pattern. A player's four armour slots and the two fall flags are
/// read once a tick and the entry is overwritten in place.
static WORN_STATE: Mutex<Vec<(u32, WornState)>> = Mutex::new(Vec::new());

/// Reads `player`'s four armour slots and fall flags and stores them for the
/// hooks that cannot read the entity.
fn cache_worn_state(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let mut state = WornState {
        // `Entity.isSuppressingBounce` is the sneak input (the pin's own
        // restitution reads exactly `shift_key_down`).
        suppressing_bounce: player.entity().is_shift_key_down(&*host).unwrap_or(false),
        // `LivingEntity.isFallFlying` is the elytra glide flag.
        fall_flying: living.is_gliding(&*host).unwrap_or(false),
        ..WornState::default()
    };
    for slot in [
        EquipmentSlot::Feet,
        EquipmentSlot::Legs,
        EquipmentSlot::Chest,
        EquipmentSlot::Head,
    ] {
        let Some(record) = living
            .equipment(&*host, slot)
            .and_then(|stack| gear_record(&stack))
        else {
            continue;
        };
        state.bounce_level = state.bounce_level.max(worn_bounce_level(&record));
        for trait_ in record_traits(&record) {
            for effect in negate_damage_mods(trait_.id) {
                state.negates.push(WornNegate {
                    tag: effect.damage_type_tag,
                    scale: effect.negated_damage_scale,
                    level: trait_.level,
                });
            }
        }
    }
    let id = player.entity().id();
    let mut cache = WORN_STATE
        .lock()
        .expect("the worn state cache lock is held");
    match cache.iter_mut().find(|(entity, _)| *entity == id) {
        Some((_, worn)) => *worn = state,
        None => cache.push((id, state)),
    }
}

/// The worn state cached for `entity` (defaults when it was never a ticking
/// player).
fn worn_state_of(entity: u32) -> WornState {
    WORN_STATE
        .lock()
        .expect("the worn state cache lock is held")
        .iter()
        .find(|(id, _)| *id == entity)
        .map(|(_, worn)| worn.clone())
        .unwrap_or_default()
}

/// The worn `negate_damage` applications cached for `entity`.
fn worn_negate_of(entity: u32) -> Vec<WornNegate> {
    worn_state_of(entity).negates
}

/// The wielder-effect keys, resolved at registration (the registry
/// is fixed until restart, so a key taken once stays valid).
static RESISTANCE_KEY: OnceLock<EffectKey> = OnceLock::new();
static WATER_BREATHING_KEY: OnceLock<EffectKey> = OnceLock::new();
static SPEED_KEY: OnceLock<EffectKey> = OnceLock::new();
static JUMP_BOOST_KEY: OnceLock<EffectKey> = OnceLock::new();

fn wielder_effect_key(effect_id: &str) -> Option<EffectKey> {
    match effect_id {
        "minecraft:resistance" => RESISTANCE_KEY.get().copied(),
        "minecraft:water_breathing" => WATER_BREATHING_KEY.get().copied(),
        "minecraft:speed" => SPEED_KEY.get().copied(),
        "minecraft:jump_boost" => JUMP_BOOST_KEY.get().copied(),
        _ => None,
    }
}

/// The armour wielder-effect part (`WielderEffectTraitEffect`): on
/// the worn armour pieces' inventory tick, every tenth level tick
/// (`game_time % 10` - the pin refuses the player's tick count, the
/// self-repair finding), count worn pieces carrying each trait and
/// apply the jar effect for the count. Deviation from upstream: the
/// trigger is the armour slots only (upstream also fires for a held
/// armour piece, whose count still reads the worn set) - see `notes.md`.
struct GearWielderEffect;

#[mod_api::horizon_part]
impl ItemPart for GearWielderEffect {
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        // Armour slots in every numbering the pin exposes them under
        // (Inventory save 100..=103 per the hook doc; the inventory
        // readback's 36..=39 and 500..=503 accepted too - the part is
        // armour-item-scoped, so a stray range can only over-fire,
        // never misfire on a non-armour stack).
        if !(100..=103).contains(&event.slot)
            && !(36..=39).contains(&event.slot)
            && !(500..=503).contains(&event.slot)
        {
            return;
        }
        let Some(player) = host.players().acting_player() else {
            return;
        };
        let Some(level) = player.level(&*host) else {
            return;
        };
        let Some(game_time) = level.game_time(&*host) else {
            return;
        };
        if !wielder_refresh_due(wielder_refresh_tick(game_time)) {
            return;
        }
        let Some(living) = host.living(player.entity()) else {
            return;
        };
        let mut worn: Vec<Vec<&'static str>> = Vec::with_capacity(4);
        for slot in [
            EquipmentSlot::Feet,
            EquipmentSlot::Legs,
            EquipmentSlot::Chest,
            EquipmentSlot::Head,
        ] {
            let traits = living
                .equipment(&*host, slot)
                .and_then(|stack| gear_record(&stack))
                .map(|record| {
                    record_traits(&record)
                        .iter()
                        .map(|trait_| trait_.id)
                        .collect::<Vec<&'static str>>()
                })
                .unwrap_or_default();
            worn.push(traits);
        }
        let worn_refs: Vec<&[&str]> = worn.iter().map(Vec::as_slice).collect();
        for application in wielder_applications(&worn_refs) {
            let Some(key) = wielder_effect_key(application.effect_id) else {
                continue;
            };
            let effect = ActiveEffect::new(
                key,
                application.duration,
                application.amplifier,
                true,
                false,
                true,
            );
            let _ = living.add_effect(host, &effect);
        }
    }
}

/// The bow's use duration when drawn: held until let go, as vanilla's
/// bow (72000 ticks), so a right-click hold charges the bow.
const BOW_USE_DURATION: i32 = 72_000;

/// The vanilla arrow item a Silent Gear bow draws. (Further
/// `#minecraft:arrows` members — spectral/tipped arrows — are not
/// exercised; a vanilla arrow contributes the 1.0 `getArrowDamage`
/// upstream gives non-gear ammo. A gear arrow (`silentgear:arrow`))
/// contributes its folded `ranged_damage` instead — see [`carried_ammo`].)
const VANILLA_ARROW: &str = "minecraft:arrow";

/// What a ranged release found to shoot: the ammo's ranged-damage
/// contribution (`GearRangedWeapon.getArrowDamage` — 1.0 for a vanilla
/// arrow, the folded `ranged_damage` for a gear arrow), the velocity
/// multiplier the shot flies at (the gear arrow's folded projectile
/// speed, 1.0 for vanilla), and for a gear arrow the slot and stack it
/// was found in (consumed by count on a fired shot, and carried as the
/// summoned arrow's pickup stack).
struct CarriedAmmo {
    damage: f32,
    speed_multiplier: f32,
    gear_slot: Option<u32>,
    gear_stack: Option<ItemStack>,
}

/// Finds the ammo a bow/crossbow release shoots, gear arrows first
/// (recorded deviation: upstream searches the `#minecraft:arrows` tag in
/// inventory order; this port's parts search the carried slots for a gear
/// arrow stack first, then a vanilla arrow). `None` when neither is
/// carried.
fn carried_ammo(host: &dyn ServerHost, player: PlayerRef) -> Option<CarriedAmmo> {
    let slots = player.inventory_slots(host)?;
    let mut vanilla = false;
    for (slot, stack) in &slots {
        if !carried_slot(*slot) {
            continue;
        }
        let id = stack.item().id(host);
        if id == ARROW
            && let Some(record) = gear_record(stack)
            && record.gear_type == ARROW
        {
            return Some(CarriedAmmo {
                damage: record.stats.ranged_damage,
                speed_multiplier: arrow_speed_multiplier(&record.stats),
                gear_slot: Some(*slot),
                gear_stack: Some(stack.clone()),
            });
        }
        if id == VANILLA_ARROW {
            vanilla = true;
        }
    }
    vanilla.then_some(CarriedAmmo {
        damage: 1.0,
        speed_multiplier: 1.0,
        gear_slot: None,
        gear_stack: None,
    })
}

/// `Item.getUseDuration` / `Item.releaseUsing` for `silentgear:bow`:
/// this part carries the draw itself (the theurgy rod's pattern —
/// `use_duration` answers 72000, `release_using` computes the shot
/// from the folded component with [`runtime::bow_shot`] and summons
/// the arrow with the folded base damage). The pin's engine bow path
/// also runs for a content item copied from `minecraft:bow`
/// ([`ItemInfo::is`]), so [`Mod::arrow_loose`] cancels that shot;
/// this part is the one release.
struct BowRelease;

#[mod_api::horizon_part]
impl ItemPart for BowRelease {
    fn use_duration(&self, _host: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = BOW_USE_DURATION;
    }

    fn release_using(&self, host: HostSide<'_>, event: &mut ReleaseUsingEvent<'_>) {
        let HostSide::Server(host) = host else {
            return;
        };
        bow_release(host, event);
    }
}

/// The unit view vector of a vanilla look (`Entity.getViewVector`).
fn view_vector(yaw: f32, pitch: f32) -> [f64; 3] {
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ]
}

/// `Item.getUseDuration` / `Item.releaseUsing` for
/// `silentgear:crossbow`: the pin's vanilla crossbow paths (use,
/// charge tick, release, duration, animation) all match the exact
/// item id `minecraft:crossbow`, so a templated mod crossbow never
/// charges through them and this part carries the charged shot
/// itself — the bow's release-part route, with the crossbow's own
/// charge threshold ([`crossbow_shot`]) in place of the bow's
/// draw curve. Deviation: upstream shoots on the click *after* the
/// charge completes and stays loaded; here the release ending a
/// long-enough hold shoots (see `notes.md`).
struct CrossbowRelease;

#[mod_api::horizon_part]
impl ItemPart for CrossbowRelease {
    fn use_duration(&self, _host: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = BOW_USE_DURATION;
    }

    fn release_using(&self, host: HostSide<'_>, event: &mut ReleaseUsingEvent<'_>) {
        let HostSide::Server(host) = host else {
            return;
        };
        crossbow_release(host, event);
    }
}

/// Lets go of a drawn Silent Gear bow: with charge from the use's
/// time left and a vanilla arrow carried (creative draws without),
/// summons one `minecraft:arrow` at the shooter's eyes with the
/// folded velocity and base damage, wears the bow one point
/// (survival; it breaks at its folded durability) and consumes one
/// arrow (survival). A shot that cannot be summoned costs nothing.
fn bow_release(host: &mut dyn ServerHost, event: &mut ReleaseUsingEvent<'_>) {
    let Some(record) = gear_record(event.stack) else {
        return;
    };
    if record.gear_type != BOW {
        return;
    }
    let Some(player) = host.players().acting_player() else {
        return;
    };
    let charge = (BOW_USE_DURATION - event.time_left).max(0);
    // Gear ammo first (its folded ranged contribution and speed), else a
    // vanilla arrow's 1.0; creative draws without ammo shoot vanilla.
    let creative = player.is_creative(&*host).unwrap_or(false);
    let ammo = carried_ammo(&*host, player);
    let (ammo_damage, speed_multiplier) = match &ammo {
        Some(found) => (found.damage, found.speed_multiplier),
        None if creative => (1.0, 1.0),
        None => return,
    };
    let Some((velocity_factor, base_damage)) = bow_shot(&record.stats, charge, ammo_damage) else {
        return;
    };
    let critical = velocity_factor >= 1.0;
    let speed = f64::from(velocity_factor) * 3.0 * f64::from(speed_multiplier);
    fire_ranged_shot(
        host,
        event,
        player,
        &record,
        RangedShot {
            speed,
            base_damage,
            critical,
        },
        ammo,
    );
}

/// Lets go of a charged Silent Gear crossbow (see [`CrossbowRelease`]):
/// the shot fires only when the hold reached the folded charge time
/// ([`crossbow_shot`]); the summoned arrow flies at the fixed
/// crossbow power and is always critical, as vanilla's are.
fn crossbow_release(host: &mut dyn ServerHost, event: &mut ReleaseUsingEvent<'_>) {
    let Some(record) = gear_record(event.stack) else {
        return;
    };
    if record.gear_type != CROSSBOW {
        return;
    }
    let Some(player) = host.players().acting_player() else {
        return;
    };
    let charge = (BOW_USE_DURATION - event.time_left).max(0);
    let creative = player.is_creative(&*host).unwrap_or(false);
    let ammo = carried_ammo(&*host, player);
    let (ammo_damage, speed_multiplier) = match &ammo {
        Some(found) => (found.damage, found.speed_multiplier),
        None if creative => (1.0, 1.0),
        None => return,
    };
    let Some((power, base_damage)) = crossbow_shot(&record.stats, charge, ammo_damage) else {
        return;
    };
    fire_ranged_shot(
        host,
        event,
        player,
        &record,
        RangedShot {
            speed: f64::from(power) * f64::from(speed_multiplier),
            base_damage,
            critical: true,
        },
        ammo,
    );
}

/// `Item.getUseDuration` / `Item.releaseUsing` for
/// `silentgear:trident`: the pin's vanilla trident paths (use, use
/// tick, release) all match the exact item id `minecraft:trident`
/// only, so a templated mod trident never throws through them and
/// this part carries the throw itself — the bow's release-part route.
/// Deviations at this pin (see `notes.md`): a player's thrown
/// trident damage is fixed at 8.0 (the folded projectile damage,
/// iron 7.5 / diamond 10.5, has no per-stack surface), and a riptide
/// trident's spin attack is not driven (a riptide hold releases to
/// nothing here).
struct TridentRelease;

#[mod_api::horizon_part]
impl ItemPart for TridentRelease {
    fn use_duration(&self, _host: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = BOW_USE_DURATION;
    }

    fn release_using(&self, host: HostSide<'_>, event: &mut ReleaseUsingEvent<'_>) {
        let HostSide::Server(host) = host else {
            return;
        };
        trident_release(host, event);
    }
}

/// Lets go of a charged Silent Gear trident (see [`TridentRelease`]):
/// once the hold reached the folded throw time
/// ([`runtime::trident_shot`]), summons one `minecraft:trident`
/// carrying the worn stack itself (one wear, as upstream's
/// `hurtAndBreak` before the spawn) at the folded velocity; in
/// survival the held slot empties (the thrown copy is the held
/// stack), in creative it keeps the worn copy. A throw that cannot
/// be summoned, or whose next wear would break the trident, costs
/// nothing.
fn trident_release(host: &mut dyn ServerHost, event: &mut ReleaseUsingEvent<'_>) {
    let Some(record) = gear_record(event.stack) else {
        return;
    };
    if record.gear_type != TRIDENT {
        return;
    }
    if riptide_level(event.stack) > 0 {
        // Upstream spin-attacks a riptide trident in water or rain;
        // that surface is blocked at this pin (see `notes.md`), so a
        // riptide hold releases to nothing rather than throwing.
        return;
    }
    let Some(player) = host.players().acting_player() else {
        return;
    };
    let charge = (BOW_USE_DURATION - event.time_left).max(0);
    let Some(velocity) = trident_shot(&record.stats, charge) else {
        return;
    };
    // The throw's one wear rolls the gear's durability traits like any
    // other (`GearTridentItem.damageItem` upstream); the glue writes it
    // itself here, so the roll happens here too.
    let throw_level = player.level(&*host);
    let wear = adjusted_wear_for_level(host, throw_level, &record, 1);
    let worn_damage = event.stack.damage() + wear as u32;
    if worn_damage >= record.stats.durability {
        return;
    }
    let creative = player.is_creative(&*host).unwrap_or(false);
    let Some(slots) = player.inventory_slots(&*host) else {
        return;
    };
    let Some((slot, _)) = slots.iter().find(|(_, carried)| {
        carried.same_item(event.stack) && carried.same_components(event.stack)
    }) else {
        return;
    };
    let slot = *slot;
    let entity = player.entity();
    let Some(eye) = entity.eye_position(&*host) else {
        return;
    };
    let Some([yaw, pitch]) = entity.rotation(&*host) else {
        return;
    };
    let look = view_vector(yaw, pitch);
    let speed = f64::from(velocity);
    let motion = [look[0] * speed, look[1] * speed, look[2] * speed];
    let start = [eye[0], eye[1] - 0.1, eye[2]];
    let mut worn = event.stack.clone();
    worn.set_damage(worn_damage);
    let Some(item_nbt) = worn.to_nbt(&*host) else {
        return;
    };
    let mut nbt: Compound = [
        (
            "Motion".into(),
            Tag::List(vec![
                Tag::Double(motion[0].to_bits()),
                Tag::Double(motion[1].to_bits()),
                Tag::Double(motion[2].to_bits()),
            ]),
        ),
        ("pickup".into(), Tag::Byte(if creative { 2 } else { 1 })),
        ("item".into(), Tag::Compound(item_nbt)),
    ]
    .into_iter()
    .collect();
    if let Some(uuid) = entity.uuid(&mut *host) {
        // `Projectile`'s Owner is a vanilla UUID int array; a tag list
        // does not parse and the trident loads ownerless.
        nbt.insert(
            "Owner".into(),
            Tag::IntArray(vec![
                (uuid >> 96) as i32,
                (uuid >> 64) as i32,
                (uuid >> 32) as i32,
                uuid as i32,
            ]),
        );
    }
    let Some(id) = host.summon(host.dimension(), "minecraft:trident", start, nbt) else {
        return;
    };
    let _ = id;
    let next = if creative { Some(worn) } else { None };
    let _ = player.set_inventory_slot(&mut *host, slot, next);
    event.used = true;
}

/// The `minecraft:enchantments` component descriptor, for the one
/// enchantment read this port makes (riptide, above). The 26.3 shape
/// is the bare level map; a pre-1.21.5 `{levels: {…}}` wrapper reads
/// through the same map.
struct EnchantmentsTag;

impl Component for EnchantmentsTag {
    type Value = Tag;

    fn id(&self) -> &str {
        "minecraft:enchantments"
    }

    fn decode(&self, value: &Tag) -> Option<Tag> {
        matches!(value, Tag::Compound(_)).then(|| value.clone())
    }

    fn encode(&self, value: Tag) -> Tag {
        value
    }
}

/// The riptide level on a stack (0 when unriptide-enchanted or the
/// component cannot be read).
fn riptide_level(stack: &ItemStack) -> i32 {
    let Some(data) = stack.get(&EnchantmentsTag) else {
        return 0;
    };
    let Tag::Compound(map) = &data else {
        return 0;
    };
    let wrapped = map
        .iter()
        .find(|(key, _)| key.to_string_lossy() == "levels")
        .and_then(|(_, value)| match value {
            Tag::Compound(inner) => Some(inner),
            _ => None,
        });
    let levels = wrapped.unwrap_or(map);
    levels
        .iter()
        .find(|(key, _)| key.to_string_lossy() == "minecraft:riptide")
        .and_then(|(_, value)| match value {
            Tag::Int(level) => Some(*level),
            _ => None,
        })
        .unwrap_or(0)
}

/// One computed ranged shot: its flight speed, the arrow's base damage
/// (already folded with the ammo contribution), and whether it flies
/// critical.
struct RangedShot {
    speed: f64,
    base_damage: f32,
    critical: bool,
}

/// Summons one vanilla arrow for a ranged gear release (the shot's
/// parameters in [`RangedShot`], the ammo it was found with in `ammo`),
/// wears the drawn gear one point and consumes one arrow, both in
/// survival only. A shot that cannot be summoned costs nothing.
fn fire_ranged_shot(
    host: &mut dyn ServerHost,
    event: &mut ReleaseUsingEvent<'_>,
    player: PlayerRef,
    record: &GearRecord,
    shot: RangedShot,
    ammo: Option<CarriedAmmo>,
) {
    let speed = shot.speed;
    let base_damage = shot.base_damage;
    let critical = shot.critical;
    let creative = player.is_creative(&*host).unwrap_or(false);
    if !creative && ammo.is_none() {
        return;
    }
    let entity = player.entity();
    let Some(eye) = entity.eye_position(&*host) else {
        return;
    };
    let Some([yaw, pitch]) = entity.rotation(&*host) else {
        return;
    };
    let look = view_vector(yaw, pitch);
    let motion = [look[0] * speed, look[1] * speed, look[2] * speed];
    let start = [eye[0], eye[1] - 0.1, eye[2]];
    let mut nbt: Compound = [(
        "Motion".into(),
        Tag::List(vec![
            Tag::Double(motion[0].to_bits()),
            Tag::Double(motion[1].to_bits()),
            Tag::Double(motion[2].to_bits()),
        ]),
    )]
    .into_iter()
    .collect();
    if let Some(uuid) = entity.uuid(&mut *host) {
        nbt.insert(
            "Owner".into(),
            Tag::List(vec![Tag::Int((uuid >> 64) as i32), Tag::Int(uuid as i32)]),
        );
    }
    if let Some(gear_stack) = ammo.as_ref().and_then(|found| found.gear_stack.as_ref()) {
        // Upstream's `GearArrowEntity` carries the ammo stack itself as
        // its pickup stack (`setArrowStack`, count 1): a gear arrow shot
        // is picked back up as the gear arrow it was.
        let mut one = gear_stack.clone();
        let _ = one.set_count(1);
        if let Some(item_nbt) = one.to_nbt(&*host) {
            nbt.insert("item".into(), Tag::Compound(item_nbt));
        }
    }
    let Some(id) = host.summon(host.dimension(), "minecraft:arrow", start, nbt) else {
        return;
    };
    if let Some(projectile) = host.entity(id).and_then(|arrow| host.projectile(arrow)) {
        let _ = projectile.set_base_damage(&mut *host, f64::from(base_damage));
        // The summoned arrow starts non-critical; vanilla marks a
        // full-power bow shot (and every crossbow shot) critical.
        if critical {
            let _ = projectile.set_critical(&mut *host, true);
        }
    }
    if !creative {
        // One wear on the drawn gear (the stack the release names),
        // removed when it reaches the folded durability; one arrow
        // consumed from the carried slots. The wear rolls the gear's
        // durability traits here because the glue applies it itself
        // (upstream's `hurtAndBreak` would roll them in `damageItem`).
        let shot_level = player.level(&*host);
        let wear = adjusted_wear_for_level(host, shot_level, record, 1);
        if let Some(slots) = player.inventory_slots(&*host) {
            for (slot, carried) in slots {
                if carried.same_item(event.stack) && carried.same_components(event.stack) {
                    let damage = carried.damage() + wear as u32;
                    let next = if damage >= record.stats.durability {
                        None
                    } else {
                        let mut stack = carried.clone();
                        stack.set_damage(damage);
                        Some(stack)
                    };
                    let _ = player.set_inventory_slot(&mut *host, slot, next);
                    break;
                }
            }
        }
        match ammo.as_ref().and_then(|found| found.gear_slot) {
            Some(slot) => {
                // One gear arrow spent from the stack it was found in.
                if let Some(slots) = player.inventory_slots(&*host)
                    && let Some((_, stack)) = slots.iter().find(|(found, _)| *found == slot)
                {
                    let split = stack.clone().split(1);
                    let _ = player.set_inventory_slot(&mut *host, slot, split.remainder);
                }
            }
            None => {
                let _ = take_one(host, player, VANILLA_ARROW);
            }
        }
    }
    event.used = true;
}

// ---------------------------------------------------------------------------
// The `silentgear:gear` component
// ---------------------------------------------------------------------------

/// The `silentgear:gear` component: the gear type, its parts and their folded stats, as the one
/// compound the retired port's `native_set_component` wrote.
struct GearTag;

impl Component for GearTag {
    type Value = Tag;

    fn id(&self) -> &str {
        COMPONENT
    }

    /// Only a compound is this component: anything else on a stack is not a gear record and is
    /// read as "not assembled Silent Gear" rather than guessed at.
    fn decode(&self, value: &Tag) -> Option<Tag> {
        matches!(value, Tag::Compound(_)).then(|| value.clone())
    }

    fn encode(&self, value: Tag) -> Tag {
        value
    }
}

/// Reads the gear record a stack carries.
fn gear_record(stack: &ItemStack) -> Option<GearRecord> {
    let tag = stack.get(&GearTag)?;
    let fields = tag_to_fields(&tag)?;
    GearRecord::decode(&fields).ok()
}

/// Writes a gear record into a stack's component patch; whether the stack took it.
fn write_gear(stack: &mut ItemStack, record: &GearRecord) -> bool {
    stack.set(&GearTag, fields_to_tag(&record.encode())).is_ok()
}

/// Converts the runtime's flat component pairs into NBT.
fn fields_to_tag(fields: &[(String, Value)]) -> Tag {
    Tag::compound(
        fields
            .iter()
            .map(|(key, value)| (key.as_str(), value_to_tag(value))),
    )
}

fn value_to_tag(value: &Value) -> Tag {
    match value {
        Value::Int(number) => Tag::Int(*number as i32),
        Value::Double(number) => Tag::Double(number.to_bits()),
        Value::Str(text) => Tag::String(text.as_str().into()),
        Value::List(items) => Tag::List(items.iter().map(value_to_tag).collect()),
        Value::Compound(pairs) => Tag::compound(
            pairs
                .iter()
                .map(|(key, value)| (key.as_str(), value_to_tag(value))),
        ),
    }
}

/// Converts an NBT compound back into the runtime's flat pairs.
fn tag_to_fields(tag: &Tag) -> Option<Vec<(String, Value)>> {
    let Tag::Compound(pairs) = tag else {
        return None;
    };
    Some(
        pairs
            .iter()
            .map(|(key, value)| (key.to_string_lossy(), tag_to_value(value)))
            .collect(),
    )
}

fn tag_to_value(tag: &Tag) -> Value {
    match tag {
        Tag::Byte(number) => Value::Int(i64::from(*number)),
        Tag::Short(number) => Value::Int(i64::from(*number)),
        Tag::Int(number) => Value::Int(i64::from(*number)),
        Tag::Long(number) => Value::Int(*number),
        Tag::Float(number) => Value::Double(f64::from(f32::from_bits(*number))),
        Tag::Double(number) => Value::Double(f64::from_bits(*number)),
        Tag::String(text) => Value::Str(text.to_string_lossy()),
        Tag::List(items) => Value::List(items.iter().map(tag_to_value).collect()),
        Tag::Compound(pairs) => Value::Compound(
            pairs
                .iter()
                .map(|(key, value)| (key.to_string_lossy(), tag_to_value(value)))
                .collect(),
        ),
        _ => Value::Str(String::new()),
    }
}

// ---------------------------------------------------------------------------
// The command
// ---------------------------------------------------------------------------

/// The action a dispatched usage stands for. `literals` is the literal path the dispatcher
/// parsed (the command name and its subcommands); the typed arguments carry the words the old
/// glue split out of the raw line.
fn action_of(literals: &[String], arguments: &[CommandArgument]) -> Action {
    match literals {
        [root] if is_root(root) => Action::Help,
        [root, sub] if is_root(root) => match sub.as_str() {
            "help" => Action::Help,
            "stats" => Action::Stats,
            "assemble" => match (
                word_argument(arguments, "gear"),
                word_argument(arguments, "head"),
                word_argument(arguments, "rod"),
            ) {
                (Some(gear), Some(head), Some(rod)) => Action::Assemble {
                    gear,
                    head,
                    rod,
                    cord: word_argument(arguments, "cord"),
                },
                _ => Action::Unknown,
            },
            _ => Action::Unknown,
        },
        _ => Action::Unknown,
    }
}

/// Whether `literal` is this mod's command root (upstream accepts `sg` as well).
fn is_root(literal: &str) -> bool {
    literal == "silentgear" || literal == "sg"
}

/// The word argument `name`, if the dispatcher resolved one.
fn word_argument(arguments: &[CommandArgument], name: &str) -> Option<String> {
    match arguments
        .iter()
        .rev()
        .find(|argument| argument.name == name)
        .map(|argument| &argument.value)
    {
        Some(CommandArgumentValue::String(word)) => Some(word.clone()),
        _ => None,
    }
}

/// The player a command came from; the console and command blocks have none.
fn command_player(source: &CommandSource) -> Option<PlayerRef> {
    match source {
        CommandSource::Player { player, .. } => Some(*player),
        _ => None,
    }
}

/// The held stack's stat block, as `/silentgear stats` answers it.
fn stats_text(host: &dyn ServerHost, player: PlayerRef) -> String {
    let Some(held) = held_item(host, player) else {
        return "Hold a Silent Gear tool first.".to_owned();
    };
    match gear_record(&held) {
        Some(record) => stats_line_with_damage(&record, held.damage()),
        None => format!("{} is not assembled Silent Gear.", held.item().id(host)),
    }
}

/// The stack in the player's main hand.
fn held_item(host: &dyn ServerHost, player: PlayerRef) -> Option<ItemStack> {
    let living = host.living(player.entity())?;
    living.hand_item(host, Hand::Main)
}

/// The player, held stack and gear record of the player entity
/// `player_id` is mining with, for the break-speed hook. On the server
/// that is the acting player (its state is swapped in), else the online
/// player with that entity id; on the client only the local player
/// mines, so it is that player when the ids match.
fn held_gear(host: &HostSide<'_>, player_id: u32) -> Option<(PlayerRef, ItemStack, GearRecord)> {
    let (player, base): (PlayerRef, &dyn Host) = match host {
        HostSide::Server(server) => {
            let players = server.players();
            let player = players
                .acting_player()
                .filter(|player| player.entity().id() == player_id)
                .or_else(|| {
                    players
                        .server_players()
                        .into_iter()
                        .find(|player| player.entity().id() == player_id)
                })?;
            (player, &**server)
        }
        HostSide::Client(client) => {
            let player = client
                .local_player()
                .filter(|player| player.entity().id() == player_id)?;
            (player, &**client)
        }
    };
    let living = base.living(player.entity())?;
    let held = living.hand_item(base, Hand::Main)?;
    let record = gear_record(&held)?;
    Some((player, held, record))
}

/// The player's block position (`Entity.blockPosition`): the server read
/// upstream uses, with the both-sides position floored per component (what
/// `blockPosition` computes) where that read is refused, on the client.
fn entity_block_pos(host: &dyn Host, player: PlayerRef) -> Option<[i32; 3]> {
    let entity = player.entity();
    entity.block_position(host).or_else(|| {
        entity.position(host).map(|pos| {
            [
                pos[0].floor() as i32,
                pos[1].floor() as i32,
                pos[2].floor() as i32,
            ]
        })
    })
}

/// Upstream's guessed harvest level for a block (`IAoeTool`'s
/// `guessHarvestLevel`): the `needs_*_tool` tag it sits in, else 0.
fn harvest_level(host: &dyn Host, state: BlockState) -> u8 {
    for (tag, level) in HARVEST_LEVEL_TAGS {
        if host.block_in_tag(state.block(), tag) == Some(true) {
            return level;
        }
    }
    0
}

/// The 8 neighbour offsets in the plane perpendicular to `face`
/// (`IAoeTool.getExtraBlocks` with radius 1 — the widen trait is gap 3).
fn plane_offsets(face: BlockFace) -> Vec<[i32; 3]> {
    let mut offsets = Vec::with_capacity(8);
    for a in -1..=1 {
        for b in -1..=1 {
            if a == 0 && b == 0 {
                continue;
            }
            offsets.push(match face {
                BlockFace::Down | BlockFace::Up => [a, 0, b],
                BlockFace::North | BlockFace::South => [a, b, 0],
                BlockFace::East | BlockFace::West => [0, a, b],
                _ => [a, 0, b],
            });
        }
    }
    offsets
}

/// An area tool's area facts at one block, as [`aoe_analysis`] reads them.
struct AoeAnalysis {
    /// Whether the tool is effective on the centre block.
    effective: bool,
    /// The centre block's hardness.
    target_hardness: f32,
    /// The extra blocks' hardnesses, in step with `extra_positions`.
    extra_hardnesses: Vec<f32>,
    /// The extra blocks it would break with the centre block.
    extra_positions: Vec<[i32; 3]>,
}

/// An area tool's area facts at `centre` for `player` holding `stack`:
/// whether the tool is effective on the centre block, its hardness,
/// and the hardnesses/positions of the extra blocks it would break with
/// it. The mineable tag is the gear's own (`mineable/pickaxe` for the
/// hammer, `mineable/shovel` for the excavator — the plane math itself
/// is tool-agnostic, face-axis only). No extras while crouching or when
/// the player's pick misses the centre block (upstream's empty list in
/// both cases; the centre's effectiveness still stands, for the
/// isolated-block speed boost).
fn aoe_analysis(
    host: &dyn Host,
    player: PlayerRef,
    stack: &ItemStack,
    record: &GearRecord,
    centre: [i32; 3],
) -> Option<AoeAnalysis> {
    let level = player.level(host)?;
    let states = host.block_states();
    let target_state = level.block_state(host, centre)?;
    let target_hardness = states.destroy_speed(target_state).unwrap_or(0.0);
    let mineable_tag = if record.gear_type == EXCAVATOR {
        MINEABLE_SHOVEL
    } else {
        MINEABLE_PICKAXE
    };
    let effective = aoe_effective(
        states
            .is_correct_tool_for_drops(target_state, stack)
            .unwrap_or(false),
        host.block_in_tag(target_state.block(), mineable_tag) == Some(true),
        record.stats.harvest_speed,
    );
    let none = AoeAnalysis {
        effective,
        target_hardness,
        extra_hardnesses: Vec::new(),
        extra_positions: Vec::new(),
    };
    if !effective || player.entity().is_crouching(host).unwrap_or(false) {
        return Some(none);
    }
    let hit = player.entity().pick(host, 6.0)?;
    if hit.miss || hit.block != centre {
        return Some(none);
    }
    let target_block = level.block(host, centre).map(|block| block.id(host));
    let target_level = harvest_level(host, target_state);
    let mut hardnesses = Vec::new();
    let mut positions = Vec::new();
    for offset in plane_offsets(hit.face) {
        let pos = [
            centre[0] + offset[0],
            centre[1] + offset[1],
            centre[2] + offset[2],
        ];
        let Some(state) = level.block_state(host, pos) else {
            continue;
        };
        let hardness = states.destroy_speed(state).unwrap_or(0.0);
        if hardness <= 0.0 {
            continue;
        }
        let extra_effective = aoe_effective(
            states
                .is_correct_tool_for_drops(state, stack)
                .unwrap_or(false),
            host.block_in_tag(state.block(), mineable_tag) == Some(true),
            record.stats.harvest_speed,
        );
        if !extra_effective {
            continue;
        }
        let same_block = target_block.is_some()
            && level.block(host, pos).map(|block| block.id(host)) == target_block;
        if !aoe_similar(target_level, harvest_level(host, state), same_block) {
            continue;
        }
        hardnesses.push(hardness);
        positions.push(pos);
    }
    Some(AoeAnalysis {
        effective,
        target_hardness,
        extra_hardnesses: hardnesses,
        extra_positions: positions,
    })
}

/// One buildable gear: its output item, the head part it needs, the other
/// harvest heads (the first carried one is named in the cross-gear
/// refusal), and its blueprint.
struct GearSpec {
    output: &'static str,
    head: &'static str,
    other_heads: &'static [&'static str],
    blueprint: &'static str,
    /// The second consumed part item: the rod for tools, the lining for
    /// the armour pieces (upstream's `helmet_with_lining` /
    /// `chestplate_with_lining` / `leggings_with_lining` / `boots_with_lining` recipes),
    /// the binding for the elytra (upstream's only elytra gear recipe).
    second_item: &'static str,
    /// The second part's type in the gear record.
    second_kind: PartType,
    /// The optional third consumed part item (the bow's cord; every
    /// other gear is a two-part recipe).
    third: Option<(&'static str, PartType)>,
}

/// The gear the command word `gear` builds, if this slice builds it.
fn gear_spec(gear: &str) -> Option<GearSpec> {
    match gear {
        "pickaxe" => Some(GearSpec {
            output: PICKAXE,
            head: HEAD,
            other_heads: &[
                AXE_HEAD,
                SHOVEL_HEAD,
                HOE_HEAD,
                SWORD_BLADE,
                DAGGER_BLADE,
                HELMET_PLATES,
                CHESTPLATE_PLATES,
                LEGGING_PLATES,
                BOOT_PLATES,
                ELYTRA_WINGS,
                HAMMER_HEAD,
                EXCAVATOR_HEAD,
                SICKLE_BLADE,
                SHEAR_BLADES,
                BOW_LIMBS,
                CROSSBOW_LIMBS,
                SHIELD_PLATE,
                FISHING_REEL_AND_HOOK,
                TRIDENT_PRONGS,
                ARROW_HEADS,
            ],
            blueprint: BLUEPRINT,
            second_item: ROD,
            second_kind: PartType::Rod,
            third: None,
        }),
        "axe" => Some(GearSpec {
            output: AXE,
            head: AXE_HEAD,
            other_heads: &[
                HEAD,
                SHOVEL_HEAD,
                HOE_HEAD,
                SWORD_BLADE,
                DAGGER_BLADE,
                HELMET_PLATES,
                CHESTPLATE_PLATES,
                LEGGING_PLATES,
                BOOT_PLATES,
                ELYTRA_WINGS,
                HAMMER_HEAD,
                EXCAVATOR_HEAD,
                SICKLE_BLADE,
                SHEAR_BLADES,
                BOW_LIMBS,
                CROSSBOW_LIMBS,
                SHIELD_PLATE,
                FISHING_REEL_AND_HOOK,
                TRIDENT_PRONGS,
                ARROW_HEADS,
            ],
            blueprint: AXE_BLUEPRINT,
            second_item: ROD,
            second_kind: PartType::Rod,
            third: None,
        }),
        "shovel" => Some(GearSpec {
            output: SHOVEL,
            head: SHOVEL_HEAD,
            other_heads: &[
                HEAD,
                AXE_HEAD,
                HOE_HEAD,
                SWORD_BLADE,
                DAGGER_BLADE,
                HELMET_PLATES,
                CHESTPLATE_PLATES,
                LEGGING_PLATES,
                BOOT_PLATES,
                ELYTRA_WINGS,
                HAMMER_HEAD,
                EXCAVATOR_HEAD,
                SICKLE_BLADE,
                SHEAR_BLADES,
                BOW_LIMBS,
                CROSSBOW_LIMBS,
                SHIELD_PLATE,
                FISHING_REEL_AND_HOOK,
                TRIDENT_PRONGS,
                ARROW_HEADS,
            ],
            blueprint: SHOVEL_BLUEPRINT,
            second_item: ROD,
            second_kind: PartType::Rod,
            third: None,
        }),
        "hoe" => Some(GearSpec {
            output: HOE,
            head: HOE_HEAD,
            other_heads: &[
                HEAD,
                AXE_HEAD,
                SHOVEL_HEAD,
                SWORD_BLADE,
                DAGGER_BLADE,
                HELMET_PLATES,
                CHESTPLATE_PLATES,
                LEGGING_PLATES,
                BOOT_PLATES,
                ELYTRA_WINGS,
                HAMMER_HEAD,
                EXCAVATOR_HEAD,
                SICKLE_BLADE,
                SHEAR_BLADES,
                BOW_LIMBS,
                CROSSBOW_LIMBS,
                SHIELD_PLATE,
                FISHING_REEL_AND_HOOK,
                TRIDENT_PRONGS,
                ARROW_HEADS,
            ],
            blueprint: HOE_BLUEPRINT,
            second_item: ROD,
            second_kind: PartType::Rod,
            third: None,
        }),
        "sword" => Some(GearSpec {
            output: SWORD,
            head: SWORD_BLADE,
            other_heads: &[
                HEAD,
                AXE_HEAD,
                SHOVEL_HEAD,
                HOE_HEAD,
                DAGGER_BLADE,
                HELMET_PLATES,
                CHESTPLATE_PLATES,
                LEGGING_PLATES,
                BOOT_PLATES,
                ELYTRA_WINGS,
                HAMMER_HEAD,
                EXCAVATOR_HEAD,
                SICKLE_BLADE,
                SHEAR_BLADES,
                BOW_LIMBS,
                CROSSBOW_LIMBS,
                SHIELD_PLATE,
                FISHING_REEL_AND_HOOK,
                TRIDENT_PRONGS,
                ARROW_HEADS,
            ],
            blueprint: SWORD_BLUEPRINT,
            second_item: ROD,
            second_kind: PartType::Rod,
            third: None,
        }),
        "dagger" => Some(GearSpec {
            output: DAGGER,
            head: DAGGER_BLADE,
            other_heads: &[
                HEAD,
                AXE_HEAD,
                SHOVEL_HEAD,
                HOE_HEAD,
                SWORD_BLADE,
                HELMET_PLATES,
                CHESTPLATE_PLATES,
                LEGGING_PLATES,
                BOOT_PLATES,
                ELYTRA_WINGS,
                HAMMER_HEAD,
                EXCAVATOR_HEAD,
                SICKLE_BLADE,
                SHEAR_BLADES,
                BOW_LIMBS,
                CROSSBOW_LIMBS,
                SHIELD_PLATE,
                FISHING_REEL_AND_HOOK,
                TRIDENT_PRONGS,
                ARROW_HEADS,
            ],
            blueprint: DAGGER_BLUEPRINT,
            second_item: ROD,
            second_kind: PartType::Rod,
            third: None,
        }),
        "helmet" => Some(GearSpec {
            output: HELMET,
            head: HELMET_PLATES,
            other_heads: &[
                HEAD,
                AXE_HEAD,
                SHOVEL_HEAD,
                HOE_HEAD,
                SWORD_BLADE,
                DAGGER_BLADE,
                CHESTPLATE_PLATES,
                LEGGING_PLATES,
                BOOT_PLATES,
                ELYTRA_WINGS,
                HAMMER_HEAD,
                EXCAVATOR_HEAD,
                SICKLE_BLADE,
                SHEAR_BLADES,
                BOW_LIMBS,
                CROSSBOW_LIMBS,
                SHIELD_PLATE,
                FISHING_REEL_AND_HOOK,
                TRIDENT_PRONGS,
                ARROW_HEADS,
            ],
            blueprint: HELMET_BLUEPRINT,
            second_item: LINING,
            second_kind: PartType::Lining,
            third: None,
        }),
        "chestplate" => Some(GearSpec {
            output: CHESTPLATE,
            head: CHESTPLATE_PLATES,
            other_heads: &[
                HEAD,
                AXE_HEAD,
                SHOVEL_HEAD,
                HOE_HEAD,
                SWORD_BLADE,
                DAGGER_BLADE,
                HELMET_PLATES,
                LEGGING_PLATES,
                BOOT_PLATES,
                ELYTRA_WINGS,
                HAMMER_HEAD,
                EXCAVATOR_HEAD,
                SICKLE_BLADE,
                SHEAR_BLADES,
                BOW_LIMBS,
                CROSSBOW_LIMBS,
                SHIELD_PLATE,
                FISHING_REEL_AND_HOOK,
                TRIDENT_PRONGS,
                ARROW_HEADS,
            ],
            blueprint: CHESTPLATE_BLUEPRINT,
            second_item: LINING,
            second_kind: PartType::Lining,
            third: None,
        }),
        "leggings" => Some(GearSpec {
            output: LEGGINGS,
            head: LEGGING_PLATES,
            other_heads: &[
                HEAD,
                AXE_HEAD,
                SHOVEL_HEAD,
                HOE_HEAD,
                SWORD_BLADE,
                DAGGER_BLADE,
                HELMET_PLATES,
                CHESTPLATE_PLATES,
                BOOT_PLATES,
                ELYTRA_WINGS,
                HAMMER_HEAD,
                EXCAVATOR_HEAD,
                SICKLE_BLADE,
                SHEAR_BLADES,
                BOW_LIMBS,
                CROSSBOW_LIMBS,
                SHIELD_PLATE,
                FISHING_REEL_AND_HOOK,
                TRIDENT_PRONGS,
                ARROW_HEADS,
            ],
            blueprint: LEGGINGS_BLUEPRINT,
            second_item: LINING,
            second_kind: PartType::Lining,
            third: None,
        }),
        "boots" => Some(GearSpec {
            output: BOOTS,
            head: BOOT_PLATES,
            other_heads: &[
                HEAD,
                AXE_HEAD,
                SHOVEL_HEAD,
                HOE_HEAD,
                SWORD_BLADE,
                DAGGER_BLADE,
                HELMET_PLATES,
                CHESTPLATE_PLATES,
                LEGGING_PLATES,
                ELYTRA_WINGS,
                HAMMER_HEAD,
                EXCAVATOR_HEAD,
                SICKLE_BLADE,
                SHEAR_BLADES,
                BOW_LIMBS,
                CROSSBOW_LIMBS,
                SHIELD_PLATE,
                FISHING_REEL_AND_HOOK,
                TRIDENT_PRONGS,
                ARROW_HEADS,
            ],
            blueprint: BOOTS_BLUEPRINT,
            second_item: LINING,
            second_kind: PartType::Lining,
            third: None,
        }),
        "elytra" => Some(GearSpec {
            output: ELYTRA,
            head: ELYTRA_WINGS,
            other_heads: &[
                HEAD,
                AXE_HEAD,
                SHOVEL_HEAD,
                HOE_HEAD,
                SWORD_BLADE,
                DAGGER_BLADE,
                HELMET_PLATES,
                CHESTPLATE_PLATES,
                LEGGING_PLATES,
                BOOT_PLATES,
                HAMMER_HEAD,
                EXCAVATOR_HEAD,
                SICKLE_BLADE,
                SHEAR_BLADES,
                BOW_LIMBS,
                CROSSBOW_LIMBS,
                SHIELD_PLATE,
                FISHING_REEL_AND_HOOK,
                TRIDENT_PRONGS,
                ARROW_HEADS,
            ],
            blueprint: ELYTRA_BLUEPRINT,
            second_item: BINDING,
            second_kind: PartType::Binding,
            third: None,
        }),
        "hammer" => Some(GearSpec {
            output: HAMMER,
            head: HAMMER_HEAD,
            other_heads: &[
                HEAD,
                AXE_HEAD,
                SHOVEL_HEAD,
                HOE_HEAD,
                SWORD_BLADE,
                DAGGER_BLADE,
                HELMET_PLATES,
                CHESTPLATE_PLATES,
                LEGGING_PLATES,
                BOOT_PLATES,
                ELYTRA_WINGS,
                EXCAVATOR_HEAD,
                SICKLE_BLADE,
                SHEAR_BLADES,
                BOW_LIMBS,
                CROSSBOW_LIMBS,
                SHIELD_PLATE,
                FISHING_REEL_AND_HOOK,
                TRIDENT_PRONGS,
                ARROW_HEADS,
            ],
            blueprint: HAMMER_BLUEPRINT,
            second_item: ROD,
            second_kind: PartType::Rod,
            third: None,
        }),
        "excavator" => Some(GearSpec {
            output: EXCAVATOR,
            head: EXCAVATOR_HEAD,
            other_heads: &[
                HEAD,
                AXE_HEAD,
                SHOVEL_HEAD,
                HOE_HEAD,
                SWORD_BLADE,
                DAGGER_BLADE,
                HELMET_PLATES,
                CHESTPLATE_PLATES,
                LEGGING_PLATES,
                BOOT_PLATES,
                ELYTRA_WINGS,
                HAMMER_HEAD,
                SICKLE_BLADE,
                SHEAR_BLADES,
                BOW_LIMBS,
                CROSSBOW_LIMBS,
                SHIELD_PLATE,
                FISHING_REEL_AND_HOOK,
                TRIDENT_PRONGS,
                ARROW_HEADS,
            ],
            blueprint: EXCAVATOR_BLUEPRINT,
            second_item: ROD,
            second_kind: PartType::Rod,
            third: None,
        }),
        "sickle" => Some(GearSpec {
            output: SICKLE,
            head: SICKLE_BLADE,
            other_heads: &[
                HEAD,
                AXE_HEAD,
                SHOVEL_HEAD,
                HOE_HEAD,
                SWORD_BLADE,
                DAGGER_BLADE,
                HELMET_PLATES,
                CHESTPLATE_PLATES,
                LEGGING_PLATES,
                BOOT_PLATES,
                ELYTRA_WINGS,
                HAMMER_HEAD,
                EXCAVATOR_HEAD,
                SHEAR_BLADES,
                BOW_LIMBS,
                CROSSBOW_LIMBS,
                SHIELD_PLATE,
                FISHING_REEL_AND_HOOK,
                TRIDENT_PRONGS,
                ARROW_HEADS,
            ],
            blueprint: SICKLE_BLUEPRINT,
            second_item: ROD,
            second_kind: PartType::Rod,
            third: None,
        }),
        "shears" => Some(GearSpec {
            output: SHEARS,
            head: SHEAR_BLADES,
            other_heads: &[
                HEAD,
                AXE_HEAD,
                SHOVEL_HEAD,
                HOE_HEAD,
                SWORD_BLADE,
                DAGGER_BLADE,
                HELMET_PLATES,
                CHESTPLATE_PLATES,
                LEGGING_PLATES,
                BOOT_PLATES,
                ELYTRA_WINGS,
                HAMMER_HEAD,
                EXCAVATOR_HEAD,
                SICKLE_BLADE,
                BOW_LIMBS,
                CROSSBOW_LIMBS,
                SHIELD_PLATE,
                FISHING_REEL_AND_HOOK,
                TRIDENT_PRONGS,
                ARROW_HEADS,
            ],
            blueprint: SHEARS_BLUEPRINT,
            second_item: ROD,
            second_kind: PartType::Rod,
            third: None,
        }),
        "bow" => Some(GearSpec {
            output: BOW,
            head: BOW_LIMBS,
            other_heads: &[
                HEAD,
                AXE_HEAD,
                SHOVEL_HEAD,
                HOE_HEAD,
                SWORD_BLADE,
                DAGGER_BLADE,
                HELMET_PLATES,
                CHESTPLATE_PLATES,
                LEGGING_PLATES,
                BOOT_PLATES,
                ELYTRA_WINGS,
                HAMMER_HEAD,
                EXCAVATOR_HEAD,
                SICKLE_BLADE,
                SHEAR_BLADES,
                CROSSBOW_LIMBS,
                SHIELD_PLATE,
                FISHING_REEL_AND_HOOK,
                TRIDENT_PRONGS,
                ARROW_HEADS,
            ],
            blueprint: BOW_BLUEPRINT,
            second_item: ROD,
            second_kind: PartType::Rod,
            // The jar's bow recipe is the only three-part gear recipe:
            // limbs (`main`) + rod + cord (`GearRangedWeapon`).
            third: Some((CORD, PartType::Cord)),
        }),
        "crossbow" => Some(GearSpec {
            output: CROSSBOW,
            head: CROSSBOW_LIMBS,
            other_heads: &[
                BOW_LIMBS,
                HEAD,
                AXE_HEAD,
                SHOVEL_HEAD,
                HOE_HEAD,
                SWORD_BLADE,
                DAGGER_BLADE,
                HELMET_PLATES,
                CHESTPLATE_PLATES,
                LEGGING_PLATES,
                BOOT_PLATES,
                ELYTRA_WINGS,
                HAMMER_HEAD,
                EXCAVATOR_HEAD,
                SICKLE_BLADE,
                SHEAR_BLADES,
                SHIELD_PLATE,
                FISHING_REEL_AND_HOOK,
                TRIDENT_PRONGS,
                ARROW_HEADS,
            ],
            blueprint: CROSSBOW_BLUEPRINT,
            second_item: ROD,
            second_kind: PartType::Rod,
            // The jar's crossbow recipe is a three-part gear like the
            // bow's: limbs (`main`) + rod + cord (`GearRangedWeapon`).
            third: Some((CORD, PartType::Cord)),
        }),
        "shield" => Some(GearSpec {
            output: SHIELD,
            head: SHIELD_PLATE,
            other_heads: &[
                HEAD,
                AXE_HEAD,
                SHOVEL_HEAD,
                HOE_HEAD,
                SWORD_BLADE,
                DAGGER_BLADE,
                HELMET_PLATES,
                CHESTPLATE_PLATES,
                LEGGING_PLATES,
                BOOT_PLATES,
                ELYTRA_WINGS,
                HAMMER_HEAD,
                EXCAVATOR_HEAD,
                SICKLE_BLADE,
                SHEAR_BLADES,
                BOW_LIMBS,
                CROSSBOW_LIMBS,
                FISHING_REEL_AND_HOOK,
                TRIDENT_PRONGS,
                ARROW_HEADS,
            ],
            blueprint: SHIELD_BLUEPRINT,
            second_item: ROD,
            second_kind: PartType::Rod,
            third: None,
        }),
        "fishing_rod" => Some(GearSpec {
            output: FISHING_ROD,
            head: FISHING_REEL_AND_HOOK,
            other_heads: &[
                HEAD,
                AXE_HEAD,
                SHOVEL_HEAD,
                HOE_HEAD,
                SWORD_BLADE,
                DAGGER_BLADE,
                HELMET_PLATES,
                CHESTPLATE_PLATES,
                LEGGING_PLATES,
                BOOT_PLATES,
                ELYTRA_WINGS,
                HAMMER_HEAD,
                EXCAVATOR_HEAD,
                SICKLE_BLADE,
                SHEAR_BLADES,
                BOW_LIMBS,
                CROSSBOW_LIMBS,
                SHIELD_PLATE,
                ARROW_HEADS,
            ],
            blueprint: FISHING_ROD_BLUEPRINT,
            second_item: ROD,
            second_kind: PartType::Rod,
            // The jar's fishing rod recipe is a three-part gear like
            // the bow's and crossbow's: reel (`main`) + rod + cord
            // (`GearFishingRodItem`).
            third: Some((CORD, PartType::Cord)),
        }),
        "trident" => Some(GearSpec {
            output: TRIDENT,
            head: TRIDENT_PRONGS,
            other_heads: &[
                HEAD,
                AXE_HEAD,
                SHOVEL_HEAD,
                HOE_HEAD,
                SWORD_BLADE,
                DAGGER_BLADE,
                HELMET_PLATES,
                CHESTPLATE_PLATES,
                LEGGING_PLATES,
                BOOT_PLATES,
                ELYTRA_WINGS,
                HAMMER_HEAD,
                EXCAVATOR_HEAD,
                SICKLE_BLADE,
                SHEAR_BLADES,
                BOW_LIMBS,
                CROSSBOW_LIMBS,
                SHIELD_PLATE,
                FISHING_REEL_AND_HOOK,
                ARROW_HEADS,
            ],
            blueprint: TRIDENT_BLUEPRINT,
            second_item: ROD,
            second_kind: PartType::Rod,
            // The jar's trident recipe is a two-part gear: prongs
            // (`main`) + rod (no cord).
            third: None,
        }),
        "arrow" => Some(GearSpec {
            output: ARROW,
            head: ARROW_HEADS,
            other_heads: &[
                HEAD,
                AXE_HEAD,
                SHOVEL_HEAD,
                HOE_HEAD,
                SWORD_BLADE,
                DAGGER_BLADE,
                HELMET_PLATES,
                CHESTPLATE_PLATES,
                LEGGING_PLATES,
                BOOT_PLATES,
                ELYTRA_WINGS,
                HAMMER_HEAD,
                EXCAVATOR_HEAD,
                SICKLE_BLADE,
                SHEAR_BLADES,
                BOW_LIMBS,
                CROSSBOW_LIMBS,
                SHIELD_PLATE,
                FISHING_REEL_AND_HOOK,
                TRIDENT_PRONGS,
            ],
            blueprint: ARROW_BLUEPRINT,
            second_item: ROD,
            second_kind: PartType::Rod,
            // The jar's arrow recipe is a three-part gear: heads (`main`)
            // + rod + fletching (`GearArrowItem`).
            third: Some((FLETCHING, PartType::Fletching)),
        }),
        _ => None,
    }
}

/// Builds the requested gear from the blueprint and the parts in the player's inventory: one of
/// each is consumed (main slots first, then the off hand), and the assembled stack goes back
/// with its `silentgear:gear` component plus the vanilla
/// `minecraft:tool`/`minecraft:max_damage` patch that makes the engine honour the folded tier,
/// wear and durability per stack (speed is the break-speed hook's, at mining time). A
/// structurally invalid fold is refused before anything is consumed.
fn assemble_command(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    gear: &str,
    head: &str,
    rod: &str,
    cord: Option<&str>,
) -> Result<String, String> {
    let Some(spec) = gear_spec(gear) else {
        return Err(format!(
            "this slice builds only the pickaxe, axe, shovel, hoe, sword, dagger, helmet, chestplate, leggings, boots, elytra, hammer, excavator, sickle, shears, bow, crossbow, shield, fishing rod, trident and arrow, not {gear}."
        ));
    };
    let Some(head_material) = material(head) else {
        return Err(format!("unknown material {head}."));
    };
    let Some(rod_material) = material(rod) else {
        return Err(format!("unknown material {rod}."));
    };
    // The bow and crossbow are three-part gears: their cord material
    // word is required (the two-part gears ignore a fourth word's absence).
    let cord_material = if spec.third.is_some() {
        let Some(cord) = cord else {
            let third_name = match spec.third.map(|(_, kind)| kind) {
                Some(PartType::Fletching) => "fletching",
                _ => "cord",
            };
            return Err(format!("the {gear} needs a {third_name} material."));
        };
        let Some(material) = material(cord) else {
            return Err(format!("unknown material {cord}."));
        };
        Some(material)
    } else {
        None
    };

    // The parts and the blueprint must be carried; the wrong part is named so the e2e's control
    // reads as a refusal, not a silent no-op.
    let carried = carried_items(&*host, player);
    if slot_holding(&carried, spec.blueprint).is_none() {
        return Err(format!("carry a {} first.", spec.blueprint));
    }
    if slot_holding(&carried, spec.head).is_none() {
        if let Some(other) = spec
            .other_heads
            .iter()
            .find(|other| slot_holding(&carried, other).is_some())
        {
            return Err(format!("a {other} is not a {}.", spec.head));
        }
        return Err(format!("carry a {} first.", spec.head));
    }
    if slot_holding(&carried, spec.second_item).is_none() {
        return Err(format!("carry a {} first.", spec.second_item));
    }
    if let Some((third_item, _)) = spec.third
        && slot_holding(&carried, third_item).is_none()
    {
        return Err(format!("carry a {third_item} first."));
    }

    // The parts the gear folds from: the head (main), the second carried part
    // (the rod for tools, the lining for armour, the binding for the elytra)
    // and the third (cord or fletching for the three-part gears). The fold
    // itself is `runtime::assemble_for_gear`, the same one the crafting
    // station uses, so the command and the station build identical records.
    let mut fold_parts = vec![
        (PartType::Main, head_material),
        (spec.second_kind, rod_material),
    ];
    if let Some((_, third_kind)) = spec.third {
        let cord_material = cord_material.expect("the gear's cord word was required above");
        fold_parts.push((third_kind, cord_material));
    }
    let stats = assemble_for_gear(spec.output, &fold_parts).map_err(|error| error.to_string())?;
    let record = GearRecord {
        gear_type: spec.output.to_owned(),
        parts: fold_parts
            .iter()
            .map(|(kind, material)| (*kind, material_id(material.id)))
            .collect(),
        stats,
    };
    supported(&record).map_err(|error| error.to_string())?;

    let key = Identifier::parse(spec.output)
        .ok()
        .and_then(|id| host.item_key(&id))
        .ok_or_else(|| format!("this world has no {}.", spec.output))?;
    let mut stack = ItemStack::of(key);
    if spec.output == ARROW {
        // `GearArrowItem.construct`: the folded durability sets how many
        // arrows this assembly makes (iron 8, diamond 48), never a
        // damageable stack.
        let _ = stack.set_count(arrow_stack_count(record.stats.durability));
    }
    if !write_gear(&mut stack, &record) {
        return Err("the gear component could not be written.".to_owned());
    }
    // The vanilla patch the engine reads per stack (correct-for-drops per tier,
    // wear 1, folded max damage). Written before any input is consumed, so a
    // refusal here costs the player nothing.
    let base_patch = tool_patch(&record);
    let mut entries: Vec<(&str, Tag)> = base_patch
        .iter()
        .map(|(key, value)| (key.as_str(), value_to_tag(value)))
        .collect();
    if is_attacking_gear(spec.output) {
        // An attacking item keeps its template's attribute rows and writes the
        // folded values into them: the attack_damage row's amount becomes the
        // folded value, the attack_speed row's the folded speed minus the
        // player's base 4.0, upstream `GearHelper.onAddAttackDamageModifier`
        // writing `Item.BASE_ATTACK_DAMAGE_ID` and
        // `onAddAttackSpeedModifier` `Item.BASE_ATTACK_SPEED_ID`.
        let default = host.item_default_component(key, "minecraft:attribute_modifiers");
        let template = default.map_or(Value::List(Vec::new()), |tag| tag_to_value(&tag));
        let Value::List(rows) = template else {
            return Err("the gear template's attribute modifiers are malformed.".to_owned());
        };
        let folded =
            attack_attribute_rows(&rows, record.stats.attack_damage, record.stats.attack_speed);
        entries.push((
            "minecraft:attribute_modifiers",
            value_to_tag(&Value::List(folded)),
        ));
    }
    let patch: Compound = entries
        .into_iter()
        .map(|(key, value)| (key.into(), value))
        .collect();
    if stack.apply_components(&patch).is_err() {
        return Err("the gear's tool components could not be written.".to_owned());
    }

    let mut taken: Vec<ItemStack> = Vec::with_capacity(4);
    let mut inputs: Vec<&'static str> = vec![spec.blueprint, spec.head, spec.second_item];
    if let Some((third_item, _)) = spec.third {
        inputs.push(third_item);
    }
    for item in inputs {
        let Some(one) = take_one(host, player, item) else {
            refund(host, player, taken);
            return Err(format!("carry a {item} first."));
        };
        taken.push(one);
    }
    if let Err(error) = player.give_stack(host, stack) {
        refund(host, player, taken);
        return Err(format!("the {gear} could not be given ({error:?})."));
    }
    Ok(format!(
        "Assembled {} from {head} and {rod}: {}",
        spec.output,
        stats_line_with_damage(&record, 0)
    ))
}

/// `silentgear:<material>` for a material's short id.
fn material_id(short: &str) -> String {
    format!("silentgear:{short}")
}

/// The player's main inventory and off hand as `(slot, item id)`.
fn carried_items(host: &dyn ServerHost, player: PlayerRef) -> Vec<(u32, String)> {
    let Some(slots) = player.inventory_slots(host) else {
        return Vec::new();
    };
    slots
        .into_iter()
        .filter(|(slot, _)| carried_slot(*slot))
        .map(|(slot, stack)| (slot, stack.item().id(host)))
        .collect()
}

/// Whether `slot` is one the assembly reads: the main inventory (0 to 35) or the off hand (40).
/// A part in an armour slot is not carried for assembly, as the retired port's scan of
/// `Inventory.items` and the off hand did not see one.
fn carried_slot(slot: u32) -> bool {
    slot <= MAIN_INVENTORY_END || slot == OFF_HAND
}

/// The lowest-numbered slot holding `item` in the carried slots, so the main inventory is used
/// before the off hand (slot 40 is the highest number).
fn slot_holding(carried: &[(u32, String)], item: &str) -> Option<u32> {
    carried
        .iter()
        .filter(|(_, id)| id == item)
        .map(|(slot, _)| *slot)
        .min()
}

/// Takes one `item` out of the player's inventory: the stack's count drops by one in place, so
/// the rest of it stays where it was.
fn take_one(host: &mut dyn ServerHost, player: PlayerRef, item: &str) -> Option<ItemStack> {
    let slots = player.inventory_slots(&*host)?;
    let (slot, stack) = slots
        .into_iter()
        .filter(|(slot, _)| carried_slot(*slot))
        .filter(|(_, stack)| stack.item().id(&*host) == item)
        .min_by_key(|(slot, _)| *slot)?;
    let split = stack.split(1);
    let taken = split.taken?;
    // A refused write leaves the slot as it was, so nothing was consumed and the caller must not
    // refund this stack.
    player
        .set_inventory_slot(host, slot, split.remainder)
        .ok()?;
    Some(taken)
}

/// Gives consumed items back where the assembly failed after taking them.
fn refund(host: &mut dyn ServerHost, player: PlayerRef, stacks: Vec<ItemStack>) {
    for stack in stacks {
        let _ = player.give_stack(host, stack);
    }
}

// ---------------------------------------------------------------------------
// The crafting-station recipe types (gap 4): `silentgear:gear_crafting` and
// `silentgear:compound_part` as crafting serializers.
//
// The jar has no station block of its own: both are crafting recipe types
// read at a vanilla crafting table. The pure model (decode, grid match,
// compound fold, gear record) is `runtime::`; this half owns the item keys and
// the stack components.
// ---------------------------------------------------------------------------

/// The part component: what a compound-crafted part carries (its part type,
/// its materials and its folded numbers).
const PART_COMPONENT: &str = "silentgear:part";

struct PartTag;

impl Component for PartTag {
    type Value = Tag;

    fn id(&self) -> &str {
        PART_COMPONENT
    }

    /// Only a compound is this component: anything else is read as "not a
    /// crafted part" rather than guessed at.
    fn decode(&self, value: &Tag) -> Option<Tag> {
        matches!(value, Tag::Compound(_)).then(|| value.clone())
    }

    fn encode(&self, value: Tag) -> Tag {
        value
    }
}

/// Reads the part data a stack carries.
fn part_data(stack: &ItemStack) -> Option<PartData> {
    let tag = stack.get(&PartTag)?;
    PartData::decode(&tag_to_fields(&tag)?).ok()
}

/// Writes part data into a stack's component patch; whether the stack took it.
fn write_part(stack: &mut ItemStack, part: &PartData) -> bool {
    stack.set(&PartTag, fields_to_tag(&part.encode())).is_ok()
}

/// The item ids a station recipe may see in this slice's grids and results:
/// the carried parts and blueprints it names, and the vanilla items the jar's
/// material tags resolve to. A crafting callback has no host or registrar, so
/// these are resolved once at registration and nothing else can appear.
const STATION_ITEMS: &[&str] = &[
    PICKAXE,
    HEAD,
    AXE_HEAD,
    SWORD,
    SWORD_BLADE,
    SWORD_BLUEPRINT,
    BOW,
    BOW_LIMBS,
    BOW_BLUEPRINT,
    CROSSBOW_LIMBS,
    CHESTPLATE,
    CHESTPLATE_PLATES,
    CHESTPLATE_BLUEPRINT,
    HELMET,
    HELMET_PLATES,
    HELMET_BLUEPRINT,
    LINING,
    CORD,
    ROD,
    BLUEPRINT,
    "minecraft:iron_ingot",
    "minecraft:gold_ingot",
    "minecraft:diamond",
    "minecraft:flint",
    "minecraft:cobblestone",
];

/// The item keys resolved at registration, by id.
#[derive(Clone, Default)]
struct StationKeys {
    ids: Vec<(ItemKey, &'static str)>,
}

impl StationKeys {
    /// The key of an id, when this slice declared it.
    fn key(&self, id: &str) -> Option<ItemKey> {
        self.ids
            .iter()
            .find(|(_, name)| *name == id)
            .map(|(key, _)| *key)
    }

    /// The id of a key, when this slice declared it.
    fn id(&self, key: ItemKey) -> Option<&'static str> {
        self.ids
            .iter()
            .find(|(other, _)| *other == key)
            .map(|(_, name)| *name)
    }
}

/// One registered station serializer: which jar kind it reads and the item
/// keys its callbacks may meet.
struct StationSerializer {
    kind: StationKind,
    keys: StationKeys,
}

impl StationSerializer {
    /// The grid as the pure model sees it: item ids and part data.
    fn cells(&self, grid: &CraftingGrid) -> Vec<Option<GridItem>> {
        grid.cells
            .iter()
            .map(|cell| {
                cell.as_ref().map(|stack| {
                    GridItem::new(
                        self.keys.id(stack.item()).unwrap_or_default(),
                        part_data(stack),
                    )
                })
            })
            .collect()
    }

    /// The decoded recipe, when the value is one of this kind.
    fn recipe(&self, value: &str) -> Option<StationRecipe> {
        decode_station_recipe(self.kind, value).ok()
    }

    /// The result stack for a recipe, when this slice declared its item.
    fn result(&self, recipe: &StationRecipe) -> Option<ItemStack> {
        let key = self.keys.key(&recipe.result)?;
        let mut stack = ItemStack::of(key);
        if recipe.count > 1 {
            stack.set_count(recipe.count).ok()?;
        }
        Some(stack)
    }
}

impl CraftingRecipeKind for StationSerializer {
    /// The recipe file itself (its `type` field removed), re-decoded by the
    /// pure model on each callback: the wire form is the port's own JSON.
    type Value = Box<str>;

    fn codec(&self) -> Option<CraftingRecipeCodec<Box<str>>> {
        Some(CraftingRecipeCodec::wire())
    }

    fn decode(&self, json: &str) -> Result<Box<str>, String> {
        decode_station_recipe(self.kind, json)?;
        Ok(json.into())
    }

    fn write(&self, value: &Box<str>) -> Result<String, String> {
        Ok(value.to_string())
    }

    fn matches(&self, value: &Box<str>, grid: CraftingGrid) -> bool {
        self.recipe(value)
            .is_some_and(|recipe| match_recipe(&recipe, &self.cells(&grid)).is_some())
    }

    fn assemble(&self, value: &Box<str>, grid: CraftingGrid) -> Option<ItemStack> {
        let recipe = self.recipe(value)?;
        let cells = self.cells(&grid);
        let mut stack = self.result(&recipe)?;
        match recipe.kind {
            StationKind::CompoundPart => {
                let part = compound_part(&recipe, &cells)?;
                write_part(&mut stack, &part).then_some(stack)
            }
            StationKind::GearCrafting => {
                let record = station_gear(&recipe, &cells)?;
                if !write_gear(&mut stack, &record) {
                    return None;
                }
                let folded_patch = tool_patch(&record);
                let entries: Vec<(&str, Tag)> = folded_patch
                    .iter()
                    .map(|(key, value)| (key.as_str(), value_to_tag(value)))
                    .collect();
                let patch: Compound = entries
                    .into_iter()
                    .map(|(key, value)| (key.into(), value))
                    .collect();
                stack.apply_components(&patch).ok()?;
                Some(stack)
            }
        }
    }

    fn remaining_items(
        &self,
        value: &Box<str>,
        grid: CraftingGrid,
    ) -> Option<Vec<Option<ItemStack>>> {
        let recipe = self.recipe(value)?;
        if recipe.kind != StationKind::CompoundPart {
            return None;
        }
        let assignment = match_recipe(&recipe, &self.cells(&grid))?;
        let mut remainders = vec![None; grid.cells.len()];
        for (index, ingredient) in recipe.ingredients.iter().enumerate() {
            if matches!(ingredient, StationIngredient::Blueprint { .. }) {
                remainders[assignment[index]] = grid.cells[assignment[index]].clone();
            }
        }
        Some(remainders)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| (*word).to_owned()).collect()
    }

    fn argument(name: &str, value: &str) -> CommandArgument {
        CommandArgument::new(
            name.to_owned(),
            CommandArgumentValue::String(value.to_owned()),
        )
    }

    #[test]
    fn the_registered_usages_parse_back_to_their_actions() {
        let literals = strings(&["silentgear", "stats"]);
        assert_eq!(action_of(&literals, &[]), Action::Stats);
        let literals = strings(&["silentgear", "help"]);
        assert_eq!(action_of(&literals, &[]), Action::Help);
        let literals = strings(&["silentgear", "assemble"]);
        let arguments = [
            argument("gear", "pickaxe"),
            argument("head", "iron"),
            argument("rod", "wood"),
        ];
        assert_eq!(
            action_of(&literals, &arguments),
            Action::Assemble {
                gear: "pickaxe".to_owned(),
                head: "iron".to_owned(),
                rod: "wood".to_owned(),
                cord: None,
            }
        );
        // The bow's four-word usage carries its cord material word;
        // the three-word usage leaves it absent.
        let arguments = [
            argument("gear", "bow"),
            argument("head", "iron"),
            argument("rod", "wood"),
            argument("cord", "string"),
        ];
        assert_eq!(
            action_of(&literals, &arguments),
            Action::Assemble {
                gear: "bow".to_owned(),
                head: "iron".to_owned(),
                rod: "wood".to_owned(),
                cord: Some("string".to_owned()),
            }
        );
    }

    #[test]
    fn an_unregistered_or_incomplete_usage_is_unknown() {
        assert_eq!(
            action_of(&strings(&["silentgear", "salvage"]), &[]),
            Action::Unknown
        );
        assert_eq!(action_of(&strings(&["other"]), &[]), Action::Unknown);
        // A missing argument (the dispatcher omits absent optional ones) is not an assembly.
        let literals = strings(&["silentgear", "assemble"]);
        let arguments = [argument("gear", "pickaxe"), argument("head", "iron")];
        assert_eq!(action_of(&literals, &arguments), Action::Unknown);
    }

    #[test]
    fn the_short_root_is_accepted_like_upstream() {
        assert_eq!(action_of(&strings(&["sg", "stats"]), &[]), Action::Stats);
    }

    #[test]
    fn the_lowest_slot_wins_and_the_off_hand_is_last() {
        let slots = [
            (OFF_HAND, "silentgear:rod".to_owned()),
            (7, "silentgear:rod".to_owned()),
            (2, "silentgear:pickaxe_head".to_owned()),
        ];
        assert_eq!(slot_holding(&slots, "silentgear:rod"), Some(7));
        assert_eq!(slot_holding(&slots, "silentgear:pickaxe_head"), Some(2));
        assert_eq!(slot_holding(&slots, "silentgear:blueprint"), None);
        // The off hand is a fallback, not a competitor of a main slot.
        let only_off_hand = [(OFF_HAND, "silentgear:rod".to_owned())];
        assert_eq!(
            slot_holding(&only_off_hand, "silentgear:rod"),
            Some(OFF_HAND)
        );
    }

    #[test]
    fn the_assembly_reads_the_main_inventory_and_the_off_hand_only() {
        for slot in [0, 8, MAIN_INVENTORY_END, OFF_HAND] {
            assert!(carried_slot(slot), "slot {slot} is carried");
        }
        for slot in [36, 39, 41, 42] {
            assert!(!carried_slot(slot), "slot {slot} is not carried");
        }
    }

    #[test]
    fn the_gear_component_round_trips_through_nbt() {
        let record = GearRecord {
            gear_type: PICKAXE.to_owned(),
            parts: vec![
                (PartType::Main, "silentgear:iron".to_owned()),
                (PartType::Rod, "silentgear:wood".to_owned()),
            ],
            stats: runtime::ITEM_STATS,
        };
        let tag = fields_to_tag(&record.encode());
        assert!(
            matches!(tag, Tag::Compound(_)),
            "a record encodes to a compound"
        );
        let fields = tag_to_fields(&tag).expect("a compound reads back");
        assert_eq!(GearRecord::decode(&fields), Ok(record));
    }

    #[test]
    fn a_value_that_is_not_a_compound_is_not_the_component() {
        assert!(GearTag.decode(&Tag::Int(7)).is_none());
        assert!(GearTag.decode(&Tag::Compound(Default::default())).is_some());
        assert_eq!(GearTag.id(), COMPONENT);
    }

    #[test]
    fn the_material_prefix_matches_the_component_format() {
        assert_eq!(material_id("iron"), "silentgear:iron");
    }

    #[test]
    fn the_excavator_spec_names_its_head_blueprint_and_rod() {
        let spec = gear_spec("excavator").expect("the excavator is buildable");
        assert_eq!(spec.output, EXCAVATOR);
        assert_eq!(spec.head, EXCAVATOR_HEAD);
        assert_eq!(spec.blueprint, EXCAVATOR_BLUEPRINT);
        assert_eq!(spec.second_item, ROD);
        // Every other gear's cross-refusal list names the excavator
        // head, and the excavator refuses every other gear's head.
        assert!(spec.other_heads.contains(&SHOVEL_HEAD));
        assert!(spec.other_heads.contains(&HAMMER_HEAD));
        for gear in [
            "pickaxe",
            "axe",
            "shovel",
            "hoe",
            "sword",
            "dagger",
            "helmet",
            "chestplate",
            "leggings",
            "boots",
            "elytra",
            "hammer",
        ] {
            let other = gear_spec(gear).expect("prior gear is buildable");
            assert!(
                other.other_heads.contains(&EXCAVATOR_HEAD),
                "{gear} refuses an excavator head by name"
            );
        }
    }

    #[test]
    fn the_shears_spec_names_its_blades_blueprint_and_rod() {
        // Jar part item is `shear_blades` (`shears_head` is only the
        // compound recipe's name); the spec refuses the nearest
        // harvest heads by name, and every prior spec refuses the
        // blades.
        let spec = gear_spec("shears").expect("the shears are buildable");
        assert_eq!(spec.output, SHEARS);
        assert_eq!(spec.head, SHEAR_BLADES);
        assert_eq!(spec.blueprint, SHEARS_BLUEPRINT);
        assert_eq!(spec.second_item, ROD);
        assert!(spec.other_heads.contains(&SICKLE_BLADE));
        assert!(spec.other_heads.contains(&EXCAVATOR_HEAD));
        for gear in [
            "pickaxe",
            "axe",
            "shovel",
            "hoe",
            "sword",
            "dagger",
            "helmet",
            "chestplate",
            "leggings",
            "boots",
            "elytra",
            "hammer",
            "excavator",
            "sickle",
        ] {
            let other = gear_spec(gear).expect("prior gear is buildable");
            assert!(
                other.other_heads.contains(&SHEAR_BLADES),
                "{gear} refuses shear blades by name"
            );
        }
    }

    #[test]
    fn the_sickle_spec_names_its_blade_blueprint_and_rod() {
        // Jar part item is `sickle_blade` (`sickle_head` is only the
        // compound recipe's name); the spec refuses every other gear's
        // head by name, and every prior spec refuses the blade.
        let spec = gear_spec("sickle").expect("the sickle is buildable");
        assert_eq!(spec.output, SICKLE);
        assert_eq!(spec.head, SICKLE_BLADE);
        assert_eq!(spec.blueprint, SICKLE_BLUEPRINT);
        assert_eq!(spec.second_item, ROD);
        assert!(spec.other_heads.contains(&EXCAVATOR_HEAD));
        assert!(spec.other_heads.contains(&SHOVEL_HEAD));
        for gear in [
            "pickaxe",
            "axe",
            "shovel",
            "hoe",
            "sword",
            "dagger",
            "helmet",
            "chestplate",
            "leggings",
            "boots",
            "elytra",
            "hammer",
            "excavator",
        ] {
            let other = gear_spec(gear).expect("prior gear is buildable");
            assert!(
                other.other_heads.contains(&SICKLE_BLADE),
                "{gear} refuses a sickle blade by name"
            );
        }
    }

    #[test]
    fn the_bow_spec_names_its_limbs_blueprint_rod_and_cord() {
        // Jar gear recipe: `bow_limbs` + rod part_type + cord part_type
        // (the only three-part gear); the spec refuses the nearest
        // harvest heads by name, and every prior spec refuses the
        // limbs.
        let spec = gear_spec("bow").expect("the bow is buildable");
        assert_eq!(spec.output, BOW);
        assert_eq!(spec.head, BOW_LIMBS);
        assert_eq!(spec.blueprint, BOW_BLUEPRINT);
        assert_eq!(spec.second_item, ROD);
        assert_eq!(spec.second_kind, PartType::Rod);
        assert_eq!(spec.third, Some((CORD, PartType::Cord)));
        assert!(spec.other_heads.contains(&SHEAR_BLADES));
        assert!(spec.other_heads.contains(&SICKLE_BLADE));
        for gear in [
            "pickaxe",
            "axe",
            "shovel",
            "hoe",
            "sword",
            "dagger",
            "helmet",
            "chestplate",
            "leggings",
            "boots",
            "elytra",
            "hammer",
            "excavator",
            "sickle",
            "shears",
        ] {
            let other = gear_spec(gear).expect("prior gear is buildable");
            assert!(
                other.other_heads.contains(&BOW_LIMBS),
                "{gear} refuses bow limbs by name"
            );
            assert_eq!(other.third, None, "{gear} is a two-part gear");
        }
    }

    #[test]
    fn the_crossbow_spec_names_its_limbs_blueprint_rod_and_cord() {
        // Jar gear recipe: `crossbow_limbs` + rod part_type + cord
        // part_type (the bow's three-part shape, its own limbs); the
        // spec refuses the bow's limbs by name, and every prior spec
        // refuses the crossbow limbs.
        let spec = gear_spec("crossbow").expect("the crossbow is buildable");
        assert_eq!(spec.output, CROSSBOW);
        assert_eq!(spec.head, CROSSBOW_LIMBS);
        assert_eq!(spec.blueprint, CROSSBOW_BLUEPRINT);
        assert_eq!(spec.second_item, ROD);
        assert_eq!(spec.second_kind, PartType::Rod);
        assert_eq!(spec.third, Some((CORD, PartType::Cord)));
        assert!(spec.other_heads.contains(&BOW_LIMBS));
        for gear in [
            "pickaxe",
            "axe",
            "shovel",
            "hoe",
            "sword",
            "dagger",
            "helmet",
            "chestplate",
            "leggings",
            "boots",
            "elytra",
            "hammer",
            "excavator",
            "sickle",
            "shears",
            "bow",
        ] {
            let other = gear_spec(gear).expect("prior gear is buildable");
            assert!(
                other.other_heads.contains(&CROSSBOW_LIMBS),
                "{gear} refuses crossbow limbs by name"
            );
        }
    }

    #[test]
    fn the_shield_spec_names_its_plate_blueprint_and_rod() {
        // Jar gear recipe: `shield_plate` (singular) + rod part_type;
        // the spec refuses the elytra's wings by name, and the elytra
        // spec refuses the plate.
        let spec = gear_spec("shield").expect("the shield is buildable");
        assert_eq!(spec.output, SHIELD);
        assert_eq!(spec.head, SHIELD_PLATE);
        assert_eq!(spec.blueprint, SHIELD_BLUEPRINT);
        assert_eq!(spec.second_item, ROD);
        assert_eq!(spec.second_kind, PartType::Rod);
        assert_eq!(spec.third, None);
        assert!(spec.other_heads.contains(&ELYTRA_WINGS));
        let elytra = gear_spec("elytra").expect("the elytra is buildable");
        assert!(
            elytra.other_heads.contains(&SHIELD_PLATE),
            "elytra refuses shield plates by name"
        );
    }

    #[test]
    fn the_fishing_rod_spec_names_its_reel_blueprint_rod_and_cord() {
        // Jar gear recipe: `fishing_reel_and_hook` + rod part_type +
        // cord part_type (the bow's three-part shape, its own reel);
        // the spec refuses the shield's plate by name, and the shield
        // spec refuses the reel.
        let spec = gear_spec("fishing_rod").expect("the fishing rod is buildable");
        assert_eq!(spec.output, FISHING_ROD);
        assert_eq!(spec.head, FISHING_REEL_AND_HOOK);
        assert_eq!(spec.blueprint, FISHING_ROD_BLUEPRINT);
        assert_eq!(spec.second_item, ROD);
        assert_eq!(spec.second_kind, PartType::Rod);
        assert_eq!(spec.third, Some((CORD, PartType::Cord)));
        assert!(spec.other_heads.contains(&SHIELD_PLATE));
        let shield = gear_spec("shield").expect("the shield is buildable");
        assert!(
            shield.other_heads.contains(&FISHING_REEL_AND_HOOK),
            "shield refuses fishing reels by name"
        );
    }

    #[test]
    fn the_trident_spec_names_its_prongs_blueprint_and_rod() {
        // Jar gear recipe: `trident_prongs` + rod part_type (a two-part
        // gear, no cord; `trident_head` is only the compound recipe's
        // name); the spec refuses the shield's plate by name, and the
        // shield spec refuses the prongs.
        let spec = gear_spec("trident").expect("the trident is buildable");
        assert_eq!(spec.output, TRIDENT);
        assert_eq!(spec.head, TRIDENT_PRONGS);
        assert_eq!(spec.blueprint, TRIDENT_BLUEPRINT);
        assert_eq!(spec.second_item, ROD);
        assert_eq!(spec.second_kind, PartType::Rod);
        assert_eq!(spec.third, None);
        assert!(spec.other_heads.contains(&SHIELD_PLATE));
        let shield = gear_spec("shield").expect("the shield is buildable");
        assert!(
            shield.other_heads.contains(&TRIDENT_PRONGS),
            "shield refuses trident prongs by name"
        );
    }

    #[test]
    fn the_arrow_spec_names_its_heads_blueprint_rod_and_fletching() {
        // Jar gear recipe: `arrow_heads` + rod part_type + fletching
        // part_type (three parts; `arrow_head` is only the compound
        // recipe's name); the spec refuses the trident's prongs by name,
        // and the trident spec refuses the arrow heads.
        let spec = gear_spec("arrow").expect("the arrow is buildable");
        assert_eq!(spec.output, ARROW);
        assert_eq!(spec.head, ARROW_HEADS);
        assert_eq!(spec.blueprint, ARROW_BLUEPRINT);
        assert_eq!(spec.second_item, ROD);
        assert_eq!(spec.second_kind, PartType::Rod);
        assert_eq!(spec.third, Some((FLETCHING, PartType::Fletching)));
        assert!(spec.other_heads.contains(&TRIDENT_PRONGS));
        let trident = gear_spec("trident").expect("the trident is buildable");
        assert!(
            trident.other_heads.contains(&ARROW_HEADS),
            "trident refuses arrow heads by name"
        );
    }

    #[test]
    fn the_station_items_declare_the_chestplate_chain() {
        // Both carried chestplate recipes name these ids; a crafting callback
        // has no host or registrar, so every one must be in STATION_ITEMS.
        for id in [CHESTPLATE, CHESTPLATE_PLATES, CHESTPLATE_BLUEPRINT, LINING] {
            assert!(
                STATION_ITEMS.contains(&id),
                "the station items omit {id} (chestplate chain)"
            );
        }
    }
}
