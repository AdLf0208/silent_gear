// Silent Gear slice 1: the pickaxe's material stat block.
//
// This file is both the standalone library (`cargo test`) and the module the
// planner injects into the game as `crate::game::silentgear`; it uses no game
// types, so the rules are testable without staging Horizon.
//
// Slice 1 builds `silentgear:pickaxe` from a `silentgear:pickaxe_head`
// (main part) and a `silentgear:rod` (rod part); the axe slice adds
// `silentgear:axe` from the matching `silentgear:axe_head` + rod, the
// shovel slice `silentgear:shovel` from `silentgear:shovel_head` + rod,
// the hoe slice `silentgear:hoe` from `silentgear:hoe_head` + rod, the
// sword slice `silentgear:sword` from `silentgear:sword_blade` + rod, and
// the dagger slice `silentgear:dagger` from `silentgear:dagger_blade` +
// rod. The first four are diggers on the same drivers; the sword and the
// dagger are not (their mining speeds are the item template's fixed
// rules — see [`tool_patch`]). The helmet slice adds `silentgear:helmet`
// from `silentgear:helmet_plates` + `silentgear:lining` on the armour
// fold (see [`assemble_helmet`]), and the chestplate slice
// `silentgear:chestplate` from `silentgear:chestplate_plates` + lining
// on the same fold at multiplier 16 (see [`assemble_chestplate`]), and the
// leggings slice `silentgear:leggings` from `silentgear:legging_plates` +
// lining on the same fold at multiplier 15 (see [`assemble_leggings`]), and
// the boots slice `silentgear:boots` from `silentgear:boot_plates` + lining
// on the same fold at multiplier 13 (see [`assemble_boots`]), and the
// elytra slice `silentgear:elytra` from `silentgear:elytra_wings` +
// `silentgear:binding` on its own fold at multiplier 25 (see
// [`assemble_elytra`]), and the hammer slice `silentgear:hammer` from
// `silentgear:hammer_head` + rod on the digger drivers with the head's
// own fold modifiers (see [`assemble_hammer`]) plus the area-break rules
// (see [`aoe_break_speed`]), and the excavator slice `silentgear:excavator`
// from `silentgear:excavator_head` + rod on the shovel digger drivers with
// the same head-modifier fold shape (see [`assemble_excavator`]) and the
// same area-break rules, and the sickle slice `silentgear:sickle` from
// `silentgear:sickle_blade` + rod on the digger drivers with no blade
// fold modifiers and its own horizontal plant-break rule (see
// [`assemble_sickle`] and [`sickle_extra_is_target`]), and the
// shears slice `silentgear:shears` from `silentgear:shear_blades` +
// rod on its own shears-branch tool rules (see [`assemble_shears`]
// and [`tool_patch`]), and the bow slice `silentgear:bow` from
// `silentgear:bow_limbs` + rod + `silentgear:cord` on the ranged
// drivers (see [`assemble_bow`], [`bow_draw_delay`] and [`bow_shot`]),
// and the crossbow slice `silentgear:crossbow` from
// `silentgear:crossbow_limbs` + rod + `silentgear:cord` on the
// charged-shot drivers (see [`assemble_crossbow`],
// [`crossbow_charge_ticks`] and [`crossbow_shot`]), and the shield
// slice `silentgear:shield` from `silentgear:shield_plate` + rod on
// its own armor-durability fold with vanilla template blocking (see
// [`assemble_shield`] and [`tool_patch`]), and the fishing rod slice
// `silentgear:fishing_rod` from `silentgear:fishing_reel_and_hook` +
// rod + `silentgear:cord` on the reel part's own MULTIPLY_BASE fold
// with vanilla template casting (see [`assemble_fishing_rod`] and
// [`tool_patch`]), and the trident slice `silentgear:trident` from
// `silentgear:trident_prongs` + rod on the plain fold with a
// max_damage-only patch (see [`assemble_trident`] and [`tool_patch`]),
// and the arrow slice `silentgear:arrow` from `silentgear:arrow_heads` +
// rod + `silentgear:fletching` on the projectile fold (see
// [`assemble_arrow`], [`arrow_stack_count`] and [`arrow_speed_multiplier`]),
// consumed as ammo by the bow/crossbow release parts. The
// material property fold follows Silent Gear's
// `NumberProperty.compute` (see `FINDINGS.md`), and the result is written
// into the stack's `silentgear:gear` component.

use std::fmt;

/// The component a gear stack carries (`silentgear:gear`).
pub const COMPONENT: &str = "silentgear:gear";
/// The assembled tool this slice builds.
pub const PICKAXE: &str = "silentgear:pickaxe";
/// The second assembled tool (jar gear type `silentgear:axe`).
pub const AXE: &str = "silentgear:axe";
/// The third assembled tool (jar gear type `silentgear:shovel`).
pub const SHOVEL: &str = "silentgear:shovel";
/// The fourth assembled tool (jar gear type `silentgear:hoe`).
pub const HOE: &str = "silentgear:hoe";
/// The fifth assembled gear (jar gear type `silentgear:sword`).
pub const SWORD: &str = "silentgear:sword";
/// The sixth assembled gear (jar gear type `silentgear:dagger`).
pub const DAGGER: &str = "silentgear:dagger";
/// The first armour piece (jar gear type `silentgear:helmet`, under `armor`).
pub const HELMET: &str = "silentgear:helmet";
/// The second armour piece (jar gear type `silentgear:chestplate`, under `armor`).
pub const CHESTPLATE: &str = "silentgear:chestplate";
/// The third armour piece (jar gear type `silentgear:leggings`, under `armor`).
pub const LEGGINGS: &str = "silentgear:leggings";
/// The fourth armour piece (jar gear type `silentgear:boots`, under `armor`).
pub const BOOTS: &str = "silentgear:boots";
/// The fifth armour piece (jar gear type `silentgear:elytra`, under `armor`).
pub const ELYTRA: &str = "silentgear:elytra";
/// The seventh tool family (jar gear type `silentgear:hammer`, under
/// `pickaxe` in `harvest_tool`).
pub const HAMMER: &str = "silentgear:hammer";
/// The eighth tool family (jar gear type `silentgear:excavator`, under
/// `shovel` in `harvest_tool`).
pub const EXCAVATOR: &str = "silentgear:excavator";
/// The ninth tool family (jar gear type `silentgear:sickle`, directly
/// under `harvest_tool`).
pub const SICKLE: &str = "silentgear:sickle";
/// The tenth tool family (jar gear type `silentgear:shears`, directly
/// under `harvest_tool`).
pub const SHEARS: &str = "silentgear:shears";
/// The eleventh tool family (jar gear type `silentgear:bow`, under
/// `ranged_weapon`).
pub const BOW: &str = "silentgear:bow";
/// The twelfth tool family (jar gear type `silentgear:crossbow`, beside
/// the bow's `ranged_weapon`).
pub const CROSSBOW: &str = "silentgear:crossbow";
/// The thirteenth tool family (jar gear type `silentgear:shield`, under
/// `tool`).
pub const SHIELD: &str = "silentgear:shield";
/// The fourteenth tool family (jar gear type `silentgear:fishing_rod`,
/// under `tool`).
pub const FISHING_ROD: &str = "silentgear:fishing_rod";
/// The fifteenth tool family (jar gear type `silentgear:trident`, under
/// `hybrid_weapon`).
pub const TRIDENT: &str = "silentgear:trident";
/// The sixteenth tool family (jar gear type `silentgear:arrow`, under
/// `projectile`).
pub const ARROW: &str = "silentgear:arrow";
/// The reusable template the assembly consumes.
pub const BLUEPRINT: &str = "silentgear:pickaxe_blueprint";
/// The axe's reusable template (`silentgear:axe_blueprint`).
pub const AXE_BLUEPRINT: &str = "silentgear:axe_blueprint";
/// The shovel's reusable template (`silentgear:shovel_blueprint`).
pub const SHOVEL_BLUEPRINT: &str = "silentgear:shovel_blueprint";
/// The hoe's reusable template (`silentgear:hoe_blueprint`).
pub const HOE_BLUEPRINT: &str = "silentgear:hoe_blueprint";
/// The sword's reusable template (`silentgear:sword_blueprint`).
pub const SWORD_BLUEPRINT: &str = "silentgear:sword_blueprint";
/// The dagger's reusable template (`silentgear:dagger_blueprint`).
pub const DAGGER_BLUEPRINT: &str = "silentgear:dagger_blueprint";
/// The helmet's reusable template (`silentgear:helmet_blueprint`).
pub const HELMET_BLUEPRINT: &str = "silentgear:helmet_blueprint";
/// The chestplate's reusable template (`silentgear:chestplate_blueprint`).
pub const CHESTPLATE_BLUEPRINT: &str = "silentgear:chestplate_blueprint";
/// The leggings' reusable template (`silentgear:leggings_blueprint`).
pub const LEGGINGS_BLUEPRINT: &str = "silentgear:leggings_blueprint";
/// The boots' reusable template (`silentgear:boots_blueprint`).
pub const BOOTS_BLUEPRINT: &str = "silentgear:boots_blueprint";
/// The elytra's reusable template (`silentgear:elytra_blueprint`).
pub const ELYTRA_BLUEPRINT: &str = "silentgear:elytra_blueprint";
/// The hammer's reusable template (`silentgear:hammer_blueprint`).
pub const HAMMER_BLUEPRINT: &str = "silentgear:hammer_blueprint";
/// The excavator's reusable template (`silentgear:excavator_blueprint`).
pub const EXCAVATOR_BLUEPRINT: &str = "silentgear:excavator_blueprint";
/// The sickle's reusable template (`silentgear:sickle_blueprint`).
pub const SICKLE_BLUEPRINT: &str = "silentgear:sickle_blueprint";
/// The shears' reusable template (`silentgear:shears_blueprint`).
pub const SHEARS_BLUEPRINT: &str = "silentgear:shears_blueprint";
/// The bow's reusable template (`silentgear:bow_blueprint`).
pub const BOW_BLUEPRINT: &str = "silentgear:bow_blueprint";
/// The crossbow's reusable template (`silentgear:crossbow_blueprint`).
pub const CROSSBOW_BLUEPRINT: &str = "silentgear:crossbow_blueprint";
/// The shield's reusable template (`silentgear:shield_blueprint`).
pub const SHIELD_BLUEPRINT: &str = "silentgear:shield_blueprint";
/// The fishing rod's reusable template (`silentgear:fishing_rod_blueprint`).
pub const FISHING_ROD_BLUEPRINT: &str = "silentgear:fishing_rod_blueprint";
/// The trident's reusable template (`silentgear:trident_blueprint`).
pub const TRIDENT_BLUEPRINT: &str = "silentgear:trident_blueprint";
/// The arrow's reusable template (`silentgear:arrow_blueprint`).
pub const ARROW_BLUEPRINT: &str = "silentgear:arrow_blueprint";
/// The `main` part a pickaxe needs.
pub const HEAD: &str = "silentgear:pickaxe_head";
/// The `rod` part a pickaxe needs.
pub const ROD: &str = "silentgear:rod";
/// An axe head: the wrong part for a pickaxe (the e2e's control).
pub const AXE_HEAD: &str = "silentgear:axe_head";
/// A shovel head: the `main` part a shovel needs.
pub const SHOVEL_HEAD: &str = "silentgear:shovel_head";
/// A hoe head: the `main` part a hoe needs.
pub const HOE_HEAD: &str = "silentgear:hoe_head";
/// A sword blade: the `main` part a sword needs (the jar's part item is
/// `sword_blade`; `sword_head` is only the compound-part recipe's name).
pub const SWORD_BLADE: &str = "silentgear:sword_blade";
/// A dagger blade: the `main` part a dagger needs (the jar's part item is
/// `dagger_blade`; `dagger_head` is only the compound-part recipe's name).
pub const DAGGER_BLADE: &str = "silentgear:dagger_blade";
/// The helmet's `main` part (`silentgear:helmet_plates`; the jar has no
/// `helmet_head` item).
pub const HELMET_PLATES: &str = "silentgear:helmet_plates";
/// The chestplate's `main` part (`silentgear:chestplate_plates`; the jar has
/// no `chestplate_head` item).
pub const CHESTPLATE_PLATES: &str = "silentgear:chestplate_plates";
/// The leggings' `main` part (`silentgear:legging_plates` — singular in the
/// jar; there is no `leggings_plates` or `leggings_head` item).
pub const LEGGING_PLATES: &str = "silentgear:legging_plates";
/// The boots' `main` part (`silentgear:boot_plates` — singular in the jar;
/// there is no `boots_plates` or `boots_head` item).
pub const BOOT_PLATES: &str = "silentgear:boot_plates";
/// The armour lining part (`silentgear:lining`, part type `silentgear:lining`).
pub const LINING: &str = "silentgear:lining";
/// The elytra's `main` part (`silentgear:elytra_wings`; the jar has no
/// `elytra_head` item).
pub const ELYTRA_WINGS: &str = "silentgear:elytra_wings";
/// The elytra's second part (`silentgear:binding`, part type
/// `silentgear:binding` — the jar's only elytra gear recipe binds the wings,
/// it does not line them).
pub const BINDING: &str = "silentgear:binding";
/// A hammer head: the `main` part a hammer needs (the jar's part item is
/// `hammer_head`, gear type `silentgear:hammer`, part type
/// `silentgear:main`).
pub const HAMMER_HEAD: &str = "silentgear:hammer_head";
/// An excavator head: the `main` part an excavator needs (the jar's part
/// item is `excavator_head`, gear type `silentgear:excavator`, part type
/// `silentgear:main`).
pub const EXCAVATOR_HEAD: &str = "silentgear:excavator_head";
/// A sickle blade: the `main` part a sickle needs (the jar's part item
/// is `sickle_blade`; `sickle_head` is only the compound-part recipe's
/// name).
pub const SICKLE_BLADE: &str = "silentgear:sickle_blade";
/// A pair of shear blades: the `main` part the shears need (the jar's
/// part item is `shear_blades`; `shears_head` is only the
/// compound-part recipe's name).
pub const SHEAR_BLADES: &str = "silentgear:shear_blades";
/// A bow's limbs: the `main` part a bow needs (the jar's part item is
/// `bow_limbs`; `bow_main` is only the compound-part recipe's name).
pub const BOW_LIMBS: &str = "silentgear:bow_limbs";
/// A crossbow's limbs: the `main` part a crossbow needs (the jar's part
/// item is `crossbow_limbs`; `crossbow_main` is only the compound-part
/// recipe's name).
pub const CROSSBOW_LIMBS: &str = "silentgear:crossbow_limbs";
/// A shield's plate: the `main` part a shield needs (the jar's part item
/// is `shield_plate`, singular; `shield_plate` is also only the
/// compound-part recipe's name — there is no `shield_plates` item).
pub const SHIELD_PLATE: &str = "silentgear:shield_plate";
/// A fishing reel and hook: the `main` part a fishing rod needs (the
/// jar's part item is `fishing_reel_and_hook`; `fishing_rod_main` is
/// only the compound-part recipe's name).
pub const FISHING_REEL_AND_HOOK: &str = "silentgear:fishing_reel_and_hook";
/// A trident's prongs: the `main` part a trident needs (the jar's part
/// item is `trident_prongs`; `trident_head` is only the compound-part
/// recipe's name — there is no `trident_head` item).
pub const TRIDENT_PRONGS: &str = "silentgear:trident_prongs";
/// The bow's third part (`silentgear:cord`, part type
/// `silentgear:cord` — the jar's only three-part gear recipe binds
/// the limbs, it does not line them).
pub const CORD: &str = "silentgear:cord";
/// An arrow's heads: the `main` part an arrow needs (the jar's part item is
/// `arrow_heads`, plural; `arrow_head` is only the compound-part recipe's
/// name — there is no `arrow_head` item).
pub const ARROW_HEADS: &str = "silentgear:arrow_heads";
/// An arrow's fletching: the third part an arrow needs (`silentgear:fletching`,
/// part type `silentgear:fletching`).
pub const FLETCHING: &str = "silentgear:fletching";

/// A part of a gear item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PartType {
    /// The head of a harvest tool (`silentgear:main`).
    Main,
    /// The handle (`silentgear:rod`).
    Rod,
    /// The armour lining (`silentgear:lining`).
    Lining,
    /// The elytra binding (`silentgear:binding`).
    Binding,
    /// The bow cord (`silentgear:cord`).
    Cord,
    /// The arrow fletching (`silentgear:fletching`).
    Fletching,
}

impl PartType {
    /// The part types a tool assembly requires, exactly one of each. The
    /// helmet takes `Main` + `Lining` instead (see [`assemble_helmet`]), so
    /// `Lining` is deliberately not in this list.
    pub const ALL: [PartType; 2] = [PartType::Main, PartType::Rod];

    /// The part type's data id.
    pub fn id(self) -> &'static str {
        match self {
            PartType::Main => "silentgear:main",
            PartType::Rod => "silentgear:rod",
            PartType::Lining => "silentgear:lining",
            PartType::Binding => "silentgear:binding",
            PartType::Cord => "silentgear:cord",
            PartType::Fletching => "silentgear:fletching",
        }
    }

    /// Parses a part type's data id.
    pub fn from_id(id: &str) -> Option<PartType> {
        [
            PartType::Main,
            PartType::Rod,
            PartType::Lining,
            PartType::Binding,
            PartType::Cord,
            PartType::Fletching,
        ]
        .into_iter()
        .find(|part| part.id() == id)
    }
}

/// How one number combines into the gear's value (`NumberProperty.Operation`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    /// The weighted average upstream uses for a part's own value.
    Average,
    /// The largest value wins.
    Max,
    /// Added after the multiplications.
    Add,
    /// `value * factor` added to the running total.
    MultiplyBase,
    /// The running total multiplied by `1 + factor`.
    MultiplyTotal,
}

/// One number a part contributes, with the operation that folds it in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Modifier {
    /// The number itself.
    pub value: f32,
    /// How it combines.
    pub operation: Operation,
}

impl Modifier {
    /// A value with an operation.
    pub const fn new(value: f32, operation: Operation) -> Modifier {
        Modifier { value, operation }
    }

    /// The operation a bare number in a material file means.
    pub const fn average(value: f32) -> Modifier {
        Modifier::new(value, Operation::Average)
    }
}

/// The properties one material gives as one part type.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PartStats {
    /// `GearProperties.DURABILITY` for this part.
    pub durability: Option<Modifier>,
    /// `GearProperties.HARVEST_SPEED` for this part.
    pub harvest_speed: Option<Modifier>,
    /// `GearProperties.ENCHANTMENT_VALUE` for this part.
    pub enchantment_value: Option<Modifier>,
    /// The harvest tier this part's material asks for.
    pub harvest_tier: Option<HarvestTier>,
    /// `GearProperties.ARMOR_DURABILITY` for this part (the armour fold's
    /// durability stat; a helmet's max damage is 11 × its folded value).
    pub armor_durability: Option<Modifier>,
    /// `armor/helmet` for this part (the helmet-specific armour value).
    pub armor_helmet: Option<Modifier>,
    /// `armor/chestplate` for this part (the chestplate-specific armour value).
    pub armor_chestplate: Option<Modifier>,
    /// `armor/leggings` for this part (the leggings-specific armour value).
    pub armor_leggings: Option<Modifier>,
    /// `armor/boots` for this part (the boots-specific armour value).
    pub armor_boots: Option<Modifier>,
    /// `GearProperties.ARMOR` for this part (the generic armour value the
    /// elytra folds; the other pieces read their `armor/<piece>` instead).
    pub armor: Option<Modifier>,
    /// `GearProperties.ARMOR_TOUGHNESS` for this part.
    pub armor_toughness: Option<Modifier>,
    /// `GearProperties.DRAW_SPEED` for this part (the bow's draw-delay
    /// divisor and the crossbow's charge divisor; folded only by
    /// [`assemble_bow`] / [`assemble_crossbow`]).
    pub draw_speed: Option<Modifier>,
    /// `GearProperties.RANGED_DAMAGE` for this part (the bow's and
    /// crossbow's added arrow base damage; folded only by
    /// [`assemble_bow`] / [`assemble_crossbow`]).
    pub ranged_damage: Option<Modifier>,
    /// `GearProperties.ATTACK_DAMAGE` for this part (the trident's
    /// folded projectile damage input; folded only by
    /// [`assemble_trident`]).
    pub attack_damage: Option<Modifier>,
    /// `GearProperties.ATTACK_SPEED` for this part (the melee fold's
    /// charge rate; folded only by the sword's and dagger's
    /// [`assemble_sword`] / [`assemble_dagger`]).
    pub attack_speed: Option<Modifier>,
    /// `GearProperties.PROJECTILE_SPEED` for this part (the trident's
    /// folded throw velocity multiplier; folded only by
    /// [`assemble_trident`]).
    pub projectile_speed: Option<Modifier>,
    /// `GearProperties.PROJECTILE_ACCURACY` for this part (the arrow's
    /// folded accuracy; folded only by [`assemble_arrow`]).
    pub projectile_accuracy: Option<Modifier>,
}

impl PartStats {
    /// The numeric modifiers for `property`, in material-file order.
    pub fn modifiers(&self, property: Property) -> Vec<Modifier> {
        let one = match property {
            Property::Durability => self.durability,
            Property::HarvestSpeed => self.harvest_speed,
            Property::EnchantmentValue => self.enchantment_value,
            Property::ArmorDurability => self.armor_durability,
            Property::ArmorHelmet => self.armor_helmet,
            Property::ArmorChestplate => self.armor_chestplate,
            Property::ArmorLeggings => self.armor_leggings,
            Property::ArmorBoots => self.armor_boots,
            Property::Armor => self.armor,
            Property::ArmorToughness => self.armor_toughness,
            Property::DrawSpeed => self.draw_speed,
            Property::RangedDamage => self.ranged_damage,
            Property::AttackDamage => self.attack_damage,
            Property::AttackSpeed => self.attack_speed,
            Property::ProjectileSpeed => self.projectile_speed,
            Property::ProjectileAccuracy => self.projectile_accuracy,
        };
        one.into_iter().collect()
    }
}

/// A numeric gear property this slice reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Property {
    /// Durability (the item's max damage).
    Durability,
    /// Mining speed.
    HarvestSpeed,
    /// Enchanting table power.
    EnchantmentValue,
    /// The armour durability factor (a helmet's max damage is 11 × this).
    ArmorDurability,
    /// The helmet-specific armour value (`armor/helmet`).
    ArmorHelmet,
    /// The chestplate-specific armour value (`armor/chestplate`).
    ArmorChestplate,
    /// The leggings-specific armour value (`armor/leggings`).
    ArmorLeggings,
    /// The boots-specific armour value (`armor/boots`).
    ArmorBoots,
    /// The generic armour value (`GearProperties.ARMOR`; the elytra's fold).
    Armor,
    /// Armour toughness.
    ArmorToughness,
    /// Draw speed (the bow's draw-delay and the crossbow's charge divisor).
    DrawSpeed,
    /// Ranged damage (the bow's and crossbow's added arrow base damage).
    RangedDamage,
    /// Attack damage (the trident's projectile-damage input).
    AttackDamage,
    /// Attack speed (the melee weapons' charge rate).
    AttackSpeed,
    /// Projectile speed (the trident's throw velocity multiplier).
    ProjectileSpeed,
    /// Projectile accuracy (the arrow's folded accuracy).
    ProjectileAccuracy,
}

/// Silent Gear's harvest tiers, in the order the game adds them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum HarvestTier {
    /// Hand level: no block is gated.
    Zero,
    /// Wood.
    Wood,
    /// Stone (flint uses this tier in the port).
    Stone,
    /// Iron.
    Iron,
    /// Blaze gold: ranks exactly with iron (its incorrect-blocks tag is the
    /// iron one, and its level hint is iron's "2").
    BlazeGold,
    /// Diamond.
    Diamond,
    /// Gold.
    Gold,
    /// Netherite.
    Netherite,
}

impl HarvestTier {
    /// The material file's tier name.
    pub fn name(self) -> &'static str {
        match self {
            HarvestTier::Zero => "zero",
            HarvestTier::Wood => "wood",
            HarvestTier::Stone => "stone",
            HarvestTier::Iron => "iron",
            HarvestTier::BlazeGold => "blaze_gold",
            HarvestTier::Diamond => "diamond",
            HarvestTier::Gold => "gold",
            HarvestTier::Netherite => "netherite",
        }
    }

    /// Parses a material file's tier name.
    pub fn from_name(name: &str) -> Option<HarvestTier> {
        [
            HarvestTier::Zero,
            HarvestTier::Wood,
            HarvestTier::Stone,
            HarvestTier::Iron,
            HarvestTier::BlazeGold,
            HarvestTier::Diamond,
            HarvestTier::Gold,
            HarvestTier::Netherite,
        ]
        .into_iter()
        .find(|tier| tier.name().eq_ignore_ascii_case(name))
    }
}

/// A material: the properties it gives as a main part and as a rod.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    /// The material id without its namespace (`iron`).
    pub id: &'static str,
    /// What the material gives a `main` part.
    pub main: PartStats,
    /// What the material gives a `rod` part.
    pub rod: PartStats,
    /// What the material gives a `lining` part (traits only for every
    /// material in this table, as in the jar).
    pub lining: PartStats,
    /// What the material gives a `binding` part (traits only for every
    /// material in this table, as in the jar — no table material carries a
    /// `silentgear:binding` section).
    pub binding: PartStats,
    /// What the material gives a `cord` part (only `string` carries one in
    /// this table — jar `silentgear_materials/string.json`).
    pub cord: PartStats,
    /// What the material gives a `fletching` part (only `feather` carries
    /// one in this table — jar `silentgear_materials/feather.json`).
    pub fletching: PartStats,
}

/// The material table, taken from the jar's
/// `data/silentgear/silentgear_materials/<id>.json` (see `FINDINGS.md`).
const MATERIALS: [Material; 19] = [
    Material {
        id: "iron",
        main: PartStats {
            durability: Some(Modifier::average(250.0)),
            harvest_speed: Some(Modifier::average(6.0)),
            enchantment_value: Some(Modifier::average(14.0)),
            draw_speed: Some(Modifier::average(0.1)),
            ranged_damage: Some(Modifier::average(1.0)),
            attack_damage: Some(Modifier::average(2.0)),
            attack_speed: Some(Modifier::average(0.0)),
            projectile_speed: Some(Modifier::average(1.0)),
            projectile_accuracy: Some(Modifier::average(1.1)),
            harvest_tier: Some(HarvestTier::Iron),
            armor_durability: Some(Modifier::average(15.0)),
            armor_helmet: Some(Modifier::average(2.0)),
            armor_chestplate: Some(Modifier::average(6.0)),
            armor_leggings: Some(Modifier::average(5.0)),
            armor_boots: Some(Modifier::average(2.0)),
            armor: Some(Modifier::average(15.0)),
            ..PartStats::DEFAULT
        },
        rod: PartStats::DEFAULT,
        lining: PartStats::DEFAULT,
        binding: PartStats::DEFAULT,
        cord: PartStats::DEFAULT,
        fletching: PartStats::DEFAULT,
    },
    Material {
        id: "wood",
        main: PartStats {
            durability: Some(Modifier::average(59.0)),
            harvest_speed: Some(Modifier::average(2.0)),
            enchantment_value: Some(Modifier::average(15.0)),
            draw_speed: Some(Modifier::average(0.0)),
            ranged_damage: Some(Modifier::average(0.0)),
            attack_damage: Some(Modifier::average(0.0)),
            attack_speed: Some(Modifier::average(0.0)),
            projectile_speed: Some(Modifier::average(1.0)),
            projectile_accuracy: Some(Modifier::average(0.9)),
            harvest_tier: Some(HarvestTier::Wood),
            armor_durability: Some(Modifier::average(8.0)),
            armor_helmet: Some(Modifier::average(1.0)),
            armor_chestplate: Some(Modifier::average(3.0)),
            armor_leggings: Some(Modifier::average(2.0)),
            armor_boots: Some(Modifier::average(1.0)),
            armor: Some(Modifier::average(7.0)),
            ..PartStats::DEFAULT
        },
        rod: PartStats::DEFAULT,
        lining: PartStats::DEFAULT,
        binding: PartStats::DEFAULT,
        cord: PartStats::DEFAULT,
        fletching: PartStats::DEFAULT,
    },
    Material {
        id: "stone",
        main: PartStats {
            durability: Some(Modifier::average(131.0)),
            harvest_speed: Some(Modifier::average(4.0)),
            enchantment_value: Some(Modifier::average(5.0)),
            draw_speed: Some(Modifier::average(-0.2)),
            ranged_damage: Some(Modifier::average(0.0)),
            attack_damage: Some(Modifier::average(1.0)),
            attack_speed: Some(Modifier::average(0.0)),
            projectile_speed: Some(Modifier::average(1.0)),
            projectile_accuracy: Some(Modifier::average(0.8)),
            harvest_tier: Some(HarvestTier::Stone),
            armor_durability: Some(Modifier::average(5.0)),
            armor_helmet: Some(Modifier::average(1.0)),
            armor_chestplate: Some(Modifier::average(2.0)),
            armor_leggings: Some(Modifier::average(1.0)),
            armor_boots: Some(Modifier::average(1.0)),
            armor: Some(Modifier::average(5.0)),
            ..PartStats::DEFAULT
        },
        rod: PartStats {
            harvest_speed: Some(Modifier::new(0.1, Operation::MultiplyTotal)),
            ..PartStats::DEFAULT
        },
        lining: PartStats::DEFAULT,
        binding: PartStats::DEFAULT,
        cord: PartStats::DEFAULT,
        fletching: PartStats::DEFAULT,
    },
    Material {
        id: "diamond",
        main: PartStats {
            durability: Some(Modifier::average(1561.0)),
            harvest_speed: Some(Modifier::average(8.0)),
            enchantment_value: Some(Modifier::average(10.0)),
            draw_speed: Some(Modifier::average(-0.2)),
            ranged_damage: Some(Modifier::average(2.0)),
            attack_damage: Some(Modifier::average(3.0)),
            attack_speed: Some(Modifier::average(0.0)),
            projectile_speed: Some(Modifier::average(0.9)),
            projectile_accuracy: Some(Modifier::average(1.1)),
            harvest_tier: Some(HarvestTier::Diamond),
            armor_durability: Some(Modifier::average(33.0)),
            armor_helmet: Some(Modifier::average(3.0)),
            armor_chestplate: Some(Modifier::average(8.0)),
            armor_leggings: Some(Modifier::average(6.0)),
            armor_boots: Some(Modifier::average(3.0)),
            armor: Some(Modifier::average(20.0)),
            armor_toughness: Some(Modifier::average(8.0)),
        },
        rod: PartStats {
            harvest_speed: Some(Modifier::new(0.2, Operation::MultiplyTotal)),
            ..PartStats::DEFAULT
        },
        lining: PartStats::DEFAULT,
        binding: PartStats::DEFAULT,
        cord: PartStats::DEFAULT,
        fletching: PartStats::DEFAULT,
    },
    Material {
        id: "gold",
        main: PartStats {
            durability: Some(Modifier::average(32.0)),
            harvest_speed: Some(Modifier::average(12.0)),
            enchantment_value: Some(Modifier::average(22.0)),
            draw_speed: Some(Modifier::average(0.3)),
            ranged_damage: Some(Modifier::average(0.0)),
            attack_damage: Some(Modifier::average(0.0)),
            attack_speed: Some(Modifier::average(0.0)),
            projectile_speed: Some(Modifier::average(1.1)),
            projectile_accuracy: Some(Modifier::average(1.0)),
            harvest_tier: Some(HarvestTier::Gold),
            armor_durability: Some(Modifier::average(7.0)),
            armor_helmet: Some(Modifier::average(2.0)),
            armor_chestplate: Some(Modifier::average(5.0)),
            armor_leggings: Some(Modifier::average(3.0)),
            armor_boots: Some(Modifier::average(1.0)),
            armor: Some(Modifier::average(11.0)),
            ..PartStats::DEFAULT
        },
        rod: PartStats {
            harvest_speed: Some(Modifier::new(3.0, Operation::Add)),
            ..PartStats::DEFAULT
        },
        lining: PartStats::DEFAULT,
        binding: PartStats::DEFAULT,
        cord: PartStats::DEFAULT,
        fletching: PartStats::DEFAULT,
    },
    Material {
        id: "flint",
        main: PartStats {
            durability: Some(Modifier::average(124.0)),
            harvest_speed: Some(Modifier::average(5.0)),
            enchantment_value: Some(Modifier::average(3.0)),
            draw_speed: Some(Modifier::average(-0.3)),
            ranged_damage: Some(Modifier::average(1.0)),
            attack_damage: Some(Modifier::average(2.0)),
            attack_speed: Some(Modifier::average(-0.1)),
            projectile_speed: Some(Modifier::average(1.0)),
            projectile_accuracy: Some(Modifier::average(1.0)),
            harvest_tier: Some(HarvestTier::Stone),
            armor_durability: Some(Modifier::average(4.0)),
            armor_helmet: Some(Modifier::average(0.5)),
            armor_chestplate: Some(Modifier::average(2.0)),
            armor_leggings: Some(Modifier::average(1.0)),
            armor_boots: Some(Modifier::average(0.5)),
            armor: Some(Modifier::average(4.0)),
            ..PartStats::DEFAULT
        },
        rod: PartStats::DEFAULT,
        lining: PartStats::DEFAULT,
        binding: PartStats::DEFAULT,
        cord: PartStats::DEFAULT,
        fletching: PartStats::DEFAULT,
    },
    Material {
        id: "leather",
        main: PartStats {
            durability: Some(Modifier::average(0.0)),
            enchantment_value: Some(Modifier::average(15.0)),
            armor_durability: Some(Modifier::average(5.0)),
            armor_helmet: Some(Modifier::average(1.0)),
            armor_chestplate: Some(Modifier::average(3.0)),
            armor_leggings: Some(Modifier::average(2.0)),
            armor_boots: Some(Modifier::average(1.0)),
            armor: Some(Modifier::average(7.0)),
            ..PartStats::DEFAULT
        },
        rod: PartStats::DEFAULT,
        // The jar's leather lining carries traits only (no numeric fold).
        lining: PartStats::DEFAULT,
        binding: PartStats::DEFAULT,
        cord: PartStats::DEFAULT,
        fletching: PartStats::DEFAULT,
    },
    Material {
        // Jar `silentgear_materials/slime.json`: its only section is the
        // lining (armor_toughness ADD 0.5; its `bounce` trait instance is in
        // MATERIAL_TRAITS), so it is refused as a head like the end rod.
        id: "slime",
        main: PartStats::DEFAULT,
        rod: PartStats::DEFAULT,
        lining: PartStats {
            armor_toughness: Some(Modifier::new(0.5, Operation::Add)),
            ..PartStats::DEFAULT
        },
        binding: PartStats::DEFAULT,
        cord: PartStats::DEFAULT,
        fletching: PartStats::DEFAULT,
    },
    Material {
        id: "netherite",
        main: PartStats::DEFAULT,
        rod: PartStats::DEFAULT,
        lining: PartStats::DEFAULT,
        binding: PartStats::DEFAULT,
        cord: PartStats::DEFAULT,
        fletching: PartStats::DEFAULT,
    },
    Material {
        // Jar `silentgear_materials/string.json`: a cord-only material
        // (no `main` section — it can never be a limbs material). Its
        // binding section carries repair efficiency only, not driven.
        id: "string",
        main: PartStats::DEFAULT,
        rod: PartStats::DEFAULT,
        lining: PartStats::DEFAULT,
        binding: PartStats::DEFAULT,
        cord: PartStats {
            draw_speed: Some(Modifier::new(0.1, Operation::MultiplyBase)),
            ..PartStats::DEFAULT
        },
        fletching: PartStats::DEFAULT,
    },
    Material {
        // Jar `silentgear_materials/feather.json`: the fletching material
        // (accuracy 1.1 / speed 0.9 in its fletching section). Its main
        // section carries durability 0 — as a heads material it folds to
        // no durability and `assemble_arrow` refuses it there.
        id: "feather",
        main: PartStats {
            durability: Some(Modifier::average(0.0)),
            enchantment_value: Some(Modifier::average(9.0)),
            armor_durability: Some(Modifier::average(2.0)),
            armor_helmet: Some(Modifier::average(0.5)),
            armor_chestplate: Some(Modifier::average(1.0)),
            armor_leggings: Some(Modifier::average(1.0)),
            armor_boots: Some(Modifier::average(0.5)),
            armor: Some(Modifier::average(3.0)),
            ..PartStats::DEFAULT
        },
        rod: PartStats::DEFAULT,
        lining: PartStats::DEFAULT,
        binding: PartStats::DEFAULT,
        cord: PartStats::DEFAULT,
        fletching: PartStats {
            projectile_accuracy: Some(Modifier::average(1.1)),
            projectile_speed: Some(Modifier::average(0.9)),
            ..PartStats::DEFAULT
        },
    },
    // Jar `silentgear_materials/invar.json` (0.2.27): adamant-carrier main
    // plus a durability/attack MULTIPLY_TOTAL rod.
    Material {
        id: "invar",
        main: PartStats {
            durability: Some(Modifier::average(640.0)),
            harvest_speed: Some(Modifier::average(7.0)),
            enchantment_value: Some(Modifier::average(13.0)),
            draw_speed: Some(Modifier::average(0.0)),
            ranged_damage: Some(Modifier::average(2.0)),
            attack_damage: Some(Modifier::average(3.5)),
            attack_speed: Some(Modifier::average(0.0)),
            harvest_tier: Some(HarvestTier::Iron),
            armor_durability: Some(Modifier::average(20.0)),
            armor_helmet: Some(Modifier::average(2.0)),
            armor_chestplate: Some(Modifier::average(8.0)),
            armor_leggings: Some(Modifier::average(6.0)),
            armor_boots: Some(Modifier::average(2.0)),
            armor: Some(Modifier::average(18.0)),
            armor_toughness: Some(Modifier::average(2.0)),
            ..PartStats::DEFAULT
        },
        rod: PartStats {
            durability: Some(Modifier::new(0.3, Operation::MultiplyTotal)),
            attack_damage: Some(Modifier::new(0.1, Operation::MultiplyTotal)),
            ..PartStats::DEFAULT
        },
        lining: PartStats::DEFAULT,
        binding: PartStats::DEFAULT,
        cord: PartStats::DEFAULT,
        fletching: PartStats::DEFAULT,
    },
    // Jar `silentgear_materials/lead.json` (0.2.27): aquatic-carrier main
    // plus a durability/harvest MULTIPLY_TOTAL rod (soft trait there).
    Material {
        id: "lead",
        main: PartStats {
            durability: Some(Modifier::average(260.0)),
            harvest_speed: Some(Modifier::average(4.0)),
            enchantment_value: Some(Modifier::average(15.0)),
            draw_speed: Some(Modifier::average(-0.3)),
            ranged_damage: Some(Modifier::average(1.0)),
            attack_damage: Some(Modifier::average(2.0)),
            attack_speed: Some(Modifier::average(-0.4)),
            harvest_tier: Some(HarvestTier::Iron),
            armor_durability: Some(Modifier::average(14.0)),
            armor_helmet: Some(Modifier::average(2.0)),
            armor_chestplate: Some(Modifier::average(5.0)),
            armor_leggings: Some(Modifier::average(4.0)),
            armor_boots: Some(Modifier::average(2.0)),
            armor: Some(Modifier::average(13.0)),
            ..PartStats::DEFAULT
        },
        rod: PartStats {
            durability: Some(Modifier::new(0.1, Operation::MultiplyTotal)),
            harvest_speed: Some(Modifier::new(-0.1, Operation::MultiplyTotal)),
            ..PartStats::DEFAULT
        },
        lining: PartStats::DEFAULT,
        binding: PartStats::DEFAULT,
        cord: PartStats::DEFAULT,
        fletching: PartStats::DEFAULT,
    },
    // Jar `silentgear_materials/nickel.json` (0.2.27): adamant-carrier main
    // plus a durability/attack MULTIPLY_TOTAL rod.
    Material {
        id: "nickel",
        main: PartStats {
            durability: Some(Modifier::average(380.0)),
            harvest_speed: Some(Modifier::average(7.0)),
            enchantment_value: Some(Modifier::average(12.0)),
            draw_speed: Some(Modifier::average(0.1)),
            ranged_damage: Some(Modifier::average(0.5)),
            attack_damage: Some(Modifier::average(2.5)),
            attack_speed: Some(Modifier::average(0.1)),
            harvest_tier: Some(HarvestTier::Iron),
            armor_durability: Some(Modifier::average(17.0)),
            armor_helmet: Some(Modifier::average(2.0)),
            armor_chestplate: Some(Modifier::average(5.0)),
            armor_leggings: Some(Modifier::average(4.0)),
            armor_boots: Some(Modifier::average(2.0)),
            armor: Some(Modifier::average(13.0)),
            ..PartStats::DEFAULT
        },
        rod: PartStats {
            durability: Some(Modifier::new(0.2, Operation::MultiplyTotal)),
            attack_damage: Some(Modifier::new(0.1, Operation::MultiplyTotal)),
            ..PartStats::DEFAULT
        },
        lining: PartStats::DEFAULT,
        binding: PartStats::DEFAULT,
        cord: PartStats::DEFAULT,
        fletching: PartStats::DEFAULT,
    },
    // Jar `silentgear_materials/refined_iron.json` (0.2.27):
    // stellar-carrier main plus a durability/ranged MULTIPLY_TOTAL rod.
    Material {
        id: "refined_iron",
        main: PartStats {
            durability: Some(Modifier::average(512.0)),
            harvest_speed: Some(Modifier::average(7.0)),
            enchantment_value: Some(Modifier::average(15.0)),
            draw_speed: Some(Modifier::average(0.0)),
            ranged_damage: Some(Modifier::average(2.0)),
            attack_damage: Some(Modifier::average(3.0)),
            attack_speed: Some(Modifier::average(0.0)),
            harvest_tier: Some(HarvestTier::Iron),
            armor_durability: Some(Modifier::average(20.0)),
            armor_helmet: Some(Modifier::average(3.0)),
            armor_chestplate: Some(Modifier::average(7.0)),
            armor_leggings: Some(Modifier::average(5.0)),
            armor_boots: Some(Modifier::average(3.0)),
            armor: Some(Modifier::average(18.0)),
            armor_toughness: Some(Modifier::average(2.0)),
            ..PartStats::DEFAULT
        },
        rod: PartStats {
            durability: Some(Modifier::new(0.15, Operation::MultiplyTotal)),
            ranged_damage: Some(Modifier::new(0.1, Operation::MultiplyTotal)),
            ..PartStats::DEFAULT
        },
        lining: PartStats::DEFAULT,
        binding: PartStats::DEFAULT,
        cord: PartStats::DEFAULT,
        fletching: PartStats::DEFAULT,
    },
    // Jar `silentgear_materials/barrier.json` (0.2.27): adamant+holy main,
    // no rod section at all (a rod part folds nothing numeric there).
    Material {
        id: "barrier",
        main: PartStats {
            durability: Some(Modifier::average(1337.0)),
            harvest_speed: Some(Modifier::average(5.0)),
            enchantment_value: Some(Modifier::average(5.0)),
            draw_speed: Some(Modifier::average(0.0)),
            ranged_damage: Some(Modifier::average(1.0)),
            attack_damage: Some(Modifier::average(1.0)),
            attack_speed: Some(Modifier::average(0.0)),
            harvest_tier: Some(HarvestTier::Wood),
            armor_durability: Some(Modifier::average(84.0)),
            armor_helmet: Some(Modifier::average(3.0)),
            armor_chestplate: Some(Modifier::average(8.0)),
            armor_leggings: Some(Modifier::average(6.0)),
            armor_boots: Some(Modifier::average(3.0)),
            armor: Some(Modifier::average(20.0)),
            armor_toughness: Some(Modifier::average(10.0)),
            ..PartStats::DEFAULT
        },
        rod: PartStats::DEFAULT,
        lining: PartStats::DEFAULT,
        binding: PartStats::DEFAULT,
        cord: PartStats::DEFAULT,
        fletching: PartStats::DEFAULT,
    },
    // Jar `silentgear_materials/blaze_gold.json` (0.2.31): main
    // 69/15/24 with its own tier variant (the iron tag), armour
    // 13/2/5/4/2 and toughness 1, ranged/attack rows; rod harvest
    // speed MULTIPLY_TOTAL 0.1. Tip/coating sections exist in the jar
    // but have no part type in this port.
    Material {
        id: "blaze_gold",
        main: PartStats {
            durability: Some(Modifier::average(69.0)),
            harvest_speed: Some(Modifier::average(15.0)),
            enchantment_value: Some(Modifier::average(24.0)),
            draw_speed: Some(Modifier::average(0.2)),
            ranged_damage: Some(Modifier::average(1.0)),
            attack_damage: Some(Modifier::average(2.0)),
            attack_speed: Some(Modifier::average(0.1)),
            projectile_speed: Some(Modifier::average(1.2)),
            projectile_accuracy: Some(Modifier::average(0.9)),
            harvest_tier: Some(HarvestTier::BlazeGold),
            armor_durability: Some(Modifier::average(9.0)),
            armor_helmet: Some(Modifier::average(2.0)),
            armor_chestplate: Some(Modifier::average(5.0)),
            armor_leggings: Some(Modifier::average(4.0)),
            armor_boots: Some(Modifier::average(2.0)),
            armor: Some(Modifier::average(13.0)),
            armor_toughness: Some(Modifier::average(1.0)),
        },
        rod: PartStats {
            harvest_speed: Some(Modifier::new(0.1, Operation::MultiplyTotal)),
            ..PartStats::DEFAULT
        },
        lining: PartStats::DEFAULT,
        binding: PartStats::DEFAULT,
        cord: PartStats::DEFAULT,
        fletching: PartStats::DEFAULT,
    },
    // Jar `silentgear_materials/lumium.json` (0.2.34): main 920/15/14 with
    // the diamond tier, armour 20/2/8/6/2 + toughness 4, ranged 2, attack 4;
    // rod harvest speed MULTIPLY_TOTAL 0.2 and ranged MULTIPLY_TOTAL 0.1.
    // Main and rod both carry malleable 3 and refractive 1 (ratio 0.5).
    Material {
        id: "lumium",
        main: PartStats {
            durability: Some(Modifier::average(920.0)),
            harvest_speed: Some(Modifier::average(15.0)),
            enchantment_value: Some(Modifier::average(14.0)),
            draw_speed: Some(Modifier::average(0.0)),
            ranged_damage: Some(Modifier::average(2.0)),
            attack_damage: Some(Modifier::average(4.0)),
            attack_speed: Some(Modifier::average(0.2)),
            harvest_tier: Some(HarvestTier::Diamond),
            armor_durability: Some(Modifier::average(20.0)),
            armor_helmet: Some(Modifier::average(2.0)),
            armor_chestplate: Some(Modifier::average(8.0)),
            armor_leggings: Some(Modifier::average(6.0)),
            armor_boots: Some(Modifier::average(2.0)),
            armor: Some(Modifier::average(18.0)),
            armor_toughness: Some(Modifier::average(4.0)),
            ..PartStats::DEFAULT
        },
        rod: PartStats {
            harvest_speed: Some(Modifier::new(0.2, Operation::MultiplyTotal)),
            ranged_damage: Some(Modifier::new(0.1, Operation::MultiplyTotal)),
            ..PartStats::DEFAULT
        },
        lining: PartStats::DEFAULT,
        binding: PartStats::DEFAULT,
        cord: PartStats::DEFAULT,
        fletching: PartStats::DEFAULT,
    },
    // Jar `silentgear_materials/end_rod.json` (0.2.35): a rod-only material
    // (no main section) whose rod carries attack/ranged MULTIPLY_TOTAL 0.1
    // and harvest speed 0.2. Its traits are in `MATERIAL_TRAITS`.
    Material {
        id: "end_rod",
        main: PartStats::DEFAULT,
        rod: PartStats {
            attack_damage: Some(Modifier::new(0.1, Operation::MultiplyTotal)),
            harvest_speed: Some(Modifier::new(0.2, Operation::MultiplyTotal)),
            ranged_damage: Some(Modifier::new(0.1, Operation::MultiplyTotal)),
            ..PartStats::DEFAULT
        },
        lining: PartStats::DEFAULT,
        binding: PartStats::DEFAULT,
        cord: PartStats::DEFAULT,
        fletching: PartStats::DEFAULT,
    },
];

impl PartStats {
    /// An empty set of part properties.
    pub const DEFAULT: PartStats = PartStats {
        durability: None,
        harvest_speed: None,
        enchantment_value: None,
        harvest_tier: None,
        armor_durability: None,
        armor_helmet: None,
        armor_chestplate: None,
        armor_leggings: None,
        armor_boots: None,
        armor: None,
        armor_toughness: None,
        draw_speed: None,
        ranged_damage: None,
        attack_damage: None,
        attack_speed: None,
        projectile_speed: None,
        projectile_accuracy: None,
    };
}

/// Looks a material up by its short id or its namespaced id.
pub fn material(id: &str) -> Option<Material> {
    let short = id.strip_prefix("silentgear:").unwrap_or(id);
    MATERIALS.into_iter().find(|material| material.id == short)
}

/// One condition on a trait instance (`ITraitCondition`): the trait only
/// applies when every condition on it matches the gear being built.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TraitCondition {
    /// The gear type is the named type or descends from it
    /// (`GearTypeTraitCondition`).
    GearType(&'static str),
    /// At least this many parts carry the trait (`MaterialCountTraitCondition`).
    MaterialCount(u32),
    /// At least this share of the parts carries it (`MaterialRatioTraitCondition`).
    MaterialRatio(f32),
    /// Any child matches (`OrTraitCondition`).
    Or(&'static [TraitCondition]),
    /// Every child matches (`AndTraitCondition`).
    And(&'static [TraitCondition]),
    /// The single child does not match (`NotTraitCondition`).
    Not(&'static [TraitCondition]),
}

/// One trait a material gives as one part type (`TraitInstance` in a
/// material file's `traits` list).
#[derive(Clone, Copy, Debug, PartialEq)]
struct TraitSpec {
    /// The trait id.
    id: &'static str,
    /// The level this material section grants.
    level: u32,
    /// Instance conditions from the material file.
    conditions: &'static [TraitCondition],
}

/// A trait definition carried for this port's materials: its maximum level
/// and its definition-level conditions (the jar's `silentgear_traits/*.json`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct TraitDef {
    id: &'static str,
    max_level: u32,
    conditions: &'static [TraitCondition],
}

/// The trait definitions the table below references.
const TRAIT_DEFS: &[TraitDef] = &[
    TraitDef {
        id: "silentgear:malleable",
        max_level: 5,
        conditions: &[],
    },
    TraitDef {
        id: "silentgear:flexible",
        max_level: 5,
        conditions: &[],
    },
    // Jar `silentgear_traits/sturdy.json` (0.2.35): max level 5, no
    // definition conditions (a durability trait, its effect parameters in
    // `durability_mods`).
    TraitDef {
        id: "silentgear:sturdy",
        max_level: 5,
        conditions: &[],
    },
    TraitDef {
        id: "silentgear:flammable",
        max_level: 1,
        conditions: &[],
    },
    TraitDef {
        id: "silentgear:jagged",
        max_level: 5,
        conditions: &[TraitCondition::GearType("silentgear:tool")],
    },
    TraitDef {
        id: "silentgear:ancient",
        max_level: 5,
        conditions: &[TraitCondition::GearType("silentgear:tool")],
    },
    TraitDef {
        id: "silentgear:brittle",
        max_level: 5,
        conditions: &[],
    },
    TraitDef {
        id: "silentgear:crushing",
        max_level: 5,
        conditions: &[],
    },
    TraitDef {
        id: "silentgear:lustrous",
        max_level: 5,
        conditions: &[TraitCondition::GearType("silentgear:harvest_tool")],
    },
    TraitDef {
        id: "silentgear:brilliant",
        max_level: 1,
        conditions: &[],
    },
    TraitDef {
        id: "silentgear:soft",
        max_level: 5,
        conditions: &[TraitCondition::GearType("silentgear:tool")],
    },
    TraitDef {
        id: "silentgear:bending",
        max_level: 5,
        conditions: &[],
    },
    TraitDef {
        id: "silentgear:snow_walker",
        max_level: 1,
        conditions: &[],
    },
    TraitDef {
        id: "silentgear:flutter",
        max_level: 5,
        conditions: &[],
    },
    TraitDef {
        id: "silentgear:adamant",
        max_level: 5,
        conditions: &[],
    },
    TraitDef {
        id: "silentgear:aquatic",
        max_level: 5,
        conditions: &[],
    },
    TraitDef {
        id: "silentgear:stellar",
        max_level: 5,
        conditions: &[],
    },
    TraitDef {
        id: "silentgear:holy",
        max_level: 5,
        conditions: &[TraitCondition::GearType("silentgear:weapon")],
    },
    // Jar `silentgear_traits/greedy.json` and `magnetic.json` (0.2.31):
    // the item_magnet carriers (the block-mining-speed effect greedy also
    // carries is a separate family, still gap 3).
    TraitDef {
        id: "silentgear:greedy",
        max_level: 5,
        conditions: &[],
    },
    TraitDef {
        id: "silentgear:magnetic",
        max_level: 5,
        conditions: &[],
    },
    // Jar `silentgear_traits/refractive.json` (0.2.34): the block placer.
    TraitDef {
        id: "silentgear:refractive",
        max_level: 1,
        conditions: &[TraitCondition::GearType("silentgear:tool")],
    },
    // Jar `silentgear_traits/bounce.json` (0.2.36): the negate_damage
    // carrier, definition condition gear_type silentgear:armor.
    TraitDef {
        id: "silentgear:bounce",
        max_level: 1,
        conditions: &[TraitCondition::GearType("silentgear:armor")],
    },
];

fn trait_def(id: &str) -> Option<TraitDef> {
    TRAIT_DEFS.iter().find(|def| def.id == id).copied()
}

/// The trait lists the jar's material files carry, per material and part
/// type, for the sections this port's parts use (`silentgear_materials/*.json`;
/// tip/coating/grip/setting sections have no part here and are not carried).
const MATERIAL_TRAITS: &[(&str, PartType, &[TraitSpec])] = &[
    (
        "iron",
        PartType::Main,
        &[TraitSpec {
            id: "silentgear:malleable",
            level: 3,
            conditions: &[],
        }],
    ),
    (
        "iron",
        PartType::Rod,
        &[TraitSpec {
            id: "silentgear:flexible",
            level: 2,
            conditions: &[],
        }],
    ),
    (
        "wood",
        PartType::Main,
        &[
            TraitSpec {
                id: "silentgear:flammable",
                level: 1,
                conditions: &[],
            },
            TraitSpec {
                id: "silentgear:jagged",
                level: 1,
                conditions: &[],
            },
        ],
    ),
    (
        "wood",
        PartType::Rod,
        &[TraitSpec {
            id: "silentgear:flexible",
            level: 2,
            conditions: &[],
        }],
    ),
    (
        "stone",
        PartType::Main,
        &[TraitSpec {
            id: "silentgear:ancient",
            level: 1,
            conditions: &[],
        }],
    ),
    (
        "stone",
        PartType::Rod,
        &[
            TraitSpec {
                id: "silentgear:brittle",
                level: 2,
                conditions: &[],
            },
            TraitSpec {
                id: "silentgear:crushing",
                level: 2,
                conditions: &[],
            },
        ],
    ),
    (
        "diamond",
        PartType::Main,
        &[
            TraitSpec {
                id: "silentgear:brittle",
                level: 2,
                conditions: &[],
            },
            TraitSpec {
                id: "silentgear:lustrous",
                level: 1,
                conditions: &[TraitCondition::Or(&[
                    TraitCondition::MaterialCount(3),
                    TraitCondition::MaterialRatio(0.5),
                ])],
            },
        ],
    ),
    (
        "diamond",
        PartType::Rod,
        &[
            TraitSpec {
                id: "silentgear:brittle",
                level: 5,
                conditions: &[TraitCondition::MaterialRatio(0.5)],
            },
            TraitSpec {
                id: "silentgear:lustrous",
                level: 4,
                conditions: &[TraitCondition::MaterialRatio(0.5)],
            },
        ],
    ),
    (
        "gold",
        PartType::Main,
        &[
            TraitSpec {
                id: "silentgear:brilliant",
                level: 1,
                conditions: &[TraitCondition::MaterialRatio(0.7)],
            },
            TraitSpec {
                id: "silentgear:malleable",
                level: 1,
                conditions: &[],
            },
            TraitSpec {
                id: "silentgear:soft",
                level: 3,
                conditions: &[],
            },
        ],
    ),
    (
        "gold",
        PartType::Rod,
        &[TraitSpec {
            id: "silentgear:bending",
            level: 4,
            conditions: &[],
        }],
    ),
    (
        "flint",
        PartType::Main,
        &[TraitSpec {
            id: "silentgear:jagged",
            level: 3,
            conditions: &[],
        }],
    ),
    (
        "flint",
        PartType::Rod,
        &[
            TraitSpec {
                id: "silentgear:brittle",
                level: 3,
                conditions: &[],
            },
            TraitSpec {
                id: "silentgear:jagged",
                level: 2,
                conditions: &[],
            },
        ],
    ),
    (
        "leather",
        PartType::Main,
        &[TraitSpec {
            id: "silentgear:snow_walker",
            level: 1,
            conditions: &[TraitCondition::GearType("silentgear:boots")],
        }],
    ),
    (
        "leather",
        PartType::Lining,
        &[TraitSpec {
            id: "silentgear:flexible",
            level: 4,
            conditions: &[],
        }],
    ),
    (
        "slime",
        PartType::Lining,
        &[TraitSpec {
            id: "silentgear:bounce",
            level: 1,
            conditions: &[],
        }],
    ),
    (
        "string",
        PartType::Binding,
        &[TraitSpec {
            id: "silentgear:flexible",
            level: 1,
            conditions: &[],
        }],
    ),
    (
        "feather",
        PartType::Main,
        &[TraitSpec {
            id: "silentgear:flutter",
            level: 1,
            conditions: &[],
        }],
    ),
    // Jar `silentgear_materials/invar.json` (0.2.27).
    (
        "invar",
        PartType::Main,
        &[
            TraitSpec {
                id: "silentgear:malleable",
                level: 3,
                conditions: &[],
            },
            TraitSpec {
                id: "silentgear:adamant",
                level: 2,
                conditions: &[TraitCondition::Or(&[
                    TraitCondition::MaterialCount(3),
                    TraitCondition::MaterialRatio(0.35),
                ])],
            },
        ],
    ),
    (
        "invar",
        PartType::Rod,
        &[TraitSpec {
            id: "silentgear:malleable",
            level: 3,
            conditions: &[],
        }],
    ),
    // Jar `silentgear_materials/lead.json` (0.2.27).
    (
        "lead",
        PartType::Main,
        &[
            TraitSpec {
                id: "silentgear:malleable",
                level: 2,
                conditions: &[],
            },
            TraitSpec {
                id: "silentgear:aquatic",
                level: 2,
                conditions: &[TraitCondition::Or(&[
                    TraitCondition::MaterialCount(3),
                    TraitCondition::MaterialRatio(0.35),
                ])],
            },
        ],
    ),
    (
        "lead",
        PartType::Rod,
        &[TraitSpec {
            id: "silentgear:soft",
            level: 4,
            conditions: &[],
        }],
    ),
    // Jar `silentgear_materials/nickel.json` (0.2.27).
    (
        "nickel",
        PartType::Main,
        &[
            TraitSpec {
                id: "silentgear:malleable",
                level: 3,
                conditions: &[],
            },
            TraitSpec {
                id: "silentgear:adamant",
                level: 1,
                conditions: &[TraitCondition::Or(&[
                    TraitCondition::MaterialCount(3),
                    TraitCondition::MaterialRatio(0.35),
                ])],
            },
        ],
    ),
    (
        "nickel",
        PartType::Rod,
        &[TraitSpec {
            id: "silentgear:malleable",
            level: 3,
            conditions: &[],
        }],
    ),
    // Jar `silentgear_materials/refined_iron.json` (0.2.27).
    (
        "refined_iron",
        PartType::Main,
        &[
            TraitSpec {
                id: "silentgear:malleable",
                level: 4,
                conditions: &[],
            },
            TraitSpec {
                id: "silentgear:stellar",
                level: 1,
                conditions: &[],
            },
        ],
    ),
    (
        "refined_iron",
        PartType::Rod,
        &[TraitSpec {
            id: "silentgear:malleable",
            level: 4,
            conditions: &[],
        }],
    ),
    // Jar `silentgear_materials/barrier.json` (0.2.27; no rod section).
    (
        "barrier",
        PartType::Main,
        &[
            TraitSpec {
                id: "silentgear:adamant",
                level: 5,
                conditions: &[],
            },
            TraitSpec {
                id: "silentgear:holy",
                level: 5,
                conditions: &[],
            },
        ],
    ),
    // Jar `silentgear_materials/blaze_gold.json` (0.2.31): main brilliant 1
    // (ratio-gated at 0.7), greedy 3, malleable 3; rod flexible 3.
    (
        "blaze_gold",
        PartType::Main,
        &[
            TraitSpec {
                id: "silentgear:brilliant",
                level: 1,
                conditions: &[TraitCondition::MaterialRatio(0.7)],
            },
            TraitSpec {
                id: "silentgear:greedy",
                level: 3,
                conditions: &[],
            },
            TraitSpec {
                id: "silentgear:malleable",
                level: 3,
                conditions: &[],
            },
        ],
    ),
    (
        "blaze_gold",
        PartType::Rod,
        &[TraitSpec {
            id: "silentgear:flexible",
            level: 3,
            conditions: &[],
        }],
    ),
    // Jar `silentgear_materials/lumium.json` (0.2.34): main and rod carry
    // malleable 3 and refractive 1 under material_ratio >= 0.5.
    (
        "lumium",
        PartType::Main,
        &[
            TraitSpec {
                id: "silentgear:malleable",
                level: 3,
                conditions: &[],
            },
            TraitSpec {
                id: "silentgear:refractive",
                level: 1,
                conditions: &[TraitCondition::MaterialRatio(0.5)],
            },
        ],
    ),
    (
        "lumium",
        PartType::Rod,
        &[
            TraitSpec {
                id: "silentgear:malleable",
                level: 3,
                conditions: &[],
            },
            TraitSpec {
                id: "silentgear:refractive",
                level: 1,
                conditions: &[TraitCondition::MaterialRatio(0.5)],
            },
        ],
    ),
    // Jar `silentgear_materials/end_rod.json` (0.2.35): the rod carries
    // flexible 4, sturdy 2 and refractive 1.
    (
        "end_rod",
        PartType::Rod,
        &[
            TraitSpec {
                id: "silentgear:flexible",
                level: 4,
                conditions: &[],
            },
            TraitSpec {
                id: "silentgear:sturdy",
                level: 2,
                conditions: &[],
            },
            TraitSpec {
                id: "silentgear:refractive",
                level: 1,
                conditions: &[],
            },
        ],
    ),
];

fn material_traits(material_id: &str, part: PartType) -> &'static [TraitSpec] {
    MATERIAL_TRAITS
        .iter()
        .find(|(id, kind, _)| *id == material_id && *kind == part)
        .map(|(_, _, specs)| *specs)
        .unwrap_or(&[])
}

/// The parent gear types of `gear_type` (`GearTypes` Builder parents), by
/// short id.
fn gear_type_ancestors(gear_type: &str) -> &'static [&'static str] {
    match gear_type {
        "pickaxe" | "axe" | "shovel" | "hoe" | "shears" | "sickle" | "hammer" | "excavator" => &[
            "silentgear:harvest_tool",
            "silentgear:tool",
            "silentgear:all",
        ],
        "sword" | "dagger" => &[
            "silentgear:melee_weapon",
            "silentgear:weapon",
            "silentgear:tool",
            "silentgear:all",
        ],
        "bow" | "crossbow" => &[
            "silentgear:ranged_weapon",
            "silentgear:weapon",
            "silentgear:tool",
            "silentgear:all",
        ],
        "trident" => &[
            "silentgear:hybrid_weapon",
            "silentgear:weapon",
            "silentgear:tool",
            "silentgear:all",
        ],
        "fishing_rod" | "shield" => &["silentgear:tool", "silentgear:all"],
        "helmet" | "chestplate" | "leggings" | "boots" | "elytra" => {
            &["silentgear:armor", "silentgear:all"]
        }
        "arrow" => &["silentgear:projectile", "silentgear:all"],
        "harvest_tool" => &["silentgear:tool", "silentgear:all"],
        "melee_weapon" | "ranged_weapon" | "hybrid_weapon" => {
            &["silentgear:weapon", "silentgear:tool", "silentgear:all"]
        }
        "weapon" => &["silentgear:tool", "silentgear:all"],
        _ => &["silentgear:all"],
    }
}

/// Whether `gear_type` is `required` or descends from it
/// (`GearType.matches`).
fn gear_type_matches(gear_type: &str, required: &str) -> bool {
    let short = gear_type.strip_prefix("silentgear:").unwrap_or(gear_type);
    gear_type == required || gear_type_ancestors(short).contains(&required)
}

fn condition_matches(
    condition: &TraitCondition,
    gear_type: &str,
    parts_with_trait: usize,
    part_count: usize,
) -> bool {
    match condition {
        TraitCondition::GearType(required) => gear_type_matches(gear_type, required),
        TraitCondition::MaterialCount(count) => parts_with_trait >= *count as usize,
        TraitCondition::MaterialRatio(ratio) => {
            part_count > 0 && (parts_with_trait as f32 / part_count as f32) >= *ratio
        }
        TraitCondition::Or(children) => children
            .iter()
            .any(|child| condition_matches(child, gear_type, parts_with_trait, part_count)),
        TraitCondition::And(children) => children
            .iter()
            .all(|child| condition_matches(child, gear_type, parts_with_trait, part_count)),
        TraitCondition::Not(children) => !children
            .first()
            .is_some_and(|child| condition_matches(child, gear_type, parts_with_trait, part_count)),
    }
}

/// One trait on an assembled gear, after aggregation and condition
/// filtering (`TraitInstance` in the gear's final trait list).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AggregatedTrait {
    /// The trait id.
    pub id: &'static str,
    /// The aggregated level.
    pub level: u32,
}

/// The traits an assembly carries: every part's material trait instances,
/// aggregated with `TraitListProperty.computeTraits` (levels summed,
/// divided by `min(total instances / 2, instances of the trait)`, rounded,
/// clamped to the trait's maximum) and filtered by their conditions
/// (definition conditions unioned with instance conditions,
/// `TraitInstance.conditionsMatch`). Parts are this port's collapsed
/// one-material-per-part list (compound parts are gap 4).
pub fn gear_traits(parts: &[(PartType, Material)], gear_type: &str) -> Vec<AggregatedTrait> {
    let mut instances: Vec<(&'static str, u32, Vec<TraitCondition>)> = Vec::new();
    let mut parts_with: Vec<(&'static str, usize)> = Vec::new();
    for (kind, material_) in parts {
        let specs = material_traits(material_.id, *kind);
        let mut seen_on_part: Vec<&'static str> = Vec::new();
        for spec in specs {
            if !seen_on_part.contains(&spec.id) {
                seen_on_part.push(spec.id);
                match parts_with.iter_mut().find(|(id, _)| *id == spec.id) {
                    Some((_, count)) => *count += 1,
                    None => parts_with.push((spec.id, 1)),
                }
            }
            let mut conditions: Vec<TraitCondition> = trait_def(spec.id)
                .map(|def| def.conditions)
                .unwrap_or(&[])
                .to_vec();
            conditions.extend(spec.conditions.iter().copied());
            instances.push((spec.id, spec.level, conditions));
        }
    }
    let total = instances.len() as f32;
    let mut order: Vec<&'static str> = Vec::new();
    for (id, _, _) in &instances {
        if !order.contains(id) {
            order.push(id);
        }
    }
    let mut ret = Vec::new();
    for id in order {
        let mut sum = 0u32;
        let mut count = 0usize;
        let mut conditions: Vec<TraitCondition> = Vec::new();
        for (inst_id, level, inst_conditions) in &instances {
            if *inst_id == id {
                sum += *level;
                count += 1;
                for condition in inst_conditions {
                    if !conditions.contains(condition) {
                        conditions.push(*condition);
                    }
                }
            }
        }
        let divisor = (total / 2.0).min(count as f32);
        let level = if divisor > 0.0 {
            (sum as f32 / divisor).round()
        } else {
            sum as f32
        };
        let max_level = trait_def(id).map(|def| def.max_level).unwrap_or(5);
        let level = (level as i64).clamp(1, i64::from(max_level)) as u32;
        let with = parts_with
            .iter()
            .find(|(part_id, _)| *part_id == id)
            .map(|(_, count)| *count)
            .unwrap_or(0);
        if conditions
            .iter()
            .all(|condition| condition_matches(condition, gear_type, with, parts.len()))
        {
            ret.push(AggregatedTrait { id, level });
        }
    }
    ret
}

/// The traits on a stored gear record (its carried parts, resolved through
/// the material table).
pub fn record_traits(record: &GearRecord) -> Vec<AggregatedTrait> {
    let parts: Vec<(PartType, Material)> = record
        .parts
        .iter()
        .filter_map(|(kind, id)| material(id).map(|material_| (*kind, material_)))
        .collect();
    gear_traits(&parts, &record.gear_type)
}

/// The traits readout: `traits: soft=3, malleable=1` (or `traits: none`).
pub fn traits_readout(record: &GearRecord) -> String {
    let traits = record_traits(record);
    if traits.is_empty() {
        return "traits: none".to_owned();
    }
    let names: Vec<String> = traits
        .iter()
        .map(|trait_| {
            let short = trait_.id.strip_prefix("silentgear:").unwrap_or(trait_.id);
            format!("{}={}", short, trait_.level)
        })
        .collect();
    format!("traits: {}", names.join(", "))
}

/// One number-property modifier a trait carries
/// (`NumberPropertyModifierTraitEffect.StatMod`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NumberPropertyMod {
    /// The property it modifies.
    pub property: Property,
    /// The base multiplier per level.
    pub multiplier: f32,
    /// Whether the damage ratio scales it.
    pub multiply_damage_ratio: bool,
    /// Whether the property's base value scales it.
    pub multiply_original_value: bool,
}

/// The number-property modifiers of the jar's eleven
/// `number_property_modifier` traits, for the properties this port folds
/// (the jar's `attack_speed` trait entries are not carried yet even though
/// the melee fold now reads it; `magic_damage` has no folded property).
pub fn number_property_mods(trait_id: &str) -> &'static [NumberPropertyMod] {
    let short = trait_id.strip_prefix("silentgear:").unwrap_or(trait_id);
    match short {
        "accelerate" => &[
            NumberPropertyMod {
                property: Property::DrawSpeed,
                multiplier: 0.01,
                multiply_damage_ratio: true,
                multiply_original_value: false,
            },
            NumberPropertyMod {
                property: Property::HarvestSpeed,
                multiplier: 2.0,
                multiply_damage_ratio: true,
                multiply_original_value: false,
            },
        ],
        "chipping" => &[
            NumberPropertyMod {
                property: Property::Armor,
                multiplier: -0.075,
                multiply_damage_ratio: true,
                multiply_original_value: true,
            },
            NumberPropertyMod {
                property: Property::HarvestSpeed,
                multiplier: 0.25,
                multiply_damage_ratio: true,
                multiply_original_value: true,
            },
        ],
        "crushing" => &[
            NumberPropertyMod {
                property: Property::Armor,
                multiplier: 0.05,
                multiply_damage_ratio: true,
                multiply_original_value: true,
            },
            NumberPropertyMod {
                property: Property::AttackDamage,
                multiplier: -0.1667,
                multiply_damage_ratio: true,
                multiply_original_value: true,
            },
        ],
        "dulling" => &[
            NumberPropertyMod {
                property: Property::AttackDamage,
                multiplier: -1.0,
                multiply_damage_ratio: true,
                multiply_original_value: false,
            },
            NumberPropertyMod {
                property: Property::HarvestSpeed,
                multiplier: -1.0,
                multiply_damage_ratio: true,
                multiply_original_value: false,
            },
        ],
        "eroded" => &[
            NumberPropertyMod {
                property: Property::AttackDamage,
                multiplier: -0.15,
                multiply_damage_ratio: true,
                multiply_original_value: true,
            },
            NumberPropertyMod {
                property: Property::HarvestSpeed,
                multiplier: 0.15,
                multiply_damage_ratio: true,
                multiply_original_value: true,
            },
        ],
        "hard" => &[
            NumberPropertyMod {
                property: Property::HarvestSpeed,
                multiplier: 0.05,
                multiply_damage_ratio: true,
                multiply_original_value: true,
            },
            NumberPropertyMod {
                property: Property::RangedDamage,
                multiplier: -0.1,
                multiply_damage_ratio: true,
                multiply_original_value: true,
            },
        ],
        "jagged" => &[
            NumberPropertyMod {
                property: Property::AttackDamage,
                multiplier: 0.1667,
                multiply_damage_ratio: true,
                multiply_original_value: true,
            },
            NumberPropertyMod {
                property: Property::RangedDamage,
                multiplier: -0.1667,
                multiply_damage_ratio: true,
                multiply_original_value: true,
            },
        ],
        "organic" => &[NumberPropertyMod {
            property: Property::EnchantmentValue,
            multiplier: 0.1,
            multiply_damage_ratio: true,
            multiply_original_value: true,
        }],
        "sharp" => &[
            NumberPropertyMod {
                property: Property::AttackDamage,
                multiplier: 0.125,
                multiply_damage_ratio: true,
                multiply_original_value: true,
            },
            NumberPropertyMod {
                property: Property::HarvestSpeed,
                multiplier: 0.125,
                multiply_damage_ratio: true,
                multiply_original_value: true,
            },
        ],
        "soft" => &[NumberPropertyMod {
            property: Property::HarvestSpeed,
            multiplier: -0.15,
            multiply_damage_ratio: true,
            multiply_original_value: true,
        }],
        _ => &[],
    }
}

/// The bonus one trait adds to one property (`getAddedValue`):
/// multiplier x level, scaled by the damage ratio and the base value when
/// the modifier says so.
pub fn number_property_bonus(
    trait_id: &str,
    level: u32,
    property: Property,
    base_value: f32,
    damage_ratio: f32,
) -> f32 {
    let Some(mods) = number_property_mods(trait_id)
        .iter()
        .find(|mods| mods.property == property)
    else {
        return 0.0;
    };
    let mut bonus = mods.multiplier * level as f32;
    if mods.multiply_damage_ratio {
        bonus *= damage_ratio;
    }
    if mods.multiply_original_value {
        bonus *= base_value;
    }
    bonus
}

/// The harvest speed a worn gear actually digs at: the folded base plus
/// every carried trait's harvest-speed bonus at the current damage ratio
/// (`GearData.calculateBonusProperties`, ratio = damage / folded
/// durability, clamped to the property range).
pub fn effective_harvest_speed(record: &GearRecord, damage: u32) -> f32 {
    let base = record.stats.harvest_speed;
    let ratio = if record.stats.durability > 0 {
        (damage as f32 / record.stats.durability as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let bonus: f32 = record_traits(record)
        .iter()
        .map(|trait_| {
            number_property_bonus(trait_.id, trait_.level, Property::HarvestSpeed, base, ratio)
        })
        .sum();
    (base + bonus).clamp(0.0, i32::MAX as f32)
}

/// The `speed_modifier` of the `block_mining_speed` trait effect
/// (`BlockMiningSpeedTraitEffect`, jar `silentgear_traits/greedy.json`:
/// 0.2 over the `c:ores` block tag), per trait level.
pub const GREEDY_BLOCK_MINING_SPEED: f32 = 0.2;

/// The summed block-mining-speed modifier of `record`'s carried traits for a
/// dug block (`GearHelper.getTraitModifiedMiningSpeed`): each effect adds
/// `level * speed_modifier` when the block is in the effect's tag. `greedy`
/// is the only carried trait with a `block_mining_speed` effect.
pub fn block_mining_speed_modifier(record: &GearRecord, block_in_ores: bool) -> f32 {
    if !block_in_ores {
        return 0.0;
    }
    let level: u32 = record_traits(record)
        .iter()
        .filter(|trait_| trait_.id == "silentgear:greedy")
        .map(|trait_| trait_.level)
        .sum();
    level as f32 * GREEDY_BLOCK_MINING_SPEED
}

/// `GearHelper.getTraitModifiedMiningSpeed`: the speed scaled by
/// `1 + modifier`. A non-positive or non-finite speed (a cancelled or
/// unbreakable dig) is left untouched.
pub fn speed_with_block_mining(base_speed: f32, modifier: f32) -> f32 {
    if base_speed > 0.0 && base_speed.is_finite() {
        base_speed * (1.0 + modifier)
    } else {
        base_speed
    }
}

/// One `block_placer` effect a trait carries (`BlockPlacerTraitEffect`,
/// its parameters read from the jar's `silentgear_traits/<trait>.json`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockPlacerMod {
    /// The block state placed, as `/setblock` names it.
    pub block: &'static str,
    /// The wear one placement costs (0: free).
    pub damage_on_use: i32,
    /// The item cooldown in ticks after a placement (0: none).
    pub cooldown: i32,
    /// The sound event played at the clicked block.
    pub sound: &'static str,
    /// The sound's volume.
    pub volume: f32,
    /// The sound's base pitch (upstream draws a deviation around it).
    pub pitch: f32,
}

/// The `block_placer` effects `trait_id` carries (jar parameters).
pub fn block_placer_mods(trait_id: &str) -> &'static [BlockPlacerMod] {
    match trait_id {
        // `silentgear_traits/refractive.json`: phantom_light
        // (waterlogged=false), 5 wear, no cooldown, amethyst step 0.75 @ 0.5.
        "silentgear:refractive" => &[BlockPlacerMod {
            block: "silentgear:phantom_light",
            damage_on_use: 5,
            cooldown: 0,
            sound: "minecraft:block.amethyst_block.step",
            volume: 0.75,
            pitch: 0.5,
        }],
        _ => &[],
    }
}

/// The block-placer effects on `record`'s aggregated traits, in trait order.
pub fn block_placer_effects(record: &GearRecord) -> Vec<BlockPlacerMod> {
    record_traits(record)
        .iter()
        .flat_map(|trait_| block_placer_mods(trait_.id))
        .copied()
        .collect()
}

/// Where a block placement lands (`BlockItem.useOn`): a replaceable clicked
/// block is replaced in place; otherwise the clicked face's neighbour.
pub fn block_placement_target(
    clicked: [i32; 3],
    face: [i32; 3],
    clicked_replaceable: bool,
) -> [i32; 3] {
    if clicked_replaceable {
        clicked
    } else {
        [
            clicked[0] + face[0],
            clicked[1] + face[1],
            clicked[2] + face[2],
        ]
    }
}

/// Whether a block-placer use may run: `damage_on_use < 1` or the gear has
/// more than the effect's wear left (`BlockPlacerTraitEffect.onItemUse`:
/// `damage < max_damage - damage_on_use - 1`).
pub fn block_placer_can_use(damage: u32, max_damage: u32, damage_on_use: i32) -> bool {
    if damage_on_use < 1 {
        return true;
    }
    let room = i64::from(max_damage) - i64::from(damage_on_use) - 1;
    i64::from(damage) < room
}

/// The aggregated lustrous level on `record` (0 when the trait is absent or
/// filtered out — a diamond sword's definition condition fails upstream).
pub fn lustrous_level(record: &GearRecord) -> u32 {
    record_traits(record)
        .iter()
        .find(|trait_| trait_.id == "silentgear:lustrous")
        .map_or(0, |trait_| trait_.level)
}

/// One wielder-effect application (`WielderEffectTraitEffect`): the
/// vanilla effect id, the jar duration in ticks, and the amplifier
/// (upstream `MobEffectInstance` amplifier = effect level - 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WielderApplication {
    pub effect_id: &'static str,
    pub duration: i32,
    pub amplifier: i32,
}

/// Whether a wielder effect refreshes on this player tick: upstream
/// `inventoryTick` returns early unless `tickCount % 10 == 0`.
pub fn wielder_refresh_due(tick_count: i32) -> bool {
    tick_count % 10 == 0
}

/// The refresh tick the wielder part reads from the level clock:
/// `game_time % 10`. Upstream reads `player.tickCount % 10`, and
/// `EntityRef::tick_count` refuses players at this pin (the self-repair
/// finding), so the glue passes the level's game time instead - the same
/// once-per-second period, phase-shifted.
pub fn wielder_refresh_tick(game_time: i64) -> i32 {
    game_time.rem_euclid(10) as i32
}

/// How many worn armour pieces carry `trait_id` (upstream
/// `getSetPieceCount`: the same trait on any worn `GearArmor` piece,
/// mixed materials included). `worn_trait_ids` is one trait-id list
/// per worn armour slot.
pub fn wielder_set_piece_count(worn_trait_ids: &[&[&str]], trait_id: &str) -> usize {
    worn_trait_ids
        .iter()
        .filter(|traits| traits.contains(&trait_id))
        .count()
}

/// The piece-count effect level for one jar `levels` table
/// (`PotionData.getEffectLevel` PIECE_COUNT: clamp(pieceCount-1) into
/// the table; a level below 1 applies nothing upstream).
fn wielder_piece_count_level(levels: &[i32], piece_count: usize) -> Option<i32> {
    let index = piece_count
        .saturating_sub(1)
        .min(levels.len().saturating_sub(1));
    let level = levels[index];
    (level >= 1).then_some(level)
}

/// The wielder effects the worn armour set applies (`WielderEffectTraitEffect`
/// over the jar tables in `silentgear_traits/*.json`, armour-keyed
/// entries): adamant resistance by piece count, aquatic water
/// breathing full-set only, stellar speed/jump by piece count. A
/// trait with no worn piece applies nothing (the ticking piece is a
/// worn piece upstream, so the count is at least 1 when this fires).
pub fn wielder_applications(worn_trait_ids: &[&[&str]]) -> Vec<WielderApplication> {
    // (trait id, effect id, jar duration, levels, full-set-only)
    const TABLE: &[(&str, &str, i32, &[i32], bool)] = &[
        (
            "silentgear:adamant",
            "minecraft:resistance",
            38,
            &[1, 1, 1, 2],
            false,
        ),
        (
            "silentgear:aquatic",
            "minecraft:water_breathing",
            38,
            &[1],
            true,
        ),
        (
            "silentgear:stellar",
            "minecraft:speed",
            38,
            &[0, 1, 2, 3],
            false,
        ),
        (
            "silentgear:stellar",
            "minecraft:jump_boost",
            38,
            &[1, 2, 3, 4],
            false,
        ),
    ];
    let mut applications = Vec::new();
    for &(trait_id, effect_id, duration, levels, full_set_only) in TABLE {
        let piece_count = wielder_set_piece_count(worn_trait_ids, trait_id);
        if piece_count == 0 {
            continue;
        }
        let level = if full_set_only {
            (piece_count >= 4 && levels[0] >= 1).then_some(levels[0])
        } else {
            wielder_piece_count_level(levels, piece_count)
        };
        if let Some(level) = level {
            applications.push(WielderApplication {
                effect_id,
                duration,
                amplifier: level - 1,
            });
        }
    }
    applications
}

/// The aggregated ancient level on `record` (0 when absent or filtered
/// out — ancient's definition condition is `gear_type = tool`, so a
/// stone sword or helmet carries none).
pub fn ancient_level(record: &GearRecord) -> u32 {
    record_traits(record)
        .iter()
        .find(|trait_| trait_.id == "silentgear:ancient")
        .map_or(0, |trait_| trait_.level)
}

/// The bonus XP ancient adds to one drop (`GearEvents.onBlockDrops` /
/// `onXpDrop`): `(int)(base * 0.25 * level)` in float arithmetic with a
/// truncating cast — upstream's `Const.Traits.ANCIENT_XP_BOOST` is
/// 0.25f per level, uncapped. A sample under 4 at level 1 earns nothing.
pub fn ancient_bonus_xp(base: u32, level: u32) -> u32 {
    (base as f32 * 0.25 * level as f32) as u32
}

/// The experience a block break awards an ancient gear holder: the
/// sampled base (already enchantment-adjusted at the pin's
/// `block_drops`, as upstream's event value) plus its ancient bonus.
pub fn xp_with_ancient(record: &GearRecord, base: u32) -> u32 {
    base + ancient_bonus_xp(base, ancient_level(record))
}

/// The light lustrous reads at the player's block position
/// (`GearEvents.getLightForLustrousTrait`): the brighter of the stored sky
/// light and three quarters of the stored block light, integer maths. Both
/// layers are stored nibbles (0..15); out-of-range reads clamp.
pub fn lustrous_light(block_light: i32, sky_light: i32) -> i32 {
    let block = block_light.clamp(0, 15);
    let sky = sky_light.clamp(0, 15);
    sky.max(block * 3 / 4)
}

/// The speed lustrous adds at `level` and `light`
/// (`GearEvents.getLustrousSpeedBonus`): `4 * level * light / 15`, integer
/// division.
pub fn lustrous_speed_bonus(level: u32, light: i32) -> i32 {
    4 * level as i32 * light.clamp(0, 15) / 15
}

/// [`speed`], already rescaled to the gear's effective harvest speed (and
/// area-adjusted upstream-style), plus lustrous's additive bonus
/// (`GearEvents.onBreakSpeed`: `setNewSpeed(getNewSpeed() + bonus)`) — only
/// on a correct-for-drops dig, with both light layers readable, at a
/// positive finite speed. Everything else is left untouched.
pub fn speed_with_lustrous(
    record: &GearRecord,
    speed: f32,
    correct_for_drops: bool,
    block_light: Option<i32>,
    sky_light: Option<i32>,
) -> f32 {
    if !(correct_for_drops && speed > 0.0 && speed.is_finite()) {
        return speed;
    }
    let (Some(block), Some(sky)) = (block_light, sky_light) else {
        return speed;
    };
    let bonus = lustrous_speed_bonus(lustrous_level(record), lustrous_light(block, sky));
    if bonus > 0 {
        speed + bonus as f32
    } else {
        speed
    }
}

/// One durability wear modifier a trait carries
/// (`DurabilityTraitEffect`'s activation chance and effect scale).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DurabilityMod {
    /// The activation chance per aggregated trait level (the jar's
    /// `activation_chance`); the roll fires below chance × level.
    pub chance_per_level: f32,
    /// The fixed wear change on activation (the jar's `effect_scale`):
    /// negative negates wear, positive adds it. It does not scale with level.
    pub scale: i32,
}

/// The durability wear modifiers of the jar's five wear-modification traits
/// (`silentgear_traits/<trait>.json`, one `durability` effect each):
/// malleable and sturdy negate at 0.1/0.175 per level, flexible negates at
/// 0.075, brittle and bending add at 0.1/0.075. Sturdy's first material
/// instance is end_rod's rod (0.2.35); every other trait id carries none.
pub fn durability_mods(trait_id: &str) -> &'static [DurabilityMod] {
    let short = trait_id.strip_prefix("silentgear:").unwrap_or(trait_id);
    match short {
        "malleable" => &[DurabilityMod {
            chance_per_level: 0.1,
            scale: -1,
        }],
        "flexible" => &[DurabilityMod {
            chance_per_level: 0.075,
            scale: -1,
        }],
        "brittle" => &[DurabilityMod {
            chance_per_level: 0.1,
            scale: 1,
        }],
        "bending" => &[DurabilityMod {
            chance_per_level: 0.075,
            scale: 1,
        }],
        "sturdy" => &[DurabilityMod {
            chance_per_level: 0.175,
            scale: -1,
        }],
        _ => &[],
    }
}

/// How many random draws one wear event on `record` may consume: one per
/// durability effect on its aggregated traits, in trait-list order. The glue
/// provisions exactly this many draws from the level stream (and none when
/// it is 0, so gears without a wear trait neither roll nor move the stream).
pub fn durability_roll_count(record: &GearRecord) -> usize {
    record_traits(record)
        .iter()
        .map(|trait_| durability_mods(trait_.id).len())
        .sum()
}

/// The wear `amount` a gear takes after its durability traits roll, applying
/// them sequentially in aggregated trait order upstream-style
/// (`TraitHelper.activateTraits` threading the running amount through
/// `DurabilityTraitEffect.onDurabilityDamage`): a trait fires when its draw
/// is below chance × level, adding its fixed scale to the running amount,
/// and no trait rolls once the running amount reaches 0 (upstream's
/// `damageTaken != 0` guard, per effect). `draws` are consumed in roll order,
/// one per roll; a missing draw (the glue had no level stream to provision)
/// never fires. A non-positive `amount` is returned untouched (the
/// `damage_item` contract: 0 or less leaves the item whole).
pub fn durability_adjusted_wear(record: &GearRecord, amount: i32, draws: &[f32]) -> i32 {
    if amount <= 0 {
        return amount;
    }
    let mut running = amount;
    let mut draw = 0usize;
    for trait_ in record_traits(record) {
        if running == 0 {
            break;
        }
        for wear_mod in durability_mods(trait_.id) {
            if running == 0 {
                break;
            }
            let rolled = draws.get(draw).copied();
            draw += 1;
            if rolled.is_some_and(|value| value < wear_mod.chance_per_level * trait_.level as f32) {
                running += wear_mod.scale;
            }
        }
    }
    running
}

/// One self-repair effect a trait carries (`SelfRepairTraitEffect`'s
/// activation chance and repair amount).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SelfRepairMod {
    /// The activation chance per aggregated trait level, rolled once
    /// per second (every 20 player ticks) at a due tick.
    pub chance_per_level: f32,
    /// The damage restored per aggregated trait level on activation.
    pub repair_per_level: i32,
}

/// The self-repair modifiers of the two jar traits that carry a
/// `self_repair` effect: `renew` (0.018/level, restore 1/level —
/// `TraitsProvider`) and `stellar` (0.02/level, restore 1/level, the
/// effect bundled into the stellar wielder trait). No other carried
/// trait self-repairs. Renew has no reachable instance on this port's
/// material table (its amethyst instance is ratio-gated off a 2-part
/// gear); stellar fires at level 1 on refined-iron mains.
pub fn self_repair_mods(trait_id: &str) -> &'static [SelfRepairMod] {
    let short = trait_id.strip_prefix("silentgear:").unwrap_or(trait_id);
    match short {
        "renew" => &[SelfRepairMod {
            chance_per_level: 0.018,
            repair_per_level: 1,
        }],
        "stellar" => &[SelfRepairMod {
            chance_per_level: 0.02,
            repair_per_level: 1,
        }],
        _ => &[],
    }
}

/// How many random draws one renewal check on `record` may consume:
/// one per self-repair effect on its aggregated traits, in trait-list
/// order. The glue provisions exactly this many draws, and only on a
/// due tick, so gears without a self-repair trait never move the
/// level stream.
pub fn self_repair_roll_count(record: &GearRecord) -> usize {
    record_traits(record)
        .iter()
        .map(|trait_| self_repair_mods(trait_.id).len())
        .sum()
}

/// Whether a player tick is a renewal tick: upstream rolls only when
/// `player.tickCount % 20 == 0` (once per second).
pub fn self_repair_due(tick_count: i32) -> bool {
    tick_count % 20 == 0
}

/// The damage a worn gear carries after one renewal check
/// (`SelfRepairTraitEffect.inventoryTick` -> `GearHelper.attemptDamage`
/// with a negative amount): on a due tick in survival, each
/// self-repair effect rolls its draw against chance x level (strict
/// `<`, as upstream's `tryPercentage`) and on a hit restores
/// repair x level damage, clamped to `0..=durability` (upstream's
/// `max(0, damage + amount)` for the restoring direction). Off
/// cadence, in creative (upstream's instabuild early return) and for
/// a gear with no self-repair trait, the damage is exact and
/// unchanged. A missing draw never fires.
pub fn self_repair_damage_after(
    record: &GearRecord,
    damage: u32,
    tick_count: i32,
    creative: bool,
    draws: &[f32],
) -> u32 {
    if creative || !self_repair_due(tick_count) {
        return damage;
    }
    let mut running = damage as i32;
    let mut draw = 0usize;
    for trait_ in record_traits(record) {
        for repair_mod in self_repair_mods(trait_.id) {
            let rolled = draws.get(draw).copied();
            draw += 1;
            let threshold = repair_mod.chance_per_level * trait_.level as f32;
            if rolled.is_some_and(|value| value < threshold) {
                running -= repair_mod.repair_per_level * trait_.level as i32;
                running = running.clamp(0, record.stats.durability as i32);
            }
        }
    }
    running.max(0) as u32
}

/// One item_magnet effect a trait carries (`ItemMagnetTraitEffect`'s
/// range, strength and item filter).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MagnetMod {
    /// The range added per aggregated trait level: the effect's
    /// `effect_range`, read as `effect_range * level + 1`.
    pub effect_range: f32,
    /// The length of the pull vector the effect applies
    /// (`pull_strength`, 0.06 in both jar traits).
    pub pull_strength: f64,
    /// The item tag the effect attracts (`affected_items`), or `None`
    /// for every item.
    pub affected_tag: Option<&'static str>,
}

/// The item_magnet effects of the jar traits that carry one
/// (`silentgear_traits/greedy.json`: range 2.0 over
/// `#silentgear:greedy_magnet_attracted`; `magnetic.json`: range 3.0 over
/// all items). No other carried trait magnetises. Greedy has a material
/// instance (blaze_gold main, level 3); magnetic is defined but has no
/// material instance in the jar.
pub fn magnet_mods(trait_id: &str) -> &'static [MagnetMod] {
    let short = trait_id.strip_prefix("silentgear:").unwrap_or(trait_id);
    match short {
        "greedy" => &[MagnetMod {
            effect_range: 2.0,
            pull_strength: 0.06,
            affected_tag: Some("silentgear:greedy_magnet_attracted"),
        }],
        "magnetic" => &[MagnetMod {
            effect_range: 3.0,
            pull_strength: 0.06,
            affected_tag: None,
        }],
        _ => &[],
    }
}

/// One resolved magnet effect on an assembled gear: the mod's values
/// with the range scaled by the aggregated trait level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MagnetEffect {
    /// `effect_range * level + 1`, the radius the effect reads (block
    /// distance to the player, strict `<`).
    pub range: f32,
    /// The pull vector's length.
    pub pull_strength: f64,
    /// The attracted item tag, or `None` for every item.
    pub affected_tag: Option<&'static str>,
}

/// The magnet effects an assembled gear carries, in aggregated trait
/// order (`ItemMagnetTraitEffect` instances on the gear's traits).
pub fn magnet_effects(record: &GearRecord) -> Vec<MagnetEffect> {
    let mut effects = Vec::new();
    for trait_ in record_traits(record) {
        for magnet_mod in magnet_mods(trait_.id) {
            effects.push(MagnetEffect {
                range: magnet_mod.effect_range * trait_.level as f32 + 1.0,
                pull_strength: magnet_mod.pull_strength,
                affected_tag: magnet_mod.affected_tag,
            });
        }
    }
    effects
}

/// Whether an item at `item` is inside a magnet of `range`: upstream's
/// `e.distanceToSqr(player) < range * range`, a strict boundary.
pub fn magnet_in_range(item: [f64; 3], target: [f64; 3], range: f32) -> bool {
    let dx = item[0] - target[0];
    let dy = item[1] - target[1];
    let dz = item[2] - target[2];
    let range = f64::from(range);
    dx * dx + dy * dy + dz * dz < range * range
}

/// The pull vector one magnet effect adds to an item's velocity
/// (`ItemMagnetTraitEffect.tickMagnet`): from the item to the player's
/// mid-body point (`player.getY(0.5)`), normalised (`Vec3.normalize`,
/// near-zero stays zero) and scaled by the pull strength; an item below
/// that point also gains `0.005 + xzDistanceSquared / 1000` upward.
pub fn magnet_pull(item: [f64; 3], player: [f64; 3], pull_strength: f64) -> [f64; 3] {
    let target = [player[0], player[1] + 0.5, player[2]];
    let delta = [
        target[0] - item[0],
        target[1] - item[1],
        target[2] - item[2],
    ];
    let length = (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
    let mut pull = if length < 1.0e-4 {
        [0.0; 3]
    } else {
        [
            delta[0] / length * pull_strength,
            delta[1] / length * pull_strength,
            delta[2] / length * pull_strength,
        ]
    };
    if item[1] < target[1] {
        let xz_distance_sq = (item[0] - target[0]).powi(2) + (item[2] - target[2]).powi(2);
        pull[1] += 0.005 + xz_distance_sq / 1000.0;
    }
    pull
}

/// The velocity after one pull: upstream's `item.push(force)` adds the
/// force to the entity's current delta movement.
pub fn magnet_velocity_after(current: [f64; 3], pull: [f64; 3]) -> [f64; 3] {
    [
        current[0] + pull[0],
        current[1] + pull[1],
        current[2] + pull[2],
    ]
}

/// Whether a dropped item may be pulled (`canMagneticPullItem`): it must
/// have no pickup delay (`!hasPickUpDelay`, the signed delay `<= 0`) and
/// pass the effect's item filter. Upstream also refuses an item flagged
/// `PreventRemoteMovement`; that persistent-data key has no instance in
/// this port's proof and is a recorded deviation (see `notes.md`).
pub fn magnet_can_pull(pickup_delay: i32, affected: bool) -> bool {
    pickup_delay <= 0 && affected
}

/// Whether a magnet is disabled for a crouching player: upstream's
/// `isCrouching() && Config.Common.magnetPullDisabledOnCrouch`, whose
/// default is `true` (the port has no config surface, so the default is
/// the rule).
pub fn magnet_pull_disabled(crouching: bool) -> bool {
    crouching
}

/// One `negate_damage` effect a trait carries (`NegateDamageTraitEffect`,
/// its parameters read from the jar's `silentgear_traits/<trait>.json`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NegateDamageMod {
    /// The damage-type tag the effect protects against (`damage_type_tag`).
    pub damage_type_tag: &'static str,
    /// The share of the hit's ORIGINAL damage negated per level and per
    /// armour piece (`negated_damage_scale`).
    pub negated_damage_scale: f32,
}

/// The `negate_damage` effects `trait_id` carries (jar parameters).
pub fn negate_damage_mods(trait_id: &str) -> &'static [NegateDamageMod] {
    match trait_id {
        // `silentgear_traits/bounce.json`: bounce_protects, 0.2 per level.
        "silentgear:bounce" => &[NegateDamageMod {
            damage_type_tag: "silentgear:bounce_protects",
            negated_damage_scale: 0.2,
        }],
        _ => &[],
    }
}

/// The members of a carried damage-type tag. The pin's `Tags` service reads
/// item, block and fluid tags only, so the native side mirrors the carried
/// data files here (recorded deviation in `notes.md`).
fn damage_type_tag_members(tag: &str) -> &'static [&'static str] {
    match tag {
        // `data/silentgear/tags/damage_type/bounce_protects.json`
        "silentgear:bounce_protects" => &["minecraft:fly_into_wall"],
        _ => &[],
    }
}

/// Whether `damage_type` is in the damage-type tag `tag` (`DamageSource.is`).
pub fn damage_type_in_tag(tag: &str, damage_type: &str) -> bool {
    damage_type_tag_members(tag).contains(&damage_type)
}

/// The `negate_damage` applications one armour piece contributes against
/// `damage_type`: `(scale, level)` per matching effect on `record`'s
/// aggregated traits, in trait order.
pub fn negate_damage_effects_for(record: &GearRecord, damage_type: &str) -> Vec<(f32, u32)> {
    record_traits(record)
        .iter()
        .flat_map(|trait_| {
            negate_damage_mods(trait_.id)
                .iter()
                .filter(|effect| damage_type_in_tag(effect.damage_type_tag, damage_type))
                .map(move |effect| (effect.negated_damage_scale, trait_.level))
        })
        .collect()
}

/// The damage left after every worn piece's `negate_damage` effects, applied
/// in order as upstream does:
/// `clamp(amount - original * scale * level, 0, amount)`. The reduction is
/// off the ORIGINAL amount each time; only the amount it is subtracted from
/// runs down.
pub fn negate_damage_after(amount: f32, original: f32, effects: &[(f32, u32)]) -> f32 {
    let mut amount = amount;
    for (scale, level) in effects {
        let reduction = original * scale * *level as f32;
        // `Mth.clamp(amount - reduction, 0, amount)` without the panic
        // `f32::clamp` has when the running amount is already negative.
        let reduced = amount - reduction;
        amount = if reduced < 0.0 {
            0.0
        } else if reduced > amount {
            amount
        } else {
            reduced
        };
    }
    amount
}

/// The highest `bounce` trait level a worn piece carries (upstream
/// `TraitHelper.getHighestLevelArmorOrCurio(..., BOUNCE)`, taken across the
/// worn pieces by the caller; [`record_traits`] aggregates one piece).
pub fn worn_bounce_level(record: &GearRecord) -> u32 {
    record_traits(record)
        .iter()
        .filter(|trait_| trait_.id == "silentgear:bounce")
        .map(|trait_| trait_.level)
        .max()
        .unwrap_or(0)
}

/// Whether a fall is cancelled by a worn bounce gear (upstream
/// `GearEvents.onLivingFall`): a fall over 3 blocks, bounce worn, not
/// suppressing bounce (sneaking) and not elytra-flying. The bounce push, the
/// feet wear and the slime sound have no write surface in the hook and are
/// recorded `blocked(no Host in living_fall ...)`.
pub fn fall_cancelled(
    bounce: u32,
    distance: f64,
    suppressing_bounce: bool,
    fall_flying: bool,
) -> bool {
    distance > 3.0 && bounce > 0 && !suppressing_bounce && !fall_flying
}

/// The stat block the carried `silentgear:pickaxe` item is defined with
/// (vanilla's iron pickaxe components).
pub const ITEM_STATS: GearStats = GearStats {
    durability: 250,
    harvest_speed: 6.0,
    enchantment_value: 14,
    harvest_tier: HarvestTier::Iron,
    armor: 0.0,
    armor_toughness: 0.0,
    draw_speed: 0.0,
    ranged_damage: 0.0,
    attack_damage: 0.0,
    attack_speed: 0.0,
    projectile_speed: 0.0,
    projectile_accuracy: 0.0,
};

/// The combined stats of an assembled gear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GearStats {
    /// The item's max damage.
    pub durability: u32,
    /// The tool's mining speed.
    pub harvest_speed: f32,
    /// The enchanting table power.
    pub enchantment_value: u32,
    /// The harvest tier (what the tool can harvest for drops).
    pub harvest_tier: HarvestTier,
    /// The worn armour value (an armour piece's folded `armor/<piece>`; 0 for tools).
    pub armor: f32,
    /// The worn armour toughness (0 for tools and most materials).
    pub armor_toughness: f32,
    /// The bow's/crossbow's folded draw speed (0 for every other gear).
    pub draw_speed: f32,
    /// The bow's/crossbow's folded ranged damage (0 for every other gear).
    pub ranged_damage: f32,
    /// The trident's folded attack damage (0 for every other gear).
    pub attack_damage: f32,
    /// The sword's and dagger's folded attack speed (0 for every other gear).
    pub attack_speed: f32,
    /// The trident's folded projectile speed (0 for every other gear).
    pub projectile_speed: f32,
    /// The arrow's folded projectile accuracy (0 for every other gear).
    pub projectile_accuracy: f32,
}

/// Why an assembly was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AssembleError {
    /// A required part type is absent.
    MissingPart(PartType),
    /// A part type is present twice.
    DuplicatePart(PartType),
    /// The material gives nothing to that part type.
    NotGearMaterial(String),
    /// The folded durability is zero, so the item would break at once.
    NoDurability,
    /// The stat block is not the one the slice's item is defined with.
    Unsupported(Vec<String>),
}

impl fmt::Display for AssembleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AssembleError::MissingPart(part) => write!(f, "missing {} part", part.id()),
            AssembleError::DuplicatePart(part) => write!(f, "more than one {} part", part.id()),
            AssembleError::NotGearMaterial(material) => {
                write!(f, "{material} gives this part no properties")
            }
            AssembleError::NoDurability => f.write_str("the gear would have no durability"),
            AssembleError::Unsupported(stat) => {
                write!(
                    f,
                    "this slice builds only the pickaxe, axe, shovel, hoe, sword, dagger, helmet, chestplate, leggings, boots, elytra, hammer, excavator, sickle, shears, bow, crossbow, shield, fishing rod, trident and arrow (got {})",
                    stat.join(", ")
                )
            }
        }
    }
}

impl std::error::Error for AssembleError {}

/// The fold `NumberProperty.compute` performs.
pub fn fold(base: f32, modifiers: &[Modifier]) -> f32 {
    // The properties this slice folds have vanilla's `(0, i32::MAX)` range.
    let min = 0.0f32;
    let max = i32::MAX as f32;
    let mut value = base;

    // AVERAGE: the weighted average upstream uses, added to the base. The
    // first AVERAGE value sets the weights; the same `1 + v/(1+|first|)`
    // formula as `NumberProperty.getWeightedAverage`.
    let averages: Vec<Modifier> = modifiers
        .iter()
        .copied()
        .filter(|modifier| modifier.operation == Operation::Average)
        .collect();
    if let Some(first) = averages.first() {
        let primary = if first.value > 0.0 { first.value } else { 1.0 };
        let mut total_weight = 0.0f32;
        let mut weighted = 0.0f32;
        for modifier in &averages {
            let weight = 1.0 + modifier.value / (1.0 + primary.abs());
            total_weight += weight;
            weighted += modifier.value * weight;
        }
        if total_weight > 0.0 {
            value += weighted / total_weight;
        }
    }
    for modifier in modifiers {
        if modifier.operation == Operation::Max {
            value = value.max(modifier.value);
        }
    }
    let before_multiplies = value;
    let mut result = value;
    for modifier in modifiers {
        if modifier.operation == Operation::MultiplyBase {
            result += before_multiplies * modifier.value;
        }
    }
    for modifier in modifiers {
        if modifier.operation == Operation::MultiplyTotal {
            result *= 1.0 + modifier.value;
        }
    }
    for modifier in modifiers {
        if modifier.operation == Operation::Add {
            result += modifier.value;
        }
    }
    result.clamp(min, max)
}

/// The stat values' precision: the fold's f32 rounding is trimmed to four
/// decimals so an exact material reads back as its file value (`6`, not
/// `5.9999995`) and the item's components and the component agree.
fn round_stat(value: f32) -> f32 {
    (value * 10_000.0).round() / 10_000.0
}

/// Assembles the pickaxe's stat block from one part per part type.
pub fn assemble(parts: &[(PartType, Material)]) -> Result<GearStats, AssembleError> {
    // The head is the gear's body: a material that gives a main part nothing
    // is not a gear material (a rod may add only traits, as wood does).
    if let Some((_, main)) = parts.iter().find(|(kind, _)| *kind == PartType::Main)
        && main.main == PartStats::DEFAULT
    {
        return Err(AssembleError::NotGearMaterial(main.id.to_owned()));
    }

    for part in PartType::ALL {
        let count = parts.iter().filter(|(kind, _)| *kind == part).count();
        if count > 1 {
            return Err(AssembleError::DuplicatePart(part));
        }
        if count == 0 {
            return Err(AssembleError::MissingPart(part));
        }
    }

    let main = parts
        .iter()
        .find(|(kind, _)| *kind == PartType::Main)
        .map(|(_, material)| material.main)
        .expect("the part count check ensured a main part");
    let rod = parts
        .iter()
        .find(|(kind, _)| *kind == PartType::Rod)
        .map(|(_, material)| material.rod)
        .expect("the part count check ensured a rod part");

    let modifiers = |property: Property| {
        let mut all = main.modifiers(property);
        all.extend(rod.modifiers(property));
        all
    };
    let durability = round_stat(fold(0.0, &modifiers(Property::Durability))).round();
    if durability <= 0.0 {
        return Err(AssembleError::NoDurability);
    }
    Ok(GearStats {
        durability: durability as u32,
        harvest_speed: round_stat(fold(0.0, &modifiers(Property::HarvestSpeed))),
        enchantment_value: round_stat(fold(0.0, &modifiers(Property::EnchantmentValue))).round()
            as u32,
        harvest_tier: main.harvest_tier.unwrap_or(HarvestTier::Zero),
        armor: 0.0,
        armor_toughness: 0.0,
        draw_speed: 0.0,
        ranged_damage: 0.0,
        attack_damage: 0.0,
        attack_speed: 0.0,
        projectile_speed: 0.0,
        projectile_accuracy: 0.0,
    })
}

/// The sword blade's own `attack_damage` ADD (jar
/// `silentgear_parts/sword_blade.json`).
pub const SWORD_BLADE_ATTACK_ADD: f32 = 3.0;

/// The dagger blade's own `attack_damage` ADD (jar
/// `silentgear_parts/dagger_blade.json`).
pub const DAGGER_BLADE_ATTACK_ADD: f32 = 2.0;

/// The dagger blade's own `attack_damage` MULTIPLY_BASE (jar
/// `silentgear_parts/dagger_blade.json`).
pub const DAGGER_BLADE_ATTACK_MULTIPLY_BASE: f32 = -0.5;

/// The sword blade's own `attack_speed` ADD (jar
/// `silentgear_parts/sword_blade.json`).
pub const SWORD_BLADE_SPEED_ADD: f32 = 1.6;

/// The dagger blade's own `attack_speed` ADD (jar
/// `silentgear_parts/dagger_blade.json`).
pub const DAGGER_BLADE_SPEED_ADD: f32 = 2.8;

/// The harvest tool heads' own attack modifiers (jar
/// `silentgear_parts/<head>.json`), folded into the attack property pair after
/// the materials' AVERAGE values exactly as the blades' above:
/// `GearHelper.onAddAttackDamageModifier` / `onAddAttackSpeedModifier` run for
/// every attacking item, and a harvest tool is one.
const AXE_HEAD_ATTACK_ADD: f32 = 5.0;
const AXE_HEAD_SPEED_ADD: f32 = 1.0;
const PICKAXE_HEAD_ATTACK_ADD: f32 = 1.0;
const PICKAXE_HEAD_SPEED_ADD: f32 = 1.2;
const SHOVEL_HEAD_ATTACK_ADD: f32 = 1.5;
const SHOVEL_HEAD_SPEED_ADD: f32 = 1.0;
const HOE_HEAD_ATTACK_MULTIPLY_BASE: f32 = -1.0;
const HOE_HEAD_SPEED_ADD: f32 = 3.0;
const HAMMER_HEAD_ATTACK_ADD: f32 = 4.0;
const HAMMER_HEAD_SPEED_ADD: f32 = 0.8;
const EXCAVATOR_HEAD_ATTACK_ADD: f32 = 2.0;
const EXCAVATOR_HEAD_SPEED_ADD: f32 = 1.0;
const SICKLE_BLADE_ATTACK_ADD: f32 = 1.0;
const SICKLE_BLADE_SPEED_ADD: f32 = 2.2;

/// Folds a gear's attack property pair into `stats`: the main and rod
/// materials' values plus the head part's own attack modifiers, in
/// `NumberProperty.compute` order (AVERAGE, MULTIPLY_BASE, ADD). Upstream
/// `GearHelper.onAddAttackDamageModifier` and `onAddAttackSpeedModifier` run
/// for every attacking item (a melee weapon or a harvest tool).
fn fold_attack(
    stats: &mut GearStats,
    parts: &[(PartType, Material)],
    head_damage: &[Modifier],
    head_speed: &[Modifier],
) {
    let main = parts
        .iter()
        .find(|(kind, _)| *kind == PartType::Main)
        .map(|(_, material)| material.main)
        .expect("the caller checked the main part");
    let rod = parts
        .iter()
        .find(|(kind, _)| *kind == PartType::Rod)
        .map(|(_, material)| material.rod)
        .expect("the caller checked the rod part");
    let mut attack = main.modifiers(Property::AttackDamage);
    attack.extend(rod.modifiers(Property::AttackDamage));
    attack.extend_from_slice(head_damage);
    stats.attack_damage = round_stat(fold(0.0, &attack));
    let mut speed = main.modifiers(Property::AttackSpeed);
    speed.extend(rod.modifiers(Property::AttackSpeed));
    speed.extend_from_slice(head_speed);
    stats.attack_speed = round_stat(fold(0.0, &speed));
}

/// Assembles a melee weapon's stat block: the shared material fold
/// ([`assemble`]) plus the blade part's own attack modifiers, folded in the
/// jar's `NumberProperty.compute` order (AVERAGE, MULTIPLY_BASE, ADD). The
/// speed fold is the same shape on `GearProperties.ATTACK_SPEED` (the jar's
/// blades carry an ADD there; materials average their own value).
fn assemble_melee(
    parts: &[(PartType, Material)],
    blade_damage: &[Modifier],
    blade_speed: &[Modifier],
) -> Result<GearStats, AssembleError> {
    let mut stats = assemble(parts)?;
    fold_attack(&mut stats, parts, blade_damage, blade_speed);
    Ok(stats)
}

/// Assembles the sword's stat block: the material fold plus the sword
/// blade's own attack ADD 3.0 (iron blade 5.0, diamond 6.0) and speed ADD
/// 1.6 (the template's attack speed exactly).
pub fn assemble_sword(parts: &[(PartType, Material)]) -> Result<GearStats, AssembleError> {
    assemble_melee(
        parts,
        &[Modifier::new(SWORD_BLADE_ATTACK_ADD, Operation::Add)],
        &[Modifier::new(SWORD_BLADE_SPEED_ADD, Operation::Add)],
    )
}

/// Assembles the dagger's stat block: the material fold plus the dagger
/// blade's own attack ADD 2.0 and MULTIPLY_BASE -0.5. The multiply applies
/// to the material average before the add (iron blade 3.0, diamond 3.5),
/// `NumberProperty.compute`'s operation order. Its speed ADD is 2.8.
pub fn assemble_dagger(parts: &[(PartType, Material)]) -> Result<GearStats, AssembleError> {
    assemble_melee(
        parts,
        &[
            Modifier::new(DAGGER_BLADE_ATTACK_ADD, Operation::Add),
            Modifier::new(DAGGER_BLADE_ATTACK_MULTIPLY_BASE, Operation::MultiplyBase),
        ],
        &[Modifier::new(DAGGER_BLADE_SPEED_ADD, Operation::Add)],
    )
}

/// Assembles a harvest tool's stat block (pickaxe, axe, shovel, hoe): the
/// shared material fold ([`assemble`]) plus the head part's own attack
/// modifiers, which differ per gear type (jar
/// `silentgear_parts/<head>.json`).
pub fn assemble_harvest_tool(
    parts: &[(PartType, Material)],
    gear_type: &str,
) -> Result<GearStats, AssembleError> {
    let mut stats = assemble(parts)?;
    let (damage, speed): (Vec<Modifier>, Vec<Modifier>) = match gear_type {
        AXE => (
            vec![Modifier::new(AXE_HEAD_ATTACK_ADD, Operation::Add)],
            vec![Modifier::new(AXE_HEAD_SPEED_ADD, Operation::Add)],
        ),
        PICKAXE => (
            vec![Modifier::new(PICKAXE_HEAD_ATTACK_ADD, Operation::Add)],
            vec![Modifier::new(PICKAXE_HEAD_SPEED_ADD, Operation::Add)],
        ),
        SHOVEL => (
            vec![Modifier::new(SHOVEL_HEAD_ATTACK_ADD, Operation::Add)],
            vec![Modifier::new(SHOVEL_HEAD_SPEED_ADD, Operation::Add)],
        ),
        HOE => (
            vec![Modifier::new(
                HOE_HEAD_ATTACK_MULTIPLY_BASE,
                Operation::MultiplyBase,
            )],
            vec![Modifier::new(HOE_HEAD_SPEED_ADD, Operation::Add)],
        ),
        _ => (Vec::new(), Vec::new()),
    };
    fold_attack(&mut stats, parts, &damage, &speed);
    Ok(stats)
}

/// The helmet's armour-durability multiplier (`GearTypes.HELMET`:
/// `.armorDurabilityMultiplier(11)`; max damage is `round(11 × folded
/// armor_durability)`, upstream `GearType.getBaseDurability`).
pub const HELMET_DURABILITY_MULTIPLIER: f32 = 11.0;

/// Assembles the helmet's stat block from its plates (`main`) and lining
/// parts. The fold differs from a tool's in its durability stat: upstream
/// `GearArmorItem` durability is the folded `armor_durability` × 11, and
/// the worn values are the folded `armor/helmet` and the generic
/// `armor_toughness`. The lining contributes its numeric modifiers to the
/// same fold (none for the materials in this table — traits only, gap 3).
pub fn assemble_helmet(plates: &Material, lining: &Material) -> Result<GearStats, AssembleError> {
    assemble_armour(
        plates,
        lining,
        HELMET_DURABILITY_MULTIPLIER,
        Property::ArmorHelmet,
    )
}

/// The chestplate's armour-durability multiplier (`GearTypes.CHESTPLATE`:
/// `.armorDurabilityMultiplier(16)`; max damage is `round(16 × folded
/// armor_durability)`, upstream `GearType.getBaseDurability`).
pub const CHESTPLATE_DURABILITY_MULTIPLIER: f32 = 16.0;

/// Assembles the chestplate's stat block from its plates (`main`) and
/// lining parts, on the helmet's armour fold at the chestplate's
/// multiplier: durability is the folded `armor_durability` × 16, and the
/// worn values are the folded `armor/chestplate` and the generic
/// `armor_toughness`.
pub fn assemble_chestplate(
    plates: &Material,
    lining: &Material,
) -> Result<GearStats, AssembleError> {
    assemble_armour(
        plates,
        lining,
        CHESTPLATE_DURABILITY_MULTIPLIER,
        Property::ArmorChestplate,
    )
}

/// The leggings' armour-durability multiplier (`GearTypes.LEGGINGS`:
/// `.armorDurabilityMultiplier(15)`; max damage is `round(15 x folded
/// armor_durability)`, upstream `GearType.getBaseDurability`).
pub const LEGGINGS_DURABILITY_MULTIPLIER: f32 = 15.0;

/// Assembles the leggings' stat block from its plates (`main`) and
/// lining parts, on the helmet's armour fold at the leggings'
/// multiplier: durability is the folded `armor_durability` x 15, and the
/// worn values are the folded `armor/leggings` and the generic
/// `armor_toughness`.
pub fn assemble_leggings(plates: &Material, lining: &Material) -> Result<GearStats, AssembleError> {
    assemble_armour(
        plates,
        lining,
        LEGGINGS_DURABILITY_MULTIPLIER,
        Property::ArmorLeggings,
    )
}

/// The boots' armour-durability multiplier (`GearTypes.BOOTS`:
/// `.armorDurabilityMultiplier(13)`; max damage is `round(13 x folded
/// armor_durability)`, upstream `GearType.getBaseDurability`).
pub const BOOTS_DURABILITY_MULTIPLIER: f32 = 13.0;

/// Assembles the boots' stat block from its plates (`main`) and
/// lining parts, on the helmet's armour fold at the boots'
/// multiplier: durability is the folded `armor_durability` x 13, and the
/// worn values are the folded `armor/boots` and the generic
/// `armor_toughness`.
pub fn assemble_boots(plates: &Material, lining: &Material) -> Result<GearStats, AssembleError> {
    assemble_armour(
        plates,
        lining,
        BOOTS_DURABILITY_MULTIPLIER,
        Property::ArmorBoots,
    )
}

/// The elytra's armour-durability multiplier (`GearTypes.ELYTRA`:
/// `.armorDurabilityMultiplier(25)`; max damage is `25 x folded
/// armor_durability`, upstream `GearElytraItem.getMaxDamage`).
pub const ELYTRA_DURABILITY_MULTIPLIER: f32 = 25.0;

/// The elytra wings part's own `armor` modifiers
/// (`silentgear_parts/elytra_wings.json`: MULTIPLY_BASE -0.65, ADD -3.5 —
/// folded into the generic armor value by `NumberProperty.compute` order).
const ELYTRA_WING_ARMOR_MULTIPLY_BASE: f32 = -0.65;
const ELYTRA_WING_ARMOR_ADD: f32 = -3.5;

/// Assembles the elytra's stat block from its wings (`main`) and binding
/// parts. This piece does **not** fold on [`assemble_armour`]: upstream
/// `GearElytraItem` (not `GearArmorItem`) reads the folded **generic**
/// `armor` property — no material carries an `armor/elytra` key — with the
/// wings part's own armor modifiers folded in, writes no toughness row, and
/// builds its durability as 25 x the folded `armor_durability`. The binding
/// contributes its numeric modifiers to the same fold (none for the
/// materials in this table — traits only, gap 3).
pub fn assemble_elytra(wings: &Material, binding: &Material) -> Result<GearStats, AssembleError> {
    if wings.main == PartStats::DEFAULT {
        return Err(AssembleError::NotGearMaterial(wings.id.to_owned()));
    }
    let modifiers = |property: Property| {
        let mut all = wings.main.modifiers(property);
        all.extend(binding.binding.modifiers(property));
        all
    };
    let armor_durability = (ELYTRA_DURABILITY_MULTIPLIER
        * round_stat(fold(0.0, &modifiers(Property::ArmorDurability))))
    .round();
    if armor_durability <= 0.0 {
        return Err(AssembleError::NoDurability);
    }
    let mut armor_modifiers = modifiers(Property::Armor);
    armor_modifiers.push(Modifier::new(
        ELYTRA_WING_ARMOR_MULTIPLY_BASE,
        Operation::MultiplyBase,
    ));
    armor_modifiers.push(Modifier::new(ELYTRA_WING_ARMOR_ADD, Operation::Add));
    Ok(GearStats {
        durability: armor_durability as u32,
        harvest_speed: round_stat(fold(0.0, &modifiers(Property::HarvestSpeed))),
        enchantment_value: round_stat(fold(0.0, &modifiers(Property::EnchantmentValue))).round()
            as u32,
        harvest_tier: wings.main.harvest_tier.unwrap_or(HarvestTier::Zero),
        armor: round_stat(fold(0.0, &armor_modifiers)),
        armor_toughness: 0.0,
        draw_speed: 0.0,
        ranged_damage: 0.0,
        attack_damage: 0.0,
        attack_speed: 0.0,
        projectile_speed: 0.0,
        projectile_accuracy: 0.0,
    })
}

/// The shield's armour-durability multiplier (`GearTypes.SHIELD`:
/// `.armorDurabilityMultiplier(22.466667f)` in the jar — `337f / 15f`
/// in the upstream clone; max damage is
/// `round(multiplier x folded armor_durability)`, upstream
/// `GearShieldItem.getMaxDamage`).
pub const SHIELD_DURABILITY_MULTIPLIER: f32 = 337.0 / 15.0;

/// Assembles the shield's stat block from its plate (`main`) and rod
/// parts. The shield durability stat is `ARMOR_DURABILITY` (jar
/// `GearTypes.SHIELD`), folded plain and multiplied by 337/15: iron
/// armor_durability 15 folds to durability **337**, diamond 33 to
/// **741**. The jar's `shield_plate` part carries **no** fold modifiers
/// of its own (only `repair_efficiency` 1.0 — verified from the jar for
/// this slice, unlike the elytra wings' armor modifiers or the limbs'
/// ranged ADDs), and the shield writes no worn armor rows and reads no
/// harvest speed or tier: those folded values are readout only, and
/// blocking rides the `minecraft:shield` template's own
/// `blocks_attacks` component (see [`tool_patch`]).
pub fn assemble_shield(plate: &Material, rod: &Material) -> Result<GearStats, AssembleError> {
    if plate.main == PartStats::DEFAULT {
        return Err(AssembleError::NotGearMaterial(plate.id.to_owned()));
    }
    let modifiers = |property: Property| {
        let mut all = plate.main.modifiers(property);
        all.extend(rod.rod.modifiers(property));
        all
    };
    let armor_durability = (SHIELD_DURABILITY_MULTIPLIER
        * round_stat(fold(0.0, &modifiers(Property::ArmorDurability))))
    .round();
    if armor_durability <= 0.0 {
        return Err(AssembleError::NoDurability);
    }
    Ok(GearStats {
        durability: armor_durability as u32,
        harvest_speed: round_stat(fold(0.0, &modifiers(Property::HarvestSpeed))),
        enchantment_value: round_stat(fold(0.0, &modifiers(Property::EnchantmentValue))).round()
            as u32,
        harvest_tier: plate.main.harvest_tier.unwrap_or(HarvestTier::Zero),
        armor: 0.0,
        armor_toughness: 0.0,
        draw_speed: 0.0,
        ranged_damage: 0.0,
        attack_damage: 0.0,
        attack_speed: 0.0,
        projectile_speed: 0.0,
        projectile_accuracy: 0.0,
    })
}

/// The fishing reel part's own `durability` modifier
/// (`silentgear_parts/fishing_reel_and_hook.json`: MULTIPLY_BASE -0.5 —
/// the folded durability halves).
const FISHING_REEL_DURABILITY_MULTIPLY_BASE: f32 = -0.5;
/// The fishing reel part's own `enchantment_value` modifier
/// (MULTIPLY_BASE -0.75 — the folded enchantment value quarters).
const FISHING_REEL_ENCHANTMENT_MULTIPLY_BASE: f32 = -0.75;

/// Assembles the fishing rod's stat block from its reel (`main`), rod
/// and cord parts — the bow's three-part shape, on the reel part's own
/// fold: durability MULTIPLY_BASE -0.5 and enchantment MULTIPLY_BASE
/// -0.75 (jar `silentgear_parts/fishing_reel_and_hook.json`; its
/// attack-speed ADD 4.0 and repair efficiency 1.25 are not driven, as
/// for every gear). The durability stat is the plain `DURABILITY` — jar
/// `GearTypes.FISHING_ROD` sets no durability stat or multiplier, so
/// max damage is the folded durability itself. Iron folds to
/// 125/6/4/iron (14 x 0.25 = 3.5 rounds to 4), diamond to 781/8/3/
/// diamond (1561 x 0.5 = 780.5 rounds to 781). The folded harvest
/// speed/tier are readout only: upstream `GearFishingRodItem` never
/// reads them, and its cast luck/lure come from enchantments alone
/// (see [`tool_patch`]).
pub fn assemble_fishing_rod(
    reel: &Material,
    rod: &Material,
    cord: &Material,
) -> Result<GearStats, AssembleError> {
    if reel.main == PartStats::DEFAULT {
        return Err(AssembleError::NotGearMaterial(reel.id.to_owned()));
    }
    let modifiers = |property: Property| {
        let mut all = reel.main.modifiers(property);
        all.extend(rod.rod.modifiers(property));
        all.extend(cord.cord.modifiers(property));
        all
    };
    let mut durability_modifiers = modifiers(Property::Durability);
    durability_modifiers.push(Modifier::new(
        FISHING_REEL_DURABILITY_MULTIPLY_BASE,
        Operation::MultiplyBase,
    ));
    let durability = round_stat(fold(0.0, &durability_modifiers)).round();
    if durability <= 0.0 {
        return Err(AssembleError::NoDurability);
    }
    let mut enchantment_modifiers = modifiers(Property::EnchantmentValue);
    enchantment_modifiers.push(Modifier::new(
        FISHING_REEL_ENCHANTMENT_MULTIPLY_BASE,
        Operation::MultiplyBase,
    ));
    Ok(GearStats {
        durability: durability as u32,
        harvest_speed: round_stat(fold(0.0, &modifiers(Property::HarvestSpeed))),
        enchantment_value: round_stat(fold(0.0, &enchantment_modifiers)).round() as u32,
        harvest_tier: reel.main.harvest_tier.unwrap_or(HarvestTier::Zero),
        armor: 0.0,
        armor_toughness: 0.0,
        draw_speed: 0.0,
        ranged_damage: 0.0,
        attack_damage: 0.0,
        attack_speed: 0.0,
        projectile_speed: 0.0,
        projectile_accuracy: 0.0,
    })
}

/// Assembles the trident's stat block from its prongs (`main`) and rod
/// parts. The trident is a hybrid weapon (`GearTridentItem extends
/// TridentItem`): the harvest fold is the plain one — the jar's
/// `trident_prongs` part carries **no** durability / harvest-speed /
/// enchantment modifiers of its own (attack/draw/ranged ADDs only, on
/// the attack and projectile sets the melee row and the throw drivers
/// read alike — see `notes.md`), and
/// `GearTypes.TRIDENT` sets no durability stat or multiplier. Iron
/// folds to 250/6/14/iron, diamond to 1561/8/10/diamond, verified from
/// the jar for this slice (the sickle's shape, not inherited blindly).
pub fn assemble_trident(prongs: &Material, rod: &Material) -> Result<GearStats, AssembleError> {
    if prongs.main == PartStats::DEFAULT {
        return Err(AssembleError::NotGearMaterial(prongs.id.to_owned()));
    }
    let modifiers = |property: Property| {
        let mut all = prongs.main.modifiers(property);
        all.extend(rod.rod.modifiers(property));
        all
    };
    let durability = round_stat(fold(0.0, &modifiers(Property::Durability))).round();
    if durability <= 0.0 {
        return Err(AssembleError::NoDurability);
    }
    // The prongs part's own modifiers (jar
    // `silentgear_parts/trident_prongs.json`): draw ADD 1.0, ranged
    // ADD 1.0, attack ADD 4.0 damage / 1.1 speed. One ATTACK_DAMAGE
    // property feeds both the melee attribute row and
    // `GearTridentItem.getProjectileAttackDamage`, so the attack ADDs are
    // folded once, here, and shared. None on the harvest set above.
    let mut draw_modifiers = modifiers(Property::DrawSpeed);
    draw_modifiers.push(Modifier::new(TRIDENT_PRONGS_DRAW_ADD, Operation::Add));
    let mut ranged_modifiers = modifiers(Property::RangedDamage);
    ranged_modifiers.push(Modifier::new(TRIDENT_PRONGS_RANGED_ADD, Operation::Add));
    let mut attack_modifiers = modifiers(Property::AttackDamage);
    attack_modifiers.push(Modifier::new(TRIDENT_PRONGS_ATTACK_ADD, Operation::Add));
    let mut speed_modifiers = modifiers(Property::AttackSpeed);
    speed_modifiers.push(Modifier::new(TRIDENT_PRONGS_SPEED_ADD, Operation::Add));
    Ok(GearStats {
        durability: durability as u32,
        harvest_speed: round_stat(fold(0.0, &modifiers(Property::HarvestSpeed))),
        enchantment_value: round_stat(fold(0.0, &modifiers(Property::EnchantmentValue))).round()
            as u32,
        harvest_tier: prongs.main.harvest_tier.unwrap_or(HarvestTier::Zero),
        armor: 0.0,
        armor_toughness: 0.0,
        draw_speed: round_stat(fold(0.0, &draw_modifiers)),
        ranged_damage: round_stat(fold(0.0, &ranged_modifiers)),
        attack_damage: round_stat(fold(0.0, &attack_modifiers)),
        attack_speed: round_stat(fold(0.0, &speed_modifiers)),
        projectile_speed: round_stat(fold(0.0, &modifiers(Property::ProjectileSpeed))),
        projectile_accuracy: 0.0,
    })
}

/// The prongs part's own `draw_speed` modifier (ADD 1.0).
const TRIDENT_PRONGS_DRAW_ADD: f32 = 1.0;
/// The prongs part's own `ranged_damage` modifier (ADD 1.0).
const TRIDENT_PRONGS_RANGED_ADD: f32 = 1.0;
/// The prongs part's own `attack_damage` modifier (ADD 4.0).
const TRIDENT_PRONGS_ATTACK_ADD: f32 = 4.0;
/// The prongs part's own `attack_speed` modifier (ADD 1.1).
const TRIDENT_PRONGS_SPEED_ADD: f32 = 1.1;

/// The trident's throw time in ticks for a folded draw speed:
/// `floor(10 / draw_speed)`, a non-positive or non-finite speed
/// counting as 1 (`GearTridentItem.getUseTimeRequiredToThrow`).
/// Iron (1.1) throws after 9 ticks, diamond (0.8) after 12.
pub fn trident_throw_time(draw_speed: f32) -> i32 {
    let speed = if draw_speed.is_finite() && draw_speed > 0.0 {
        draw_speed
    } else {
        1.0
    };
    (10.0 / speed).floor() as i32
}

/// The thrown trident's velocity for a folded projectile speed:
/// `clamp(2.5 × mult, 0, 4)`, a non-positive or non-finite multiplier
/// counting as 1 (`GearTridentItem.releaseUsing`).
pub fn trident_projectile_velocity(projectile_speed: f32) -> f32 {
    let mult = if projectile_speed.is_finite() && projectile_speed > 0.0 {
        projectile_speed
    } else {
        1.0
    };
    (2.5 * mult).clamp(0.0, 4.0)
}

/// The thrown trident's folded projectile damage upstream:
/// `ATTACK_DAMAGE × (1 + (RANGED_DAMAGE − 1) / 4)`
/// (`GearTridentItem.getProjectileAttackDamage`; iron 7.5, diamond
/// 10.5). At this pin a player's thrown trident damage is fixed at
/// 8.0 and no surface sets it per stack — see `notes.md`
/// (`blocked(...)`); this pure value is the readout and the target a
/// future surface must meet.
pub fn trident_projectile_damage(stats: &GearStats) -> f32 {
    stats.attack_damage * (1.0 + (stats.ranged_damage - 1.0) / 4.0)
}

/// What a released trident hold does, from the folded stats: the
/// throw velocity once the hold reached [`trident_throw_time`], or
/// `None` for no throw.
pub fn trident_shot(stats: &GearStats, charge_ticks: i32) -> Option<f32> {
    if charge_ticks < trident_throw_time(stats.draw_speed) {
        return None;
    }
    Some(trident_projectile_velocity(stats.projectile_speed))
}

/// The arrow heads part's own `enchantment_value` modifier
/// (`silentgear_parts/arrow_heads.json`: MULTIPLY_TOTAL 0.0 — under
/// `NumberProperty.compute` order the running total is multiplied by
/// `1 + 0.0`, a no-op; it is the heads part's only fold modifier, and the
/// fletching part carries none at all).
const ARROW_HEADS_ENCHANTMENT_MULTIPLY_TOTAL: f32 = 0.0;

/// Assembles the arrow's stat block from its heads (`main`), rod and
/// fletching parts — the bow's three-part shape on the projectile fold.
/// The durability stat is the plain `DURABILITY` (`GearTypes.ARROW` sets
/// no stat or multiplier): iron heads + wood rod + feather fletching fold
/// to durability **250** (the heads material's average alone — neither
/// other part carries durability), ranged_damage **1.0** (the heads'
/// average alone), projectile_speed **0.9508** (the weighted average of
/// the heads' 1.0 and feather's fletching 0.9), projectile_accuracy
/// **1.1**. Diamond folds to 1561 / 2.0 / 0.9 / 1.1. The folded durability
/// drives only the assembled stack count ([`arrow_stack_count`]); the
/// harvest speed/tier and enchantment value are readout only (upstream
/// `GearArrowItem` never reads them — the arrow's drivers are ranged
/// damage, projectile speed and accuracy, see `notes.md`).
pub fn assemble_arrow(
    heads: &Material,
    rod: &Material,
    fletching: &Material,
) -> Result<GearStats, AssembleError> {
    if heads.main == PartStats::DEFAULT {
        return Err(AssembleError::NotGearMaterial(heads.id.to_owned()));
    }
    let modifiers = |property: Property| {
        let mut all = heads.main.modifiers(property);
        all.extend(rod.rod.modifiers(property));
        all.extend(fletching.fletching.modifiers(property));
        all
    };
    let durability = round_stat(fold(0.0, &modifiers(Property::Durability))).round();
    if durability <= 0.0 {
        return Err(AssembleError::NoDurability);
    }
    let mut enchantment_modifiers = modifiers(Property::EnchantmentValue);
    enchantment_modifiers.push(Modifier::new(
        ARROW_HEADS_ENCHANTMENT_MULTIPLY_TOTAL,
        Operation::MultiplyTotal,
    ));
    Ok(GearStats {
        durability: durability as u32,
        harvest_speed: round_stat(fold(0.0, &modifiers(Property::HarvestSpeed))),
        enchantment_value: round_stat(fold(0.0, &enchantment_modifiers)).round() as u32,
        harvest_tier: heads.main.harvest_tier.unwrap_or(HarvestTier::Zero),
        armor: 0.0,
        armor_toughness: 0.0,
        draw_speed: 0.0,
        ranged_damage: round_stat(fold(0.0, &modifiers(Property::RangedDamage))),
        attack_damage: 0.0,
        attack_speed: 0.0,
        projectile_speed: round_stat(fold(0.0, &modifiers(Property::ProjectileSpeed))),
        projectile_accuracy: round_stat(fold(0.0, &modifiers(Property::ProjectileAccuracy))),
    })
}

/// How many arrows one assembly makes: `GearArrowItem.construct`'s
/// `clamp(round(folded durability / 32.5), 1, 64)` — iron (250) makes 8,
/// diamond (1561) makes 48.
pub fn arrow_stack_count(durability: u32) -> u32 {
    let count = (durability as f32 / 32.5).round();
    if count.is_finite() {
        count.clamp(1.0, 64.0) as u32
    } else {
        1
    }
}

/// The velocity multiplier a gear arrow's shot flies at: its folded
/// `PROJECTILE_SPEED` (`GearArrowEntity.shootFromRotation` multiplies the
/// shot velocity by it; iron + feather folds to 0.9508). A vanilla arrow
/// contributes 1.0 (see the lib's ammo search).
pub fn arrow_speed_multiplier(stats: &GearStats) -> f32 {
    stats.projectile_speed
}

/// The hammer head part's own `durability` modifier
/// (`silentgear_parts/hammer_head.json`: MULTIPLY_BASE 1.0 — the folded
/// durability doubles; no other digger head carries one).
const HAMMER_HEAD_DURABILITY_MULTIPLY_BASE: f32 = 1.0;
/// The hammer head part's own `harvest_speed` modifier (MULTIPLY_BASE
/// -0.5 — the folded harvest speed halves at the pin's base).
const HAMMER_HEAD_HARVEST_MULTIPLY_BASE: f32 = -0.5;
/// The hammer head part's own `enchantment_value` modifier
/// (MULTIPLY_BASE -0.5 — the folded enchantment value halves).
const HAMMER_HEAD_ENCHANTMENT_MULTIPLY_BASE: f32 = -0.5;

/// The excavator head part's own `durability` modifier
/// (`silentgear_parts/excavator_head.json`: MULTIPLY_BASE 1.0 — the same
/// value as the hammer head's).
const EXCAVATOR_HEAD_DURABILITY_MULTIPLY_BASE: f32 = 1.0;
/// The excavator head part's own `harvest_speed` modifier
/// (MULTIPLY_BASE -0.5).
const EXCAVATOR_HEAD_HARVEST_MULTIPLY_BASE: f32 = -0.5;
/// The excavator head part's own `enchantment_value` modifier
/// (MULTIPLY_BASE -0.5).
const EXCAVATOR_HEAD_ENCHANTMENT_MULTIPLY_BASE: f32 = -0.5;

/// Assembles the hammer's stat block from its head (`main`) and rod
/// parts. The hammer is a digger (`GearHammerItem extends
/// GearPickaxeItem`, hence `GearDiggerTool`), so it folds on the harvest
/// property set like the pickaxe — but the `hammer_head` part's own
/// properties join the fold (`CoreGearPart.getPropertyModifiers` appends
/// the part's values to its materials'), and they are unlike every other
/// digger head's attack-only set: durability MULTIPLY_BASE 1.0,
/// harvest_speed and enchantment_value MULTIPLY_BASE -0.5. Iron folds to
/// 500/3/7/iron and diamond to 3122/4/5/diamond, not the pickaxe's
/// 250/6/14 and 1561/8/10. Its attack pair is the head's own too
/// (ADD 4.0 damage / ADD 0.8 speed, [`fold_attack`]).
pub fn assemble_hammer(head: &Material, rod: &Material) -> Result<GearStats, AssembleError> {
    let mut stats = assemble_area_digger(
        head,
        rod,
        HAMMER_HEAD_DURABILITY_MULTIPLY_BASE,
        HAMMER_HEAD_HARVEST_MULTIPLY_BASE,
        HAMMER_HEAD_ENCHANTMENT_MULTIPLY_BASE,
    )?;
    fold_attack(
        &mut stats,
        &[(PartType::Main, *head), (PartType::Rod, *rod)],
        &[Modifier::new(HAMMER_HEAD_ATTACK_ADD, Operation::Add)],
        &[Modifier::new(HAMMER_HEAD_SPEED_ADD, Operation::Add)],
    );
    Ok(stats)
}

/// Assembles the excavator's stat block from its head (`main`) and rod
/// parts. The excavator is a digger too (`GearExcavatorItem extends
/// GearShovelItem`, hence `GearDiggerTool`), folding on the harvest
/// property set like the shovel — but the `excavator_head` part's own
/// properties join the fold, and for the three folded stats they are
/// identical in value and operation to the hammer head's: durability
/// MULTIPLY_BASE 1.0, harvest_speed and enchantment_value
/// MULTIPLY_BASE -0.5 (jar `silentgear_parts/excavator_head.json`; its
/// attack pair is ADD 2.0 damage / ADD 1.0 speed, [`fold_attack`]). Iron
/// folds to 500/3/7/iron and diamond to 3122/4/5/diamond, not the
/// shovel's 250/6/14 and 1561/8/10.
pub fn assemble_excavator(head: &Material, rod: &Material) -> Result<GearStats, AssembleError> {
    let mut stats = assemble_area_digger(
        head,
        rod,
        EXCAVATOR_HEAD_DURABILITY_MULTIPLY_BASE,
        EXCAVATOR_HEAD_HARVEST_MULTIPLY_BASE,
        EXCAVATOR_HEAD_ENCHANTMENT_MULTIPLY_BASE,
    )?;
    fold_attack(
        &mut stats,
        &[(PartType::Main, *head), (PartType::Rod, *rod)],
        &[Modifier::new(EXCAVATOR_HEAD_ATTACK_ADD, Operation::Add)],
        &[Modifier::new(EXCAVATOR_HEAD_SPEED_ADD, Operation::Add)],
    );
    Ok(stats)
}

/// Assembles the sickle's stat block from its blade (`main`) and rod
/// parts. The sickle is a digger (`GearSickleItem extends
/// GearDiggerItem`, a `GearDiggerTool`) folding on the harvest property
/// set like the pickaxe — and, unlike the hammer and excavator heads,
/// the jar's `sickle_blade` part carries **no** durability /
/// harvest-speed / enchantment modifiers of its own, so the harvest fold
/// is the plain one: iron 250/6/14/iron, diamond 1561/8/10/diamond
/// (verified from the jar for this slice). Its attack pair is the blade's
/// own (ADD 1.0 damage / ADD 2.2 speed, [`fold_attack`]).
pub fn assemble_sickle(head: &Material, rod: &Material) -> Result<GearStats, AssembleError> {
    let parts = [(PartType::Main, *head), (PartType::Rod, *rod)];
    let mut stats = assemble(&parts)?;
    fold_attack(
        &mut stats,
        &parts,
        &[Modifier::new(SICKLE_BLADE_ATTACK_ADD, Operation::Add)],
        &[Modifier::new(SICKLE_BLADE_SPEED_ADD, Operation::Add)],
    );
    Ok(stats)
}

/// The shear blades part's own `durability` modifier
/// (`silentgear_parts/shear_blades.json`: MULTIPLY_BASE −0.048 — the
/// folded durability is 95.2% of the material's, which is what makes
/// iron shear blades fold to vanilla shears' 238). It is the part's
/// only fold modifier on the driven stats (its attack-speed ADD and
/// repair efficiency are not driven, as for every gear).
const SHEAR_BLADES_DURABILITY_MULTIPLY_BASE: f32 = -0.048;

/// Assembles the shears' stat block from its blades (`main`) and rod
/// parts. The folds are the plain harvest folds with the blades
/// part's own durability modifier appended: iron 238/6/14/iron,
/// diamond 1486/8/10/diamond (verified from the jar for this slice —
/// unlike the hammer/excavator heads, the blades carry no
/// harvest-speed or enchantment modifiers, and unlike the sickle
/// blade they do carry the durability one).
pub fn assemble_shears(head: &Material, rod: &Material) -> Result<GearStats, AssembleError> {
    if head.main == PartStats::DEFAULT {
        return Err(AssembleError::NotGearMaterial(head.id.to_owned()));
    }
    let modifiers = |property: Property| {
        let mut all = head.main.modifiers(property);
        all.extend(rod.rod.modifiers(property));
        all
    };
    let mut durability_modifiers = modifiers(Property::Durability);
    durability_modifiers.push(Modifier::new(
        SHEAR_BLADES_DURABILITY_MULTIPLY_BASE,
        Operation::MultiplyBase,
    ));
    let durability = round_stat(fold(0.0, &durability_modifiers)).round();
    if durability <= 0.0 {
        return Err(AssembleError::NoDurability);
    }
    Ok(GearStats {
        durability: durability as u32,
        harvest_speed: round_stat(fold(0.0, &modifiers(Property::HarvestSpeed))),
        enchantment_value: round_stat(fold(0.0, &modifiers(Property::EnchantmentValue))).round()
            as u32,
        harvest_tier: head.main.harvest_tier.unwrap_or(HarvestTier::Zero),
        armor: 0.0,
        armor_toughness: 0.0,
        draw_speed: 0.0,
        ranged_damage: 0.0,
        attack_damage: 0.0,
        attack_speed: 0.0,
        projectile_speed: 0.0,
        projectile_accuracy: 0.0,
    })
}

/// The bow limbs part's own `enchantment_value` modifier
/// (`silentgear_parts/bow_limbs.json`: MULTIPLY_BASE −0.45 — the folded
/// enchantment value is 55% of the material's). It is the part's only
/// modifier on the harvest set (its draw-speed and ranged-damage ADDs
/// are on the ranged set below).
const BOW_LIMBS_ENCHANTMENT_MULTIPLY_BASE: f32 = -0.45;
/// The bow limbs part's own `draw_speed` modifier (ADD 1.0).
const BOW_LIMBS_DRAW_ADD: f32 = 1.0;
/// The bow limbs part's own `ranged_damage` modifier (ADD 1.0).
const BOW_LIMBS_RANGED_ADD: f32 = 1.0;

/// Assembles the bow's stat block from its limbs (`main`), rod and cord
/// parts — the jar's only three-part gear recipe. The limbs part's own
/// modifiers join the fold: enchantment MULTIPLY_BASE −0.45 on the
/// harvest set, ADD 1.0 on draw speed and on ranged damage (the cord
/// material contributes its own modifiers, draw MULTIPLY_BASE 0.1 for
/// string). Iron folds to 250/6/8/iron with draw 1.11 and ranged 2.0,
/// diamond to 1561/8/6/diamond with draw 0.78 and ranged 3.0 (verified
/// from the jar for this slice — a fifth fold shape, neither the
/// hammer fold, the sickle's plain fold, nor the shears' durability
/// modifier). The folded harvest speed/tier are calculated properties
/// upstream stores but the bow never reads them (see [`bow_shot`]).
pub fn assemble_bow(
    limbs: &Material,
    rod: &Material,
    cord: &Material,
) -> Result<GearStats, AssembleError> {
    assemble_ranged_weapon(limbs, rod, cord, BOW_LIMBS_RANGED_ADD)
}

/// The crossbow limbs part's own `ranged_damage` modifier (ADD 2.0 —
/// jar `silentgear_parts/crossbow_limbs.json`; the bow limbs' ADD is
/// 1.0, verified from the jar, not inherited).
const CROSSBOW_LIMBS_RANGED_ADD: f32 = 2.0;

/// Assembles the crossbow's stat block from its limbs (`main`), rod and
/// cord parts — the same three-part shape as the bow, on the limbs'
/// own fold: enchantment MULTIPLY_BASE −0.45 and draw ADD 1.0 like the
/// bow limbs, but ranged_damage ADD **2.0** where the bow's is 1.0
/// (jar `silentgear_parts/crossbow_limbs.json`, verified for this
/// slice). The string cord contributes its draw MULTIPLY_BASE 0.1.
/// Iron folds to 250/6/8/iron with draw 1.11 and ranged 3.0, diamond
/// to 1561/8/6/diamond with draw 0.78 and ranged 4.0. The folded
/// harvest speed/tier are readout only (see [`crossbow_shot`]).
pub fn assemble_crossbow(
    limbs: &Material,
    rod: &Material,
    cord: &Material,
) -> Result<GearStats, AssembleError> {
    assemble_ranged_weapon(limbs, rod, cord, CROSSBOW_LIMBS_RANGED_ADD)
}

/// The ranged fold both ranged gears share: the harvest set with the
/// limbs' enchantment MULTIPLY_BASE −0.45, plus draw ADD 1.0 and the
/// limbs' own ranged ADD on the ranged set (1.0 bow, 2.0 crossbow).
fn assemble_ranged_weapon(
    limbs: &Material,
    rod: &Material,
    cord: &Material,
    limbs_ranged_add: f32,
) -> Result<GearStats, AssembleError> {
    if limbs.main == PartStats::DEFAULT {
        return Err(AssembleError::NotGearMaterial(limbs.id.to_owned()));
    }
    let modifiers = |property: Property| {
        let mut all = limbs.main.modifiers(property);
        all.extend(rod.rod.modifiers(property));
        all.extend(cord.cord.modifiers(property));
        all
    };
    let durability = round_stat(fold(0.0, &modifiers(Property::Durability))).round();
    if durability <= 0.0 {
        return Err(AssembleError::NoDurability);
    }
    let mut enchantment_modifiers = modifiers(Property::EnchantmentValue);
    enchantment_modifiers.push(Modifier::new(
        BOW_LIMBS_ENCHANTMENT_MULTIPLY_BASE,
        Operation::MultiplyBase,
    ));
    let mut draw_modifiers = modifiers(Property::DrawSpeed);
    draw_modifiers.push(Modifier::new(BOW_LIMBS_DRAW_ADD, Operation::Add));
    let mut ranged_modifiers = modifiers(Property::RangedDamage);
    ranged_modifiers.push(Modifier::new(limbs_ranged_add, Operation::Add));
    Ok(GearStats {
        durability: durability as u32,
        harvest_speed: round_stat(fold(0.0, &modifiers(Property::HarvestSpeed))),
        enchantment_value: round_stat(fold(0.0, &enchantment_modifiers)).round() as u32,
        harvest_tier: limbs.main.harvest_tier.unwrap_or(HarvestTier::Zero),
        armor: 0.0,
        armor_toughness: 0.0,
        draw_speed: round_stat(fold(0.0, &draw_modifiers)),
        ranged_damage: round_stat(fold(0.0, &ranged_modifiers)),
        attack_damage: 0.0,
        attack_speed: 0.0,
        projectile_speed: 0.0,
        projectile_accuracy: 0.0,
    })
}

/// The bow's base draw delay in ticks (`GearRangedWeapon.
/// getBaseDrawDelay`).
pub const BOW_BASE_DRAW_DELAY: f32 = 20.0;
/// The bow's minimum draw delay (`GearBowItem.MIN_DRAW_DELAY`).
pub const BOW_MIN_DRAW_DELAY: f32 = 10.0;
/// The bow's maximum draw delay (`GearBowItem.MAX_DRAW_DELAY`).
pub const BOW_MAX_DRAW_DELAY: f32 = 100.0;

/// The bow's draw delay in ticks for a folded draw speed:
/// `clamp(20 / draw_speed, 10, 100)`, a non-positive or non-finite
/// speed counting as 1 (`GearRangedWeapon.getDrawDelay` +
/// `GearBowItem.getDrawDelay`).
pub fn bow_draw_delay(draw_speed: f32) -> f32 {
    let speed = if draw_speed.is_finite() && draw_speed > 0.0 {
        draw_speed
    } else {
        1.0
    };
    (BOW_BASE_DRAW_DELAY / speed).clamp(BOW_MIN_DRAW_DELAY, BOW_MAX_DRAW_DELAY)
}

/// What a released bow shot does, from the folded stats: the arrow's
/// velocity factor (`GearBowItem.getArrowVelocity`:
/// `f = charge / drawDelay`, `(f² + 2f)/3` capped at 1; no shot below
/// the vanilla 0.1 floor) and its base damage (`createProjectile`:
/// the ammo's ranged contribution — 1.0 for a vanilla arrow — plus
/// the bow's folded ranged damage, replacing the arrow's own base).
/// Returns `(velocity_factor, base_damage)`, or `None` for no shot.
pub fn bow_shot(
    stats: &GearStats,
    charge_ticks: i32,
    ammo_ranged_damage: f32,
) -> Option<(f32, f32)> {
    if charge_ticks < 0 || !ammo_ranged_damage.is_finite() {
        return None;
    }
    let f = charge_ticks as f32 / bow_draw_delay(stats.draw_speed);
    let velocity_factor = ((f * f + 2.0 * f) / 3.0).min(1.0);
    if velocity_factor < 0.1 {
        return None;
    }
    Some((velocity_factor, ammo_ranged_damage + stats.ranged_damage))
}

/// The crossbow's base charge time in ticks (`GearCrossbowItem.
/// getChargeTime`'s 25.0 — vanilla's 1.25 s).
pub const CROSSBOW_BASE_CHARGE_TICKS: f32 = 25.0;
/// The crossbow's minimum charge time in ticks (`GearCrossbowItem.
/// MIN_CHARGE_TIME`).
pub const CROSSBOW_MIN_CHARGE_TICKS: f32 = 5.0;
/// The crossbow's maximum charge time in ticks (`GearCrossbowItem.
/// MAX_CHARGE_TIME`).
pub const CROSSBOW_MAX_CHARGE_TICKS: f32 = 50.0;
/// The crossbow's shooting power (`CrossbowItem`'s fixed 3.15, read at
/// the pin in `shoot_crossbow`).
pub const CROSSBOW_POWER: f32 = 3.15;

/// The crossbow's charge time in ticks for a folded draw speed: the
/// jar's `GearCrossbowItem.getChargeTime` —
/// `round(clamp(25 / draw_speed, 5, 50))`, a non-positive or
/// non-finite speed counting as 1 (the `GearRangedWeapon.getDrawDelay`
/// guard). Iron (1.11) charges in 23 ticks, diamond (0.78) in 32.
/// Upstream never wires this helper (see `notes.md`); this port
/// drives the charge with it.
pub fn crossbow_charge_ticks(draw_speed: f32) -> i32 {
    let speed = if draw_speed.is_finite() && draw_speed > 0.0 {
        draw_speed
    } else {
        1.0
    };
    let raw = (CROSSBOW_BASE_CHARGE_TICKS / speed)
        .clamp(CROSSBOW_MIN_CHARGE_TICKS, CROSSBOW_MAX_CHARGE_TICKS);
    raw.round() as i32
}

/// What a charged crossbow shot does, from the folded stats: the
/// fixed shooting power 3.15 and the arrow's base damage
/// (`GearCrossbowItem.createProjectile`:
/// `super.getBaseDamage() - 1 + folded ranged_damage` — vanilla's
/// 2.0 arrow base less 1, plus the crossbow's folded ranged damage;
/// the `1.0` here is the vanilla-arrow contribution, as in
/// [`bow_shot`]). Returns `(power, base_damage)`, or `None` when
/// the hold is under [`crossbow_charge_ticks`] — no charge, no shot.
pub fn crossbow_shot(
    stats: &GearStats,
    charge_ticks: i32,
    ammo_ranged_damage: f32,
) -> Option<(f32, f32)> {
    if charge_ticks < 0 || !ammo_ranged_damage.is_finite() {
        return None;
    }
    if charge_ticks < crossbow_charge_ticks(stats.draw_speed) {
        return None;
    }
    Some((CROSSBOW_POWER, ammo_ranged_damage + stats.ranged_damage))
}

/// The shared `IAoeTool` digger fold (hammer and excavator): the head
/// and rod materials' harvest modifiers with the head part's own
/// durability / harvest-speed / enchantment-value MULTIPLY_BASE
/// modifiers appended, in `NumberProperty.compute` order.
fn assemble_area_digger(
    head: &Material,
    rod: &Material,
    durability_multiply_base: f32,
    harvest_multiply_base: f32,
    enchantment_multiply_base: f32,
) -> Result<GearStats, AssembleError> {
    if head.main == PartStats::DEFAULT {
        return Err(AssembleError::NotGearMaterial(head.id.to_owned()));
    }
    let modifiers = |property: Property| {
        let mut all = head.main.modifiers(property);
        all.extend(rod.rod.modifiers(property));
        all
    };
    let mut durability_modifiers = modifiers(Property::Durability);
    durability_modifiers.push(Modifier::new(
        durability_multiply_base,
        Operation::MultiplyBase,
    ));
    let durability = round_stat(fold(0.0, &durability_modifiers)).round();
    if durability <= 0.0 {
        return Err(AssembleError::NoDurability);
    }
    let mut harvest_modifiers = modifiers(Property::HarvestSpeed);
    harvest_modifiers.push(Modifier::new(
        harvest_multiply_base,
        Operation::MultiplyBase,
    ));
    let mut enchantment_modifiers = modifiers(Property::EnchantmentValue);
    enchantment_modifiers.push(Modifier::new(
        enchantment_multiply_base,
        Operation::MultiplyBase,
    ));
    Ok(GearStats {
        durability: durability as u32,
        harvest_speed: round_stat(fold(0.0, &harvest_modifiers)),
        enchantment_value: round_stat(fold(0.0, &enchantment_modifiers)).round() as u32,
        harvest_tier: head.main.harvest_tier.unwrap_or(HarvestTier::Zero),
        armor: 0.0,
        armor_toughness: 0.0,
        draw_speed: 0.0,
        ranged_damage: 0.0,
        attack_damage: 0.0,
        attack_speed: 0.0,
        projectile_speed: 0.0,
        projectile_accuracy: 0.0,
    })
}

/// The shared armour fold: plates (`main`) + lining, durability from
/// `armor_durability` × the piece's multiplier, worn armour from the
/// piece's own `armor/<piece>` property.
fn assemble_armour(
    plates: &Material,
    lining: &Material,
    multiplier: f32,
    armor_property: Property,
) -> Result<GearStats, AssembleError> {
    if plates.main == PartStats::DEFAULT {
        return Err(AssembleError::NotGearMaterial(plates.id.to_owned()));
    }
    let modifiers = |property: Property| {
        let mut all = plates.main.modifiers(property);
        all.extend(lining.lining.modifiers(property));
        all
    };
    let armor_durability =
        (multiplier * round_stat(fold(0.0, &modifiers(Property::ArmorDurability)))).round();
    if armor_durability <= 0.0 {
        return Err(AssembleError::NoDurability);
    }
    Ok(GearStats {
        durability: armor_durability as u32,
        harvest_speed: round_stat(fold(0.0, &modifiers(Property::HarvestSpeed))),
        enchantment_value: round_stat(fold(0.0, &modifiers(Property::EnchantmentValue))).round()
            as u32,
        harvest_tier: plates.main.harvest_tier.unwrap_or(HarvestTier::Zero),
        armor: round_stat(fold(0.0, &modifiers(armor_property))),
        armor_toughness: round_stat(fold(0.0, &modifiers(Property::ArmorToughness))),
        draw_speed: 0.0,
        ranged_damage: 0.0,
        attack_damage: 0.0,
        attack_speed: 0.0,
        projectile_speed: 0.0,
        projectile_accuracy: 0.0,
    })
}

/// The gear record stored in the `silentgear:gear` component.
#[derive(Clone, Debug, PartialEq)]
pub struct GearRecord {
    /// The gear type id (`silentgear:pickaxe`).
    pub gear_type: String,
    /// One entry per part, in assembly order.
    pub parts: Vec<(PartType, String)>,
    /// The combined stats.
    pub stats: GearStats,
}

/// A value in the component tree.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// An integer (`Tag::Int`).
    Int(i64),
    /// A double (`Tag::Double`).
    Double(f64),
    /// A string (`Tag::String`).
    Str(String),
    /// A list of values.
    List(Vec<Value>),
    /// Key/value pairs.
    Compound(Vec<(String, Value)>),
}

impl Value {
    /// The value as an integer, if it is one.
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Value::Int(value) => Some(*value),
            _ => None,
        }
    }

    /// The value as a double, accepting an integer too.
    pub fn as_double(&self) -> Option<f64> {
        match self {
            Value::Double(value) => Some(*value),
            Value::Int(value) => Some(*value as f64),
            _ => None,
        }
    }

    /// The value as a string.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(value) => Some(value),
            _ => None,
        }
    }
}

/// Why a gear record could not be read back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// A required key is absent.
    Missing(&'static str),
    /// A key has the wrong kind of value.
    WrongKind(&'static str),
    /// A part type is not one this slice knows.
    UnknownPart(String),
    /// A material id is not in the table.
    UnknownMaterial(String),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::Missing(key) => write!(f, "the gear record has no {key}"),
            DecodeError::WrongKind(key) => write!(f, "the gear record's {key} has the wrong kind"),
            DecodeError::UnknownPart(part) => write!(f, "unknown part type {part}"),
            DecodeError::UnknownMaterial(material) => write!(f, "unknown material {material}"),
        }
    }
}

impl std::error::Error for DecodeError {}

impl GearRecord {
    /// The record's flat component pairs.
    pub fn encode(&self) -> Vec<(String, Value)> {
        let parts = self
            .parts
            .iter()
            .map(|(kind, material)| {
                Value::Compound(vec![
                    ("part".to_owned(), Value::Str(kind.id().to_owned())),
                    ("material".to_owned(), Value::Str(material.clone())),
                ])
            })
            .collect();
        vec![
            ("gear_type".to_owned(), Value::Str(self.gear_type.clone())),
            ("parts".to_owned(), Value::List(parts)),
            (
                "durability".to_owned(),
                Value::Int(i64::from(self.stats.durability)),
            ),
            (
                "harvest_speed".to_owned(),
                Value::Double(f64::from(self.stats.harvest_speed)),
            ),
            (
                "enchantment_value".to_owned(),
                Value::Int(i64::from(self.stats.enchantment_value)),
            ),
            (
                "harvest_tier".to_owned(),
                Value::Str(self.stats.harvest_tier.name().to_owned()),
            ),
            (
                "armor".to_owned(),
                Value::Double(f64::from(self.stats.armor)),
            ),
            (
                "armor_toughness".to_owned(),
                Value::Double(f64::from(self.stats.armor_toughness)),
            ),
            (
                "draw_speed".to_owned(),
                Value::Double(f64::from(self.stats.draw_speed)),
            ),
            (
                "ranged_damage".to_owned(),
                Value::Double(f64::from(self.stats.ranged_damage)),
            ),
            (
                "attack_damage".to_owned(),
                Value::Double(f64::from(self.stats.attack_damage)),
            ),
            (
                "attack_speed".to_owned(),
                Value::Double(f64::from(self.stats.attack_speed)),
            ),
            (
                "projectile_speed".to_owned(),
                Value::Double(f64::from(self.stats.projectile_speed)),
            ),
            (
                "projectile_accuracy".to_owned(),
                Value::Double(f64::from(self.stats.projectile_accuracy)),
            ),
        ]
    }

    /// Reads a record back from its flat component pairs.
    pub fn decode(fields: &[(String, Value)]) -> Result<GearRecord, DecodeError> {
        let field = |key: &str| {
            fields
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value)
        };
        let gear_type = field("gear_type")
            .ok_or(DecodeError::Missing("gear_type"))?
            .as_str()
            .ok_or(DecodeError::WrongKind("gear_type"))?
            .to_owned();
        let Value::List(entries) = field("parts").ok_or(DecodeError::Missing("parts"))? else {
            return Err(DecodeError::WrongKind("parts"));
        };
        if entries.is_empty() {
            return Err(DecodeError::Missing("parts"));
        }
        let mut parts = Vec::with_capacity(entries.len());
        for entry in entries {
            let Value::Compound(pairs) = entry else {
                return Err(DecodeError::WrongKind("parts"));
            };
            let part = pairs
                .iter()
                .find(|(name, _)| name == "part")
                .and_then(|(_, value)| value.as_str())
                .ok_or(DecodeError::Missing("parts"))?;
            let kind =
                PartType::from_id(part).ok_or_else(|| DecodeError::UnknownPart(part.to_owned()))?;
            let material = pairs
                .iter()
                .find(|(name, _)| name == "material")
                .and_then(|(_, value)| value.as_str())
                .ok_or(DecodeError::Missing("parts"))?;
            let short = material.strip_prefix("silentgear:").unwrap_or(material);
            if self::material(short).is_none() {
                return Err(DecodeError::UnknownMaterial(material.to_owned()));
            }
            parts.push((kind, material.to_owned()));
        }
        let durability = field("durability")
            .ok_or(DecodeError::Missing("durability"))?
            .as_int()
            .and_then(|value| u32::try_from(value).ok())
            .ok_or(DecodeError::WrongKind("durability"))?;
        let harvest_speed = field("harvest_speed")
            .ok_or(DecodeError::Missing("harvest_speed"))?
            .as_double()
            .ok_or(DecodeError::WrongKind("harvest_speed"))? as f32;
        let enchantment_value = field("enchantment_value")
            .ok_or(DecodeError::Missing("enchantment_value"))?
            .as_int()
            .and_then(|value| u32::try_from(value).ok())
            .ok_or(DecodeError::WrongKind("enchantment_value"))?;
        let harvest_tier = field("harvest_tier")
            .ok_or(DecodeError::Missing("harvest_tier"))?
            .as_str()
            .and_then(HarvestTier::from_name)
            .ok_or(DecodeError::WrongKind("harvest_tier"))?;
        // Armour values are absent from tool records written before the
        // helmet slice; they read as 0 there.
        let armor = field("armor").and_then(Value::as_double).unwrap_or(0.0) as f32;
        let armor_toughness = field("armor_toughness")
            .and_then(Value::as_double)
            .unwrap_or(0.0) as f32;
        // Ranged values are absent from records written before the bow
        // slice; they read as 0 there.
        let draw_speed = field("draw_speed")
            .and_then(Value::as_double)
            .unwrap_or(0.0) as f32;
        let ranged_damage = field("ranged_damage")
            .and_then(Value::as_double)
            .unwrap_or(0.0) as f32;
        // Attack/projectile-speed are absent from records written
        // before the trident slice; they read as 0 there.
        let attack_damage = field("attack_damage")
            .and_then(Value::as_double)
            .unwrap_or(0.0) as f32;
        // Attack speed is absent from records written before the speed
        // fold; it reads as 0 there.
        let attack_speed = field("attack_speed")
            .and_then(Value::as_double)
            .unwrap_or(0.0) as f32;
        let projectile_speed = field("projectile_speed")
            .and_then(Value::as_double)
            .unwrap_or(0.0) as f32;
        // Projectile accuracy is absent from records written before the
        // arrow slice; it reads as 0 there.
        let projectile_accuracy = field("projectile_accuracy")
            .and_then(Value::as_double)
            .unwrap_or(0.0) as f32;
        Ok(GearRecord {
            gear_type,
            parts,
            stats: GearStats {
                durability,
                harvest_speed,
                enchantment_value,
                harvest_tier,
                armor,
                armor_toughness,
                draw_speed,
                ranged_damage,
                attack_damage,
                attack_speed,
                projectile_speed,
                projectile_accuracy,
            },
        })
    }
}

/// A gear's durability, and what wear does to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Durability {
    max: u32,
}

impl Durability {
    /// The durability of a gear with `max` points.
    pub fn new(max: u32) -> Durability {
        Durability { max }
    }

    /// The maximum.
    pub fn max(self) -> u32 {
        self.max
    }

    /// The points left at `damage`.
    pub fn remaining(self, damage: u32) -> u32 {
        self.max.saturating_sub(damage)
    }

    /// Whether `damage` has destroyed the item.
    pub fn is_broken(self, damage: u32) -> bool {
        damage >= self.max
    }
}

/// What `/silentgear …` asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Assemble a gear from a head material and a rod material.
    Assemble {
        /// The gear type's short name.
        gear: String,
        /// The head material.
        head: String,
        /// The rod material.
        rod: String,
        /// The cord material (the bow's third part; absent for the
        /// two-part gears).
        cord: Option<String>,
    },
    /// Print the held gear's stat block.
    Stats,
    /// Print the help text.
    Help,
    /// Nothing this mod knows.
    Unknown,
}

/// Parses a command line, with or without its leading slash and root.
pub fn parse(command: &str) -> Action {
    let command = command.trim();
    let command = command.strip_prefix('/').unwrap_or(command);
    let mut words = command.split_whitespace();
    if !matches!(words.next(), Some("silentgear" | "sg")) {
        return Action::Unknown;
    }
    match words.next() {
        None | Some("help") => Action::Help,
        Some("stats") => Action::Stats,
        Some("assemble") => match (words.next(), words.next(), words.next()) {
            (Some(gear), Some(head), Some(rod)) => Action::Assemble {
                gear: gear.to_owned(),
                head: head.to_owned(),
                rod: rod.to_owned(),
                cord: words.next().map(str::to_owned),
            },
            _ => Action::Unknown,
        },
        Some(_) => Action::Unknown,
    }
}

/// The help text.
pub fn help_lines() -> Vec<&'static str> {
    vec![
        "/silentgear assemble pickaxe <head> <rod>   build the pickaxe",
        "/silentgear assemble axe <head> <rod>       build the axe",
        "/silentgear assemble shovel <head> <rod>    build the shovel",
        "/silentgear assemble hoe <head> <rod>       build the hoe",
        "/silentgear assemble sword <head> <rod>     build the sword",
        "/silentgear assemble dagger <head> <rod>    build the dagger",
        "/silentgear assemble helmet <plates> <lining>  build the helmet",
        "/silentgear assemble chestplate <plates> <lining>  build the chestplate",
        "/silentgear assemble leggings <plates> <lining>  build the leggings",
        "/silentgear assemble boots <plates> <lining>     build the boots",
        "/silentgear assemble elytra <wings> <binding>     build the elytra",
        "/silentgear assemble hammer <head> <rod>      build the hammer",
        "/silentgear assemble excavator <head> <rod>   build the excavator",
        "/silentgear assemble sickle <head> <rod>      build the sickle",
        "/silentgear assemble shears <head> <rod>      build the shears",
        "/silentgear assemble bow <limbs> <rod> <cord>  build the bow",
        "/silentgear assemble crossbow <limbs> <rod> <cord>  build the crossbow",
        "/silentgear assemble shield <plate> <rod>     build the shield",
        "/silentgear assemble trident <prongs> <rod>    build the trident",
        "/silentgear assemble arrow <heads> <rod> <fletching>  build the arrow",
        "/silentgear stats                           the held gear's stat block",
        "/silentgear help                            this text",
    ]
}

/// One line describing a gear's stat block, with the points it has lost.
pub fn stats_line_with_damage(record: &GearRecord, damage: u32) -> String {
    let durability = Durability::new(record.stats.durability);
    let broken = if durability.is_broken(damage) {
        " broken"
    } else {
        ""
    };
    if record.gear_type == ELYTRA {
        // Upstream writes no toughness row for the elytra, so the readout
        // carries none either.
        return format!(
            "durability={}/{} armor={} enchantment_value={} tier={}{broken}",
            durability.remaining(damage),
            durability.max(),
            record.stats.armor,
            record.stats.enchantment_value,
            record.stats.harvest_tier.name()
        );
    }
    if record.gear_type == HELMET
        || record.gear_type == CHESTPLATE
        || record.gear_type == LEGGINGS
        || record.gear_type == BOOTS
    {
        return format!(
            "durability={}/{} armor={} armor_toughness={} enchantment_value={} tier={}{broken}",
            durability.remaining(damage),
            durability.max(),
            record.stats.armor,
            record.stats.armor_toughness,
            record.stats.enchantment_value,
            record.stats.harvest_tier.name()
        );
    }
    if record.gear_type == TRIDENT {
        // The trident's readout carries its throw set beside the harvest
        // set upstream folds for it (the HYBRID_WEAPON groups).
        return format!(
            "durability={}/{} harvest_speed={} enchantment_value={} tier={} draw_speed={} ranged_damage={} attack_damage={} projectile_speed={}{broken}",
            durability.remaining(damage),
            durability.max(),
            record.stats.harvest_speed,
            record.stats.enchantment_value,
            record.stats.harvest_tier.name(),
            record.stats.draw_speed,
            record.stats.ranged_damage,
            record.stats.attack_damage,
            record.stats.projectile_speed
        );
    }
    if record.gear_type == ARROW {
        // The arrow's readout carries its projectile set beside the
        // harvest readout upstream folds for it (the PROJECTILE groups).
        return format!(
            "durability={}/{} harvest_speed={} enchantment_value={} tier={} ranged_damage={} projectile_speed={} projectile_accuracy={}{broken}",
            durability.remaining(damage),
            durability.max(),
            record.stats.harvest_speed,
            record.stats.enchantment_value,
            record.stats.harvest_tier.name(),
            record.stats.ranged_damage,
            record.stats.projectile_speed,
            record.stats.projectile_accuracy
        );
    }
    if record.gear_type == BOW || record.gear_type == CROSSBOW {
        // The bow's and crossbow's readouts carry their ranged pair beside the harvest
        // set upstream folds for it (the SPECIAL/GENERAL/PROJECTILE
        // groups its type reads).
        return format!(
            "durability={}/{} harvest_speed={} enchantment_value={} tier={} draw_speed={} ranged_damage={}{broken}",
            durability.remaining(damage),
            durability.max(),
            record.stats.harvest_speed,
            record.stats.enchantment_value,
            record.stats.harvest_tier.name(),
            record.stats.draw_speed,
            record.stats.ranged_damage
        );
    }
    format!(
        "durability={}/{} harvest_speed={} enchantment_value={} tier={}{broken}",
        durability.remaining(damage),
        durability.max(),
        record.stats.harvest_speed,
        record.stats.enchantment_value,
        record.stats.harvest_tier.name()
    )
}

/// Whether the slice can honour `record` without the stack lying about a stat.
///
/// The four per-stack stats are driven at `11cd443` (see `notes.md`): mining
/// speed by the `player_break_speed` hook rescaling with [`speed_factor`],
/// correct-for-drops, wear and max damage by the vanilla component patch
/// [`tool_patch`] writes at assembly. Enchantment value stays the item's (14,
/// iron) — gap 7, disclosed, and not one of the four. So any structurally
/// valid pickaxe, axe, shovel, hoe, sword, dagger, helmet, chestplate, leggings, boots, elytra, hammer, excavator, sickle, shears, bow, crossbow, shield, fishing rod, trident or arrow fold is supported;
/// another gear type is refused. (A sword's or dagger's folded durability
/// is driven per stack and its mining speeds are the item template's fixed
/// rules — [`tool_patch`] and [`speed_factor`] carry the sword-branch
/// handling; its folded harvest speed/tier are calculated properties
/// upstream stores but never mines with.)
pub fn supported(record: &GearRecord) -> Result<(), AssembleError> {
    if record.gear_type == PICKAXE
        || record.gear_type == AXE
        || record.gear_type == SHOVEL
        || record.gear_type == HOE
        || record.gear_type == SWORD
        || record.gear_type == DAGGER
        || record.gear_type == HELMET
        || record.gear_type == CHESTPLATE
        || record.gear_type == LEGGINGS
        || record.gear_type == BOOTS
        || record.gear_type == ELYTRA
        || record.gear_type == HAMMER
        || record.gear_type == EXCAVATOR
        || record.gear_type == SICKLE
        || record.gear_type == SHEARS
        || record.gear_type == BOW
        || record.gear_type == CROSSBOW
        || record.gear_type == SHIELD
        || record.gear_type == FISHING_ROD
        || record.gear_type == TRIDENT
        || record.gear_type == ARROW
    {
        return Ok(());
    }
    Err(AssembleError::Unsupported(vec![format!(
        "gear type {}",
        record.gear_type
    )]))
}

/// Whether `gear_type` is an attacking item, so assembly writes its folded
/// attack rows: upstream `GearHelper.isAttackingItem` matches a melee weapon
/// or a harvest tool. The trident is included although upstream's check misses
/// it: `GearTypes.TRIDENT` is a HYBRID_WEAPON (a sibling of MELEE_WEAPON, not a
/// child), yet it is a weapon in the ATTACK property group, so the folded
/// attack pair is what its rows mean. Fixing that is the campaign's
/// upstream-defect rule, not a deviation (see the attackfold-trident
/// derivation). Its throw stays `blocked(...)` at this pin; the melee rows do
/// not depend on the throw.
pub fn is_attacking_gear(gear_type: &str) -> bool {
    matches!(
        gear_type,
        AXE | PICKAXE | SHOVEL | HOE | HAMMER | EXCAVATOR | SICKLE | SWORD | DAGGER | TRIDENT
    )
}

/// How far the gear's folded harvest speed stands from the item's fixed speed
/// (`ITEM_STATS`, the iron template's 6.0): the `player_break_speed` hook
/// multiplies the engine's destroy speed by this factor, which is exact when
/// no efficiency enchantment is in play and proportional with one (the hook
/// sees the post-modifier speed, not the tool speed alone). A sword — and
/// a dagger, whose `GearDaggerItem extends GearSwordItem` — is the
/// exception: upstream sword-branch mining speeds are the template's fixed
/// rule speeds (15 / max / 1.5), never the folded harvest speed, so its
/// factor is 1.0 and the hook leaves a diamond sword's or dagger's speeds
/// untouched. The shears likewise return 1.0: upstream scales their
/// rule speeds by folded/6 inside the tool patch itself (see
/// [`tool_patch`]), so a hook rescale would double-apply on ruled
/// blocks and wrongly scale the unscaled 1.0 default speed off-rule.
/// Armour (helmet, chestplate, leggings, boots, elytra), the shield, the fishing rod, the trident and the arrow likewise return 1.0: they have no
/// mining to rescale.
pub fn speed_factor(record: &GearRecord) -> f32 {
    if record.gear_type == SWORD
        || record.gear_type == DAGGER
        || record.gear_type == SHEARS
        || record.gear_type == BOW
        || record.gear_type == CROSSBOW
        || record.gear_type == HELMET
        || record.gear_type == CHESTPLATE
        || record.gear_type == LEGGINGS
        || record.gear_type == BOOTS
        || record.gear_type == ELYTRA
        || record.gear_type == SHIELD
        || record.gear_type == FISHING_ROD
        || record.gear_type == TRIDENT
        || record.gear_type == ARROW
    {
        return 1.0;
    }
    speed_factor_with_harvest(record, record.stats.harvest_speed)
}

/// [`speed_factor`] at an explicit harvest speed (the worn gear's
/// effective speed from [`effective_harvest_speed`]).
pub fn speed_factor_with_harvest(record: &GearRecord, harvest_speed: f32) -> f32 {
    if record.gear_type == SWORD
        || record.gear_type == DAGGER
        || record.gear_type == SHEARS
        || record.gear_type == BOW
        || record.gear_type == CROSSBOW
        || record.gear_type == HELMET
        || record.gear_type == CHESTPLATE
        || record.gear_type == LEGGINGS
        || record.gear_type == BOOTS
        || record.gear_type == ELYTRA
        || record.gear_type == SHIELD
        || record.gear_type == FISHING_ROD
        || record.gear_type == TRIDENT
        || record.gear_type == ARROW
    {
        return 1.0;
    }
    let factor = harvest_speed / ITEM_STATS.harvest_speed;
    if factor.is_finite() && factor >= 0.0 {
        factor
    } else {
        1.0
    }
}

/// The destroy speed the break-speed hook writes back for `record`: the
/// engine's `original_speed` rescaled by [`speed_factor`]. A non-positive or
/// non-finite original (a cancelled or unbreakable dig) is left untouched.
pub fn rescaled_speed(record: &GearRecord, original_speed: f32) -> f32 {
    if original_speed > 0.0 && original_speed.is_finite() {
        original_speed * speed_factor(record)
    } else {
        original_speed
    }
}

/// [`rescaled_speed`] at an explicit (worn, trait-adjusted) harvest speed.
pub fn rescaled_speed_with_harvest(
    record: &GearRecord,
    original_speed: f32,
    harvest_speed: f32,
) -> f32 {
    if original_speed > 0.0 && original_speed.is_finite() {
        original_speed * speed_factor_with_harvest(record, harvest_speed)
    } else {
        original_speed
    }
}

/// Whether a gear type digs in area (`IAoeTool`): the hammer
/// (`GearHammerItem`) and the excavator (`GearExcavatorItem`) are the
/// two area diggers; every other gear breaks single blocks. The area
/// rules themselves are tool-agnostic upstream — only the gear's
/// mineable tag (pickaxe for the hammer, shovel for the excavator)
/// differs. The sickle is **not** an `IAoeTool` (jar `GearSickleItem`
/// implements `BreakEventHandler` only); its horizontal plant break
/// is [`sickle_extra_is_target`]'s separate rule.
pub fn is_area_tool(gear_type: &str) -> bool {
    gear_type == HAMMER || gear_type == EXCAVATOR
}

/// The sickle's break-plane reach (`GearSickleItem.BREAK_RANGE` in the
/// jar): same-state neighbours within ±4 blocks horizontally break
/// with the dug plant.
pub const SICKLE_BREAK_RANGE: i32 = 4;

/// Whether a neighbouring block breaks with a sickle's dig
/// (`BreakEventHandler.breakPlantsInRange`): the dug block is in the
/// sickle's tag, the neighbour is in it too, and it is the same block
/// (upstream compares the full block state; this port compares block
/// ids — recorded deviation). Unlike `IAoeTool` there is no
/// face/crouch gate and no speed boost on the centre block.
pub fn sickle_extra_is_target(
    centre_in_tag: bool,
    neighbour_in_tag: bool,
    same_block: bool,
) -> bool {
    centre_in_tag && neighbour_in_tag && same_block
}

/// Whether a neighbouring block is one an area tool breaks with the dig
/// (`IAoeTool.isEffectiveOnBlock`): correct tool for drops, in the
/// gear's mineable set (`#minecraft:mineable/pickaxe` for the hammer,
/// `#minecraft:mineable/shovel` for the excavator), and the gear's
/// folded destroy speed on it above 1 — a folded speed of exactly 1
/// (a wood hammer or excavator) breaks no area.
pub fn aoe_effective(
    correct_for_drops: bool,
    in_mineable_tag: bool,
    folded_harvest_speed: f32,
) -> bool {
    correct_for_drops && in_mineable_tag && folded_harvest_speed > 1.0
}

/// Whether a neighbouring block is *similar* enough to break with the
/// hammered block (`IAoeTool.BreakHandler.areBlocksSimilar`, upstream's
/// default MODERATE mode): the same block always; a different block only
/// when its guessed harvest level (`needs_netherite` 4, `needs_diamond`
/// 3, `needs_iron` 2, `needs_stone` 1, otherwise 0) is at or below the
/// target's, or the neighbour's level is 0.
pub fn aoe_similar(target_level: u8, extra_level: u8, same_block: bool) -> bool {
    same_block || target_level >= extra_level || extra_level == 0
}

/// The area factor `IAoeTool`'s break-speed handler applies on top of an
/// area tool's digger speed: 1.0 when the tool is not effective on the
/// block; 1.5 when effective with no extra blocks (an isolated block, or
/// a crouching dig whose area list is empty); otherwise the targeted
/// block's hardness over the hardest block in the plane (target
/// included), so the dig takes as long as its hardest neighbour.
pub fn aoe_speed_factor(effective: bool, target_hardness: f32, extra_hardnesses: &[f32]) -> f32 {
    if !effective {
        return 1.0;
    }
    if extra_hardnesses.is_empty() {
        return 1.5;
    }
    let hardest = extra_hardnesses
        .iter()
        .copied()
        .fold(target_hardness, f32::max);
    if hardest > 0.0 && target_hardness > 0.0 {
        target_hardness / hardest
    } else {
        1.0
    }
}

/// The destroy speed the break-speed hook writes back for an area tool: the
/// digger rescale ([`rescaled_speed`]) times the area factor
/// ([`aoe_speed_factor`]), exactly upstream's two handlers composed
/// (`GearDiggerTool`'s tool speed, then `IAoeTool`'s BreakSpeed adjust).
pub fn aoe_break_speed(
    record: &GearRecord,
    original_speed: f32,
    effective: bool,
    target_hardness: f32,
    extra_hardnesses: &[f32],
) -> f32 {
    rescaled_speed(record, original_speed)
        * aoe_speed_factor(effective, target_hardness, extra_hardnesses)
}

/// [`aoe_break_speed`] at an explicit (worn, trait-adjusted) harvest speed:
/// upstream's trait bonus is part of the final harvest property, so it
/// lands inside the area factor, not on top of it.
pub fn aoe_break_speed_with_harvest(
    record: &GearRecord,
    original_speed: f32,
    effective: bool,
    target_hardness: f32,
    extra_hardnesses: &[f32],
    harvest_speed: f32,
) -> f32 {
    rescaled_speed_with_harvest(record, original_speed, harvest_speed)
        * aoe_speed_factor(effective, target_hardness, extra_hardnesses)
}

/// The vanilla block tag whose blocks the tier must not harvest for drops
/// (`#minecraft:incorrect_for_<tier>_tool`, the first rule of every vanilla
/// pickaxe template in 26.3). `Zero` gates nothing.
pub fn incorrect_tag(tier: HarvestTier) -> Option<&'static str> {
    match tier {
        HarvestTier::Zero => None,
        HarvestTier::Wood => Some("#minecraft:incorrect_for_wooden_tool"),
        HarvestTier::Stone => Some("#minecraft:incorrect_for_stone_tool"),
        HarvestTier::Iron => Some("#minecraft:incorrect_for_iron_tool"),
        // The jar's `incorrect_for_blaze_gold_tools.json` holds exactly
        // `#minecraft:incorrect_for_iron_tool`, so blaze gold ranks with iron.
        HarvestTier::BlazeGold => Some("#minecraft:incorrect_for_iron_tool"),
        HarvestTier::Diamond => Some("#minecraft:incorrect_for_diamond_tool"),
        HarvestTier::Gold => Some("#minecraft:incorrect_for_gold_tool"),
        HarvestTier::Netherite => Some("#minecraft:incorrect_for_netherite_tool"),
    }
}

/// The vanilla component patch assembly writes on the stack: the folded
/// durability as `minecraft:max_damage`, and — for the four diggers — a
/// `minecraft:tool` whose rules put the tier's incorrect-blocks tag first
/// (correct-for-drops per tier, `Items::correct_for_drops` stack read), then
/// the gear's mineable rule, with `damage_per_block` 1 (wear; every vanilla
/// pickaxe and Silent Gear digger alike). The patch rule speed is the item's
/// own (`ITEM_STATS`), not the gear's: the break-speed hook owns the
/// per-stack speed rescale, and writing the gear speed here too would
/// double-apply it. The digger items are declared from vanilla's iron
/// templates (speed 6.0), so the rescale base is the same for the pickaxe,
/// axe, shovel, hoe, hammer, excavator and sickle (declared from the
/// `iron_hoe` template — 26.3 has no sickle template; see notes); the only
/// gear-specific choice there is the mineable tag (the sickle's is this
/// mod's own `#silentgear:mineable/sickle`).
///
/// A **sword** takes a different branch: upstream `GearSwordItem` is not a
/// `GearDiggerTool` — its tool rules are fixed template rules (cobweb 15
/// correct, `#sword_instantly_mines` at max speed, `#sword_efficient` at
/// 1.5, `damage_per_block` 2) and never read the folded harvest speed/tier,
/// and 26.3 has no `#minecraft:mineable/sword` tag to name. Writing the
/// digger shape for a sword would fabricate tier mining upstream does not
/// have, so the sword patch is `minecraft:max_damage` only (the per-stack
/// durability every gear drives) and the declared `minecraft:iron_sword`
/// template's own tool rules drive its mining — the same rules with the
/// same speeds at every tier, in vanilla and upstream alike. A **dagger**
/// takes the same branch: `GearDaggerItem extends GearSwordItem` and
/// inherits its tool properties unchanged (its one override,
/// `hurtEnemy`'s invulnerability-time cut, is `blocked(...)` at this pin —
/// see `notes.md`), and it is likewise declared from `iron_sword` (26.3
/// has no vanilla dagger template).
///
/// The **shears** take a third branch: `GearShearsItem extends
/// ShearsItem` (not a `GearDiggerTool`, not the sword branch) and
/// writes its own rules — cobweb mines-and-drops, leaves/wool/
/// vine+glow-lichen speed overrides — at 15/15/5/2 scaled by the
/// folded harvest speed over 6, with default mining speed 1.0 and
/// wear 1, and no tier rule. The patch therefore carries the scaled
/// speeds itself (26.3's `shears_*_breaking_speed` tags name the same
/// sets its own shears template uses) and [`speed_factor`] leaves the
/// shears unrescaled.
///
/// A **bow** takes the sword branch's shape for a different reason:
/// `GearBowItem extends BowItem` is no digger at all — no tool rules,
/// no harvest read — so its patch is `minecraft:max_damage` only (the
/// folded durability), [`speed_factor`] leaves it unrescaled, and its
/// draw/ranged drivers are [`bow_shot`]'s, driven from the component
/// by the release hook (see `notes.md`). A **crossbow** takes the same
/// shape: `GearCrossbowItem extends CrossbowItem` is no digger either,
/// so its patch is `minecraft:max_damage` only and its charged-shot
/// drivers are [`crossbow_shot`]'s. A **shield** takes the same shape:
/// `GearShieldItem extends ShieldItem` (the jar) is no digger and no
/// armour piece — its blocking is vanilla's, carried in 26.3 by the
/// declared `minecraft:shield` template's own `blocks_attacks`
/// component, and its only per-stack stat is the folded durability. A
/// **fishing rod** takes the same shape: `GearFishingRodItem extends
/// FishingRodItem` (the jar) is no digger either — its cast/retrieve is
/// vanilla's, carried in 26.3 by the declared `minecraft:fishing_rod`
/// template through the pin's template-generic rod path, its
/// luck/lure come from enchantments alone, and its only per-stack stat
/// is the folded durability. A **trident** takes the same shape:
/// `GearTridentItem extends TridentItem` (the jar) is no digger either —
/// its only per-stack stat at this pin is the folded durability (its
/// throw drivers are `blocked(...)` at this pin; see `notes.md`).
/// The `minecraft:attribute_modifiers` rows a melee weapon's stack carries:
/// the template's rows with the `minecraft:attack_damage` row's amount
/// replaced by the gear's folded attack damage and the `minecraft:attack_speed`
/// row's amount by the folded attack speed minus the player's base 4.0, or
/// each row appended when the template has none. Upstream writes the folded
/// attack as `Item.BASE_ATTACK_DAMAGE_ID`
/// (`GearHelper.onAddAttackDamageModifier`) and the speed as
/// `Item.BASE_ATTACK_SPEED_ID` (`GearHelper.onAddAttackSpeedModifier`), the
/// ids the vanilla sword template already carries.
pub fn attack_attribute_rows(
    template: &[Value],
    attack_damage: f32,
    attack_speed: f32,
) -> Vec<Value> {
    let speed_amount = f64::from(attack_speed) - f64::from(BASE_ATTACK_SPEED);
    let writes = [
        (
            "minecraft:attack_damage",
            "minecraft:base_attack_damage",
            f64::from(attack_damage),
        ),
        (
            "minecraft:attack_speed",
            "minecraft:base_attack_speed",
            speed_amount,
        ),
    ];
    let mut rows = template.to_vec();
    for (kind, id, amount) in writes {
        match rows.iter().position(|row| is_attribute_row(row, kind, id)) {
            Some(index) => {
                let Value::Compound(fields) = &mut rows[index] else {
                    continue;
                };
                match fields.iter_mut().find(|(key, _)| key.as_str() == "amount") {
                    Some((_, value)) => *value = Value::Double(amount),
                    None => fields.push(("amount".to_owned(), Value::Double(amount))),
                }
            }
            None => rows.push(Value::Compound(vec![
                ("type".to_owned(), Value::Str(kind.to_owned())),
                ("id".to_owned(), Value::Str(id.to_owned())),
                ("amount".to_owned(), Value::Double(amount)),
                ("operation".to_owned(), Value::Str("add_value".to_owned())),
                ("slot".to_owned(), Value::Str("mainhand".to_owned())),
            ])),
        }
    }
    rows
}

/// The player's base attack speed (`Attributes.ATTACK_SPEED` base value).
pub const BASE_ATTACK_SPEED: f32 = 4.0;

/// Whether `row` is the attribute-modifier compound for `kind`/`id`.
fn is_attribute_row(row: &Value, kind: &str, id: &str) -> bool {
    let Value::Compound(fields) = row else {
        return false;
    };
    fields
        .iter()
        .any(|(key, value)| match (key.as_str(), value) {
            ("type", Value::Str(type_)) => type_.as_str() == kind,
            ("id", Value::Str(id_)) => id_.as_str() == id,
            _ => false,
        })
}

/// The vanilla component patch assembly writes on the stack: the folded
/// durability as `minecraft:max_damage`, the folded enchantment value as
/// `minecraft:enchantable`, and the per-family entries below.
pub fn tool_patch(record: &GearRecord) -> Vec<(String, Value)> {
    let mut patch = vanilla_tool_patch(record);
    // Upstream `GearItem.construct` writes every folded property's vanilla
    // component (`setGearDataComponentsFromProperties`), and
    // `GearProperties.ENCHANTMENT_VALUE.addDataComponents` sets
    // `DataComponents.ENCHANTABLE`. At this pin `Enchantments::enchantable_of`
    // reads a stack's `minecraft:enchantable` patch before the item default and
    // the enchanting menu's costs and selection go through it, so the assembled
    // value is the stack's. The arrow keeps its empty patch (0.2.22: no
    // damageable stack; its template carries no enchantable either).
    if record.gear_type != ARROW {
        let value = Value::Int(i64::from(record.stats.enchantment_value));
        patch.push((
            "minecraft:enchantable".to_owned(),
            Value::Compound(vec![("value".to_owned(), value)]),
        ));
    }
    patch
}

fn vanilla_tool_patch(record: &GearRecord) -> Vec<(String, Value)> {
    if record.gear_type == ELYTRA {
        // Upstream `GearElytraItem.buildAttributes` is not the armour
        // branch: it reads the folded generic `armor` property and, when it
        // is > 0, writes one row at slot `chest` with id
        // `minecraft:armor.chestplate` (ArmorType CHESTPLATE) — no toughness
        // row, no knockback/magic rows, and no `minecraft:tool`. Durability
        // rides `minecraft:max_damage` per stack like every gear; the
        // template's own `glider`/`equippable` components carry the flight.
        let rows = if record.stats.armor > 0.0 {
            vec![Value::Compound(vec![
                ("type".to_owned(), Value::Str("minecraft:armor".to_owned())),
                (
                    "id".to_owned(),
                    Value::Str("minecraft:armor.chestplate".to_owned()),
                ),
                (
                    "amount".to_owned(),
                    Value::Double(f64::from(record.stats.armor)),
                ),
                ("operation".to_owned(), Value::Str("add_value".to_owned())),
                ("slot".to_owned(), Value::Str("chest".to_owned())),
            ])]
        } else {
            Vec::new()
        };
        return vec![
            (
                "minecraft:max_damage".to_owned(),
                Value::Int(i64::from(record.stats.durability)),
            ),
            (
                "minecraft:attribute_modifiers".to_owned(),
                Value::List(rows),
            ),
        ];
    }
    if record.gear_type == HELMET
        || record.gear_type == CHESTPLATE
        || record.gear_type == LEGGINGS
        || record.gear_type == BOOTS
    {
        // Upstream `GearArmorItem` has no tool rules: worn stats ride the
        // `minecraft:attribute_modifiers` rows (slot `head`/`chest`/`legs`, ids
        // `minecraft:armor.helmet`/`minecraft:armor.chestplate`/
        // `minecraft:armor.leggings`/`minecraft:armor.boots` — the rows
        // vanilla's own armour templates write), and durability rides
        // `minecraft:max_damage` per stack like every gear. A
        // `minecraft:tool` patch would fabricate mining upstream armour
        // does not have.
        let (slot, row_id) = if record.gear_type == HELMET {
            ("head", "minecraft:armor.helmet")
        } else if record.gear_type == CHESTPLATE {
            ("chest", "minecraft:armor.chestplate")
        } else if record.gear_type == LEGGINGS {
            ("legs", "minecraft:armor.leggings")
        } else {
            ("feet", "minecraft:armor.boots")
        };
        let row = |kind: &str, amount: f32| {
            Value::Compound(vec![
                ("type".to_owned(), Value::Str(kind.to_owned())),
                ("id".to_owned(), Value::Str(row_id.to_owned())),
                ("amount".to_owned(), Value::Double(f64::from(amount))),
                ("operation".to_owned(), Value::Str("add_value".to_owned())),
                ("slot".to_owned(), Value::Str(slot.to_owned())),
            ])
        };
        return vec![
            (
                "minecraft:max_damage".to_owned(),
                Value::Int(i64::from(record.stats.durability)),
            ),
            (
                "minecraft:attribute_modifiers".to_owned(),
                Value::List(vec![
                    row("minecraft:armor", record.stats.armor),
                    row("minecraft:armor_toughness", record.stats.armor_toughness),
                ]),
            ),
        ];
    }
    if record.gear_type == ARROW {
        // `GearArrowItem extends ArrowItem`: no max damage, no tool rules,
        // no enchantable — the folded block lives only in the gear
        // component, and its durability drives the assembled stack count
        // ([`arrow_stack_count`]), never a damageable stack. The declared
        // `minecraft:arrow` template carries everything else.
        return Vec::new();
    }
    if record.gear_type == SWORD
        || record.gear_type == DAGGER
        || record.gear_type == BOW
        || record.gear_type == CROSSBOW
        || record.gear_type == SHIELD
        || record.gear_type == FISHING_ROD
        || record.gear_type == TRIDENT
    {
        return vec![(
            "minecraft:max_damage".to_owned(),
            Value::Int(i64::from(record.stats.durability)),
        )];
    }
    if record.gear_type == SHEARS {
        // `GearShearsItem.createToolProperties`: the vanilla shears
        // rules at 15/15/5/2 scaled by harvest/6 (the raw speed is
        // clamped to >= 0.1 first upstream), default mining speed 1.0
        // unscaled, wear 1. `overrideSpeed` rules carry no
        // correct_for_drops field upstream, so none is written here;
        // only the cobweb rule mines-and-drops.
        let raw = record.stats.harvest_speed;
        let adjusted = if raw.is_finite() && raw >= 0.1 {
            raw / 6.0
        } else {
            0.1 / 6.0
        };
        let rule = |blocks: &str, correct: Option<i64>, base_speed: f32| {
            let mut pairs = vec![("blocks".to_owned(), Value::Str(blocks.to_owned()))];
            if let Some(correct) = correct {
                pairs.push(("correct_for_drops".to_owned(), Value::Int(correct)));
            }
            pairs.push((
                "speed".to_owned(),
                Value::Double(f64::from(base_speed * adjusted)),
            ));
            Value::Compound(pairs)
        };
        let rules = vec![
            rule("minecraft:cobweb", Some(1), 15.0),
            rule("#minecraft:shears_extreme_breaking_speed", None, 15.0),
            rule("#minecraft:shears_major_breaking_speed", None, 5.0),
            rule("#minecraft:shears_minor_breaking_speed", None, 2.0),
        ];
        return vec![
            (
                "minecraft:max_damage".to_owned(),
                Value::Int(i64::from(record.stats.durability)),
            ),
            (
                "minecraft:tool".to_owned(),
                Value::Compound(vec![
                    ("rules".to_owned(), Value::List(rules)),
                    ("default_mining_speed".to_owned(), Value::Double(1.0)),
                    ("damage_per_block".to_owned(), Value::Int(1)),
                ]),
            ),
        ];
    }
    let mineable_tag = match record.gear_type.as_str() {
        AXE => "#minecraft:mineable/axe",
        SHOVEL | EXCAVATOR => "#minecraft:mineable/shovel",
        HOE => "#minecraft:mineable/hoe",
        SICKLE => "#silentgear:mineable/sickle",
        _ => "#minecraft:mineable/pickaxe",
    };
    let mut rules = Vec::with_capacity(2);
    if let Some(tag) = incorrect_tag(record.stats.harvest_tier) {
        rules.push(Value::Compound(vec![
            ("blocks".to_owned(), Value::Str(tag.to_owned())),
            ("correct_for_drops".to_owned(), Value::Int(0)),
        ]));
    }
    rules.push(Value::Compound(vec![
        ("blocks".to_owned(), Value::Str(mineable_tag.to_owned())),
        ("correct_for_drops".to_owned(), Value::Int(1)),
        (
            "speed".to_owned(),
            Value::Double(f64::from(ITEM_STATS.harvest_speed)),
        ),
    ]));
    vec![
        (
            "minecraft:max_damage".to_owned(),
            Value::Int(i64::from(record.stats.durability)),
        ),
        (
            "minecraft:tool".to_owned(),
            Value::Compound(vec![
                ("rules".to_owned(), Value::List(rules)),
                ("damage_per_block".to_owned(), Value::Int(1)),
            ]),
        ),
    ]
}

// ---------------------------------------------------------------------------
// The crafting-station recipe types (gap 4): `silentgear:gear_crafting` and
// `silentgear:compound_part`.
//
// The jar has no station block of its own: both are *crafting* recipe types
// used at a vanilla crafting table (`data/silentgear/recipe/gear/*.json`,
// `"type": "silentgear:gear_crafting"` / `"silentgear:compound_part"`). The
// pin's `CraftingRecipeKind` lets a mod register its own crafting serializer,
// so this model is the pure half: decode the jar's JSON, match the grid, fold
// the compound part and assemble the gear. The glue in `lib.rs` owns the item
// keys and the components.
// ---------------------------------------------------------------------------

/// A minimal JSON value: enough for the jar's recipe files (objects, arrays,
/// strings, numbers, booleans, null). The runtime has no JSON dependency, and
/// the crafting serializer receives the recipe file as text.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    /// The `null` literal.
    Null,
    /// The `true` literal.
    True,
    /// The `false` literal.
    False,
    /// A number (the recipe files use integers only).
    Number(f64),
    /// A string.
    Str(String),
    /// An array.
    Array(Vec<Json>),
    /// An object, keys in file order.
    Object(Vec<(String, Json)>),
}

impl Json {
    /// The value of an object key.
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(pairs) => pairs
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    /// The value as a string.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(text) => Some(text),
            _ => None,
        }
    }

    /// The value as an array.
    pub fn as_array(&self) -> Option<&[Json]> {
        match self {
            Json::Array(items) => Some(items),
            _ => None,
        }
    }

    /// The value as a non-negative whole number.
    pub fn as_u32(&self) -> Option<u32> {
        match self {
            Json::Number(number)
                if *number >= 0.0 && number.fract() == 0.0 && *number <= f64::from(u32::MAX) =>
            {
                Some(*number as u32)
            }
            _ => None,
        }
    }
}

/// Parses one JSON document; `None` on any syntax error or trailing text.
pub fn parse_json(text: &str) -> Option<Json> {
    let mut parser = JsonParser {
        bytes: text.as_bytes(),
        at: 0,
    };
    let value = parser.value()?;
    parser.whitespace();
    (parser.at == parser.bytes.len()).then_some(value)
}

/// The byte cursor behind [`parse_json`].
struct JsonParser<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl JsonParser<'_> {
    fn whitespace(&mut self) {
        while matches!(
            self.bytes.get(self.at).copied(),
            Some(b' ' | b'\t' | b'\n' | b'\r')
        ) {
            self.at += 1;
        }
    }

    fn eat(&mut self, byte: u8) -> bool {
        self.whitespace();
        if self.bytes.get(self.at).copied() == Some(byte) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn value(&mut self) -> Option<Json> {
        self.whitespace();
        match self.bytes.get(self.at).copied()? {
            b'{' => self.object(),
            b'[' => self.array(),
            b'"' => self.string().map(Json::Str),
            b't' => self.literal("true", Json::True),
            b'f' => self.literal("false", Json::False),
            b'n' => self.literal("null", Json::Null),
            b'-' | b'0'..=b'9' => self.number(),
            _ => None,
        }
    }

    fn literal(&mut self, word: &str, value: Json) -> Option<Json> {
        if self.bytes[self.at..].starts_with(word.as_bytes()) {
            self.at += word.len();
            Some(value)
        } else {
            None
        }
    }

    fn number(&mut self) -> Option<Json> {
        let start = self.at;
        while matches!(
            self.bytes.get(self.at).copied(),
            Some(b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-')
        ) {
            self.at += 1;
        }
        std::str::from_utf8(&self.bytes[start..self.at])
            .ok()?
            .parse()
            .ok()
            .map(Json::Number)
    }

    fn string(&mut self) -> Option<String> {
        if !self.eat(b'"') {
            return None;
        }
        let mut out = String::new();
        loop {
            match self.bytes.get(self.at).copied()? {
                b'"' => {
                    self.at += 1;
                    return Some(out);
                }
                b'\\' => {
                    self.at += 1;
                    match self.bytes.get(self.at).copied()? {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b't' => out.push('\t'),
                        b'r' => out.push('\r'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'u' => {
                            let hex =
                                std::str::from_utf8(self.bytes.get(self.at + 1..self.at + 5)?)
                                    .ok()?;
                            out.push(char::from_u32(u32::from_str_radix(hex, 16).ok()?)?);
                            self.at += 4;
                        }
                        _ => return None,
                    }
                    self.at += 1;
                }
                byte if byte < 0x80 => {
                    out.push(byte as char);
                    self.at += 1;
                }
                byte => {
                    let len = if byte & 0xE0 == 0xC0 {
                        2
                    } else if byte & 0xF0 == 0xE0 {
                        3
                    } else {
                        4
                    };
                    out.push_str(
                        std::str::from_utf8(self.bytes.get(self.at..self.at + len)?).ok()?,
                    );
                    self.at += len;
                }
            }
        }
    }

    fn array(&mut self) -> Option<Json> {
        if !self.eat(b'[') {
            return None;
        }
        let mut items = Vec::new();
        if self.eat(b']') {
            return Some(Json::Array(items));
        }
        loop {
            items.push(self.value()?);
            if self.eat(b']') {
                return Some(Json::Array(items));
            }
            if !self.eat(b',') {
                return None;
            }
        }
    }

    fn object(&mut self) -> Option<Json> {
        if !self.eat(b'{') {
            return None;
        }
        let mut pairs = Vec::new();
        if self.eat(b'}') {
            return Some(Json::Object(pairs));
        }
        loop {
            self.whitespace();
            let key = self.string()?;
            if !self.eat(b':') {
                return None;
            }
            pairs.push((key, self.value()?));
            if self.eat(b'}') {
                return Some(Json::Object(pairs));
            }
            if !self.eat(b',') {
                return None;
            }
        }
    }
}

/// The two jar crafting recipe kinds this slice reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StationKind {
    /// `silentgear:gear_crafting`: parts in, one gear out.
    GearCrafting,
    /// `silentgear:compound_part`: blueprint + materials in, one part out.
    CompoundPart,
}

impl StationKind {
    /// The kind a recipe file's `type` names, if it is one of these.
    pub fn from_type(id: &str) -> Option<StationKind> {
        match id {
            "silentgear:gear_crafting" => Some(StationKind::GearCrafting),
            "silentgear:compound_part" => Some(StationKind::CompoundPart),
            _ => None,
        }
    }
}

/// One ingredient of a station recipe, as the jar writes it.
#[derive(Clone, Debug, PartialEq)]
pub enum StationIngredient {
    /// `{"item": "<id>"}`: one exact item.
    Item(String),
    /// `{"type": "silentgear:part_type", "part_type": "<id>"}`: any part of that type.
    PartType(String),
    /// `{"type": "silentgear:blueprint", "gear_type": …, "part_type": …}`: a blueprint.
    Blueprint {
        /// The gear the blueprint makes (`silentgear:pickaxe`).
        gear_type: String,
        /// The part type the blueprint is for (`silentgear:main`).
        part_type: String,
    },
    /// `{"type": "silentgear:material", …}`: a material item.
    Material {
        /// The gear the material is for.
        gear_type: String,
        /// The part type the material is for.
        part_type: String,
    },
}

/// A decoded `gear_crafting` / `compound_part` recipe.
#[derive(Clone, Debug, PartialEq)]
pub struct StationRecipe {
    /// Which jar recipe type this file is.
    pub kind: StationKind,
    /// The ingredients, in file order.
    pub ingredients: Vec<StationIngredient>,
    /// The result item id.
    pub result: String,
    /// The result count.
    pub count: u32,
}

fn string_field(value: &Json, key: &str) -> Result<String, String> {
    value
        .get(key)
        .and_then(Json::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("a station ingredient has no {key}"))
}

fn decode_ingredient(value: &Json) -> Result<StationIngredient, String> {
    if let Some(item) = value.get("item").and_then(Json::as_str) {
        return Ok(StationIngredient::Item(item.to_owned()));
    }
    let kind = value
        .get("type")
        .and_then(Json::as_str)
        .ok_or_else(|| "a station ingredient names neither an item nor a type".to_owned())?;
    match kind {
        "silentgear:part_type" => Ok(StationIngredient::PartType(string_field(
            value,
            "part_type",
        )?)),
        "silentgear:blueprint" => Ok(StationIngredient::Blueprint {
            gear_type: string_field(value, "gear_type")?,
            part_type: string_field(value, "part_type")?,
        }),
        "silentgear:material" => Ok(StationIngredient::Material {
            gear_type: string_field(value, "gear_type")?,
            part_type: string_field(value, "part_type")?,
        }),
        other => Err(format!("unsupported station ingredient type {other}")),
    }
}

/// Decodes one `gear_crafting` / `compound_part` recipe file (its `type`
/// field already consumed by the caller or still present: it is ignored).
pub fn decode_station_recipe(kind: StationKind, json: &str) -> Result<StationRecipe, String> {
    let value = parse_json(json).ok_or_else(|| "the station recipe is not JSON".to_owned())?;
    let ingredients = value
        .get("ingredients")
        .and_then(Json::as_array)
        .ok_or_else(|| "the station recipe has no ingredients list".to_owned())?
        .iter()
        .map(decode_ingredient)
        .collect::<Result<Vec<_>, _>>()?;
    if ingredients.is_empty() {
        return Err("the station recipe has an empty ingredients list".to_owned());
    }
    let result = value
        .get("result")
        .ok_or_else(|| "the station recipe has no result".to_owned())?;
    let id = result
        .get("id")
        .and_then(Json::as_str)
        .ok_or_else(|| "the station recipe's result has no id".to_owned())?
        .to_owned();
    let count = match result.get("count") {
        Some(count) => count
            .as_u32()
            .ok_or_else(|| "the station recipe's result count is not a whole number".to_owned())?,
        None => 1,
    };
    if !(1..=99).contains(&count) {
        return Err("the station recipe's result count is outside 1..=99".to_owned());
    }
    Ok(StationRecipe {
        kind,
        ingredients,
        result: id,
        count,
    })
}

/// What a crafted part carries in its `silentgear:part` component: the part
/// type, the materials it folded and the folded numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct PartData {
    /// The part type (`silentgear:main`).
    pub part_type: String,
    /// The material ids folded into it (`silentgear:iron`), in grid order.
    pub materials: Vec<String>,
    /// The folded durability.
    pub durability: u32,
    /// The folded harvest speed.
    pub harvest_speed: f32,
    /// The folded enchantment value.
    pub enchantment_value: u32,
    /// The highest folded harvest tier.
    pub harvest_tier: HarvestTier,
}

impl PartData {
    /// The part data's flat component pairs.
    pub fn encode(&self) -> Vec<(String, Value)> {
        vec![
            ("part_type".to_owned(), Value::Str(self.part_type.clone())),
            (
                "materials".to_owned(),
                Value::List(self.materials.iter().cloned().map(Value::Str).collect()),
            ),
            (
                "durability".to_owned(),
                Value::Int(i64::from(self.durability)),
            ),
            (
                "harvest_speed".to_owned(),
                Value::Double(f64::from(self.harvest_speed)),
            ),
            (
                "enchantment_value".to_owned(),
                Value::Int(i64::from(self.enchantment_value)),
            ),
            (
                "harvest_tier".to_owned(),
                Value::Str(self.harvest_tier.name().to_owned()),
            ),
        ]
    }

    /// Reads part data back from its flat component pairs.
    pub fn decode(fields: &[(String, Value)]) -> Result<PartData, DecodeError> {
        let field = |key: &str| {
            fields
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value)
        };
        let part_type = field("part_type")
            .ok_or(DecodeError::Missing("part_type"))?
            .as_str()
            .ok_or(DecodeError::WrongKind("part_type"))?
            .to_owned();
        let Value::List(entries) = field("materials").ok_or(DecodeError::Missing("materials"))?
        else {
            return Err(DecodeError::WrongKind("materials"));
        };
        let materials = entries
            .iter()
            .map(|entry| {
                entry
                    .as_str()
                    .map(str::to_owned)
                    .ok_or(DecodeError::WrongKind("materials"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        if materials.is_empty() {
            return Err(DecodeError::Missing("materials"));
        }
        let durability = field("durability")
            .ok_or(DecodeError::Missing("durability"))?
            .as_int()
            .and_then(|value| u32::try_from(value).ok())
            .ok_or(DecodeError::WrongKind("durability"))?;
        let harvest_speed = field("harvest_speed")
            .ok_or(DecodeError::Missing("harvest_speed"))?
            .as_double()
            .ok_or(DecodeError::WrongKind("harvest_speed"))? as f32;
        let enchantment_value = field("enchantment_value")
            .ok_or(DecodeError::Missing("enchantment_value"))?
            .as_int()
            .and_then(|value| u32::try_from(value).ok())
            .ok_or(DecodeError::WrongKind("enchantment_value"))?;
        let harvest_tier = field("harvest_tier")
            .ok_or(DecodeError::Missing("harvest_tier"))?
            .as_str()
            .and_then(HarvestTier::from_name)
            .ok_or(DecodeError::WrongKind("harvest_tier"))?;
        Ok(PartData {
            part_type,
            materials,
            durability,
            harvest_speed,
            enchantment_value,
            harvest_tier,
        })
    }
}

/// One grid cell as a station recipe sees it: the item id and the part data
/// that item carries, if any.
#[derive(Clone, Debug, PartialEq)]
pub struct GridItem {
    /// The item id (`silentgear:pickaxe_head`).
    pub item: String,
    /// The `silentgear:part` component's data.
    pub part: Option<PartData>,
}

impl GridItem {
    /// A cell with an item id and optional part data.
    pub fn new(item: &str, part: Option<PartData>) -> GridItem {
        GridItem {
            item: item.to_owned(),
            part,
        }
    }

    /// The part type the cell is, from its component or its item id.
    pub fn part_type(&self) -> Option<String> {
        self.part
            .as_ref()
            .map(|part| part.part_type.clone())
            .or_else(|| item_part_type(&self.item).map(str::to_owned))
    }

    /// The materials the cell carries.
    pub fn materials(&self) -> Vec<String> {
        self.part
            .as_ref()
            .map(|part| part.materials.clone())
            .unwrap_or_default()
    }
}

/// The part type a carried part item is, by its id, when no
/// `silentgear:part` component says otherwise. Only the ids this port carries
/// are named; a component is authoritative.
pub fn item_part_type(item: &str) -> Option<&'static str> {
    match item {
        "silentgear:rod" => Some("silentgear:rod"),
        "silentgear:cord" => Some("silentgear:cord"),
        "silentgear:fletching" => Some("silentgear:fletching"),
        "silentgear:lining" => Some("silentgear:lining"),
        "silentgear:binding" => Some("silentgear:binding"),
        _ if item.starts_with("silentgear:")
            && (item.ends_with("_head")
                || item.ends_with("_blade")
                || item.ends_with("_plates")
                || item.ends_with("_prongs")
                || item.ends_with("_limbs")
                || item.ends_with("_wings")
                || item.ends_with("_reel_and_hook")
                || item.ends_with("_plate")) =>
        {
            Some("silentgear:main")
        }
        _ => None,
    }
}

/// The gear a blueprint item makes, from its id: `silentgear:pickaxe_blueprint`
/// -> `silentgear:pickaxe` (the jar registers one blueprint item per gear).
pub fn blueprint_gear_type(item: &str) -> Option<String> {
    let path = item
        .strip_prefix("silentgear:")?
        .strip_suffix("_blueprint")?;
    (!path.is_empty()).then(|| format!("silentgear:{path}"))
}

/// The material a vanilla item stands for: the jar's `crafting.ingredient`
/// per material, mapped to the items those tags hold. 26.3 carries no `c:`
/// tags, so tag membership is spelled here: `c:ingots/iron` -> iron ingot,
/// `c:ingots/gold` -> gold ingot, `c:gems/diamond` -> diamond,
/// `c:cobblestones` -> cobblestone, `minecraft:planks` -> any planks,
/// `minecraft:flint` -> flint.
pub fn material_source(item: &str) -> Option<&'static str> {
    match item {
        "minecraft:iron_ingot" => Some("iron"),
        "minecraft:gold_ingot" => Some("gold"),
        "minecraft:diamond" => Some("diamond"),
        "minecraft:flint" => Some("flint"),
        "minecraft:cobblestone" => Some("stone"),
        _ if item.ends_with("_planks") => Some("wood"),
        _ => None,
    }
}

/// Whether one ingredient accepts one grid cell.
pub fn ingredient_matches(ingredient: &StationIngredient, item: &GridItem) -> bool {
    match ingredient {
        StationIngredient::Item(id) => &item.item == id,
        StationIngredient::PartType(part) => item.part_type().as_deref() == Some(part.as_str()),
        StationIngredient::Blueprint { gear_type, .. } => {
            blueprint_gear_type(&item.item).as_deref() == Some(gear_type.as_str())
        }
        StationIngredient::Material { .. } => material_source(&item.item).is_some(),
    }
}

/// Assigns every non-empty grid cell to exactly one ingredient. Returns the
/// cell index of each ingredient (in file order), or None when the grid is not
/// exactly the recipe's multiset.
pub fn match_recipe(recipe: &StationRecipe, grid: &[Option<GridItem>]) -> Option<Vec<usize>> {
    let filled: Vec<usize> = grid
        .iter()
        .enumerate()
        .filter(|(_, cell)| cell.is_some())
        .map(|(index, _)| index)
        .collect();
    if filled.len() != recipe.ingredients.len() {
        return None;
    }
    let mut used = vec![false; recipe.ingredients.len()];
    let mut assignment = vec![usize::MAX; recipe.ingredients.len()];
    fn walk(
        ingredients: &[StationIngredient],
        grid: &[Option<GridItem>],
        filled: &[usize],
        at: usize,
        used: &mut [bool],
        assignment: &mut [usize],
    ) -> bool {
        if at == filled.len() {
            return true;
        }
        let cell = filled[at];
        let Some(item) = grid[cell].as_ref() else {
            return false;
        };
        for (index, ingredient) in ingredients.iter().enumerate() {
            if used[index] || !ingredient_matches(ingredient, item) {
                continue;
            }
            used[index] = true;
            assignment[index] = cell;
            if walk(ingredients, grid, filled, at + 1, used, assignment) {
                return true;
            }
            used[index] = false;
        }
        false
    }
    walk(
        &recipe.ingredients,
        grid,
        &filled,
        0,
        &mut used,
        &mut assignment,
    )
    .then_some(assignment)
}

fn part_stats_of(material: &Material, part: PartType) -> PartStats {
    match part {
        PartType::Main => material.main,
        PartType::Rod => material.rod,
        PartType::Lining => material.lining,
        PartType::Binding => material.binding,
        PartType::Cord => material.cord,
        PartType::Fletching => material.fletching,
    }
}

fn trim_stat(value: f32) -> f32 {
    (value * 10_000.0).round() / 10_000.0
}

/// Folds the materials of a compound part into the part's data, exactly as
/// `NumberProperty.compute` folds a gear's properties: every material's
/// modifiers for the part type enter one fold per property.
pub fn fold_part(materials: &[String], part_type: &str) -> Option<PartData> {
    let part = PartType::from_id(part_type)?;
    let table: Vec<Material> = materials
        .iter()
        .map(|id| {
            let short = id.strip_prefix("silentgear:").unwrap_or(id.as_str());
            material(short).ok_or_else(|| format!("unknown material {id}"))
        })
        .collect::<Result<_, _>>()
        .ok()?;
    let modifiers = |property: Property| {
        table
            .iter()
            .flat_map(|material| part_stats_of(material, part).modifiers(property))
            .collect::<Vec<_>>()
    };
    let durability = trim_stat(fold(0.0, &modifiers(Property::Durability)));
    let harvest_speed = trim_stat(fold(0.0, &modifiers(Property::HarvestSpeed)));
    let enchantment_value = trim_stat(fold(0.0, &modifiers(Property::EnchantmentValue)));
    let harvest_tier = table
        .iter()
        .filter_map(|material| part_stats_of(material, part).harvest_tier)
        .max()
        .unwrap_or(HarvestTier::Zero);
    Some(PartData {
        part_type: part_type.to_owned(),
        materials: materials.to_vec(),
        durability: durability.round() as u32,
        harvest_speed,
        enchantment_value: enchantment_value.round() as u32,
        harvest_tier,
    })
}

/// Crafts a compound part from a matched grid: the blueprint fixes the part
/// type and every material cell folds into the result.
pub fn compound_part(recipe: &StationRecipe, grid: &[Option<GridItem>]) -> Option<PartData> {
    if recipe.kind != StationKind::CompoundPart {
        return None;
    }
    let assignment = match_recipe(recipe, grid)?;
    let mut materials: Vec<String> = Vec::new();
    let mut part_type: Option<String> = None;
    for (ingredient, &cell) in recipe.ingredients.iter().zip(&assignment) {
        let item = grid.get(cell)?.as_ref()?;
        match ingredient {
            StationIngredient::Blueprint {
                part_type: blueprint_part,
                ..
            } => part_type = Some(blueprint_part.clone()),
            StationIngredient::Material { .. } => {
                let carried = item.materials();
                if carried.is_empty() {
                    let source = material_source(&item.item)?;
                    materials.push(format!("silentgear:{source}"));
                } else {
                    materials.extend(carried);
                }
            }
            _ => {}
        }
    }
    let part_type = part_type?;
    fold_part(&materials, &part_type)
}

/// The PartStats a crafted part stands for when it is folded into a gear. A
/// folded zero contributes nothing (the jar writes no property key rather than
/// a zero average for it), so only non-zero values become modifiers.
fn part_stats(part: &PartData) -> PartStats {
    let average = |value: f32| (value != 0.0).then(|| Modifier::average(value));
    PartStats {
        durability: average(part.durability as f32),
        harvest_speed: average(part.harvest_speed),
        enchantment_value: average(part.enchantment_value as f32),
        harvest_tier: Some(part.harvest_tier),
        ..PartStats::DEFAULT
    }
}

/// The Material a crafted part contributes to the gear fold. A part made of
/// one material (every proven station leg is uniform) stands for that
/// material's own section, so its operations survive the round trip - the
/// string cord's draw MULTIPLY_BASE included, which a folded average would
/// lose. A part with no material list, or a genuinely mixed one, keeps the
/// folded readback as one average (the existing approximation; no mixed leg
/// is proven).
fn part_material(part: &PartData) -> Material {
    let mut synthetic = Material {
        id: "compound",
        main: PartStats::DEFAULT,
        rod: PartStats::DEFAULT,
        lining: PartStats::DEFAULT,
        binding: PartStats::DEFAULT,
        cord: PartStats::DEFAULT,
        fletching: PartStats::DEFAULT,
    };
    let Some(kind) = PartType::from_id(&part.part_type) else {
        return synthetic;
    };
    let uniform = part
        .materials
        .first()
        .filter(|first| part.materials.iter().all(|other| other == *first));
    let stats = uniform
        .and_then(|id| material(id.strip_prefix("silentgear:").unwrap_or(id)))
        .map(|source| match kind {
            PartType::Main => source.main,
            PartType::Rod => source.rod,
            PartType::Lining => source.lining,
            PartType::Binding => source.binding,
            PartType::Cord => source.cord,
            PartType::Fletching => source.fletching,
        })
        .unwrap_or_else(|| part_stats(part));
    // The part type decides which slot the stats stand for, exactly as a real
    // material file has a section per part type.
    match kind {
        PartType::Main => synthetic.main = stats,
        PartType::Rod => synthetic.rod = stats,
        PartType::Lining => synthetic.lining = stats,
        PartType::Binding => synthetic.binding = stats,
        PartType::Cord => synthetic.cord = stats,
        PartType::Fletching => synthetic.fletching = stats,
    }
    synthetic
}

/// A bare part item's data when the stack carries no `silentgear:part`
/// component: the rod item is the jar's wood rod, the cord item the jar's
/// string cord and the lining item the jar's leather lining (the only
/// materials this port carries for those part types); any other bare part
/// contributes no material (its part type alone).
fn bare_part(kind: PartType) -> PartData {
    PartData {
        part_type: kind.id().to_owned(),
        materials: match kind {
            PartType::Rod => vec!["silentgear:wood".to_owned()],
            PartType::Cord => vec!["silentgear:string".to_owned()],
            PartType::Lining => vec!["silentgear:leather".to_owned()],
            _ => Vec::new(),
        },
        durability: 0,
        harvest_speed: 0.0,
        enchantment_value: 0,
        harvest_tier: HarvestTier::Zero,
    }
}

/// The gear a set of parts builds, through the same fold the
/// `/silentgear assemble` command uses: every gear type this port supports
/// reads its own assembly (a sword its blade fold, a helmet its armour fold,
/// a bow its ranged fold), so a station recipe and the command build the same
/// record. `parts` carries one material per part type in the grid (main, rod,
/// lining, binding, cord, fletching); a part a fold needs but the grid lacks
/// is [`AssembleError::MissingPart`].
pub fn assemble_for_gear(
    gear_type: &str,
    parts: &[(PartType, Material)],
) -> Result<GearStats, AssembleError> {
    let part = |kind: PartType| {
        parts
            .iter()
            .find(|(other, _)| *other == kind)
            .map(|(_, material)| *material)
            .ok_or(AssembleError::MissingPart(kind))
    };
    let main = part(PartType::Main)?;
    match gear_type {
        HELMET => assemble_helmet(&main, &part(PartType::Lining)?),
        CHESTPLATE => assemble_chestplate(&main, &part(PartType::Lining)?),
        LEGGINGS => assemble_leggings(&main, &part(PartType::Lining)?),
        BOOTS => assemble_boots(&main, &part(PartType::Lining)?),
        ELYTRA => assemble_elytra(&main, &part(PartType::Binding)?),
        HAMMER => assemble_hammer(&main, &part(PartType::Rod)?),
        EXCAVATOR => assemble_excavator(&main, &part(PartType::Rod)?),
        SICKLE => assemble_sickle(&main, &part(PartType::Rod)?),
        SHEARS => assemble_shears(&main, &part(PartType::Rod)?),
        BOW => assemble_bow(&main, &part(PartType::Rod)?, &part(PartType::Cord)?),
        CROSSBOW => assemble_crossbow(&main, &part(PartType::Rod)?, &part(PartType::Cord)?),
        SHIELD => assemble_shield(&main, &part(PartType::Rod)?),
        FISHING_ROD => assemble_fishing_rod(&main, &part(PartType::Rod)?, &part(PartType::Cord)?),
        TRIDENT => assemble_trident(&main, &part(PartType::Rod)?),
        ARROW => assemble_arrow(&main, &part(PartType::Rod)?, &part(PartType::Fletching)?),
        SWORD => assemble_sword(parts),
        DAGGER => assemble_dagger(parts),
        _ => assemble_harvest_tool(parts, gear_type),
    }
}

/// Assembles a gear from a matched `gear_crafting` grid through
/// [`assemble_for_gear`]: the grid's main part (a crafted head, blade, plates
/// or limbs carrying its folded `silentgear:part`) and its second/third parts
/// (rod, lining, binding, cord, fletching) build the same record the command
/// does, for every gear type this port supports.
pub fn station_gear(recipe: &StationRecipe, grid: &[Option<GridItem>]) -> Option<GearRecord> {
    if recipe.kind != StationKind::GearCrafting {
        return None;
    }
    let assignment = match_recipe(recipe, grid)?;
    let mut fold_parts: Vec<(PartType, Material)> = Vec::new();
    let mut record_parts: Vec<(PartType, String)> = Vec::new();
    for &cell in &assignment {
        let item = grid.get(cell)?.as_ref()?;
        let Some(kind) = item.part_type().as_deref().and_then(PartType::from_id) else {
            continue;
        };
        let data = item.part.clone().unwrap_or_else(|| bare_part(kind));
        record_parts.push((kind, data.materials.first().cloned().unwrap_or_default()));
        fold_parts.push((kind, part_material(&data)));
    }
    let stats = assemble_for_gear(&recipe.result, &fold_parts).ok()?;
    let record = GearRecord {
        gear_type: recipe.result.clone(),
        parts: record_parts,
        stats,
    };
    supported(&record).ok()?;
    Some(record)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(head: &str, rod: &str) -> Vec<(PartType, Material)> {
        vec![
            (PartType::Main, material(head).expect("head material")),
            (PartType::Rod, material(rod).expect("rod material")),
        ]
    }

    #[test]
    fn weighted_average_uses_upstream_weights() {
        let folded = fold(0.0, &[Modifier::average(2.0), Modifier::average(8.0)]);
        assert!(
            (folded - 6.125).abs() < 1e-4,
            "weighted average was {folded}"
        );
    }

    #[test]
    fn operations_fold_in_upstream_order() {
        let folded = fold(
            0.0,
            &[
                Modifier::average(10.0),
                Modifier::new(0.5, Operation::MultiplyBase),
                Modifier::new(0.2, Operation::MultiplyTotal),
                Modifier::new(2.0, Operation::Add),
                Modifier::new(30.0, Operation::Max),
            ],
        );
        // base 0 -> avg 10 -> max 30 -> +0.5*30 = 45 -> *1.2 = 54 -> +2 = 56
        assert!((folded - 56.0).abs() < 1e-4, "fold was {folded}");
    }

    #[test]
    fn a_fold_never_goes_negative() {
        assert_eq!(fold(0.0, &[Modifier::new(-50.0, Operation::Add)]), 0.0);
    }

    #[test]
    fn an_iron_head_and_a_wood_rod_make_the_iron_pickaxe() {
        let stats = assemble(&parts("iron", "wood")).expect("iron is buildable");
        assert_eq!(stats.durability, 250);
        assert!((stats.harvest_speed - 6.0).abs() < 1e-4);
        assert_eq!(stats.enchantment_value, 14);
        assert_eq!(stats.harvest_tier, HarvestTier::Iron);
        assert_eq!(stats, ITEM_STATS);
    }

    #[test]
    fn a_diamond_head_follows_the_jar_numbers() {
        let stats = assemble(&parts("diamond", "wood")).expect("diamond is a material");
        assert_eq!(stats.durability, 1561);
        assert!((stats.harvest_speed - 8.0).abs() < 1e-4);
        assert_eq!(stats.enchantment_value, 10);
        assert_eq!(stats.harvest_tier, HarvestTier::Diamond);
    }

    #[test]
    fn a_diamond_rod_multiplies_the_harvest_speed() {
        let stats = assemble(&parts("iron", "diamond")).expect("diamond rod");
        assert!((stats.harvest_speed - 7.2).abs() < 1e-4, "{stats:?}");
    }

    #[test]
    fn a_gold_rod_adds_three_speed() {
        let stats = assemble(&parts("iron", "gold")).expect("gold rod");
        assert!((stats.harvest_speed - 9.0).abs() < 1e-4, "{stats:?}");
    }

    #[test]
    fn a_missing_rod_is_refused() {
        let only_head = [(PartType::Main, material("iron").expect("iron"))];
        assert_eq!(
            assemble(&only_head),
            Err(AssembleError::MissingPart(PartType::Rod))
        );
    }

    #[test]
    fn a_missing_head_is_refused() {
        let only_rod = [(PartType::Rod, material("wood").expect("wood"))];
        assert_eq!(
            assemble(&only_rod),
            Err(AssembleError::MissingPart(PartType::Main))
        );
    }

    #[test]
    fn a_repeated_part_is_refused() {
        let both_heads = [
            (PartType::Main, material("iron").expect("iron")),
            (PartType::Main, material("stone").expect("stone")),
            (PartType::Rod, material("wood").expect("wood")),
        ];
        assert_eq!(
            assemble(&both_heads),
            Err(AssembleError::DuplicatePart(PartType::Main))
        );
    }

    #[test]
    fn a_material_with_no_main_properties_is_refused() {
        let netherite = [(PartType::Main, material("netherite").expect("netherite"))];
        assert_eq!(
            assemble(&netherite),
            Err(AssembleError::NotGearMaterial("netherite".to_owned()))
        );
    }

    fn rule_field<'a>(rule: &'a Value, key: &str) -> Option<&'a Value> {
        match rule {
            Value::Compound(pairs) => pairs.iter().find(|(n, _)| n == key).map(|(_, v)| v),
            _ => None,
        }
    }

    fn record(head: &str, rod: &str) -> GearRecord {
        GearRecord {
            gear_type: PICKAXE.to_owned(),
            parts: vec![
                (PartType::Main, format!("silentgear:{head}")),
                (PartType::Rod, format!("silentgear:{rod}")),
            ],
            stats: assemble(&parts(head, rod)).expect("assembles"),
        }
    }

    /// The `value` of a `minecraft:enchantable` patch entry, if present.
    fn patch_enchantable(patch: &[(String, Value)]) -> Option<i64> {
        let value = patch
            .iter()
            .find(|(name, _)| name == "minecraft:enchantable")
            .map(|(_, value)| value)?;
        let Value::Compound(fields) = value else {
            return None;
        };
        fields
            .iter()
            .find_map(|(key, value)| match (key.as_str(), value) {
                ("value", Value::Int(n)) => Some(*n),
                _ => None,
            })
    }

    #[test]
    fn the_enchantable_patch_is_the_folded_value() {
        // Upstream `setGearDataComponentsFromProperties` writes
        // `DataComponents.ENCHANTABLE` from the folded `enchantment_value`
        // (FINDINGS.md); the pin reads a stack's component before the item
        // default (`Enchantments::enchantable_of`), so the assembled value is
        // what the table must see. Iron 14, diamond 10: the differential is 4.
        assert_eq!(
            patch_enchantable(&tool_patch(&record("iron", "wood"))),
            Some(14)
        );
        assert_eq!(
            patch_enchantable(&tool_patch(&record("diamond", "wood"))),
            Some(10)
        );
    }

    #[test]
    fn every_gear_patch_carries_its_enchantable() {
        // Armour (template 9) and the trident (template 1) take the same
        // folded value: the patch, not the declared template, is the
        // stack's answer.
        assert_eq!(
            patch_enchantable(&tool_patch(&helmet_record("diamond", "leather"))),
            Some(10)
        );
        assert_eq!(
            patch_enchantable(&tool_patch(&trident_record("diamond", "wood"))),
            Some(10)
        );
    }

    #[test]
    fn the_supported_guard_accepts_iron_and_diamond() {
        assert_eq!(supported(&record("iron", "wood")), Ok(()));
        // Per-stack speed (hook), correct-for-drops/max-damage/wear (vanilla
        // component patch) now drive every fold, so diamond is no longer refused.
        assert_eq!(supported(&record("diamond", "wood")), Ok(()));
        assert_eq!(supported(&record("gold", "wood")), Ok(()));
        assert_eq!(supported(&record("wood", "wood")), Ok(()));
    }

    #[test]
    fn a_shovel_record_is_supported_with_the_same_folds() {
        // The shovel gear type folds the same material `main` stats as the
        // pickaxe and axe (jar `silentgear_materials/*.json`): iron
        // 250/6/14/iron, diamond 1561/8/10/diamond, with a wood rod.
        let mut iron_shovel = record("iron", "wood");
        iron_shovel.gear_type = "silentgear:shovel".to_owned();
        assert_eq!(supported(&iron_shovel), Ok(()));
        assert_eq!(iron_shovel.stats, ITEM_STATS);

        let mut diamond_shovel = record("diamond", "wood");
        diamond_shovel.gear_type = "silentgear:shovel".to_owned();
        assert_eq!(supported(&diamond_shovel), Ok(()));
        assert_eq!(diamond_shovel.stats.durability, 1561);
        assert!((diamond_shovel.stats.harvest_speed - 8.0).abs() < 1e-4);
    }

    #[test]
    fn a_shovel_tool_patch_names_the_shovel_mineable_tag() {
        let mut diamond_shovel = record("diamond", "wood");
        diamond_shovel.gear_type = "silentgear:shovel".to_owned();
        let patch = tool_patch(&diamond_shovel);
        let find = |key: &str| {
            patch
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value)
        };
        assert_eq!(find("minecraft:max_damage"), Some(&Value::Int(1561)));

        let Some(Value::Compound(tool)) = find("minecraft:tool") else {
            panic!("the patch carries a minecraft:tool compound");
        };
        let field = |key: &str| tool.iter().find(|(name, _)| name == key).map(|(_, v)| v);
        assert_eq!(field("damage_per_block"), Some(&Value::Int(1)));

        let Some(Value::List(rules)) = field("rules") else {
            panic!("the tool compound carries rules");
        };
        assert_eq!(rules.len(), 2);
        // Tier gating first, then the shovel tag — vanilla's iron/diamond
        // shovel template shape in 26.3, at the item's patch speed 6.0 (the
        // break-speed hook owns the rescale to the gear's 8.0).
        assert_eq!(
            rule_field(&rules[0], "blocks"),
            Some(&Value::Str(
                "#minecraft:incorrect_for_diamond_tool".to_owned()
            ))
        );
        assert_eq!(
            rule_field(&rules[0], "correct_for_drops"),
            Some(&Value::Int(0))
        );
        assert_eq!(
            rule_field(&rules[1], "blocks"),
            Some(&Value::Str("#minecraft:mineable/shovel".to_owned()))
        );
        assert_eq!(
            rule_field(&rules[1], "correct_for_drops"),
            Some(&Value::Int(1))
        );
        assert_eq!(rule_field(&rules[1], "speed"), Some(&Value::Double(6.0)));
    }

    #[test]
    fn a_hoe_record_is_supported_with_the_same_folds() {
        // The hoe gear type folds the same material `main` stats as the
        // pickaxe, axe and shovel (jar `silentgear_materials/*.json`): iron
        // 250/6/14/iron, diamond 1561/8/10/diamond, with a wood rod.
        let mut iron_hoe = record("iron", "wood");
        iron_hoe.gear_type = "silentgear:hoe".to_owned();
        assert_eq!(supported(&iron_hoe), Ok(()));
        assert_eq!(iron_hoe.stats, ITEM_STATS);

        let mut diamond_hoe = record("diamond", "wood");
        diamond_hoe.gear_type = "silentgear:hoe".to_owned();
        assert_eq!(supported(&diamond_hoe), Ok(()));
        assert_eq!(diamond_hoe.stats.durability, 1561);
        assert!((diamond_hoe.stats.harvest_speed - 8.0).abs() < 1e-4);
    }

    #[test]
    fn a_hoe_tool_patch_names_the_hoe_mineable_tag() {
        let mut diamond_hoe = record("diamond", "wood");
        diamond_hoe.gear_type = "silentgear:hoe".to_owned();
        let patch = tool_patch(&diamond_hoe);
        let find = |key: &str| {
            patch
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value)
        };
        assert_eq!(find("minecraft:max_damage"), Some(&Value::Int(1561)));

        let Some(Value::Compound(tool)) = find("minecraft:tool") else {
            panic!("the patch carries a minecraft:tool compound");
        };
        let field = |key: &str| tool.iter().find(|(name, _)| name == key).map(|(_, v)| v);
        assert_eq!(field("damage_per_block"), Some(&Value::Int(1)));

        let Some(Value::List(rules)) = field("rules") else {
            panic!("the tool compound carries rules");
        };
        assert_eq!(rules.len(), 2);
        // Tier gating first, then the hoe tag — vanilla's iron/diamond hoe
        // template shape in 26.3, at the item's patch speed 6.0 (the
        // break-speed hook owns the rescale to the gear's 8.0).
        assert_eq!(
            rule_field(&rules[0], "blocks"),
            Some(&Value::Str(
                "#minecraft:incorrect_for_diamond_tool".to_owned()
            ))
        );
        assert_eq!(
            rule_field(&rules[0], "correct_for_drops"),
            Some(&Value::Int(0))
        );
        assert_eq!(
            rule_field(&rules[1], "blocks"),
            Some(&Value::Str("#minecraft:mineable/hoe".to_owned()))
        );
        assert_eq!(
            rule_field(&rules[1], "correct_for_drops"),
            Some(&Value::Int(1))
        );
        assert_eq!(rule_field(&rules[1], "speed"), Some(&Value::Double(6.0)));
    }

    #[test]
    fn an_axe_record_is_supported_with_the_same_folds() {
        // The axe gear type folds the same material `main` stats as the
        // pickaxe (jar `silentgear_materials/*.json`): iron 250/6/14/iron,
        // diamond 1561/8/10/diamond, with a wood rod.
        let mut iron_axe = record("iron", "wood");
        iron_axe.gear_type = "silentgear:axe".to_owned();
        assert_eq!(supported(&iron_axe), Ok(()));
        assert_eq!(iron_axe.stats, ITEM_STATS);

        let mut diamond_axe = record("diamond", "wood");
        diamond_axe.gear_type = "silentgear:axe".to_owned();
        assert_eq!(supported(&diamond_axe), Ok(()));
        assert_eq!(diamond_axe.stats.durability, 1561);
        assert!((diamond_axe.stats.harvest_speed - 8.0).abs() < 1e-4);
    }

    #[test]
    fn a_sword_record_is_supported_with_the_same_folds() {
        // The sword gear type folds the same material `main` stats as the
        // pickaxe, axe, shovel and hoe (jar `silentgear_materials/*.json`):
        // iron 250/6/14/iron, diamond 1561/8/10/diamond, with a wood rod.
        // Upstream calculates those properties for a sword too (sword ->
        // melee_weapon -> weapon -> tool carries the HARVEST group); what a
        // sword does not do is *mine* with them (see the patch test below).
        let mut iron_sword = record("iron", "wood");
        iron_sword.gear_type = "silentgear:sword".to_owned();
        assert_eq!(supported(&iron_sword), Ok(()));
        assert_eq!(iron_sword.stats, ITEM_STATS);

        let mut diamond_sword = record("diamond", "wood");
        diamond_sword.gear_type = "silentgear:sword".to_owned();
        assert_eq!(supported(&diamond_sword), Ok(()));
        assert_eq!(diamond_sword.stats.durability, 1561);
        assert!((diamond_sword.stats.harvest_speed - 8.0).abs() < 1e-4);
    }

    #[test]
    fn a_sword_tool_patch_writes_only_the_folded_max_damage() {
        // Upstream `GearSwordItem.createToolProperties` is NOT the diggers'
        // `GearDiggerTool` shape: no incorrect-for-tier rule, no mineable
        // tag (26.3 has no `#minecraft:mineable/sword`), fixed template
        // speeds (15 / MAX / 1.5) and damage_per_block 2, whatever the
        // folded harvest speed/tier. So the sword patch writes only the
        // folded durability (`BasicGearItem.getMaxDamage` is per stack for
        // every gear) and leaves the iron-sword template's tool rules —
        // cobweb 15 correct, instantly-mines MAX, efficient 1.5, wear 2 —
        // to drive mining, exactly as vanilla templates write them.
        let mut diamond_sword = record("diamond", "wood");
        diamond_sword.gear_type = "silentgear:sword".to_owned();
        let patch = tool_patch(&diamond_sword);
        assert_eq!(
            patch.len(),
            2,
            "the sword patch is max_damage + enchantable: {patch:?}"
        );
        assert_eq!(
            patch[0],
            ("minecraft:max_damage".to_owned(), Value::Int(1561))
        );
        assert_eq!(patch_enchantable(&patch), Some(10));
    }

    #[test]
    fn a_sword_speed_is_not_rescaled_by_the_break_speed_hook() {
        // The hook owns the diggers' per-stack speed (gear speed / 6.0). A
        // sword's mining speeds are the template's fixed rule speeds, so
        // rescaling a diamond sword would fabricate a tier speed upstream
        // does not have (cobweb 15 -> 20, i.e. 6 ticks instead of 8).
        let mut diamond_sword = record("diamond", "wood");
        diamond_sword.gear_type = "silentgear:sword".to_owned();
        assert!((speed_factor(&diamond_sword) - 1.0).abs() < 1e-6);
        assert!((rescaled_speed(&diamond_sword, 15.0) - 15.0).abs() < 1e-4);
        assert!((rescaled_speed(&diamond_sword, 1.5) - 1.5).abs() < 1e-4);
    }

    #[test]
    fn a_dagger_record_is_supported_with_the_same_folds() {
        // The dagger gear type folds the same material `main` stats as the
        // sword (jar `silentgear_materials/*.json`): iron 250/6/14/iron,
        // diamond 1561/8/10/diamond, with a wood rod.
        let mut iron_dagger = record("iron", "wood");
        iron_dagger.gear_type = "silentgear:dagger".to_owned();
        assert_eq!(supported(&iron_dagger), Ok(()));
        assert_eq!(iron_dagger.stats, ITEM_STATS);

        let mut diamond_dagger = record("diamond", "wood");
        diamond_dagger.gear_type = "silentgear:dagger".to_owned();
        assert_eq!(supported(&diamond_dagger), Ok(()));
        assert_eq!(diamond_dagger.stats.durability, 1561);
        assert!((diamond_dagger.stats.harvest_speed - 8.0).abs() < 1e-4);
    }

    #[test]
    fn a_dagger_tool_patch_writes_only_the_folded_max_damage() {
        // Upstream `GearDaggerItem extends GearSwordItem` and inherits its
        // fixed template tool rules (15 / MAX / 1.5, wear 2) verbatim, so
        // the dagger patch is the sword branch's: `minecraft:max_damage`
        // only, no tier/mineable rules the declared iron-sword template
        // does not carry either.
        let mut diamond_dagger = record("diamond", "wood");
        diamond_dagger.gear_type = "silentgear:dagger".to_owned();
        let patch = tool_patch(&diamond_dagger);
        assert_eq!(
            patch.len(),
            2,
            "the dagger patch is max_damage + enchantable: {patch:?}"
        );
        assert_eq!(
            patch[0],
            ("minecraft:max_damage".to_owned(), Value::Int(1561))
        );
        assert_eq!(patch_enchantable(&patch), Some(10));
    }

    #[test]
    fn a_dagger_speed_is_not_rescaled_by_the_break_speed_hook() {
        // As for the sword: template speeds are fixed, so rescaling a
        // diamond dagger would fabricate a tier speed upstream does not
        // have (cobweb 15 -> 20, i.e. 6 ticks instead of 8).
        let mut diamond_dagger = record("diamond", "wood");
        diamond_dagger.gear_type = "silentgear:dagger".to_owned();
        assert!((speed_factor(&diamond_dagger) - 1.0).abs() < 1e-6);
        assert!((rescaled_speed(&diamond_dagger, 15.0) - 15.0).abs() < 1e-4);
        assert!((rescaled_speed(&diamond_dagger, 1.5) - 1.5).abs() < 1e-4);
    }

    #[test]
    fn a_sword_and_dagger_fold_their_blades_attack() {
        // The jar's blade properties on top of the material's AVERAGE attack:
        // sword_blade ADD 3.0; dagger_blade ADD 2.0 and MULTIPLY_BASE -0.5.
        // `NumberProperty.compute`'s order makes the dagger
        // 2.0 -> 2.0 + 2.0 * -0.5 = 1.0 -> + 2.0 = 3.0, not the naive
        // (2.0 + 2.0) * 0.5 = 2.0.
        let iron_sword = assemble_sword(&parts("iron", "wood")).expect("the iron sword assembles");
        assert!(
            (iron_sword.attack_damage - 5.0).abs() < 1e-4,
            "iron sword attack {}",
            iron_sword.attack_damage
        );
        assert_eq!(iron_sword.durability, 250);
        let diamond_sword =
            assemble_sword(&parts("diamond", "wood")).expect("the diamond sword assembles");
        assert!(
            (diamond_sword.attack_damage - 6.0).abs() < 1e-4,
            "diamond sword attack {}",
            diamond_sword.attack_damage
        );
        let iron_dagger =
            assemble_dagger(&parts("iron", "wood")).expect("the iron dagger assembles");
        assert!(
            (iron_dagger.attack_damage - 3.0).abs() < 1e-4,
            "iron dagger attack {}",
            iron_dagger.attack_damage
        );
        let diamond_dagger =
            assemble_dagger(&parts("diamond", "wood")).expect("the diamond dagger assembles");
        assert!(
            (diamond_dagger.attack_damage - 3.5).abs() < 1e-4,
            "diamond dagger attack {}",
            diamond_dagger.attack_damage
        );
    }

    #[test]
    fn a_sword_and_dagger_fold_their_blades_attack_speed() {
        // The jar's blade speed properties on top of the material's AVERAGE
        // speed: sword_blade ADD 1.6, dagger_blade ADD 2.8
        // (`NumberProperty.compute` order: AVERAGE then ADD). Iron and
        // diamond main carry attack_speed 0.0; lumium main 0.2, so it is the
        // material term's witness (sword 1.8, dagger 3.0).
        let iron_sword = assemble_sword(&parts("iron", "wood")).expect("the iron sword assembles");
        assert!(
            (iron_sword.attack_speed - 1.6).abs() < 1e-4,
            "iron sword attack speed {}",
            iron_sword.attack_speed
        );
        let diamond_sword =
            assemble_sword(&parts("diamond", "wood")).expect("the diamond sword assembles");
        assert!(
            (diamond_sword.attack_speed - 1.6).abs() < 1e-4,
            "diamond sword attack speed {}",
            diamond_sword.attack_speed
        );
        let iron_dagger =
            assemble_dagger(&parts("iron", "wood")).expect("the iron dagger assembles");
        assert!(
            (iron_dagger.attack_speed - 2.8).abs() < 1e-4,
            "iron dagger attack speed {}",
            iron_dagger.attack_speed
        );
        let diamond_dagger =
            assemble_dagger(&parts("diamond", "wood")).expect("the diamond dagger assembles");
        assert!(
            (diamond_dagger.attack_speed - 2.8).abs() < 1e-4,
            "diamond dagger attack speed {}",
            diamond_dagger.attack_speed
        );
        let lumium_sword =
            assemble_sword(&parts("lumium", "wood")).expect("the lumium sword assembles");
        assert!(
            (lumium_sword.attack_speed - 1.8).abs() < 1e-4,
            "lumium sword attack speed {} (the material's 0.2 AVERAGE)",
            lumium_sword.attack_speed
        );
        let lumium_dagger =
            assemble_dagger(&parts("lumium", "wood")).expect("the lumium dagger assembles");
        assert!(
            (lumium_dagger.attack_speed - 3.0).abs() < 1e-4,
            "lumium dagger attack speed {}",
            lumium_dagger.attack_speed
        );
    }

    /// A harvest tool assembled from `head` + wood, whichever assembler its
    /// gear type uses (the plain diggers, hammer, excavator, sickle).
    fn attacking_tool(gear: &str, head: &str) -> GearStats {
        let head = material(head).expect("head material");
        let rod = material("wood").expect("rod material");
        let stats = match gear {
            HAMMER => assemble_hammer(&head, &rod),
            EXCAVATOR => assemble_excavator(&head, &rod),
            SICKLE => assemble_sickle(&head, &rod),
            _ => assemble_harvest_tool(&[(PartType::Main, head), (PartType::Rod, rod)], gear),
        };
        stats.expect("the harvest tool assembles")
    }

    #[test]
    fn a_harvest_tool_folds_its_heads_attack() {
        // Every harvest tool is an attacking item upstream
        // (`GearHelper.isAttackingItem` matches HARVEST_TOOL), so the head
        // part's own `attack_damage` property joins the material AVERAGE
        // fold: axe_head ADD 5.0, pickaxe_head ADD 1.0, shovel_head ADD 1.5,
        // hoe_head MULTIPLY_BASE -1.0, hammer_head ADD 4.0,
        // excavator_head ADD 2.0, sickle_blade ADD 1.0 (jar
        // silentgear_parts/*.json). Iron main averages 2.0, diamond 3.0.
        for (gear, iron, diamond) in [
            (AXE, 7.0, 8.0),
            (PICKAXE, 3.0, 4.0),
            (SHOVEL, 3.5, 4.5),
            (HOE, 0.0, 0.0),
            (HAMMER, 6.0, 7.0),
            (EXCAVATOR, 4.0, 5.0),
            (SICKLE, 3.0, 4.0),
        ] {
            let got_iron = attacking_tool(gear, "iron");
            assert!(
                (got_iron.attack_damage - iron).abs() < 1e-4,
                "{gear} iron attack {} != {iron}",
                got_iron.attack_damage
            );
            let got_diamond = attacking_tool(gear, "diamond");
            assert!(
                (got_diamond.attack_damage - diamond).abs() < 1e-4,
                "{gear} diamond attack {} != {diamond}",
                got_diamond.attack_damage
            );
        }
        // The hoe's MULTIPLY_BASE -1.0 zeroes either material's damage; the
        // lumium axe keeps the material term visible above the axe head alone.
        let lumium_axe = attacking_tool(AXE, "lumium");
        assert!(
            (lumium_axe.attack_damage - 9.0).abs() < 1e-4,
            "lumium axe attack {}",
            lumium_axe.attack_damage
        );
    }

    #[test]
    fn a_harvest_tool_folds_its_heads_attack_speed() {
        // The same head properties on `GearProperties.ATTACK_SPEED`:
        // axe_head ADD 1.0, pickaxe_head ADD 1.2, shovel_head ADD 1.0,
        // hoe_head ADD 3.0, hammer_head ADD 0.8, excavator_head ADD 1.0,
        // sickle_blade ADD 2.2.
        for (gear, speed) in [
            (AXE, 1.0),
            (PICKAXE, 1.2),
            (SHOVEL, 1.0),
            (HOE, 3.0),
            (HAMMER, 0.8),
            (EXCAVATOR, 1.0),
            (SICKLE, 2.2),
        ] {
            let got = attacking_tool(gear, "iron");
            assert!(
                (got.attack_speed - speed).abs() < 1e-4,
                "{gear} attack speed {} != {speed}",
                got.attack_speed
            );
        }
        // lumium main carries attack_speed 0.2 AVERAGE after the axe's 1.0.
        let lumium_axe = attacking_tool(AXE, "lumium");
        assert!(
            (lumium_axe.attack_speed - 1.2).abs() < 1e-4,
            "lumium axe attack speed {}",
            lumium_axe.attack_speed
        );
    }

    #[test]
    fn the_attack_speed_row_is_written_at_the_folded_value_minus_four() {
        // `GearHelper.onAddAttackSpeedModifier` writes `value - 4.0` at
        // `minecraft:base_attack_speed` (the player's base attack speed is
        // 4.0), so the sword's folded 1.6 is the template's -2.4 and the
        // dagger's 2.8 is -1.2.
        let row = |kind: &str, id: &str, amount: f64| {
            Value::Compound(vec![
                ("type".to_owned(), Value::Str(kind.to_owned())),
                ("id".to_owned(), Value::Str(id.to_owned())),
                ("amount".to_owned(), Value::Double(amount)),
                ("operation".to_owned(), Value::Str("add_value".to_owned())),
                ("slot".to_owned(), Value::Str("mainhand".to_owned())),
            ])
        };
        let template = vec![
            row(
                "minecraft:attack_damage",
                "minecraft:base_attack_damage",
                5.0,
            ),
            row(
                "minecraft:attack_speed",
                "minecraft:base_attack_speed",
                -2.4,
            ),
        ];
        let amount = |rows: &[Value], id: &str| {
            rows.iter()
                .find_map(|row| match row {
                    Value::Compound(fields)
                        if fields.iter().any(|(key, value)| {
                            key == "id" && *value == Value::Str(id.to_owned())
                        }) =>
                    {
                        fields
                            .iter()
                            .find_map(|(key, value)| match (key.as_str(), value) {
                                ("amount", Value::Double(amount)) => Some(*amount),
                                _ => None,
                            })
                    }
                    _ => None,
                })
                .expect("the row is present")
        };
        // The amounts carry the f32 fold's f64 expansion
        // (-2.399999976158142, not -2.4), so they compare with a tolerance.
        let close = |rows: &[Value], id: &str, expected: f64| {
            let got = amount(rows, id);
            assert!((got - expected).abs() < 1e-4, "{id}: {got} != {expected}");
        };
        let sword = attack_attribute_rows(&template, 5.0, 1.6);
        assert_eq!(sword.len(), 2, "one row per template row: {sword:?}");
        close(&sword, "minecraft:base_attack_damage", 5.0);
        close(&sword, "minecraft:base_attack_speed", -2.4);
        let dagger = attack_attribute_rows(&template, 3.0, 2.8);
        close(&dagger, "minecraft:base_attack_damage", 3.0);
        close(&dagger, "minecraft:base_attack_speed", -1.2);
        // The speed row is created when the template has none.
        let rows = attack_attribute_rows(&[], 5.0, 2.8);
        assert_eq!(rows.len(), 2, "damage and speed rows: {rows:?}");
        close(&rows, "minecraft:base_attack_speed", -1.2);
    }

    #[test]
    fn the_attack_rows_replace_the_templates_damage_and_speed() {
        // The iron sword template's two rows, in its order (prepared 26.3
        // items.json).
        let row = |kind: &str, id: &str, amount: f64| {
            Value::Compound(vec![
                ("type".to_owned(), Value::Str(kind.to_owned())),
                ("id".to_owned(), Value::Str(id.to_owned())),
                ("amount".to_owned(), Value::Double(amount)),
                ("operation".to_owned(), Value::Str("add_value".to_owned())),
                ("slot".to_owned(), Value::Str("mainhand".to_owned())),
            ])
        };
        let template = vec![
            row(
                "minecraft:attack_damage",
                "minecraft:base_attack_damage",
                5.0,
            ),
            row(
                "minecraft:attack_speed",
                "minecraft:base_attack_speed",
                -2.4,
            ),
        ];
        let rows = attack_attribute_rows(&template, 6.0, 2.8);
        assert_eq!(rows.len(), 2, "one row per template row: {rows:?}");
        let check = |index: usize, kind: &str, id: &str, amount: f64| {
            let Value::Compound(fields) = &rows[index] else {
                panic!("row {index} is a compound: {:?}", rows[index]);
            };
            let field = |key: &str| {
                fields
                    .iter()
                    .find(|(name, _)| name.as_str() == key)
                    .map(|(_, value)| value)
            };
            assert_eq!(field("type"), Some(&Value::Str(kind.to_owned())));
            assert_eq!(field("id"), Some(&Value::Str(id.to_owned())));
            assert_eq!(
                field("operation"),
                Some(&Value::Str("add_value".to_owned()))
            );
            assert_eq!(field("slot"), Some(&Value::Str("mainhand".to_owned())));
            let Some(Value::Double(got)) = field("amount") else {
                panic!("row {index} has no double amount: {:?}", rows[index]);
            };
            // The f32 fold's f64 expansion, so the amounts compare loosely.
            assert!((got - amount).abs() < 1e-4, "row {index} amount {got}");
        };
        check(
            0,
            "minecraft:attack_damage",
            "minecraft:base_attack_damage",
            6.0,
        );
        // GearHelper.onAddAttackSpeedModifier writes the folded speed - 4.0.
        check(
            1,
            "minecraft:attack_speed",
            "minecraft:base_attack_speed",
            -1.2,
        );
        // A digger's rows are replaced the same way: the iron axe template is
        // 8.0/-3.1 and the folded iron axe (axe head ADD 5.0 + iron 2.0) is
        // 7.0/1.0, so both amounts move.
        let axe_template = vec![
            row(
                "minecraft:attack_damage",
                "minecraft:base_attack_damage",
                8.0,
            ),
            row(
                "minecraft:attack_speed",
                "minecraft:base_attack_speed",
                -3.1,
            ),
        ];
        let axe = attack_attribute_rows(&axe_template, 7.0, 1.0);
        assert_eq!(axe.len(), 2, "one row per template row: {axe:?}");
        let amount = |id: &str| {
            axe.iter()
                .find_map(|row| match row {
                    Value::Compound(fields)
                        if fields.iter().any(|(key, value)| {
                            key == "id" && *value == Value::Str(id.to_owned())
                        }) =>
                    {
                        fields
                            .iter()
                            .find_map(|(key, value)| match (key.as_str(), value) {
                                ("amount", Value::Double(amount)) => Some(*amount),
                                _ => None,
                            })
                    }
                    _ => None,
                })
                .expect("the row is present")
        };
        assert!((amount("minecraft:base_attack_damage") - 7.0).abs() < 1e-4);
        assert!((amount("minecraft:base_attack_speed") - -3.0).abs() < 1e-4);
    }

    #[test]
    fn a_template_without_attack_rows_gains_them() {
        let rows = attack_attribute_rows(&[], 5.0, 2.8);
        assert_eq!(rows.len(), 2, "damage and speed rows: {rows:?}");
        let Value::Compound(damage) = &rows[0] else {
            panic!("the added damage row is a compound: {:?}", rows[0]);
        };
        let Value::Compound(speed) = &rows[1] else {
            panic!("the added speed row is a compound: {:?}", rows[1]);
        };
        let field = |fields: &[(String, Value)], key: &str| {
            fields
                .iter()
                .find(|(name, _)| name.as_str() == key)
                .map(|(_, value)| value.clone())
        };
        assert_eq!(
            field(damage, "type"),
            Some(Value::Str("minecraft:attack_damage".to_owned()))
        );
        assert_eq!(field(damage, "amount"), Some(Value::Double(5.0)));
        assert_eq!(
            field(damage, "operation"),
            Some(Value::Str("add_value".to_owned()))
        );
        let speed_type = field(speed, "type");
        assert_eq!(
            speed_type,
            Some(Value::Str("minecraft:attack_speed".to_owned()))
        );
        assert_eq!(
            field(speed, "id"),
            Some(Value::Str("minecraft:base_attack_speed".to_owned()))
        );
        let Some(Value::Double(amount)) = field(speed, "amount") else {
            panic!("the speed row has no double amount: {:?}", rows[1]);
        };
        assert!((amount + 1.2).abs() < 1e-4, "speed amount {amount}");
    }

    #[test]
    fn the_supported_guard_refuses_another_gear_type() {
        let mut wrong = record("iron", "wood");
        wrong.gear_type = "silentgear:katana".to_owned();
        let refused = supported(&wrong)
            .expect_err("only pickaxe, axe, shovel, hoe, sword and dagger are built");
        assert!(
            matches!(refused, AssembleError::Unsupported(_)),
            "{refused:?}"
        );
    }

    #[test]
    fn an_axe_tool_patch_names_the_axe_mineable_tag() {
        let mut diamond_axe = record("diamond", "wood");
        diamond_axe.gear_type = "silentgear:axe".to_owned();
        let patch = tool_patch(&diamond_axe);
        let find = |key: &str| {
            patch
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value)
        };
        assert_eq!(find("minecraft:max_damage"), Some(&Value::Int(1561)));

        let Some(Value::Compound(tool)) = find("minecraft:tool") else {
            panic!("the patch carries a minecraft:tool compound");
        };
        let field = |key: &str| tool.iter().find(|(name, _)| name == key).map(|(_, v)| v);
        assert_eq!(field("damage_per_block"), Some(&Value::Int(1)));

        let Some(Value::List(rules)) = field("rules") else {
            panic!("the tool compound carries rules");
        };
        assert_eq!(rules.len(), 2);
        // Tier gating first, then the axe tag — vanilla's iron/diamond axe
        // template shape in 26.3, at the item's patch speed 6.0 (the
        // break-speed hook owns the rescale to the gear's 8.0).
        assert_eq!(
            rule_field(&rules[0], "blocks"),
            Some(&Value::Str(
                "#minecraft:incorrect_for_diamond_tool".to_owned()
            ))
        );
        assert_eq!(
            rule_field(&rules[0], "correct_for_drops"),
            Some(&Value::Int(0))
        );
        assert_eq!(
            rule_field(&rules[1], "blocks"),
            Some(&Value::Str("#minecraft:mineable/axe".to_owned()))
        );
        assert_eq!(
            rule_field(&rules[1], "correct_for_drops"),
            Some(&Value::Int(1))
        );
        assert_eq!(rule_field(&rules[1], "speed"), Some(&Value::Double(6.0)));
    }

    #[test]
    fn gear_speed_rescales_the_items_speed() {
        let diamond = record("diamond", "wood");
        assert!((speed_factor(&diamond) - 8.0 / 6.0).abs() < 1e-6);
        assert!((rescaled_speed(&diamond, 6.0) - 8.0).abs() < 1e-4);
        assert!((rescaled_speed(&diamond, 12.0) - 16.0).abs() < 1e-4);

        let iron = record("iron", "wood");
        assert!((speed_factor(&iron) - 1.0).abs() < 1e-6);
        assert!((rescaled_speed(&iron, 6.0) - 6.0).abs() < 1e-6);

        let wood = record("wood", "wood");
        assert!((rescaled_speed(&wood, 6.0) - 2.0).abs() < 1e-4);
        // A cancelled/zero dig stays zero: the hook never invents progress.
        assert_eq!(rescaled_speed(&diamond, 0.0), 0.0);
    }

    #[test]
    fn incorrect_tags_name_the_vanilla_tier_tags() {
        assert_eq!(
            incorrect_tag(HarvestTier::Diamond),
            Some("#minecraft:incorrect_for_diamond_tool")
        );
        assert_eq!(
            incorrect_tag(HarvestTier::Wood),
            Some("#minecraft:incorrect_for_wooden_tool")
        );
        assert_eq!(
            incorrect_tag(HarvestTier::Gold),
            Some("#minecraft:incorrect_for_gold_tool")
        );
        assert_eq!(
            incorrect_tag(HarvestTier::Iron),
            Some("#minecraft:incorrect_for_iron_tool")
        );
        assert_eq!(
            incorrect_tag(HarvestTier::Stone),
            Some("#minecraft:incorrect_for_stone_tool")
        );
        assert_eq!(incorrect_tag(HarvestTier::Zero), None);
    }

    #[test]
    fn the_tool_patch_carries_tier_correctness_wear_and_durability() {
        let patch = tool_patch(&record("diamond", "wood"));
        let find = |key: &str| {
            patch
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value)
        };
        assert_eq!(find("minecraft:max_damage"), Some(&Value::Int(1561)));

        let Some(Value::Compound(tool)) = find("minecraft:tool") else {
            panic!("the patch carries a minecraft:tool compound");
        };
        let field = |key: &str| tool.iter().find(|(name, _)| name == key).map(|(_, v)| v);
        assert_eq!(field("damage_per_block"), Some(&Value::Int(1)));

        let Some(Value::List(rules)) = field("rules") else {
            panic!("the tool compound carries rules");
        };
        assert_eq!(rules.len(), 2);
        // Tier gating first, exactly as vanilla's pickaxe templates write it.
        assert_eq!(
            rule_field(&rules[0], "blocks"),
            Some(&Value::Str(
                "#minecraft:incorrect_for_diamond_tool".to_owned()
            ))
        );
        assert_eq!(
            rule_field(&rules[0], "correct_for_drops"),
            Some(&Value::Int(0))
        );
        // The patch speed is the item's (6.0): the break-speed hook owns the
        // per-stack rescale to the gear's 8.0, so the two never double-apply.
        assert_eq!(
            rule_field(&rules[1], "blocks"),
            Some(&Value::Str("#minecraft:mineable/pickaxe".to_owned()))
        );
        assert_eq!(
            rule_field(&rules[1], "correct_for_drops"),
            Some(&Value::Int(1))
        );
        assert_eq!(rule_field(&rules[1], "speed"), Some(&Value::Double(6.0)));
    }

    #[test]
    fn durability_counts_down_and_breaks_at_the_maximum() {
        let durability = Durability::new(250);
        assert_eq!(durability.remaining(0), 250);
        assert_eq!(durability.remaining(1), 249);
        assert_eq!(durability.remaining(250), 0);
        assert!(!durability.is_broken(249));
        assert!(durability.is_broken(250));
        assert!(durability.is_broken(u32::MAX));
    }

    #[test]
    fn a_gear_record_round_trips_through_its_component() {
        let record = GearRecord {
            gear_type: PICKAXE.to_owned(),
            parts: vec![
                (PartType::Main, "silentgear:iron".to_owned()),
                (PartType::Rod, "silentgear:wood".to_owned()),
            ],
            stats: ITEM_STATS,
        };
        let fields = record.encode();
        assert_eq!(GearRecord::decode(&fields), Ok(record));
    }

    #[test]
    fn a_record_without_parts_is_refused() {
        let fields = vec![
            ("gear_type".to_owned(), Value::Str(PICKAXE.to_owned())),
            ("parts".to_owned(), Value::List(Vec::new())),
            ("durability".to_owned(), Value::Int(250)),
            ("harvest_speed".to_owned(), Value::Double(6.0)),
            ("enchantment_value".to_owned(), Value::Int(14)),
            ("harvest_tier".to_owned(), Value::Str("iron".to_owned())),
        ];
        assert_eq!(
            GearRecord::decode(&fields),
            Err(DecodeError::Missing("parts"))
        );
    }

    #[test]
    fn a_record_with_an_unknown_part_type_is_refused() {
        let fields = vec![
            ("gear_type".to_owned(), Value::Str(PICKAXE.to_owned())),
            (
                "parts".to_owned(),
                Value::List(vec![Value::Compound(vec![
                    ("part".to_owned(), Value::Str("silentgear:tip".to_owned())),
                    (
                        "material".to_owned(),
                        Value::Str("silentgear:iron".to_owned()),
                    ),
                ])]),
            ),
            ("durability".to_owned(), Value::Int(250)),
            ("harvest_speed".to_owned(), Value::Double(6.0)),
            ("enchantment_value".to_owned(), Value::Int(14)),
            ("harvest_tier".to_owned(), Value::Str("iron".to_owned())),
        ];
        assert_eq!(
            GearRecord::decode(&fields),
            Err(DecodeError::UnknownPart("silentgear:tip".to_owned()))
        );
    }

    #[test]
    fn assemble_parses_short_and_namespaced_materials() {
        assert_eq!(
            parse("/silentgear assemble pickaxe iron wood"),
            Action::Assemble {
                gear: "pickaxe".to_owned(),
                head: "iron".to_owned(),
                rod: "wood".to_owned(),
                cord: None,
            }
        );
        assert_eq!(
            parse("silentgear assemble pickaxe silentgear:iron silentgear:wood"),
            Action::Assemble {
                gear: "pickaxe".to_owned(),
                head: "silentgear:iron".to_owned(),
                rod: "silentgear:wood".to_owned(),
                cord: None,
            }
        );
    }

    #[test]
    fn stats_and_help_parse() {
        assert_eq!(parse("/silentgear stats"), Action::Stats);
        assert_eq!(parse("/silentgear help"), Action::Help);
        assert_eq!(parse("/silentgear"), Action::Help);
        assert_eq!(parse("/sg stats"), Action::Stats);
    }

    #[test]
    fn an_unknown_command_is_unknown() {
        assert_eq!(parse("/silentgear dance"), Action::Unknown);
        assert_eq!(parse("/othermod stats"), Action::Unknown);
    }

    #[test]
    fn the_stats_line_reports_every_stat() {
        let record = GearRecord {
            gear_type: PICKAXE.to_owned(),
            parts: vec![
                (PartType::Main, "silentgear:iron".to_owned()),
                (PartType::Rod, "silentgear:wood".to_owned()),
            ],
            stats: ITEM_STATS,
        };
        assert_eq!(
            stats_line_with_damage(&record, 0),
            "durability=250/250 harvest_speed=6 enchantment_value=14 tier=iron"
        );
    }

    #[test]
    fn the_stats_line_shows_damage() {
        let record = GearRecord {
            gear_type: PICKAXE.to_owned(),
            parts: vec![(PartType::Main, "silentgear:iron".to_owned())],
            stats: ITEM_STATS,
        };
        assert_eq!(
            stats_line_with_damage(&record, 1),
            "durability=249/250 harvest_speed=6 enchantment_value=14 tier=iron"
        );
    }

    fn helmet_record(plates: &str, lining: &str) -> GearRecord {
        let stats = assemble_helmet(
            &material(plates).expect("plates material"),
            &material(lining).expect("lining material"),
        )
        .expect("the helmet assembles");
        GearRecord {
            gear_type: "silentgear:helmet".to_owned(),
            parts: vec![
                (PartType::Main, format!("silentgear:{plates}")),
                (PartType::Lining, format!("silentgear:{lining}")),
            ],
            stats,
        }
    }

    #[test]
    fn a_helmet_folds_armour_durability_times_eleven() {
        // Jar `silentgear_materials`: iron main armor_durability 15,
        // armor/helmet 2; diamond 33 / 3 / armor_toughness 8. Helmet
        // max damage is round(11 * armor_durability) (GearTypes.HELMET),
        // which lands exactly on vanilla's 165 / 363.
        let iron = helmet_record("iron", "leather");
        assert_eq!(supported(&iron), Ok(()));
        assert_eq!(iron.stats.durability, 165);
        assert!((iron.stats.armor - 2.0).abs() < 1e-4, "{iron:?}");
        assert!((iron.stats.armor_toughness - 0.0).abs() < 1e-4);

        let diamond = helmet_record("diamond", "leather");
        assert_eq!(supported(&diamond), Ok(()));
        assert_eq!(diamond.stats.durability, 363);
        assert!((diamond.stats.armor - 3.0).abs() < 1e-4, "{diamond:?}");
        assert!((diamond.stats.armor_toughness - 8.0).abs() < 1e-4);
    }

    #[test]
    fn a_helmet_tool_patch_writes_head_attribute_rows_only() {
        // No minecraft:tool (upstream armour has no tool rules): the patch
        // is the folded max damage plus the two worn attribute rows at
        // slot head, in vanilla's iron/diamond helmet row shape.
        let patch = tool_patch(&helmet_record("diamond", "leather"));
        let find = |key: &str| {
            patch
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value)
        };
        assert_eq!(find("minecraft:tool"), None);
        assert_eq!(find("minecraft:max_damage"), Some(&Value::Int(363)));

        let Some(Value::List(rows)) = find("minecraft:attribute_modifiers") else {
            panic!("the patch carries attribute modifier rows: {patch:?}");
        };
        assert_eq!(rows.len(), 2);
        let row = |index: usize, key: &str| rule_field(&rows[index], key).cloned();
        assert_eq!(
            row(0, "type"),
            Some(Value::Str("minecraft:armor".to_owned()))
        );
        assert_eq!(row(0, "amount"), Some(Value::Double(3.0)));
        assert_eq!(row(0, "slot"), Some(Value::Str("head".to_owned())));
        assert_eq!(
            row(1, "type"),
            Some(Value::Str("minecraft:armor_toughness".to_owned()))
        );
        assert_eq!(row(1, "amount"), Some(Value::Double(8.0)));
        assert_eq!(row(1, "slot"), Some(Value::Str("head".to_owned())));
    }

    #[test]
    fn a_helmet_is_not_rescaled_by_the_break_speed_hook() {
        let diamond = helmet_record("diamond", "leather");
        assert!((speed_factor(&diamond) - 1.0).abs() < 1e-6);
        assert!((rescaled_speed(&diamond, 6.0) - 6.0).abs() < 1e-4);
    }

    #[test]
    fn a_helmet_record_round_trips_with_its_lining_part() {
        let record = helmet_record("iron", "leather");
        let fields = record.encode();
        assert_eq!(GearRecord::decode(&fields), Ok(record));
    }

    fn chestplate_record(plates: &str, lining: &str) -> GearRecord {
        let stats = assemble_chestplate(
            &material(plates).expect("plates material"),
            &material(lining).expect("lining material"),
        )
        .expect("the chestplate assembles");
        GearRecord {
            gear_type: CHESTPLATE.to_owned(),
            parts: vec![
                (PartType::Main, format!("silentgear:{plates}")),
                (PartType::Lining, format!("silentgear:{lining}")),
            ],
            stats,
        }
    }

    #[test]
    fn a_chestplate_folds_armour_durability_times_sixteen() {
        // Jar `silentgear_materials`: iron main armor_durability 15,
        // armor/chestplate 6; diamond 33 / 8 / armor_toughness 8. Chestplate
        // max damage is round(16 * armor_durability) (GearTypes.CHESTPLATE),
        // which lands exactly on vanilla's 240 / 528.
        let iron = chestplate_record("iron", "leather");
        assert_eq!(supported(&iron), Ok(()));
        assert_eq!(iron.stats.durability, 240);
        assert!((iron.stats.armor - 6.0).abs() < 1e-4, "{iron:?}");
        assert!((iron.stats.armor_toughness - 0.0).abs() < 1e-4);

        let diamond = chestplate_record("diamond", "leather");
        assert_eq!(supported(&diamond), Ok(()));
        assert_eq!(diamond.stats.durability, 528);
        assert!((diamond.stats.armor - 8.0).abs() < 1e-4, "{diamond:?}");
        assert!((diamond.stats.armor_toughness - 8.0).abs() < 1e-4);
    }

    #[test]
    fn a_chestplate_tool_patch_writes_chest_attribute_rows_only() {
        // No minecraft:tool (upstream armour has no tool rules): the patch
        // is the folded max damage plus the two worn attribute rows at
        // slot chest, in vanilla's iron/diamond chestplate row shape.
        let patch = tool_patch(&chestplate_record("diamond", "leather"));
        let find = |key: &str| {
            patch
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value)
        };
        assert_eq!(find("minecraft:tool"), None);
        assert_eq!(find("minecraft:max_damage"), Some(&Value::Int(528)));

        let Some(Value::List(rows)) = find("minecraft:attribute_modifiers") else {
            panic!("the patch carries attribute modifier rows: {patch:?}");
        };
        assert_eq!(rows.len(), 2);
        let row = |index: usize, key: &str| rule_field(&rows[index], key).cloned();
        assert_eq!(
            row(0, "type"),
            Some(Value::Str("minecraft:armor".to_owned()))
        );
        assert_eq!(row(0, "amount"), Some(Value::Double(8.0)));
        assert_eq!(
            row(0, "id"),
            Some(Value::Str("minecraft:armor.chestplate".to_owned()))
        );
        assert_eq!(row(0, "slot"), Some(Value::Str("chest".to_owned())));
        assert_eq!(
            row(1, "type"),
            Some(Value::Str("minecraft:armor_toughness".to_owned()))
        );
        assert_eq!(row(1, "amount"), Some(Value::Double(8.0)));
        assert_eq!(row(1, "slot"), Some(Value::Str("chest".to_owned())));
    }

    #[test]
    fn a_chestplate_is_not_rescaled_by_the_break_speed_hook() {
        let diamond = chestplate_record("diamond", "leather");
        assert!((speed_factor(&diamond) - 1.0).abs() < 1e-6);
        assert!((rescaled_speed(&diamond, 6.0) - 6.0).abs() < 1e-4);
    }

    #[test]
    fn a_chestplate_record_round_trips_with_its_lining_part() {
        let record = chestplate_record("iron", "leather");
        let fields = record.encode();
        assert_eq!(GearRecord::decode(&fields), Ok(record));
    }

    fn leggings_record(plates: &str, lining: &str) -> GearRecord {
        let stats = assemble_leggings(
            &material(plates).expect("plates material"),
            &material(lining).expect("lining material"),
        )
        .expect("the leggings assemble");
        GearRecord {
            gear_type: LEGGINGS.to_owned(),
            parts: vec![
                (PartType::Main, format!("silentgear:{plates}")),
                (PartType::Lining, format!("silentgear:{lining}")),
            ],
            stats,
        }
    }

    #[test]
    fn a_leggings_folds_armour_durability_times_fifteen() {
        // Jar `silentgear_materials`: iron main armor_durability 15,
        // armor/leggings 5; diamond 33 / 6 / armor_toughness 8. Leggings
        // max damage is round(15 * armor_durability) (GearTypes.LEGGINGS),
        // which lands exactly on vanilla's 225 / 495.
        let iron = leggings_record("iron", "leather");
        assert_eq!(supported(&iron), Ok(()));
        assert_eq!(iron.stats.durability, 225);
        assert!((iron.stats.armor - 5.0).abs() < 1e-4, "{iron:?}");
        assert!((iron.stats.armor_toughness - 0.0).abs() < 1e-4);

        let diamond = leggings_record("diamond", "leather");
        assert_eq!(supported(&diamond), Ok(()));
        assert_eq!(diamond.stats.durability, 495);
        assert!((diamond.stats.armor - 6.0).abs() < 1e-4, "{diamond:?}");
        assert!((diamond.stats.armor_toughness - 8.0).abs() < 1e-4);
    }

    #[test]
    fn a_leggings_tool_patch_writes_legs_attribute_rows_only() {
        // No minecraft:tool (upstream armour has no tool rules): the patch
        // is the folded max damage plus the two worn attribute rows at
        // slot legs, in vanilla's iron/diamond leggings row shape.
        let patch = tool_patch(&leggings_record("diamond", "leather"));
        let find = |key: &str| {
            patch
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value)
        };
        assert_eq!(find("minecraft:tool"), None);
        assert_eq!(find("minecraft:max_damage"), Some(&Value::Int(495)));

        let Some(Value::List(rows)) = find("minecraft:attribute_modifiers") else {
            panic!("the patch carries attribute modifier rows: {patch:?}");
        };
        assert_eq!(rows.len(), 2);
        let row = |index: usize, key: &str| rule_field(&rows[index], key).cloned();
        assert_eq!(
            row(0, "type"),
            Some(Value::Str("minecraft:armor".to_owned()))
        );
        assert_eq!(row(0, "amount"), Some(Value::Double(6.0)));
        assert_eq!(
            row(0, "id"),
            Some(Value::Str("minecraft:armor.leggings".to_owned()))
        );
        assert_eq!(row(0, "slot"), Some(Value::Str("legs".to_owned())));
        assert_eq!(
            row(1, "type"),
            Some(Value::Str("minecraft:armor_toughness".to_owned()))
        );
        assert_eq!(row(1, "amount"), Some(Value::Double(8.0)));
        assert_eq!(row(1, "slot"), Some(Value::Str("legs".to_owned())));
    }

    #[test]
    fn a_leggings_is_not_rescaled_by_the_break_speed_hook() {
        let diamond = leggings_record("diamond", "leather");
        assert!((speed_factor(&diamond) - 1.0).abs() < 1e-6);
        assert!((rescaled_speed(&diamond, 6.0) - 6.0).abs() < 1e-4);
    }

    #[test]
    fn a_leggings_record_round_trips_with_its_lining_part() {
        let record = leggings_record("iron", "leather");
        let fields = record.encode();
        assert_eq!(GearRecord::decode(&fields), Ok(record));
    }

    fn boots_record(plates: &str, lining: &str) -> GearRecord {
        let stats = assemble_boots(
            &material(plates).expect("plates material"),
            &material(lining).expect("lining material"),
        )
        .expect("the boots assemble");
        GearRecord {
            gear_type: BOOTS.to_owned(),
            parts: vec![
                (PartType::Main, format!("silentgear:{plates}")),
                (PartType::Lining, format!("silentgear:{lining}")),
            ],
            stats,
        }
    }

    #[test]
    fn a_boots_folds_armour_durability_times_thirteen() {
        // Jar `silentgear_materials`: iron main armor_durability 15,
        // armor/boots 2; diamond 33 / 3 / armor_toughness 8. Boots
        // max damage is round(13 * armor_durability) (GearTypes.BOOTS),
        // which lands exactly on vanilla's 195 / 429.
        let iron = boots_record("iron", "leather");
        assert_eq!(supported(&iron), Ok(()));
        assert_eq!(iron.stats.durability, 195);
        assert!((iron.stats.armor - 2.0).abs() < 1e-4, "{iron:?}");
        assert!((iron.stats.armor_toughness - 0.0).abs() < 1e-4);

        let diamond = boots_record("diamond", "leather");
        assert_eq!(supported(&diamond), Ok(()));
        assert_eq!(diamond.stats.durability, 429);
        assert!((diamond.stats.armor - 3.0).abs() < 1e-4, "{diamond:?}");
        assert!((diamond.stats.armor_toughness - 8.0).abs() < 1e-4);
    }

    #[test]
    fn a_boots_tool_patch_writes_feet_attribute_rows_only() {
        // No minecraft:tool (upstream armour has no tool rules): the patch
        // is the folded max damage plus the two worn attribute rows at
        // slot feet, in vanilla's iron/diamond boots row shape.
        let patch = tool_patch(&boots_record("diamond", "leather"));
        let find = |key: &str| {
            patch
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value)
        };
        assert_eq!(find("minecraft:tool"), None);
        assert_eq!(find("minecraft:max_damage"), Some(&Value::Int(429)));

        let Some(Value::List(rows)) = find("minecraft:attribute_modifiers") else {
            panic!("the patch carries attribute modifier rows: {patch:?}");
        };
        assert_eq!(rows.len(), 2);
        let row = |index: usize, key: &str| rule_field(&rows[index], key).cloned();
        assert_eq!(
            row(0, "type"),
            Some(Value::Str("minecraft:armor".to_owned()))
        );
        assert_eq!(row(0, "amount"), Some(Value::Double(3.0)));
        assert_eq!(
            row(0, "id"),
            Some(Value::Str("minecraft:armor.boots".to_owned()))
        );
        assert_eq!(row(0, "slot"), Some(Value::Str("feet".to_owned())));
        assert_eq!(
            row(1, "type"),
            Some(Value::Str("minecraft:armor_toughness".to_owned()))
        );
        assert_eq!(row(1, "amount"), Some(Value::Double(8.0)));
        assert_eq!(row(1, "slot"), Some(Value::Str("feet".to_owned())));
    }

    #[test]
    fn a_boots_is_not_rescaled_by_the_break_speed_hook() {
        let diamond = boots_record("diamond", "leather");
        assert!((speed_factor(&diamond) - 1.0).abs() < 1e-6);
        assert!((rescaled_speed(&diamond, 6.0) - 6.0).abs() < 1e-4);
    }

    #[test]
    fn a_boots_record_round_trips_with_its_lining_part() {
        let record = boots_record("iron", "leather");
        let fields = record.encode();
        assert_eq!(GearRecord::decode(&fields), Ok(record));
    }

    fn elytra_record(wings: &str, binding: &str) -> GearRecord {
        let stats = assemble_elytra(
            &material(wings).expect("wings material"),
            &material(binding).expect("binding material"),
        )
        .expect("the elytra assemble");
        GearRecord {
            gear_type: ELYTRA.to_owned(),
            parts: vec![
                (PartType::Main, format!("silentgear:{wings}")),
                (PartType::Binding, format!("silentgear:{binding}")),
            ],
            stats,
        }
    }

    #[test]
    fn an_elytra_folds_armour_durability_times_twenty_five() {
        // Jar `silentgear_materials`: iron main armor_durability 15 and
        // generic armor 15; diamond 33 / 20. The wings part's own armor
        // modifiers (MULTIPLY_BASE -0.65, ADD -3.5) fold the generic value
        // to 15 * 0.35 - 3.5 = 1.75 and 20 * 0.35 - 3.5 = 3.5 (no
        // armor/elytra key exists in any material). Elytra max damage is
        // 25 * armor_durability (GearTypes.ELYTRA).
        let iron = elytra_record("iron", "leather");
        assert_eq!(supported(&iron), Ok(()));
        assert_eq!(iron.stats.durability, 375);
        assert!((iron.stats.armor - 1.75).abs() < 1e-4, "{iron:?}");
        assert!((iron.stats.armor_toughness - 0.0).abs() < 1e-4);

        let diamond = elytra_record("diamond", "leather");
        assert_eq!(supported(&diamond), Ok(()));
        assert_eq!(diamond.stats.durability, 825);
        assert!((diamond.stats.armor - 3.5).abs() < 1e-4, "{diamond:?}");
        assert!((diamond.stats.armor_toughness - 0.0).abs() < 1e-4);
    }

    #[test]
    fn an_elytra_tool_patch_writes_one_chest_armor_row_only() {
        // GearElytraItem.buildAttributes writes one generic-armor row at
        // slot chest with id minecraft:armor.chestplate (ArmorType
        // CHESTPLATE) and no toughness row; no minecraft:tool either.
        let patch = tool_patch(&elytra_record("diamond", "leather"));
        let find = |key: &str| {
            patch
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value)
        };
        assert_eq!(find("minecraft:tool"), None);
        assert_eq!(find("minecraft:max_damage"), Some(&Value::Int(825)));

        let Some(Value::List(rows)) = find("minecraft:attribute_modifiers") else {
            panic!("the patch carries attribute modifier rows: {patch:?}");
        };
        assert_eq!(rows.len(), 1);
        let row = |index: usize, key: &str| rule_field(&rows[index], key).cloned();
        assert_eq!(
            row(0, "type"),
            Some(Value::Str("minecraft:armor".to_owned()))
        );
        assert_eq!(row(0, "amount"), Some(Value::Double(3.5)));
        assert_eq!(
            row(0, "id"),
            Some(Value::Str("minecraft:armor.chestplate".to_owned()))
        );
        assert_eq!(row(0, "slot"), Some(Value::Str("chest".to_owned())));
    }

    #[test]
    fn an_elytra_is_not_rescaled_by_the_break_speed_hook() {
        let diamond = elytra_record("diamond", "leather");
        assert!((speed_factor(&diamond) - 1.0).abs() < 1e-6);
        assert!((rescaled_speed(&diamond, 6.0) - 6.0).abs() < 1e-4);
    }

    #[test]
    fn an_elytra_record_round_trips_with_its_binding_part() {
        let record = elytra_record("iron", "leather");
        let fields = record.encode();
        assert_eq!(GearRecord::decode(&fields), Ok(record));
    }

    fn hammer_record(head: &str, rod: &str) -> GearRecord {
        let stats = assemble_hammer(
            &material(head).expect("hammer head material"),
            &material(rod).expect("hammer rod material"),
        )
        .expect("the hammer assembles");
        GearRecord {
            gear_type: HAMMER.to_owned(),
            parts: vec![
                (PartType::Main, format!("silentgear:{head}")),
                (PartType::Rod, format!("silentgear:{rod}")),
            ],
            stats,
        }
    }

    #[test]
    fn a_hammer_folds_with_the_hammer_heads_own_modifiers() {
        // Jar `silentgear_parts/hammer_head.json` own properties, folded
        // in `NumberProperty.compute` order after the material values:
        // durability MULTIPLY_BASE 1.0 (x2), harvest_speed and
        // enchantment_value MULTIPLY_BASE -0.5 (x0.5). So the hammer fold
        // is NOT the pickaxe's 250/6/14: iron 500/3/7, diamond 3122/4/5.
        let iron = hammer_record("iron", "wood");
        assert_eq!(supported(&iron), Ok(()));
        assert_eq!(iron.stats.durability, 500);
        assert!((iron.stats.harvest_speed - 3.0).abs() < 1e-4, "{iron:?}");
        assert_eq!(iron.stats.enchantment_value, 7);
        assert_eq!(iron.stats.harvest_tier, HarvestTier::Iron);

        let diamond = hammer_record("diamond", "wood");
        assert_eq!(supported(&diamond), Ok(()));
        assert_eq!(diamond.stats.durability, 3122);
        assert!((diamond.stats.harvest_speed - 4.0).abs() < 1e-4);
        assert_eq!(diamond.stats.enchantment_value, 5);
        assert_eq!(diamond.stats.harvest_tier, HarvestTier::Diamond);
    }

    #[test]
    fn a_hammer_tool_patch_is_the_pickaxe_digger_shape() {
        // `GearHammerItem extends GearPickaxeItem` (a `GearDiggerTool`):
        // the tier incorrect-blocks rule first, then `#mineable/pickaxe`
        // at the item's patch speed, wear 1, folded max damage — the
        // pickaxe branch, unlike the sword's template-fixed rules.
        let patch = tool_patch(&hammer_record("diamond", "wood"));
        let find = |key: &str| {
            patch
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value)
        };
        assert_eq!(find("minecraft:max_damage"), Some(&Value::Int(3122)));

        let Some(Value::Compound(tool)) = find("minecraft:tool") else {
            panic!("the patch carries a minecraft:tool compound");
        };
        let field = |key: &str| tool.iter().find(|(name, _)| name == key).map(|(_, v)| v);
        assert_eq!(field("damage_per_block"), Some(&Value::Int(1)));

        let Some(Value::List(rules)) = field("rules") else {
            panic!("the tool compound carries rules");
        };
        assert_eq!(rules.len(), 2);
        assert_eq!(
            rule_field(&rules[0], "blocks"),
            Some(&Value::Str(
                "#minecraft:incorrect_for_diamond_tool".to_owned()
            ))
        );
        assert_eq!(
            rule_field(&rules[0], "correct_for_drops"),
            Some(&Value::Int(0))
        );
        assert_eq!(
            rule_field(&rules[1], "blocks"),
            Some(&Value::Str("#minecraft:mineable/pickaxe".to_owned()))
        );
        assert_eq!(
            rule_field(&rules[1], "correct_for_drops"),
            Some(&Value::Int(1))
        );
        assert_eq!(rule_field(&rules[1], "speed"), Some(&Value::Double(6.0)));
    }

    #[test]
    fn a_hammer_is_rescaled_like_a_digger_then_area_adjusted() {
        // Base digger rescale: folded speed over the item's 6.0 (iron
        // 3/6, diamond 4/6) — the hammer reads its folded harvest speed,
        // unlike the sword branch's fixed template speeds.
        let iron = hammer_record("iron", "wood");
        assert!((speed_factor(&iron) - 0.5).abs() < 1e-6);
        // IAoeTool BreakSpeed: isolated effective block x1.5, a uniform
        // wall x1 (target/max hardness), a harder ring slows the dig.
        assert!((aoe_break_speed(&iron, 6.0, true, 1.5, &[]) - 4.5).abs() < 1e-4);
        assert!((aoe_break_speed(&iron, 6.0, true, 1.5, &[1.5, 1.5]) - 3.0).abs() < 1e-4);
        assert!((aoe_break_speed(&iron, 6.0, true, 1.5, &[2.0, 2.0]) - 2.25).abs() < 1e-4);
        // Not effective (wrong tool for the block): the digger base alone.
        assert!((aoe_break_speed(&iron, 6.0, false, 1.5, &[]) - 3.0).abs() < 1e-4);
        assert!((aoe_speed_factor(false, 1.5, &[]) - 1.0).abs() < 1e-6);
        assert!((aoe_speed_factor(true, 1.5, &[]) - 1.5).abs() < 1e-6);
        assert!((aoe_speed_factor(true, 1.5, &[2.0]) - 0.75).abs() < 1e-6);
    }

    #[test]
    fn an_aoe_extra_must_be_effective_and_similar() {
        // `IAoeTool.BreakHandler`: effective = correct tool for drops and
        // the hammer's destroy speed on it above 1 (a mineable/pickaxe
        // block at the folded speed; a wood hammer's folded 1.0 is not).
        assert!(aoe_effective(true, true, 3.0));
        assert!(!aoe_effective(true, true, 1.0));
        assert!(!aoe_effective(false, true, 3.0));
        assert!(!aoe_effective(true, false, 3.0));
        // MODERATE similarity (the upstream default): the same block
        // always; a different block only at or below the target's
        // harvest level, or a level-0 extra against anything.
        assert!(aoe_similar(0, 0, true));
        assert!(aoe_similar(2, 1, false));
        assert!(!aoe_similar(0, 1, false));
        assert!(aoe_similar(3, 0, false));
        assert!(!aoe_similar(1, 3, false));
    }

    fn excavator_record(head: &str, rod: &str) -> GearRecord {
        let stats = assemble_excavator(
            &material(head).expect("excavator head material"),
            &material(rod).expect("excavator rod material"),
        )
        .expect("the excavator assembles");
        GearRecord {
            gear_type: EXCAVATOR.to_owned(),
            parts: vec![
                (PartType::Main, format!("silentgear:{head}")),
                (PartType::Rod, format!("silentgear:{rod}")),
            ],
            stats,
        }
    }

    #[test]
    fn an_excavator_folds_with_the_excavator_heads_own_modifiers() {
        // Jar `silentgear_parts/excavator_head.json` own properties are
        // the hammer head's three in value and operation: durability
        // MULTIPLY_BASE 1.0 (x2), harvest_speed and enchantment_value
        // MULTIPLY_BASE -0.5 (x0.5). So the excavator fold is NOT the
        // shovel's 250/6/14: iron 500/3/7, diamond 3122/4/5.
        let iron = excavator_record("iron", "wood");
        assert_eq!(supported(&iron), Ok(()));
        assert_eq!(iron.stats.durability, 500);
        assert!((iron.stats.harvest_speed - 3.0).abs() < 1e-4, "{iron:?}");
        assert_eq!(iron.stats.enchantment_value, 7);
        assert_eq!(iron.stats.harvest_tier, HarvestTier::Iron);

        let diamond = excavator_record("diamond", "wood");
        assert_eq!(supported(&diamond), Ok(()));
        assert_eq!(diamond.stats.durability, 3122);
        assert!((diamond.stats.harvest_speed - 4.0).abs() < 1e-4);
        assert_eq!(diamond.stats.enchantment_value, 5);
        assert_eq!(diamond.stats.harvest_tier, HarvestTier::Diamond);
    }

    #[test]
    fn an_excavator_tool_patch_is_the_shovel_digger_shape() {
        // `GearExcavatorItem extends GearShovelItem` (a `GearDiggerTool`
        // whose block set is `#mineable/shovel`): the tier
        // incorrect-blocks rule first, then `#mineable/shovel` at the
        // item's patch speed, wear 1, folded max damage — the shovel
        // branch, unlike the hammer's pickaxe tag.
        let patch = tool_patch(&excavator_record("diamond", "wood"));
        let find = |key: &str| {
            patch
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value)
        };
        assert_eq!(find("minecraft:max_damage"), Some(&Value::Int(3122)));

        let Some(Value::Compound(tool)) = find("minecraft:tool") else {
            panic!("the patch carries a minecraft:tool compound");
        };
        let field = |key: &str| tool.iter().find(|(name, _)| name == key).map(|(_, v)| v);
        assert_eq!(field("damage_per_block"), Some(&Value::Int(1)));

        let Some(Value::List(rules)) = field("rules") else {
            panic!("the tool compound carries rules");
        };
        assert_eq!(rules.len(), 2);
        assert_eq!(
            rule_field(&rules[0], "blocks"),
            Some(&Value::Str(
                "#minecraft:incorrect_for_diamond_tool".to_owned()
            ))
        );
        assert_eq!(
            rule_field(&rules[0], "correct_for_drops"),
            Some(&Value::Int(0))
        );
        assert_eq!(
            rule_field(&rules[1], "blocks"),
            Some(&Value::Str("#minecraft:mineable/shovel".to_owned()))
        );
        assert_eq!(
            rule_field(&rules[1], "correct_for_drops"),
            Some(&Value::Int(1))
        );
        assert_eq!(rule_field(&rules[1], "speed"), Some(&Value::Double(6.0)));
    }

    #[test]
    fn an_excavator_is_rescaled_like_a_digger_then_area_adjusted() {
        // Base digger rescale over the iron_shovel template's 6.0
        // (iron 3/6, diamond 4/6), then IAoeTool's factors on the
        // shovel axis: isolated dirt (hardness 0.5) x1.5, a uniform
        // dirt wall x1, dirt in a muddy-roots ring (0.7) at 0.5/0.7.
        let iron = excavator_record("iron", "wood");
        assert!((speed_factor(&iron) - 0.5).abs() < 1e-6);
        assert!((aoe_break_speed(&iron, 6.0, true, 0.5, &[]) - 4.5).abs() < 1e-4);
        assert!((aoe_break_speed(&iron, 6.0, true, 0.5, &[0.5, 0.5]) - 3.0).abs() < 1e-4);
        let diamond = excavator_record("diamond", "wood");
        let mixed = aoe_break_speed(&diamond, 6.0, true, 0.5, &[0.7; 8]);
        assert!(
            (mixed - 4.0 * 0.5 / 0.7).abs() < 1e-4,
            "mixed speed {mixed}"
        );
        // Not effective (wrong tool for the block): the digger base alone.
        assert!((aoe_break_speed(&iron, 6.0, false, 0.5, &[]) - 3.0).abs() < 1e-4);
    }

    #[test]
    fn the_area_tools_are_the_hammer_and_the_excavator() {
        // Both `IAoeTool` diggers share the capture/plane machinery;
        // the plain shovel (and every other gear) breaks single blocks.
        assert!(is_area_tool(HAMMER));
        assert!(is_area_tool(EXCAVATOR));
        assert!(!is_area_tool(SHOVEL));
        assert!(!is_area_tool(PICKAXE));
        assert!(!is_area_tool(SWORD));
    }

    fn sickle_record(head: &str, rod: &str) -> GearRecord {
        let stats = assemble_sickle(
            &material(head).expect("sickle blade material"),
            &material(rod).expect("sickle rod material"),
        )
        .expect("the sickle assembles");
        GearRecord {
            gear_type: SICKLE.to_owned(),
            parts: vec![
                (PartType::Main, format!("silentgear:{head}")),
                (PartType::Rod, format!("silentgear:{rod}")),
            ],
            stats,
        }
    }

    #[test]
    fn a_sickle_folds_without_blade_modifiers() {
        // Jar `silentgear_parts/sickle_blade.json` carries no durability /
        // harvest_speed / enchantment_value modifiers, so the sickle's
        // harvest fold is like the pickaxe's — NOT the hammer/excavator
        // 500/3/7: iron 250/6/14, diamond 1561/8/10. Its attack pair is the
        // blade's own (ADD 1.0 damage / ADD 2.2 speed).
        let iron = sickle_record("iron", "wood");
        assert_eq!(supported(&iron), Ok(()));
        assert_eq!(iron.stats.durability, ITEM_STATS.durability);
        assert!((iron.stats.harvest_speed - ITEM_STATS.harvest_speed).abs() < 1e-4);
        assert_eq!(iron.stats.enchantment_value, ITEM_STATS.enchantment_value);
        assert_eq!(iron.stats.harvest_tier, ITEM_STATS.harvest_tier);
        assert!((iron.stats.attack_damage - 3.0).abs() < 1e-4);
        assert!((iron.stats.attack_speed - 2.2).abs() < 1e-4);
        assert_eq!(iron.gear_type, SICKLE);

        let diamond = sickle_record("diamond", "wood");
        assert_eq!(supported(&diamond), Ok(()));
        assert_eq!(diamond.stats.durability, 1561);
        assert!((diamond.stats.harvest_speed - 8.0).abs() < 1e-4);
        assert_eq!(diamond.stats.enchantment_value, 10);
        assert_eq!(diamond.stats.harvest_tier, HarvestTier::Diamond);
        assert!((diamond.stats.attack_damage - 4.0).abs() < 1e-4);
        assert!((diamond.stats.attack_speed - 2.2).abs() < 1e-4);
    }

    #[test]
    fn a_sickle_tool_patch_is_the_digger_shape_on_the_sickle_tag() {
        // `GearSickleItem` is a digger (`GearDiggerItem`/`GearDiggerTool`)
        // whose block set is the mod tag `#silentgear:mineable/sickle`:
        // tier rule first, then that tag at the item's patch speed 6.0,
        // wear 1, folded max damage.
        let patch = tool_patch(&sickle_record("diamond", "wood"));
        let find = |key: &str| {
            patch
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value)
        };
        assert_eq!(find("minecraft:max_damage"), Some(&Value::Int(1561)));

        let Some(Value::Compound(tool)) = find("minecraft:tool") else {
            panic!("the patch carries a minecraft:tool compound");
        };
        let field = |key: &str| tool.iter().find(|(name, _)| name == key).map(|(_, v)| v);
        assert_eq!(field("damage_per_block"), Some(&Value::Int(1)));

        let Some(Value::List(rules)) = field("rules") else {
            panic!("the tool compound carries rules");
        };
        assert_eq!(rules.len(), 2);
        assert_eq!(
            rule_field(&rules[0], "blocks"),
            Some(&Value::Str(
                "#minecraft:incorrect_for_diamond_tool".to_owned()
            ))
        );
        assert_eq!(
            rule_field(&rules[0], "correct_for_drops"),
            Some(&Value::Int(0))
        );
        assert_eq!(
            rule_field(&rules[1], "blocks"),
            Some(&Value::Str("#silentgear:mineable/sickle".to_owned()))
        );
        assert_eq!(
            rule_field(&rules[1], "correct_for_drops"),
            Some(&Value::Int(1))
        );
        assert_eq!(rule_field(&rules[1], "speed"), Some(&Value::Double(6.0)));
    }

    #[test]
    fn a_sickle_is_rescaled_like_a_digger_but_is_not_an_iaoe_tool() {
        // Jar `GearSickleItem` implements `BreakEventHandler`, not
        // `IAoeTool` (contrast the hammer): its break speed is the plain
        // digger rescale over the iron template's 6.0, with no area
        // boost, and `is_area_tool` stays false for it.
        let iron = sickle_record("iron", "wood");
        assert!((speed_factor(&iron) - 1.0).abs() < 1e-6);
        assert!((rescaled_speed(&iron, 6.0) - 6.0).abs() < 1e-4);
        let diamond = sickle_record("diamond", "wood");
        assert!((speed_factor(&diamond) - 8.0 / 6.0).abs() < 1e-6);
        assert!((rescaled_speed(&diamond, 6.0) - 8.0).abs() < 1e-4);
        assert!(!is_area_tool(SICKLE));
        assert_eq!(SICKLE_BREAK_RANGE, 4);
    }

    #[test]
    fn a_sickle_breaks_same_block_neighbours_in_its_tag_only() {
        // `BreakEventHandler.breakPlantsInRange`: the centre must be in
        // the sickle tag too, and only an identical neighbour breaks.
        assert!(sickle_extra_is_target(true, true, true));
        assert!(!sickle_extra_is_target(false, true, true));
        assert!(!sickle_extra_is_target(true, false, true));
        assert!(!sickle_extra_is_target(true, true, false));
    }

    #[test]
    fn a_sickle_record_round_trips() {
        let record = sickle_record("iron", "wood");
        let fields = record.encode();
        assert_eq!(GearRecord::decode(&fields), Ok(record));
    }

    fn shears_record(head: &str, rod: &str) -> GearRecord {
        let stats = assemble_shears(
            &material(head).expect("shear blades material"),
            &material(rod).expect("shears rod material"),
        )
        .expect("the shears assemble");
        GearRecord {
            gear_type: SHEARS.to_owned(),
            parts: vec![
                (PartType::Main, format!("silentgear:{head}")),
                (PartType::Rod, format!("silentgear:{rod}")),
            ],
            stats,
        }
    }

    #[test]
    fn shears_fold_with_the_blades_durability_modifier_only() {
        // Jar `silentgear_parts/shear_blades.json`: durability
        // MULTIPLY_BASE -0.048 only (attack ADD and repair efficiency
        // are not driven) — a fourth fold shape, neither the
        // hammer/excavator halving fold nor the sickle's plain fold:
        // iron 238/6/14, diamond 1486/8/10.
        let iron = shears_record("iron", "wood");
        assert_eq!(supported(&iron), Ok(()));
        assert_eq!(iron.gear_type, SHEARS);
        assert_eq!(iron.stats.durability, 238);
        assert!((iron.stats.harvest_speed - 6.0).abs() < 1e-4);
        assert_eq!(iron.stats.enchantment_value, 14);
        assert_eq!(iron.stats.harvest_tier, HarvestTier::Iron);

        let diamond = shears_record("diamond", "wood");
        assert_eq!(supported(&diamond), Ok(()));
        assert_eq!(diamond.stats.durability, 1486);
        assert!((diamond.stats.harvest_speed - 8.0).abs() < 1e-4);
        assert_eq!(diamond.stats.enchantment_value, 10);
        assert_eq!(diamond.stats.harvest_tier, HarvestTier::Diamond);
    }

    #[test]
    fn a_shears_tool_patch_carries_the_scaled_shears_rules() {
        // `GearShearsItem.createToolProperties` (jar): cobweb
        // mines-and-drops plus leaves/wool/vine+glow-lichen speed
        // overrides at 15/15/5/2 x (folded speed / 6), default mining
        // speed 1.0, wear 1 — no tier incorrect rule, no digger tag.
        // Diamond adj is 8/6, so iron's 15/15/5/2 become 20/20/6.667/2.667.
        let patch = tool_patch(&shears_record("diamond", "wood"));
        let find = |key: &str| {
            patch
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value)
        };
        assert_eq!(find("minecraft:max_damage"), Some(&Value::Int(1486)));

        let Some(Value::Compound(tool)) = find("minecraft:tool") else {
            panic!("the patch carries a minecraft:tool compound");
        };
        let field = |key: &str| tool.iter().find(|(name, _)| name == key).map(|(_, v)| v);
        assert_eq!(field("damage_per_block"), Some(&Value::Int(1)));
        assert_eq!(field("default_mining_speed"), Some(&Value::Double(1.0)));

        let Some(Value::List(rules)) = field("rules") else {
            panic!("the tool compound carries rules");
        };
        assert_eq!(rules.len(), 4);
        assert_eq!(
            rule_field(&rules[0], "blocks"),
            Some(&Value::Str("minecraft:cobweb".to_owned()))
        );
        assert_eq!(
            rule_field(&rules[0], "correct_for_drops"),
            Some(&Value::Int(1))
        );
        // The 26.3 extreme tag is exactly the leaves set upstream names.
        assert_eq!(
            rule_field(&rules[1], "blocks"),
            Some(&Value::Str(
                "#minecraft:shears_extreme_breaking_speed".to_owned()
            ))
        );
        // overrideSpeed rules carry no correct_for_drops field.
        assert_eq!(rule_field(&rules[1], "correct_for_drops"), None);
        assert_eq!(
            rule_field(&rules[2], "blocks"),
            Some(&Value::Str(
                "#minecraft:shears_major_breaking_speed".to_owned()
            ))
        );
        assert_eq!(rule_field(&rules[2], "correct_for_drops"), None);
        assert_eq!(
            rule_field(&rules[3], "blocks"),
            Some(&Value::Str(
                "#minecraft:shears_minor_breaking_speed".to_owned()
            ))
        );
        assert_eq!(rule_field(&rules[3], "correct_for_drops"), None);
        for (rule, want) in [(0, 20.0f64), (1, 20.0), (2, 20.0 / 3.0), (3, 8.0 / 3.0)] {
            let Some(&Value::Double(speed)) = rule_field(&rules[rule], "speed") else {
                panic!("rule {rule} carries a speed");
            };
            assert!(
                (speed - want).abs() < 1e-4,
                "rule {rule} speed was {speed}, expected {want} (15/15/5/2 x 8/6)"
            );
        }
    }

    #[test]
    fn shears_are_not_rescaled_and_are_not_an_area_tool() {
        // The patch carries the scaled speeds (adj = folded/6), so the
        // break-speed hook leaves the shears at factor 1.0 at every
        // tier (the sword-branch exception), and the shears implement
        // neither IAoeTool nor BreakEventHandler (jar javap).
        let diamond = shears_record("diamond", "wood");
        assert!((speed_factor(&diamond) - 1.0).abs() < 1e-6);
        assert!((rescaled_speed(&diamond, 20.0) - 20.0).abs() < 1e-4);
        assert!(!is_area_tool(SHEARS));
    }

    #[test]
    fn a_shears_record_round_trips() {
        let record = shears_record("iron", "wood");
        let fields = record.encode();
        assert_eq!(GearRecord::decode(&fields), Ok(record));
    }

    fn bow_record(limbs: &str, rod: &str, cord: &str) -> GearRecord {
        let stats = assemble_bow(
            &material(limbs).expect("bow limbs material"),
            &material(rod).expect("bow rod material"),
            &material(cord).expect("bow cord material"),
        )
        .expect("the bow assembles");
        GearRecord {
            gear_type: BOW.to_owned(),
            parts: vec![
                (PartType::Main, format!("silentgear:{limbs}")),
                (PartType::Rod, format!("silentgear:{rod}")),
                (PartType::Cord, format!("silentgear:{cord}")),
            ],
            stats,
        }
    }

    #[test]
    fn bow_fold_with_the_limbs_enchantment_modifier_and_ranged_pair() {
        // Jar `silentgear_parts/bow_limbs.json`: enchantment_value
        // MULTIPLY_BASE -0.45 only on the harvest set (no durability or
        // harvest_speed modifier), plus draw_speed ADD 1.0 and
        // ranged_damage ADD 1.0; the string cord adds draw_speed
        // MULTIPLY_BASE 0.1 (jar `silentgear_materials/string.json`).
        // Iron: 250/6/8 (round(14 x 0.55)), draw 0.1 + 0.01 + 1.0 =
        // 1.11, ranged 1 + 1 = 2. Diamond: 1561/8/6 (round(10 x 0.55)),
        // draw -0.2 - 0.02 + 1.0 = 0.78, ranged 2 + 1 = 3.
        let iron = bow_record("iron", "wood", "string");
        assert_eq!(supported(&iron), Ok(()));
        assert_eq!(iron.gear_type, BOW);
        assert_eq!(iron.stats.durability, 250);
        assert!((iron.stats.harvest_speed - 6.0).abs() < 1e-4);
        assert_eq!(iron.stats.enchantment_value, 8);
        assert_eq!(iron.stats.harvest_tier, HarvestTier::Iron);
        assert!(
            (iron.stats.draw_speed - 1.11).abs() < 1e-4,
            "iron draw speed was {}, expected 1.11",
            iron.stats.draw_speed
        );
        assert!((iron.stats.ranged_damage - 2.0).abs() < 1e-4);

        let diamond = bow_record("diamond", "wood", "string");
        assert_eq!(supported(&diamond), Ok(()));
        assert_eq!(diamond.stats.durability, 1561);
        assert!((diamond.stats.harvest_speed - 8.0).abs() < 1e-4);
        assert_eq!(diamond.stats.enchantment_value, 6);
        assert_eq!(diamond.stats.harvest_tier, HarvestTier::Diamond);
        assert!(
            (diamond.stats.draw_speed - 0.78).abs() < 1e-4,
            "diamond draw speed was {}, expected 0.78",
            diamond.stats.draw_speed
        );
        assert!((diamond.stats.ranged_damage - 3.0).abs() < 1e-4);
    }

    #[test]
    fn a_bow_tool_patch_carries_max_damage_only() {
        // `GearBowItem extends BowItem` (not a digger, not the sword
        // branch): no tool rules at all, so the patch is the folded
        // durability as max_damage only, like the sword branch.
        let patch = tool_patch(&bow_record("diamond", "wood", "string"));
        assert_eq!(patch.len(), 2);
        assert_eq!(
            patch[0],
            ("minecraft:max_damage".to_owned(), Value::Int(1561))
        );
        assert_eq!(patch_enchantable(&patch), Some(6));
    }

    #[test]
    fn a_bow_is_not_rescaled_and_is_not_an_area_tool() {
        let diamond = bow_record("diamond", "wood", "string");
        assert!((speed_factor(&diamond) - 1.0).abs() < 1e-6);
        assert!((rescaled_speed(&diamond, 20.0) - 20.0).abs() < 1e-4);
        assert!(!is_area_tool(BOW));
    }

    #[test]
    fn bow_draw_delay_and_shot_follow_the_gear_bow_formulas() {
        // `GearRangedWeapon.getDrawDelay` clamped by `GearBowItem` to
        // [10, 100]: 20 / draw_speed (a non-positive speed counts as 1).
        let iron = bow_record("iron", "wood", "string");
        let diamond = bow_record("diamond", "wood", "string");
        assert!((bow_draw_delay(iron.stats.draw_speed) - 20.0 / 1.11).abs() < 1e-3);
        assert!((bow_draw_delay(diamond.stats.draw_speed) - 20.0 / 0.78).abs() < 1e-3);
        assert!((bow_draw_delay(0.0) - 20.0).abs() < 1e-4);
        assert!((bow_draw_delay(-1.0) - 20.0).abs() < 1e-4);
        assert!((bow_draw_delay(100.0) - 10.0).abs() < 1e-4);

        // `GearBowItem.getArrowVelocity` at a 24-tick hold, and
        // `createProjectile`'s base damage: vanilla ammo (1.0) + the
        // bow's folded ranged_damage, replacing the arrow's base.
        let (iron_vf, iron_damage) = bow_shot(&iron.stats, 24, 1.0).expect("iron shot");
        assert!((iron_vf - 1.0).abs() < 1e-4);
        assert!((iron_damage - 3.0).abs() < 1e-4);
        let (diamond_vf, diamond_damage) = bow_shot(&diamond.stats, 24, 1.0).expect("diamond shot");
        let f = 24.0f32 / (20.0 / 0.78);
        let want = ((f * f + 2.0 * f) / 3.0).min(1.0);
        assert!(
            (diamond_vf - want).abs() < 1e-4,
            "diamond velocity factor was {diamond_vf}, expected {want}"
        );
        assert!((diamond_damage - 4.0).abs() < 1e-4);
        // No charge, no shot (the vanilla vf >= 0.1 floor).
        assert_eq!(bow_shot(&iron.stats, 0, 1.0), None);
        assert_eq!(bow_shot(&iron.stats, 1, 1.0), None);
    }

    #[test]
    fn a_bow_record_round_trips() {
        let record = bow_record("iron", "wood", "string");
        let fields = record.encode();
        assert_eq!(GearRecord::decode(&fields), Ok(record));
    }

    fn crossbow_record(limbs: &str, rod: &str, cord: &str) -> GearRecord {
        let stats = assemble_crossbow(
            &material(limbs).expect("crossbow limbs material"),
            &material(rod).expect("crossbow rod material"),
            &material(cord).expect("crossbow cord material"),
        )
        .expect("the crossbow assembles");
        GearRecord {
            gear_type: CROSSBOW.to_owned(),
            parts: vec![
                (PartType::Main, format!("silentgear:{limbs}")),
                (PartType::Rod, format!("silentgear:{rod}")),
                (PartType::Cord, format!("silentgear:{cord}")),
            ],
            stats,
        }
    }

    #[test]
    fn crossbow_fold_with_the_limbs_ranged_add_two() {
        // Jar `silentgear_parts/crossbow_limbs.json`: enchantment_value
        // MULTIPLY_BASE -0.45 and draw_speed ADD 1.0 like the bow limbs,
        // but ranged_damage ADD **2.0** (the bow's is 1.0 — verified
        // from the jar, not inherited); the string cord adds draw_speed
        // MULTIPLY_BASE 0.1. Iron: 250/6/8, draw 1.11, ranged 1 + 2 = 3.
        // Diamond: 1561/8/6, draw 0.78, ranged 2 + 2 = 4.
        let iron = crossbow_record("iron", "wood", "string");
        assert_eq!(supported(&iron), Ok(()));
        assert_eq!(iron.gear_type, CROSSBOW);
        assert_eq!(iron.stats.durability, 250);
        assert!((iron.stats.harvest_speed - 6.0).abs() < 1e-4);
        assert_eq!(iron.stats.enchantment_value, 8);
        assert_eq!(iron.stats.harvest_tier, HarvestTier::Iron);
        assert!(
            (iron.stats.draw_speed - 1.11).abs() < 1e-4,
            "iron draw speed was {}, expected 1.11",
            iron.stats.draw_speed
        );
        assert!((iron.stats.ranged_damage - 3.0).abs() < 1e-4);

        let diamond = crossbow_record("diamond", "wood", "string");
        assert_eq!(supported(&diamond), Ok(()));
        assert_eq!(diamond.stats.durability, 1561);
        assert!((diamond.stats.harvest_speed - 8.0).abs() < 1e-4);
        assert_eq!(diamond.stats.enchantment_value, 6);
        assert_eq!(diamond.stats.harvest_tier, HarvestTier::Diamond);
        assert!(
            (diamond.stats.draw_speed - 0.78).abs() < 1e-4,
            "diamond draw speed was {}, expected 0.78",
            diamond.stats.draw_speed
        );
        assert!((diamond.stats.ranged_damage - 4.0).abs() < 1e-4);
    }

    #[test]
    fn a_crossbow_tool_patch_carries_max_damage_only() {
        // `GearCrossbowItem extends CrossbowItem` (not a digger): no
        // tool rules, so the patch is max_damage only, like the bow.
        let patch = tool_patch(&crossbow_record("diamond", "wood", "string"));
        assert_eq!(patch.len(), 2);
        assert_eq!(
            patch[0],
            ("minecraft:max_damage".to_owned(), Value::Int(1561))
        );
        assert_eq!(patch_enchantable(&patch), Some(6));
    }

    #[test]
    fn a_crossbow_is_not_rescaled_and_is_not_an_area_tool() {
        let diamond = crossbow_record("diamond", "wood", "string");
        assert!((speed_factor(&diamond) - 1.0).abs() < 1e-6);
        assert!((rescaled_speed(&diamond, 20.0) - 20.0).abs() < 1e-4);
        assert!(!is_area_tool(CROSSBOW));
    }

    #[test]
    fn crossbow_charge_time_and_shot_follow_the_jar_formulas() {
        // Jar `GearCrossbowItem.getChargeTime`:
        // round(clamp(25 / draw_speed, 5, 50)) — iron 23, diamond 32.
        let iron = crossbow_record("iron", "wood", "string");
        let diamond = crossbow_record("diamond", "wood", "string");
        assert_eq!(crossbow_charge_ticks(iron.stats.draw_speed), 23);
        assert_eq!(crossbow_charge_ticks(diamond.stats.draw_speed), 32);
        assert_eq!(crossbow_charge_ticks(100.0), 5);
        assert_eq!(crossbow_charge_ticks(0.1), 50);
        assert_eq!(crossbow_charge_ticks(0.0), 25);
        assert_eq!(crossbow_charge_ticks(-1.0), 25);

        // `createProjectile`: vanilla power 3.15, base damage =
        // super.getBaseDamage() - 1 + folded ranged_damage = 1.0 +
        // ranged for a vanilla arrow (iron 4.0, diamond 5.0); a hold
        // under the charge time shoots nothing.
        let (iron_power, iron_damage) =
            crossbow_shot(&iron.stats, 23, 1.0).expect("iron charged shot");
        assert!((iron_power - 3.15).abs() < 1e-4);
        assert!((iron_damage - 4.0).abs() < 1e-4);
        assert_eq!(crossbow_shot(&iron.stats, 22, 1.0), None);
        let (diamond_power, diamond_damage) =
            crossbow_shot(&diamond.stats, 32, 1.0).expect("diamond charged shot");
        assert!((diamond_power - 3.15).abs() < 1e-4);
        assert!((diamond_damage - 5.0).abs() < 1e-4);
        assert_eq!(crossbow_shot(&diamond.stats, 24, 1.0), None);
        assert_eq!(crossbow_shot(&iron.stats, -1, 1.0), None);
    }

    #[test]
    fn a_crossbow_record_round_trips() {
        let record = crossbow_record("iron", "wood", "string");
        let fields = record.encode();
        assert_eq!(GearRecord::decode(&fields), Ok(record));
    }

    fn shield_record(plate: &str, rod: &str) -> GearRecord {
        let stats = assemble_shield(
            &material(plate).expect("shield plate material"),
            &material(rod).expect("shield rod material"),
        )
        .expect("the shield assembles");
        GearRecord {
            gear_type: SHIELD.to_owned(),
            parts: vec![
                (PartType::Main, format!("silentgear:{plate}")),
                (PartType::Rod, format!("silentgear:{rod}")),
            ],
            stats,
        }
    }

    #[test]
    fn shield_fold_is_armor_durability_times_the_jar_multiplier() {
        // Jar `silentgear_parts/shield_plate.json`: repair_efficiency
        // 1.0 only — NO fold modifiers on any driven stat. Jar
        // `GearTypes.SHIELD`: durability stat ARMOR_DURABILITY,
        // multiplier 22.466667f (337/15). Iron armor_durability 15 ->
        // 337; diamond 33 -> round(741.4) = 741. Enchantment/harvest
        // fold plain (14/6 iron, 10/8 diamond).
        let iron = shield_record("iron", "wood");
        assert_eq!(supported(&iron), Ok(()));
        assert_eq!(iron.gear_type, SHIELD);
        assert_eq!(iron.stats.durability, 337);
        assert!((iron.stats.harvest_speed - 6.0).abs() < 1e-4);
        assert_eq!(iron.stats.enchantment_value, 14);
        assert_eq!(iron.stats.harvest_tier, HarvestTier::Iron);

        let diamond = shield_record("diamond", "wood");
        assert_eq!(supported(&diamond), Ok(()));
        assert_eq!(diamond.stats.durability, 741);
        assert!((diamond.stats.harvest_speed - 8.0).abs() < 1e-4);
        assert_eq!(diamond.stats.enchantment_value, 10);
        assert_eq!(diamond.stats.harvest_tier, HarvestTier::Diamond);
    }

    #[test]
    fn a_shield_tool_patch_carries_max_damage_only() {
        // `GearShieldItem extends ShieldItem` (not a digger, not
        // armour): no tool rules and no worn rows, so the patch is
        // max_damage only, like the sword/bow/crossbow; the template's
        // own blocks_attacks component carries the blocking.
        let patch = tool_patch(&shield_record("diamond", "wood"));
        assert_eq!(patch.len(), 2);
        assert_eq!(
            patch[0],
            ("minecraft:max_damage".to_owned(), Value::Int(741))
        );
        assert_eq!(patch_enchantable(&patch), Some(10));
    }

    #[test]
    fn a_shield_is_not_rescaled_and_is_not_an_area_tool() {
        let diamond = shield_record("diamond", "wood");
        assert!((speed_factor(&diamond) - 1.0).abs() < 1e-6);
        assert!((rescaled_speed(&diamond, 20.0) - 20.0).abs() < 1e-4);
        assert!(!is_area_tool(SHIELD));
    }

    #[test]
    fn a_shield_record_round_trips() {
        let record = shield_record("iron", "wood");
        let fields = record.encode();
        assert_eq!(GearRecord::decode(&fields), Ok(record));
    }

    fn fishing_rod_record(reel: &str, rod: &str, cord: &str) -> GearRecord {
        let stats = assemble_fishing_rod(
            &material(reel).expect("fishing reel material"),
            &material(rod).expect("fishing rod material"),
            &material(cord).expect("fishing cord material"),
        )
        .expect("the fishing rod assembles");
        GearRecord {
            gear_type: FISHING_ROD.to_owned(),
            parts: vec![
                (PartType::Main, format!("silentgear:{reel}")),
                (PartType::Rod, format!("silentgear:{rod}")),
                (PartType::Cord, format!("silentgear:{cord}")),
            ],
            stats,
        }
    }

    #[test]
    fn fishing_rod_fold_is_the_reel_parts_multiply_base_fold() {
        // Jar `silentgear_parts/fishing_reel_and_hook.json`: durability
        // MULTIPLY_BASE -0.5, enchantment MULTIPLY_BASE -0.75 (attack ADD
        // and repair efficiency not driven). Durability stat is the plain
        // DURABILITY (no multiplier, no override in `GearTypes.FISHING_ROD`).
        // Iron: 250 x 0.5 = 125, enchantment 14 x 0.25 = 3.5 -> 4.
        // Diamond: 1561 x 0.5 = 780.5 -> 781, enchantment 10 x 0.25 = 2.5 -> 3.
        let iron = fishing_rod_record("iron", "wood", "string");
        assert_eq!(supported(&iron), Ok(()));
        assert_eq!(iron.gear_type, FISHING_ROD);
        assert_eq!(iron.stats.durability, 125);
        assert!((iron.stats.harvest_speed - 6.0).abs() < 1e-4);
        assert_eq!(iron.stats.enchantment_value, 4);
        assert_eq!(iron.stats.harvest_tier, HarvestTier::Iron);

        let diamond = fishing_rod_record("diamond", "wood", "string");
        assert_eq!(supported(&diamond), Ok(()));
        assert_eq!(diamond.stats.durability, 781);
        assert!((diamond.stats.harvest_speed - 8.0).abs() < 1e-4);
        assert_eq!(diamond.stats.enchantment_value, 3);
        assert_eq!(diamond.stats.harvest_tier, HarvestTier::Diamond);
    }

    #[test]
    fn a_fishing_rod_tool_patch_carries_max_damage_only() {
        // `GearFishingRodItem extends FishingRodItem` (not a digger):
        // no tool rules and no worn rows, so the patch is max_damage
        // only, like the sword/bow/crossbow/shield; the template's own
        // cast path carries the fishing.
        let patch = tool_patch(&fishing_rod_record("diamond", "wood", "string"));
        assert_eq!(patch.len(), 2);
        assert_eq!(
            patch[0],
            ("minecraft:max_damage".to_owned(), Value::Int(781))
        );
        assert_eq!(patch_enchantable(&patch), Some(3));
    }

    #[test]
    fn a_fishing_rod_is_not_rescaled_and_is_not_an_area_tool() {
        let diamond = fishing_rod_record("diamond", "wood", "string");
        assert!((speed_factor(&diamond) - 1.0).abs() < 1e-6);
        assert!((rescaled_speed(&diamond, 20.0) - 20.0).abs() < 1e-4);
        assert!(!is_area_tool(FISHING_ROD));
    }

    #[test]
    fn a_fishing_rod_record_round_trips() {
        let record = fishing_rod_record("iron", "wood", "string");
        let fields = record.encode();
        assert_eq!(GearRecord::decode(&fields), Ok(record));
    }

    fn trident_record(prongs: &str, rod: &str) -> GearRecord {
        let stats = assemble_trident(
            &material(prongs).expect("trident prongs material"),
            &material(rod).expect("trident rod material"),
        )
        .expect("the trident assembles");
        GearRecord {
            gear_type: TRIDENT.to_owned(),
            parts: vec![
                (PartType::Main, format!("silentgear:{prongs}")),
                (PartType::Rod, format!("silentgear:{rod}")),
            ],
            stats,
        }
    }

    #[test]
    fn trident_fold_is_the_plain_fold() {
        // Jar `silentgear_parts/trident_prongs.json` carries attack/draw/
        // ranged ADDs only — no durability, harvest-speed or enchantment
        // modifiers — and `GearTypes.TRIDENT` sets no durability stat
        // or multiplier, so the fold is the plain DURABILITY fold:
        // iron 250/6/14/iron, diamond 1561/8/10/diamond (the sickle shape,
        // verified from the jar for this slice, not inherited).
        let iron = trident_record("iron", "wood");
        assert_eq!(supported(&iron), Ok(()));
        assert_eq!(iron.gear_type, TRIDENT);
        assert_eq!(iron.stats.durability, 250);
        assert!((iron.stats.harvest_speed - 6.0).abs() < 1e-4);
        assert_eq!(iron.stats.enchantment_value, 14);
        assert_eq!(iron.stats.harvest_tier, HarvestTier::Iron);
        // Throw drivers (jar prongs ADDs on the projectile set): iron
        // draw 0.1+1.0, ranged 1.0+1.0, attack 2.0+4.0, speed 1.0.
        assert!((iron.stats.draw_speed - 1.1).abs() < 1e-4);
        assert!((iron.stats.ranged_damage - 2.0).abs() < 1e-4);
        assert!((iron.stats.attack_damage - 6.0).abs() < 1e-4);
        assert!((iron.stats.projectile_speed - 1.0).abs() < 1e-4);

        let diamond = trident_record("diamond", "wood");
        assert_eq!(supported(&diamond), Ok(()));
        assert_eq!(diamond.stats.durability, 1561);
        assert!((diamond.stats.harvest_speed - 8.0).abs() < 1e-4);
        assert_eq!(diamond.stats.enchantment_value, 10);
        assert_eq!(diamond.stats.harvest_tier, HarvestTier::Diamond);
        assert!((diamond.stats.draw_speed - 0.8).abs() < 1e-4);
        assert!((diamond.stats.ranged_damage - 3.0).abs() < 1e-4);
        assert!((diamond.stats.attack_damage - 7.0).abs() < 1e-4);
        assert!((diamond.stats.projectile_speed - 0.9).abs() < 1e-4);
    }

    #[test]
    fn trident_throw_drivers_follow_the_jar_formulas() {
        // `GearTridentItem.getUseTimeRequiredToThrow`: floor(10/draw),
        // a zero/non-finite draw counting as 1.
        assert_eq!(trident_throw_time(1.1), 9);
        assert_eq!(trident_throw_time(0.8), 12);
        assert_eq!(trident_throw_time(0.0), 10);
        assert_eq!(trident_throw_time(f32::NAN), 10);
        // `getProjectileSpeedMultiplier` → velocity clamp(2.5×mult, 0, 4).
        assert!((trident_projectile_velocity(1.0) - 2.5).abs() < 1e-6);
        assert!((trident_projectile_velocity(0.9) - 2.25).abs() < 1e-6);
        assert!((trident_projectile_velocity(0.0) - 2.5).abs() < 1e-6);
        assert_eq!(trident_projectile_velocity(100.0), 4.0);
        // `getProjectileAttackDamage`: attack × (1 + (ranged−1)/4).
        let iron = trident_record("iron", "wood");
        assert!((trident_projectile_damage(&iron.stats) - 7.5).abs() < 1e-4);
        let diamond = trident_record("diamond", "wood");
        assert!((trident_projectile_damage(&diamond.stats) - 10.5).abs() < 1e-4);
        // A shot needs the folded charge: iron 8 ticks is not enough, 9 is.
        assert_eq!(trident_shot(&iron.stats, 8), None);
        assert_eq!(trident_shot(&iron.stats, 9), Some(2.5));
        assert_eq!(trident_shot(&diamond.stats, 11), None);
        assert!((trident_shot(&diamond.stats, 12).expect("charged") - 2.25).abs() < 1e-6);
    }

    #[test]
    fn a_trident_tool_patch_carries_max_damage_only() {
        // `GearTridentItem extends TridentItem` (not a digger): no tool
        // rules and no worn rows, so the patch is max_damage only, like
        // the sword/bow/crossbow/shield/fishing rod.
        let patch = tool_patch(&trident_record("diamond", "wood"));
        assert_eq!(patch.len(), 2);
        assert_eq!(
            patch[0],
            ("minecraft:max_damage".to_owned(), Value::Int(1561))
        );
        assert_eq!(patch_enchantable(&patch), Some(10));
    }

    #[test]
    fn a_trident_is_not_rescaled_and_is_not_an_area_tool() {
        let diamond = trident_record("diamond", "wood");
        assert!((speed_factor(&diamond) - 1.0).abs() < 1e-6);
        assert!((rescaled_speed(&diamond, 20.0) - 20.0).abs() < 1e-4);
        assert!(!is_area_tool(TRIDENT));
    }

    #[test]
    fn a_trident_record_round_trips() {
        let record = trident_record("iron", "wood");
        let fields = record.encode();
        assert_eq!(GearRecord::decode(&fields), Ok(record));
    }

    #[test]
    fn a_trident_is_an_attacking_gear() {
        // `GearTypes.TRIDENT` is a HYBRID_WEAPON, a weapon in the ATTACK
        // property group. Upstream `GearHelper.isAttackingItem` matches only
        // MELEE_WEAPON or HARVEST_TOOL, so a trident's folded attack never
        // reaches its attribute rows - an upstream defect this port fixes,
        // see the attackfold-trident derivation.
        assert!(
            is_attacking_gear(TRIDENT),
            "the trident is an attacking gear"
        );
        assert!(!is_attacking_gear(SHIELD), "the shield is not");
        assert!(!is_attacking_gear(ARROW), "the arrow is not");
    }

    #[test]
    fn the_tridents_attack_pair_folds_from_its_prongs() {
        // The prongs' own ADDs (jar `trident_prongs.json`: attack_damage
        // ADD 4.0, attack_speed ADD 1.1) join the material AVERAGE fold:
        // damage iron 2.0+4.0 = 6.0 / diamond 3.0+4.0 = 7.0, speed
        // 0.0+1.1 = 1.1. The damage values are the throw readout's too (one
        // ATTACK_DAMAGE property upstream), so this fold cannot drop the 4.0.
        let iron = trident_record("iron", "wood");
        assert!((iron.stats.attack_damage - 6.0).abs() < 1e-4);
        assert!((iron.stats.attack_speed - 1.1).abs() < 1e-4);
        let diamond = trident_record("diamond", "wood");
        assert!((diamond.stats.attack_damage - 7.0).abs() < 1e-4);
        assert!((diamond.stats.attack_speed - 1.1).abs() < 1e-4);
        // The 26.3 `minecraft:trident` template rows (8.0 / -2.9000000953674316,
        // measured items.json) are replaced: the diamond trident reads
        // 7.0 / -2.9.
        let row = |kind: &str, id: &str, amount: f64| {
            Value::Compound(vec![
                ("type".to_owned(), Value::Str(kind.to_owned())),
                ("id".to_owned(), Value::Str(id.to_owned())),
                ("amount".to_owned(), Value::Double(amount)),
                ("operation".to_owned(), Value::Str("add_value".to_owned())),
                ("slot".to_owned(), Value::Str("mainhand".to_owned())),
            ])
        };
        let template = vec![
            row(
                "minecraft:attack_damage",
                "minecraft:base_attack_damage",
                8.0,
            ),
            row(
                "minecraft:attack_speed",
                "minecraft:base_attack_speed",
                -2.900_000_095_367_431_6,
            ),
        ];
        let rows = attack_attribute_rows(
            &template,
            diamond.stats.attack_damage,
            diamond.stats.attack_speed,
        );
        let amount = |id: &str| {
            rows.iter()
                .find_map(|row| match row {
                    Value::Compound(fields)
                        if fields.iter().any(|(key, value)| {
                            key == "id" && *value == Value::Str(id.to_owned())
                        }) =>
                    {
                        fields
                            .iter()
                            .find_map(|(key, value)| match (key.as_str(), value) {
                                ("amount", Value::Double(amount)) => Some(*amount),
                                _ => None,
                            })
                    }
                    _ => None,
                })
                .expect("the row is present")
        };
        assert!((amount("minecraft:base_attack_damage") - 7.0).abs() < 1e-4);
        assert!((amount("minecraft:base_attack_speed") + 2.9).abs() < 1e-4);
    }

    fn arrow_record(heads: &str, rod: &str, fletching: &str) -> GearRecord {
        let stats = assemble_arrow(
            &material(heads).expect("arrow heads material"),
            &material(rod).expect("arrow rod material"),
            &material(fletching).expect("arrow fletching material"),
        )
        .expect("the arrow assembles");
        GearRecord {
            gear_type: ARROW.to_owned(),
            parts: vec![
                (PartType::Main, format!("silentgear:{heads}")),
                (PartType::Rod, format!("silentgear:{rod}")),
                (PartType::Fletching, format!("silentgear:{fletching}")),
            ],
            stats,
        }
    }

    #[test]
    fn arrow_fold_values_and_stack_counts_follow_the_jar() {
        // Jar: `arrow_heads` main + wood rod + feather fletching. The heads
        // part's only modifier is enchantment MULTIPLY_TOTAL 0.0 (a no-op:
        // the total is multiplied by 1 + 0.0); the fletching part carries
        // none. Feather's fletching section folds accuracy 1.1 / speed 0.9
        // with the heads' speed by weighted average; ranged/durability come
        // from the heads material alone (neither other part carries them).
        // Iron: durability 250 -> round(250/32.5) = 8 arrows; speed is the
        // weighted average of 1.0 (weight 1.5) and 0.9 (weight 1.45) =
        // 0.9508. Diamond: 1561 -> 48 arrows, speed 0.9/0.9 = 0.9.
        let iron = arrow_record("iron", "wood", "feather");
        assert_eq!(supported(&iron), Ok(()));
        assert_eq!(iron.gear_type, ARROW);
        assert_eq!(iron.stats.durability, 250);
        assert_eq!(arrow_stack_count(iron.stats.durability), 8);
        assert!((iron.stats.ranged_damage - 1.0).abs() < 1e-4);
        assert!((iron.stats.projectile_speed - 0.9508).abs() < 1e-4);
        assert!((iron.stats.projectile_accuracy - 1.1).abs() < 1e-4);
        assert!((iron.stats.harvest_speed - 6.0).abs() < 1e-4);
        assert_eq!(iron.stats.enchantment_value, 14);
        assert_eq!(iron.stats.harvest_tier, HarvestTier::Iron);

        let diamond = arrow_record("diamond", "wood", "feather");
        assert_eq!(diamond.stats.durability, 1561);
        assert_eq!(arrow_stack_count(diamond.stats.durability), 48);
        assert!((diamond.stats.ranged_damage - 2.0).abs() < 1e-4);
        assert!((diamond.stats.projectile_speed - 0.9).abs() < 1e-4);
        assert!((diamond.stats.projectile_accuracy - 1.1).abs() < 1e-4);
        assert_eq!(diamond.stats.enchantment_value, 10);
        assert_eq!(diamond.stats.harvest_tier, HarvestTier::Diamond);

        // `GearArrowItem.construct`: clamp(round(durability / 32.5), 1, 64).
        assert_eq!(arrow_stack_count(0), 1);
        assert_eq!(arrow_stack_count(32), 1);
        assert_eq!(arrow_stack_count(100_000), 64);
    }

    #[test]
    fn a_gear_arrow_drives_the_existing_bow_and_crossbow_shots() {
        // `GearRangedWeapon.getArrowDamage`: a gear ammo contributes its
        // folded ranged_damage where a vanilla arrow contributes 1.0. The
        // port's existing shot functions take that contribution as their
        // ammo parameter, so the iron gear arrow (1.0) totals the same as
        // vanilla ammo and the diamond gear arrow (2.0) adds exactly +1.0.
        let iron_bow = {
            let stats = assemble_bow(
                &material("iron").expect("iron"),
                &material("wood").expect("wood"),
                &material("string").expect("string"),
            )
            .expect("the bow assembles");
            GearStats { ..stats }
        };
        let iron_arrow = arrow_record("iron", "wood", "feather");
        let diamond_arrow = arrow_record("diamond", "wood", "feather");
        // A hold past the iron bow's draw delay (20/1.11 = 18.02 ticks).
        let (_, vanilla_base) = bow_shot(&iron_bow, 40, 1.0).expect("charged");
        let (_, iron_base) =
            bow_shot(&iron_bow, 40, iron_arrow.stats.ranged_damage).expect("charged");
        let (_, diamond_base) =
            bow_shot(&iron_bow, 40, diamond_arrow.stats.ranged_damage).expect("charged");
        assert!((vanilla_base - 3.0).abs() < 1e-4);
        assert!((iron_base - 3.0).abs() < 1e-4);
        assert!((diamond_base - 4.0).abs() < 1e-4);

        let iron_crossbow = assemble_crossbow(
            &material("iron").expect("iron"),
            &material("wood").expect("wood"),
            &material("string").expect("string"),
        )
        .expect("the crossbow assembles");
        // A hold past the iron crossbow's 23-tick charge.
        let (_, cb_base) =
            crossbow_shot(&iron_crossbow, 40, diamond_arrow.stats.ranged_damage).expect("charged");
        assert!((cb_base - 5.0).abs() < 1e-4);
        // The arrow entity's velocity multiplier is the folded projectile
        // speed (`GearArrowEntity.shootFromRotation`).
        assert!((arrow_speed_multiplier(&iron_arrow.stats) - 0.9508).abs() < 1e-4);
    }

    #[test]
    fn an_arrow_patch_is_empty_and_it_is_not_rescaled() {
        // `minecraft:arrow` carries no max_damage/tool/enchantable: the
        // folded block lives only in the gear component, so assembly writes
        // no vanilla patch, and there is no mining to rescale.
        let diamond = arrow_record("diamond", "wood", "feather");
        assert!(tool_patch(&diamond).is_empty());
        assert!((speed_factor(&diamond) - 1.0).abs() < 1e-6);
        assert!(!is_area_tool(ARROW));
        assert_eq!(
            stats_line_with_damage(&diamond, 0),
            "durability=1561/1561 harvest_speed=8 enchantment_value=10 tier=diamond ranged_damage=2 projectile_speed=0.9 projectile_accuracy=1.1"
        );
    }

    #[test]
    fn an_arrow_record_round_trips() {
        let record = arrow_record("iron", "wood", "feather");
        let fields = record.encode();
        assert_eq!(GearRecord::decode(&fields), Ok(record));
    }

    fn trait_level(traits: &[AggregatedTrait], id: &str) -> Option<u32> {
        traits
            .iter()
            .find(|trait_| trait_.id == id)
            .map(|trait_| trait_.level)
    }

    #[test]
    fn a_gold_pickaxe_carries_soft_but_brilliant_is_ratio_gated_off() {
        // Jar gold main: brilliant L1 (material_ratio 0.7 — one of two parts
        // carries it, ratio 0.5, so filtered), malleable L1, soft L3
        // (definition condition gear_type tool, met by a pickaxe); wood rod
        // flexible L2. Aggregation (`TraitListProperty.computeTraits`):
        // total instances 4, each trait on one instance, divisor 1.
        let gold = material("gold").expect("gold");
        let wood = material("wood").expect("wood");
        let traits = gear_traits(&[(PartType::Main, gold), (PartType::Rod, wood)], PICKAXE);
        assert_eq!(
            trait_level(&traits, "silentgear:soft"),
            Some(3),
            "{traits:?}"
        );
        assert_eq!(trait_level(&traits, "silentgear:malleable"), Some(1));
        assert_eq!(trait_level(&traits, "silentgear:flexible"), Some(2));
        assert_eq!(trait_level(&traits, "silentgear:brilliant"), None);
    }

    #[test]
    fn lustrous_is_on_a_diamond_pickaxe_and_off_a_diamond_sword() {
        // Diamond main lustrous: instance condition or(material_count>=3,
        // material_ratio>=0.5) — ratio 1/2 met — plus definition condition
        // gear_type harvest_tool: the pickaxe matches, the sword
        // (melee_weapon) does not.
        let diamond = material("diamond").expect("diamond");
        let wood = material("wood").expect("wood");
        let parts = [(PartType::Main, diamond), (PartType::Rod, wood)];
        let pickaxe = gear_traits(&parts, PICKAXE);
        assert_eq!(
            trait_level(&pickaxe, "silentgear:lustrous"),
            Some(1),
            "{pickaxe:?}"
        );
        assert_eq!(trait_level(&pickaxe, "silentgear:brittle"), Some(2));
        let sword = gear_traits(&parts, SWORD);
        assert_eq!(
            trait_level(&sword, "silentgear:lustrous"),
            None,
            "{sword:?}"
        );
        assert_eq!(trait_level(&sword, "silentgear:brittle"), Some(2));
    }

    #[test]
    fn snow_walker_is_boots_only() {
        // Leather main snow_walker carries the instance condition
        // gear_type boots; the same parts on a helmet filter it out.
        let leather = material("leather").expect("leather");
        let parts = [(PartType::Main, leather), (PartType::Lining, leather)];
        let boots = gear_traits(&parts, BOOTS);
        assert_eq!(
            trait_level(&boots, "silentgear:snow_walker"),
            Some(1),
            "{boots:?}"
        );
        assert_eq!(trait_level(&boots, "silentgear:flexible"), Some(4));
        let helmet = gear_traits(&parts, HELMET);
        assert_eq!(
            trait_level(&helmet, "silentgear:snow_walker"),
            None,
            "{helmet:?}"
        );
    }

    #[test]
    fn soft_slows_a_worn_gold_tool_by_the_damage_ratio() {
        // Upstream bonus (`NumberPropertyModifierTraitEffect.StatMod`):
        // multiplier * level * damageRatio * original value, with
        // damageRatio = damage / folded durability (`GearData`): soft is
        // -0.15 per level, multiply_damage_ratio and
        // multiply_original_value, so a pristine gold tool (ratio 0) is
        // unmodified and a worn one slows.
        assert!(
            (number_property_bonus("silentgear:soft", 3, Property::HarvestSpeed, 12.0, 0.0) - 0.0)
                .abs()
                < 1e-6
        );
        assert!(
            (number_property_bonus(
                "silentgear:soft",
                3,
                Property::HarvestSpeed,
                12.0,
                5.0 / 32.0
            ) + 0.84375)
                .abs()
                < 1e-6
        );
        assert!(
            (number_property_bonus("silentgear:soft", 3, Property::HarvestSpeed, 12.0, 1.0) + 5.4)
                .abs()
                < 1e-6
        );
        // The whole jar table is carried, not just soft.
        assert!(
            (number_property_bonus("silentgear:accelerate", 2, Property::HarvestSpeed, 8.0, 0.5)
                - 2.0)
                .abs()
                < 1e-6
        );
        assert!(
            (number_property_bonus("silentgear:dulling", 1, Property::HarvestSpeed, 8.0, 1.0)
                + 1.0)
                .abs()
                < 1e-6
        );
        assert!(
            (number_property_bonus("silentgear:crushing", 2, Property::Armor, 10.0, 1.0) - 1.0)
                .abs()
                < 1e-6
        );
        assert!(
            (number_property_bonus("silentgear:jagged", 3, Property::HarvestSpeed, 8.0, 1.0)).abs()
                < 1e-6
        );
        let gold_record = GearRecord {
            gear_type: PICKAXE.to_owned(),
            parts: vec![
                (PartType::Main, "silentgear:gold".to_owned()),
                (PartType::Rod, "silentgear:wood".to_owned()),
            ],
            stats: assemble(&parts("gold", "wood")).expect("gold pickaxe assembles"),
        };
        assert!(
            (gold_record.stats.harvest_speed - 12.0).abs() < 1e-4,
            "{gold_record:?}"
        );
        assert!((effective_harvest_speed(&gold_record, 0) - 12.0).abs() < 1e-6);
        assert!((effective_harvest_speed(&gold_record, 5) - 11.15625).abs() < 1e-6);
        let iron_record = GearRecord {
            gear_type: PICKAXE.to_owned(),
            parts: vec![
                (PartType::Main, "silentgear:iron".to_owned()),
                (PartType::Rod, "silentgear:wood".to_owned()),
            ],
            stats: ITEM_STATS,
        };
        assert!((effective_harvest_speed(&iron_record, 100) - 6.0).abs() < 1e-6);
        assert_eq!(
            traits_readout(&iron_record),
            "traits: malleable=3, flexible=2"
        );
    }

    #[test]
    fn lustrous_light_takes_sky_or_three_quarters_block() {
        // `GearEvents.getLightForLustrousTrait`: max(sky, block * 3 / 4),
        // integer maths, each layer a stored 0..15 nibble.
        assert_eq!(lustrous_light(0, 15), 15);
        assert_eq!(lustrous_light(15, 0), 11);
        assert_eq!(lustrous_light(8, 8), 8);
        assert_eq!(lustrous_light(12, 3), 9);
        assert_eq!(lustrous_light(0, 0), 0);
        assert_eq!(lustrous_light(-4, 20), 15);
    }

    #[test]
    fn lustrous_bonus_is_four_level_light_over_fifteen() {
        // `GearEvents.getLustrousSpeedBonus`: 4 * level * light / 15.
        assert_eq!(lustrous_speed_bonus(1, 15), 4);
        assert_eq!(lustrous_speed_bonus(1, 0), 0);
        assert_eq!(lustrous_speed_bonus(1, 14), 3);
        assert_eq!(lustrous_speed_bonus(2, 15), 8);
        assert_eq!(lustrous_speed_bonus(5, 7), 9);
        assert_eq!(lustrous_speed_bonus(0, 15), 0);
    }

    #[test]
    fn lustrous_adds_to_the_current_speed_only_when_correct() {
        // A diamond pickaxe's rescaled stone speed is its folded 8; at sky
        // light 15 lustrous 1 adds exactly 4 (12, the 4-tick dig), in
        // darkness nothing (8, the 6-tick dig). Wrong-tool digs, unreadable
        // light, a non-positive speed and gears without the trait (iron
        // pickaxe, diamond sword) are left untouched.
        let diamond = record("diamond", "wood");
        assert_eq!(lustrous_level(&diamond), 1);
        assert_eq!(
            speed_with_lustrous(&diamond, 8.0, true, Some(0), Some(15)),
            12.0
        );
        assert_eq!(
            speed_with_lustrous(&diamond, 8.0, true, Some(0), Some(0)),
            8.0
        );
        assert_eq!(
            speed_with_lustrous(&diamond, 8.0, false, Some(0), Some(15)),
            8.0
        );
        assert_eq!(
            speed_with_lustrous(&diamond, 8.0, true, None, Some(15)),
            8.0
        );
        assert_eq!(speed_with_lustrous(&diamond, 8.0, true, Some(0), None), 8.0);
        assert_eq!(
            speed_with_lustrous(&diamond, 0.0, true, Some(0), Some(15)),
            0.0
        );
        // Block light counts at three quarters: 15 -> light 11 -> +2 (44/15).
        assert_eq!(
            speed_with_lustrous(&diamond, 8.0, true, Some(15), Some(0)),
            10.0
        );
        let iron = record("iron", "wood");
        assert_eq!(lustrous_level(&iron), 0);
        assert_eq!(
            speed_with_lustrous(&iron, 6.0, true, Some(0), Some(15)),
            6.0
        );
        let mut sword = record("diamond", "wood");
        sword.gear_type = SWORD.to_owned();
        assert_eq!(lustrous_level(&sword), 0);
        assert_eq!(
            speed_with_lustrous(&sword, 8.0, true, Some(0), Some(15)),
            8.0
        );
        // The shears branch: the patch owns the rule speed (20 on cobweb),
        // and a correct dig still gains the additive bonus on top.
        let shears = shears_record("diamond", "wood");
        assert_eq!(lustrous_level(&shears), 1);
        assert_eq!(
            speed_with_lustrous(&shears, 20.0, true, Some(0), Some(15)),
            24.0
        );
        assert_eq!(
            speed_with_lustrous(&shears, 20.0, false, Some(0), Some(15)),
            20.0
        );
    }

    #[test]
    fn durability_params_carry_the_jar_chances_and_scales() {
        // Jar `silentgear_traits/*.json` durability effects (re-read this
        // slice): chance per level and the fixed scale, one effect each.
        let want = [
            ("silentgear:malleable", 0.1, -1),
            ("silentgear:flexible", 0.075, -1),
            ("silentgear:brittle", 0.1, 1),
            ("silentgear:bending", 0.075, 1),
            ("silentgear:sturdy", 0.175, -1),
        ];
        for (id, chance, scale) in want {
            let mods = durability_mods(id);
            assert_eq!(mods.len(), 1, "{id}");
            assert!((mods[0].chance_per_level - chance).abs() < 1e-6, "{id}");
            assert_eq!(mods[0].scale, scale, "{id}");
        }
        assert!(durability_mods("silentgear:lustrous").is_empty());
        assert!(durability_mods("silentgear:soft").is_empty());
        assert!(durability_mods("silentgear:unknown").is_empty());
    }

    #[test]
    fn iron_negation_rolls_malleable_then_flexible() {
        // Iron main malleable 3 (chance 0.1*3 = 0.30), wood rod flexible 2
        // (0.075*2 = 0.15), in trait-list order: each rolls on the running
        // amount, and a hit that takes it to 0 stops the sequence
        // (`DurabilityTraitEffect`'s damageTaken != 0 guard).
        let iron = record("iron", "wood");
        assert_eq!(traits_readout(&iron), "traits: malleable=3, flexible=2");
        assert_eq!(durability_roll_count(&iron), 2);
        assert_eq!(durability_adjusted_wear(&iron, 1, &[0.29, 0.99]), 0);
        assert_eq!(durability_adjusted_wear(&iron, 1, &[0.29]), 0);
        assert_eq!(durability_adjusted_wear(&iron, 1, &[0.99, 0.14]), 0);
        assert_eq!(durability_adjusted_wear(&iron, 1, &[0.99, 0.99]), 1);
        // Activation is strict: a draw equal to the chance does not fire.
        assert_eq!(durability_adjusted_wear(&iron, 1, &[0.30, 0.15]), 1);
        // Two points (the sword template's damage_per_block): both negations
        // can land in sequence.
        assert_eq!(durability_adjusted_wear(&iron, 2, &[0.0, 0.0]), 0);
        assert_eq!(durability_adjusted_wear(&iron, 2, &[0.0, 0.99]), 1);
        assert_eq!(durability_adjusted_wear(&iron, 2, &[0.99, 0.99]), 2);
    }

    #[test]
    fn brittle_adds_wear_before_flexible_subtracts_it() {
        // Diamond main brittle 2 (0.1*2 = 0.20, +1) precedes lustrous (no
        // durability effect, consumes no draw) and the wood rod's flexible 2
        // (-1 at 0.15): the running amount threads through both.
        let diamond = record("diamond", "wood");
        assert_eq!(
            traits_readout(&diamond),
            "traits: brittle=2, lustrous=1, flexible=2"
        );
        assert_eq!(durability_roll_count(&diamond), 2);
        assert_eq!(durability_adjusted_wear(&diamond, 1, &[0.19, 0.99]), 2);
        assert_eq!(durability_adjusted_wear(&diamond, 1, &[0.19, 0.14]), 1);
        assert_eq!(durability_adjusted_wear(&diamond, 1, &[0.99, 0.14]), 0);
        assert_eq!(durability_adjusted_wear(&diamond, 1, &[0.99, 0.99]), 1);
        assert_eq!(durability_adjusted_wear(&diamond, 1, &[0.20, 0.15]), 1);
        // On a two-point wear (sword/dagger template) brittle still adds first.
        let mut sword = record("diamond", "wood");
        sword.gear_type = SWORD.to_owned();
        assert_eq!(durability_adjusted_wear(&sword, 2, &[0.19, 0.99]), 3);
        assert_eq!(durability_adjusted_wear(&sword, 2, &[0.99, 0.14]), 1);
    }

    #[test]
    fn gold_negation_uses_its_aggregated_levels() {
        // Gold main malleable 1 (0.10), wood rod flexible 2 (0.15); soft and
        // the ratio-filtered brilliant carry no durability effect and consume
        // no draw, so exactly two draws drive a wear event.
        let gold = record("gold", "wood");
        assert_eq!(durability_roll_count(&gold), 2);
        assert_eq!(durability_adjusted_wear(&gold, 1, &[0.09, 0.99]), 0);
        assert_eq!(durability_adjusted_wear(&gold, 1, &[0.5, 0.14]), 0);
        assert_eq!(durability_adjusted_wear(&gold, 1, &[0.5, 0.5]), 1);
    }

    #[test]
    fn a_diamond_rod_pickaxe_rolls_brittle_alone() {
        // Diamond main + diamond rod: brittle instances 2+5 over divisor
        // min(4/2, 2) = 2 -> round(7/2) = 4 (chance 0.1*4 = 0.40); lustrous
        // 1+4 -> round(5/2) = 3. No flexible anywhere, so wear only ever
        // stays or grows: the opposite-sign leg's gear.
        let diamond = record("diamond", "diamond");
        assert_eq!(traits_readout(&diamond), "traits: brittle=4, lustrous=3");
        assert_eq!(durability_roll_count(&diamond), 1);
        assert_eq!(durability_adjusted_wear(&diamond, 1, &[0.39]), 2);
        assert_eq!(durability_adjusted_wear(&diamond, 1, &[0.40]), 1);
        assert_eq!(durability_adjusted_wear(&diamond, 1, &[0.99]), 1);
    }

    #[test]
    fn a_gear_with_no_durability_trait_wears_exactly() {
        // Stone main (ancient only) + leather rod (no trait instances in a
        // used section): no durability effect exists, so draws are never
        // consulted and the wear amount passes through untouched. The lone
        // ancient instance aggregates over divisor min(1/2, 1) = 0.5, so
        // round(1/0.5) = 2 (upstream `computeTraits`).
        let stone = record("stone", "leather");
        assert_eq!(traits_readout(&stone), "traits: ancient=2");
        assert_eq!(durability_roll_count(&stone), 0);
        assert_eq!(durability_adjusted_wear(&stone, 1, &[0.0]), 1);
        assert_eq!(durability_adjusted_wear(&stone, 2, &[0.0, 0.0]), 2);
        assert_eq!(durability_adjusted_wear(&stone, 1, &[]), 1);
    }

    #[test]
    fn a_zero_or_negative_wear_amount_is_untouched() {
        // `damage_item`'s contract: 0 or less leaves the item whole; the
        // trait sequence never rolls on a non-positive amount.
        let iron = record("iron", "wood");
        assert_eq!(durability_adjusted_wear(&iron, 0, &[0.0, 0.0]), 0);
        assert_eq!(durability_adjusted_wear(&iron, -1, &[0.0, 0.0]), -1);
    }

    #[test]
    fn ancient_bonus_is_a_quarter_of_the_sample_per_level_truncated() {
        // Upstream (`GearEvents.onBlockDrops`/`onXpDrop`): bonus =
        // (int)(base * 0.25 * level), float arithmetic, truncating cast.
        assert_eq!(ancient_bonus_xp(0, 1), 0);
        assert_eq!(ancient_bonus_xp(1, 1), 0);
        assert_eq!(ancient_bonus_xp(3, 1), 0);
        assert_eq!(ancient_bonus_xp(4, 1), 1);
        assert_eq!(ancient_bonus_xp(5, 1), 1);
        assert_eq!(ancient_bonus_xp(7, 1), 1);
        assert_eq!(ancient_bonus_xp(8, 1), 2);
        assert_eq!(ancient_bonus_xp(100, 1), 25);
        assert_eq!(ancient_bonus_xp(3, 5), 3);
        assert_eq!(ancient_bonus_xp(7, 2), 3);
        assert_eq!(ancient_bonus_xp(100, 0), 0);
        assert_eq!(ancient_bonus_xp(0, 5), 0);
    }

    #[test]
    fn ancient_is_on_a_stone_pickaxe_and_off_iron_sword_and_helmet() {
        // Stone main ancient L1 (definition condition gear_type tool);
        // stone+wood pickaxe instances: ancient 1, flexible 2, divisor
        // min(2/2, 1) = 1, so ancient aggregates to 1.
        let stone = record("stone", "wood");
        assert_eq!(traits_readout(&stone), "traits: ancient=1, flexible=2");
        assert_eq!(ancient_level(&stone), 1);
        // Iron carries no ancient at any used section.
        assert_eq!(ancient_level(&record("iron", "wood")), 0);
        // A sword descends melee_weapon -> weapon -> tool upstream
        // (`GearTypes`: WEAPON's parent is TOOL), so the gear_type=tool
        // definition condition matches it too: ancient applies.
        let mut sword = record("stone", "wood");
        sword.gear_type = SWORD.to_owned();
        assert_eq!(ancient_level(&sword), 1);
        // Armour likewise (the gear_type=tool condition fails).
        let helmet = GearRecord {
            gear_type: HELMET.to_owned(),
            parts: vec![
                (PartType::Main, "silentgear:stone".to_owned()),
                (PartType::Lining, "silentgear:leather".to_owned()),
            ],
            stats: assemble_helmet(
                &material("stone").expect("stone"),
                &material("leather").expect("leather"),
            )
            .expect("stone helmet assembles"),
        };
        assert_eq!(ancient_level(&helmet), 0);
    }

    #[test]
    fn xp_with_ancient_adds_the_bonus_only_with_the_trait() {
        let stone = record("stone", "wood");
        assert_eq!(xp_with_ancient(&stone, 0), 0);
        assert_eq!(xp_with_ancient(&stone, 3), 3);
        assert_eq!(xp_with_ancient(&stone, 4), 5);
        assert_eq!(xp_with_ancient(&stone, 7), 8);
        assert_eq!(xp_with_ancient(&stone, 100), 125);
        let iron = record("iron", "wood");
        assert_eq!(xp_with_ancient(&iron, 4), 4);
        assert_eq!(xp_with_ancient(&iron, 100), 100);
    }

    #[test]
    fn new_materials_fold_to_their_jar_numbers() {
        // Jar `silentgear_materials/<id>.json` main sections (plain
        // AVERAGE scalars; wood rod adds no numeric modifiers): the
        // pickaxe fold is the main material's own block.
        for (id, dur, spd, ench, tier) in [
            ("invar", 640, 7.0, 13, HarvestTier::Iron),
            ("lead", 260, 4.0, 15, HarvestTier::Iron),
            ("nickel", 380, 7.0, 12, HarvestTier::Iron),
            ("refined_iron", 512, 7.0, 15, HarvestTier::Iron),
            ("barrier", 1337, 5.0, 5, HarvestTier::Wood),
        ] {
            let stats = assemble(&parts(id, "wood")).expect("assembles");
            assert_eq!(stats.durability, dur, "{id}");
            assert!((stats.harvest_speed - spd).abs() < 1e-4, "{id} {stats:?}");
            assert_eq!(stats.enchantment_value, ench, "{id}");
            assert_eq!(stats.harvest_tier, tier, "{id}");
        }
    }

    #[test]
    fn new_material_pickaxes_carry_their_gated_traits() {
        // Aggregation over main+wood-rod instances (divisor 1 each);
        // the adamant/aquatic instance condition or(count>=3,
        // ratio>=0.35) passes at ratio 1/2.
        assert_eq!(
            traits_readout(&record("invar", "wood")),
            "traits: malleable=3, adamant=2, flexible=2"
        );
        assert_eq!(
            traits_readout(&record("lead", "wood")),
            "traits: malleable=2, aquatic=2, flexible=2"
        );
        assert_eq!(
            traits_readout(&record("nickel", "wood")),
            "traits: malleable=3, adamant=1, flexible=2"
        );
        assert_eq!(
            traits_readout(&record("refined_iron", "wood")),
            "traits: malleable=4, stellar=1, flexible=2"
        );
        // Barrier's holy carries definition condition gear_type=weapon:
        // filtered off a pickaxe (harvest_tool), on for a sword.
        assert_eq!(
            traits_readout(&record("barrier", "wood")),
            "traits: adamant=5, flexible=2"
        );
        let mut sword = record("barrier", "wood");
        sword.gear_type = SWORD.to_owned();
        assert_eq!(
            trait_level(&record_traits(&sword), "silentgear:holy"),
            Some(5)
        );
        assert_eq!(ancient_level(&sword), 0);
    }

    #[test]
    fn a_new_material_record_round_trips() {
        let invar_record = record("invar", "wood");
        let fields = invar_record.encode();
        assert_eq!(GearRecord::decode(&fields), Ok(invar_record));
        assert_eq!(supported(&record("refined_iron", "wood")), Ok(()));
    }

    #[test]
    fn invar_break_speed_rescales_to_seven() {
        // The in-game dig speed is the break-speed hook's rescale of the
        // template's 6.0 by folded/6: invar's pristine effective speed is
        // its folded 7 (no carried trait carries a harvest-speed number
        // mod), so a stone dig takes ceil(45/7) = 7 ticks, iron's 8.
        let invar = record("invar", "wood");
        let effective = effective_harvest_speed(&invar, 0);
        assert!((effective - 7.0).abs() < 1e-4, "effective {effective}");
        let rescaled = rescaled_speed_with_harvest(&invar, 6.0, effective);
        assert!((rescaled - 7.0).abs() < 1e-4, "rescaled {rescaled}");
    }

    #[test]
    fn wielder_refresh_fires_every_ten_ticks() {
        // Upstream `WielderEffectTraitEffect.inventoryTick`:
        // `tickCount % 10 != 0` returns early.
        assert!(wielder_refresh_due(0));
        assert!(!wielder_refresh_due(9));
        assert!(wielder_refresh_due(10));
        assert!(!wielder_refresh_due(19));
        assert!(wielder_refresh_due(20));
    }

    #[test]
    fn wielder_refresh_tick_reads_the_level_clock() {
        // The pin refuses `EntityRef::tick_count` for players (the
        // self-repair finding), so the wielder part takes its cadence from
        // the level's game time: the same once-per-second period as
        // upstream's `player.tickCount % 10`, phase-shifted. Exact values
        // over a decade and over a long-running world's clock.
        assert_eq!(wielder_refresh_tick(0), 0);
        assert_eq!(wielder_refresh_tick(9), 9);
        assert_eq!(wielder_refresh_tick(10), 0);
        assert_eq!(wielder_refresh_tick(19), 9);
        assert_eq!(wielder_refresh_tick(20), 0);
        assert_eq!(wielder_refresh_tick(1_234_570), 0);
        assert_eq!(wielder_refresh_tick(1_234_569), 9);
        let due: Vec<i64> = (1_234_567..1_234_587)
            .filter(|t| wielder_refresh_due(wielder_refresh_tick(*t)))
            .collect();
        assert_eq!(due, vec![1_234_570, 1_234_580]);
    }

    #[test]
    fn wielder_piece_count_levels_match_the_jar_tables() {
        // Jar `silentgear_traits/adamant.json`: resistance,
        // piece_count, duration 38, levels [1,1,1,2] (amplifier =
        // level-1). Stellar speed [0,1,2,3]: 1 piece is level 0,
        // which upstream drops (`effectLevel < 1` -> null).
        let worn4: [&[&str]; 4] = [&["silentgear:adamant"]; 4];
        assert_eq!(
            wielder_applications(&worn4),
            vec![WielderApplication {
                effect_id: "minecraft:resistance",
                duration: 38,
                amplifier: 1,
            }]
        );
        let worn3: [&[&str]; 4] = [
            &["silentgear:adamant"],
            &["silentgear:adamant"],
            &["silentgear:adamant"],
            &[],
        ];
        assert_eq!(
            wielder_applications(&worn3),
            vec![WielderApplication {
                effect_id: "minecraft:resistance",
                duration: 38,
                amplifier: 0,
            }]
        );
        let worn1: [&[&str]; 4] = [&["silentgear:stellar"], &[], &[], &[]];
        assert_eq!(
            wielder_applications(&worn1),
            vec![WielderApplication {
                effect_id: "minecraft:jump_boost",
                duration: 38,
                amplifier: 0,
            }]
        );
    }

    #[test]
    fn wielder_mixed_sets_count_the_same_trait_across_pieces() {
        // Upstream counting: worn armour stacks carrying the *same
        // trait*, any material. Two adamant + two stellar pieces:
        // resistance at 2 pieces (amp 0), stellar speed at 2 pieces
        // (level 1, amp 0) and jump at 2 pieces (level 2, amp 1).
        let worn: [&[&str]; 4] = [
            &["silentgear:adamant"],
            &["silentgear:stellar"],
            &["silentgear:adamant", "silentgear:stellar"],
            &[],
        ];
        assert_eq!(wielder_set_piece_count(&worn, "silentgear:adamant"), 2);
        assert_eq!(wielder_set_piece_count(&worn, "silentgear:stellar"), 2);
        assert_eq!(wielder_set_piece_count(&worn, "silentgear:aquatic"), 0);
        assert_eq!(
            wielder_applications(&worn),
            vec![
                WielderApplication {
                    effect_id: "minecraft:resistance",
                    duration: 38,
                    amplifier: 0,
                },
                WielderApplication {
                    effect_id: "minecraft:speed",
                    duration: 38,
                    amplifier: 0,
                },
                WielderApplication {
                    effect_id: "minecraft:jump_boost",
                    duration: 38,
                    amplifier: 1,
                },
            ]
        );
        // Aquatic is full_set_only: three pieces give nothing, four
        // give water_breathing amp 0.
        let worn3: [&[&str]; 4] = [
            &["silentgear:aquatic"],
            &["silentgear:aquatic"],
            &["silentgear:aquatic"],
            &[],
        ];
        assert!(wielder_applications(&worn3).is_empty());
        let worn4: [&[&str]; 4] = [&["silentgear:aquatic"]; 4];
        assert_eq!(
            wielder_applications(&worn4),
            vec![WielderApplication {
                effect_id: "minecraft:water_breathing",
                duration: 38,
                amplifier: 0,
            }]
        );
        let none: [&[&str]; 4] = [&[]; 4];
        assert!(wielder_applications(&none).is_empty());
    }

    #[test]
    fn invar_armour_folds_to_the_jar_numbers() {
        // Jar invar main: armor_durability 20, armor/helmet 2,
        // chestplate 8, leggings 6, boots 2, toughness 2, ench 13;
        // leather lining is traits-only. Durability multipliers
        // 11/16/15/13 (GearTypes).
        let invar = material("invar").expect("invar material");
        let leather = material("leather").expect("leather material");
        let helmet = assemble_helmet(&invar, &leather).expect("helmet");
        assert_eq!((helmet.durability, helmet.armor), (220, 2.0));
        assert_eq!(helmet.armor_toughness, 2.0);
        assert_eq!(helmet.enchantment_value, 13);
        let chest = assemble_chestplate(&invar, &leather).expect("chestplate");
        assert_eq!((chest.durability, chest.armor), (320, 8.0));
        let legs = assemble_leggings(&invar, &leather).expect("leggings");
        assert_eq!((legs.durability, legs.armor), (300, 6.0));
        let boots = assemble_boots(&invar, &leather).expect("boots");
        assert_eq!((boots.durability, boots.armor), (260, 2.0));
        // The adamant instance condition passes on invar+leather
        // armour (ratio 1/2 >= 0.35): level 2 aggregated.
        let record = GearRecord {
            gear_type: HELMET.to_owned(),
            parts: vec![
                (PartType::Main, "silentgear:invar".to_owned()),
                (PartType::Lining, "silentgear:leather".to_owned()),
            ],
            stats: helmet,
        };
        assert_eq!(
            trait_level(&record_traits(&record), "silentgear:adamant"),
            Some(2)
        );
    }

    #[test]
    fn exhausted_draws_never_activate_a_trait() {
        // The glue provisions one draw per durability roll; a missing draw
        // (no level stream to draw from) leaves that trait unfired rather
        // than guessing.
        let iron = record("iron", "wood");
        assert_eq!(durability_adjusted_wear(&iron, 1, &[]), 1);
        assert_eq!(durability_adjusted_wear(&iron, 1, &[0.99]), 1);
        assert_eq!(durability_adjusted_wear(&iron, 2, &[0.0]), 1);
    }

    #[test]
    fn self_repair_mods_match_the_jar_trait_definitions() {
        // Jar `silentgear_traits/renew.json` effect and the stellar
        // trait's bundled effect (TraitsProvider): renew rolls
        // 0.018/level to restore 1/level; stellar rolls 0.02/level to
        // restore 1/level. No other carried trait self-repairs.
        assert_eq!(self_repair_mods("silentgear:renew").len(), 1);
        assert_eq!(
            self_repair_mods("silentgear:renew")[0].chance_per_level,
            0.018
        );
        assert_eq!(self_repair_mods("silentgear:renew")[0].repair_per_level, 1);
        assert_eq!(self_repair_mods("silentgear:stellar").len(), 1);
        assert_eq!(
            self_repair_mods("silentgear:stellar")[0].chance_per_level,
            0.02
        );
        assert_eq!(
            self_repair_mods("silentgear:stellar")[0].repair_per_level,
            1
        );
        assert!(self_repair_mods("silentgear:malleable").is_empty());
        assert!(self_repair_mods("silentgear:flexible").is_empty());
    }

    #[test]
    fn self_repair_drops_exactly_one_damage_per_activation_at_level_1() {
        // Refined iron main carries stellar 1 (aggregated on a
        // refined_iron + wood pickaxe); one due roll below 0.02
        // restores exactly repair x level = 1 damage.
        let gear = record("refined_iron", "wood");
        assert_eq!(self_repair_roll_count(&gear), 1);
        assert!(self_repair_due(0));
        assert!(self_repair_due(20));
        assert!(!self_repair_due(19));
        assert_eq!(self_repair_damage_after(&gear, 10, 20, false, &[0.019]), 9);
        // Strict inequality at the threshold, as for durability rolls.
        assert_eq!(self_repair_damage_after(&gear, 10, 20, false, &[0.02]), 10);
        assert_eq!(self_repair_damage_after(&gear, 10, 20, false, &[0.99]), 10);
        // A missing draw (no level stream provisioned) never fires.
        assert_eq!(self_repair_damage_after(&gear, 10, 20, false, &[]), 10);
    }

    #[test]
    fn self_repair_never_fires_off_cadence_in_creative_or_at_zero_damage() {
        let gear = record("refined_iron", "wood");
        // Off cadence (tick % 20 != 0): no roll, damage exact.
        assert_eq!(self_repair_damage_after(&gear, 10, 19, false, &[0.0]), 10);
        assert_eq!(self_repair_damage_after(&gear, 10, 21, false, &[0.0]), 10);
        // Creative (instabuild): upstream attemptDamage returns early.
        assert_eq!(self_repair_damage_after(&gear, 10, 20, true, &[0.0]), 10);
        // Repair clamps at zero damage (GearHelper max(0, damage + amount)).
        assert_eq!(self_repair_damage_after(&gear, 0, 20, false, &[0.0]), 0);
        assert_eq!(self_repair_damage_after(&gear, 1, 20, false, &[0.0]), 0);
    }

    #[test]
    fn worn_gear_without_a_self_repair_trait_never_renews() {
        // The no-renewal differential: an iron + wood pickaxe carries
        // malleable/flexible only — no roll is provisioned and its
        // worn damage is exact under every tick/draw combination.
        let iron = record("iron", "wood");
        assert_eq!(self_repair_roll_count(&iron), 0);
        assert_eq!(self_repair_damage_after(&iron, 10, 20, false, &[0.0]), 10);
        assert_eq!(self_repair_damage_after(&iron, 10, 0, false, &[0.0]), 10);
        assert_eq!(self_repair_damage_after(&iron, 10, 20, false, &[]), 10);
    }

    #[test]
    fn blaze_gold_folds_its_jar_main_and_rod_sections() {
        // Jar `silentgear_materials/blaze_gold.json`: main 69/15/24 with its
        // own tier variant; rod harvest speed MULTIPLY_TOTAL 0.1.
        let blaze = material("blaze_gold").expect("blaze_gold is carried");
        assert_eq!(blaze.main.durability, Some(Modifier::average(69.0)));
        assert_eq!(blaze.main.harvest_speed, Some(Modifier::average(15.0)));
        assert_eq!(blaze.main.enchantment_value, Some(Modifier::average(24.0)));
        assert_eq!(blaze.main.harvest_tier, Some(HarvestTier::BlazeGold));
        assert_eq!(
            blaze.rod.harvest_speed,
            Some(Modifier::new(0.1, Operation::MultiplyTotal))
        );
        // The jar's tier tag is exactly the iron one, and level_hint 2 too.
        assert_eq!(
            incorrect_tag(HarvestTier::BlazeGold),
            Some("#minecraft:incorrect_for_iron_tool")
        );
        assert_eq!(
            HarvestTier::from_name("blaze_gold"),
            Some(HarvestTier::BlazeGold)
        );
        assert_eq!(HarvestTier::BlazeGold.name(), "blaze_gold");
    }

    #[test]
    fn blaze_gold_carries_greedy_and_filters_brilliant_at_half_ratio() {
        // Main: brilliant 1 (ratio 0.7 -> filtered at 1/2), greedy 3,
        // malleable 3; wood rod adds flexible 2.
        let gear = record("blaze_gold", "wood");
        let traits: Vec<(&str, u32)> = record_traits(&gear)
            .iter()
            .map(|trait_| (trait_.id, trait_.level))
            .collect();
        assert_eq!(
            traits,
            vec![
                ("silentgear:greedy", 3),
                ("silentgear:malleable", 3),
                ("silentgear:flexible", 2),
            ]
        );
        assert_eq!(
            traits_readout(&gear),
            "traits: greedy=3, malleable=3, flexible=2"
        );
    }

    #[test]
    fn magnet_effects_scale_range_by_aggregated_level() {
        // Greedy 3 on blaze_gold: range = 2.0 * 3 + 1 = 7, pull 0.06, the
        // jar's attracted-item tag. Magnetic has a definition but no
        // material instance in the jar.
        let gear = record("blaze_gold", "wood");
        let effects = magnet_effects(&gear);
        assert_eq!(effects.len(), 1);
        assert_eq!(effects[0].range, 7.0);
        assert_eq!(effects[0].pull_strength, 0.06);
        assert_eq!(
            effects[0].affected_tag,
            Some("silentgear:greedy_magnet_attracted")
        );
        assert!(magnet_mods("silentgear:magnetic").len() == 1);
        assert!(magnet_mods("silentgear:magnetic")[0].affected_tag.is_none());
        assert!(magnet_effects(&record("iron", "wood")).is_empty());
    }

    #[test]
    fn magnet_range_boundary_is_strict() {
        let player = [0.5, 101.0, 0.5];
        // 6.5 blocks away: inside 7.
        assert!(magnet_in_range([7.0, 101.5, 0.5], player, 7.0));
        // Exactly 7.0 blocks (dx 7, dy 0): distance squared is exactly 49,
        // and upstream's filter is `< range * range` -> excluded.
        assert!(!magnet_in_range([7.5, 101.0, 0.5], player, 7.0));
        // Just inside the boundary.
        assert!(magnet_in_range([7.4, 101.0, 0.5], player, 7.0));
    }

    #[test]
    fn magnet_pull_is_the_normalised_strength_with_the_below_boost() {
        // Same height as the target (player y + 0.5): pure horizontal.
        let pull = magnet_pull([3.5, 101.5, 0.5], [0.5, 101.0, 0.5], 0.06);
        assert!((pull[0] + 0.06).abs() < 1e-12, "{pull:?}");
        assert_eq!(pull[1], 0.0);
        assert_eq!(pull[2], 0.0);
        // Below the target: y gains 0.005 + xzDistanceSquared / 1000 on top
        // of the normalised (now non-horizontal) vector.
        let below = magnet_pull([3.5, 101.0, 0.5], [0.5, 101.0, 0.5], 0.06);
        let length = (9.0f64 + 0.25).sqrt();
        assert!(
            (below[0] - (-3.0 / length * 0.06)).abs() < 1e-12,
            "{below:?}"
        );
        assert!(
            (below[1] - (0.5 / length * 0.06 + 0.005 + 9.0 / 1000.0)).abs() < 1e-12,
            "{below:?}"
        );
        assert_eq!(below[2], 0.0);
        // At the target itself the normalized vector is zero.
        assert_eq!(
            magnet_pull([0.5, 101.5, 0.5], [0.5, 101.0, 0.5], 0.06),
            [0.0; 3]
        );
    }

    #[test]
    fn magnet_velocity_adds_and_eligibility_follows_the_jar() {
        let after = magnet_velocity_after([0.1, 0.0, -0.2], [-0.06, 0.014, 0.0]);
        assert!((after[0] - 0.04).abs() < 1e-12, "{after:?}");
        assert_eq!(after[1], 0.014);
        assert_eq!(after[2], -0.2);
        // !hasPickUpDelay (delay <= 0) and the affected-item filter.
        assert!(magnet_can_pull(0, true));
        assert!(magnet_can_pull(-1, true));
        assert!(!magnet_can_pull(1, true));
        assert!(!magnet_can_pull(32767, true));
        assert!(!magnet_can_pull(0, false));
        // Config `magnetPullDisabledOnCrouch` default true.
        assert!(magnet_pull_disabled(true));
        assert!(!magnet_pull_disabled(false));
    }

    #[test]
    fn greedy_block_mining_speed_is_level_times_point_two_on_ores_only() {
        // Jar `silentgear_traits/greedy.json`: block_mining_speed over
        // `c:ores` with speed_modifier 0.2; upstream
        // `GearHelper.getTraitModifiedMiningSpeed` = speed * (1 + level*0.2).
        let blaze = record("blaze_gold", "wood"); // greedy=3
        let ore_mod = block_mining_speed_modifier(&blaze, true);
        assert!((ore_mod - 0.6).abs() < 1e-6, "{ore_mod}");
        assert_eq!(block_mining_speed_modifier(&blaze, false), 0.0);
        // The folded 15 digs at 24 on an ore and stays 15 off the tag.
        let ore_speed = speed_with_block_mining(15.0, ore_mod);
        assert!((ore_speed - 24.0).abs() < 1e-4, "{ore_speed}");
        assert_eq!(speed_with_block_mining(15.0, 0.0), 15.0);
        // The no-trait iron control is unchanged either way.
        let iron = record("iron", "wood");
        assert_eq!(block_mining_speed_modifier(&iron, true), 0.0);
        assert_eq!(speed_with_block_mining(6.0, 0.0), 6.0);
        // A cancelled or unbreakable dig (non-positive speed) is untouched.
        assert_eq!(speed_with_block_mining(0.0, 0.6), 0.0);
    }

    #[test]
    fn refractive_carries_the_jar_block_placer_parameters() {
        // Jar `silentgear_traits/refractive.json`: a block_placer of
        // silentgear:phantom_light (waterlogged=false), damage_on_use 5,
        // cooldown 0, amethyst step 0.75 at pitch 0.5.
        let mods = block_placer_mods("silentgear:refractive");
        assert_eq!(mods.len(), 1);
        assert_eq!(mods[0].block, "silentgear:phantom_light");
        assert_eq!(mods[0].damage_on_use, 5);
        assert_eq!(mods[0].cooldown, 0);
        assert_eq!(mods[0].sound, "minecraft:block.amethyst_block.step");
        assert!((mods[0].volume - 0.75).abs() < 1e-6);
        assert!((mods[0].pitch - 0.5).abs() < 1e-6);
        // No other carried trait has a block_placer effect.
        assert!(block_placer_mods("silentgear:malleable").is_empty());
    }

    #[test]
    fn a_lumium_gear_finds_the_refractive_block_placer_and_iron_does_not() {
        assert_eq!(block_placer_effects(&record("lumium", "wood")).len(), 1);
        assert!(block_placer_effects(&record("iron", "wood")).is_empty());
    }

    #[test]
    fn the_block_placer_targets_the_clicked_cell_when_it_is_replaceable() {
        // `BlockItem.useOn`: a replaceable clicked block is replaced in
        // place, otherwise the clicked face decides the neighbour.
        assert_eq!(
            block_placement_target([2, 100, 0], [0, 1, 0], true),
            [2, 100, 0]
        );
        assert_eq!(
            block_placement_target([2, 100, 0], [0, 1, 0], false),
            [2, 101, 0]
        );
        assert_eq!(
            block_placement_target([2, 100, 0], [0, -1, 0], false),
            [2, 99, 0]
        );
        assert_eq!(
            block_placement_target([2, 100, 0], [1, 0, 0], false),
            [3, 100, 0]
        );
    }

    #[test]
    fn the_block_placer_needs_room_for_its_wear() {
        // `BlockPlacerTraitEffect.onItemUse`: the use runs when
        // damage_on_use < 1 or damage < max_damage - damage_on_use - 1.
        assert!(block_placer_can_use(0, 920, 5));
        assert!(block_placer_can_use(913, 920, 5));
        assert!(!block_placer_can_use(914, 920, 5));
        assert!(!block_placer_can_use(919, 920, 5));
        // A free effect (damage_on_use 0) always runs.
        assert!(block_placer_can_use(919, 920, 0));
        // A gear thinner than the effect cannot take it at all.
        assert!(!block_placer_can_use(0, 1, 5));
    }

    #[test]
    fn lumium_folds_to_its_jar_numbers() {
        // Jar `silentgear_materials/lumium.json` main section (wood rod adds
        // no numeric modifiers): 920 / 15 / 14 / diamond.
        let stats = assemble(&parts("lumium", "wood")).expect("assembles");
        assert_eq!(stats.durability, 920);
        assert!((stats.harvest_speed - 15.0).abs() < 1e-4, "{stats:?}");
        assert_eq!(stats.enchantment_value, 14);
        assert_eq!(stats.harvest_tier, HarvestTier::Diamond);
    }

    #[test]
    fn a_lumium_pickaxe_carries_refractive() {
        // Lumium main malleable 3 + refractive 1 (ratio 1/2 >= 0.5); wood rod
        // flexible 2. Aggregation over three instances divides by
        // min(3/2, 1) = 1 each; refractive's 2 clamps to its max_level 1.
        assert_eq!(
            traits_readout(&record("lumium", "wood")),
            "traits: malleable=3, refractive=1, flexible=2"
        );
    }

    #[test]
    fn refractive_needs_a_material_ratio_of_half() {
        // A three-part gear with lumium only in the main: one part of three
        // carries it, 1/3 < the jar instance condition's 0.5, so it filters off.
        let bow_parts = vec![
            (PartType::Main, material("lumium").expect("lumium")),
            (PartType::Rod, material("wood").expect("wood")),
            (PartType::Cord, material("string").expect("string")),
        ];
        let traits = gear_traits(&bow_parts, BOW);
        assert!(
            traits
                .iter()
                .all(|trait_| trait_.id != "silentgear:refractive"),
            "{traits:?}"
        );
    }

    #[test]
    fn end_rod_rod_folds_to_its_jar_numbers() {
        // Jar `silentgear_materials/end_rod.json` rod section: the iron
        // main's 250/6/14 with the rod's harvest speed MULTIPLY_TOTAL 0.2
        // -> 7.2 (attack/ranged 0.1 are not pickaxe stats).
        let stats = assemble(&parts("iron", "end_rod")).expect("assembles");
        assert_eq!(stats.durability, 250);
        assert!((stats.harvest_speed - 7.2).abs() < 1e-4, "{stats:?}");
        assert_eq!(stats.enchantment_value, 14);
        assert_eq!(stats.harvest_tier, HarvestTier::Iron);
        // end_rod has no main section: it is a rod material only.
        assert!(matches!(
            assemble(&parts("end_rod", "wood")),
            Err(AssembleError::NotGearMaterial(_))
        ));
    }

    #[test]
    fn an_end_rod_rod_carries_refractive_and_sturdy() {
        // end_rod rod flexible 4, sturdy 2, refractive 1 (no instance
        // conditions); iron main malleable 3. Four instances aggregate
        // each at min(4/2, 1) = 1.
        assert_eq!(
            traits_readout(&record("iron", "end_rod")),
            "traits: malleable=3, flexible=4, sturdy=2, refractive=1"
        );
        assert_eq!(block_placer_effects(&record("iron", "end_rod")).len(), 1);
    }

    #[test]
    fn sturdy_negates_wear_at_its_jar_chance() {
        // Jar `silentgear_traits/sturdy.json`: activation_chance 0.175,
        // effect_scale -1. The end_rod rod carries sturdy 2 beside flexible 4,
        // and the iron main malleable 3: three negating rolls in trait order.
        let gear = record("iron", "end_rod");
        assert_eq!(durability_roll_count(&gear), 3);
        assert_eq!(durability_adjusted_wear(&gear, 5, &[0.0, 0.0, 0.0]), 2);
        assert_eq!(durability_adjusted_wear(&gear, 5, &[1.0, 1.0, 1.0]), 5);
        // sturdy 2 fires below 0.35: the boundary is exact.
        assert_eq!(durability_adjusted_wear(&gear, 5, &[1.0, 1.0, 0.34]), 4);
        assert_eq!(durability_adjusted_wear(&gear, 5, &[1.0, 1.0, 0.35]), 5);
    }

    #[test]
    fn a_slime_lining_folds_toughness_and_bounce() {
        // Jar `silentgear_materials/slime.json`: the only section is the
        // lining, carrying armor_toughness ADD 0.5 and one `bounce` instance
        // at level 1 with no instance conditions. The helmet's own armour
        // rows come from the iron plates, so the toughness is the only
        // numeric difference from a leather lining.
        let helmet = helmet_record("iron", "slime");
        assert_eq!(supported(&helmet), Ok(()));
        assert_eq!(helmet.stats.durability, 165);
        assert!((helmet.stats.armor - 2.0).abs() < 1e-4, "{helmet:?}");
        assert!(
            (helmet.stats.armor_toughness - 0.5).abs() < 1e-4,
            "{helmet:?}"
        );
        assert_eq!(
            traits_readout(&helmet),
            "traits: malleable=3, bounce=1",
            "the slime lining's bounce joins the iron main's malleable"
        );
    }

    #[test]
    fn slime_cannot_be_a_main_part() {
        // The jar's slime material has no `main` section, so it gives a
        // head nothing (the end_rod rule).
        assert!(matches!(
            assemble_helmet(
                &material("slime").expect("slime material"),
                &material("leather").expect("leather material")
            ),
            Err(AssembleError::NotGearMaterial(_))
        ));
    }

    #[test]
    fn bounce_negates_a_fifth_of_the_original_damage_per_piece() {
        // Jar `bounce.json`: negated_damage_scale 0.2, applied once per
        // armour piece as clamp(amount - original * 0.2 * level, 0, amount).
        let one = [(0.2, 1)];
        assert!((negate_damage_after(4.0, 4.0, &one) - 3.2).abs() < 1e-5);
        let four = [(0.2, 1); 4];
        assert!((negate_damage_after(4.0, 4.0, &four) - 0.8).abs() < 1e-5);
        // The clamp floors at zero and never goes below it.
        let ten = [(0.2, 1); 10];
        assert_eq!(negate_damage_after(4.0, 4.0, &ten), 0.0);
        // No piece leaves the amount untouched.
        assert_eq!(negate_damage_after(4.0, 4.0, &[]), 4.0);
        // The reduction is off the ORIGINAL, not off the running amount:
        // a second piece still takes 0.8 from 3.2, not 0.64.
        let two = [(0.2, 1); 2];
        assert!((negate_damage_after(4.0, 4.0, &two) - 2.4).abs() < 1e-5);
    }

    #[test]
    fn the_bounce_protects_tag_is_the_carried_member_list() {
        // Carried `data/silentgear/tags/damage_type/bounce_protects.json`:
        // values ["minecraft:fly_into_wall"]. The pin's Tags service reads
        // item, block and fluid tags only, so the native side mirrors the
        // carried list (recorded deviation).
        assert!(damage_type_in_tag(
            "silentgear:bounce_protects",
            "minecraft:fly_into_wall"
        ));
        assert!(!damage_type_in_tag(
            "silentgear:bounce_protects",
            "minecraft:fall"
        ));
        assert!(!damage_type_in_tag(
            "silentgear:another_tag",
            "minecraft:fly_into_wall"
        ));
    }

    #[test]
    fn only_tagged_hits_collect_bounce_effects() {
        let slime = helmet_record("iron", "slime");
        // A hit the tag protects: one 0.2-scale application at bounce 1.
        assert_eq!(
            negate_damage_effects_for(&slime, "minecraft:fly_into_wall"),
            vec![(0.2, 1)]
        );
        // A hit the tag does not protect: the bounce trait is inert.
        assert!(negate_damage_effects_for(&slime, "minecraft:fall").is_empty());
        // A lining without the trait: nothing to negate.
        let leather = helmet_record("iron", "leather");
        assert!(negate_damage_effects_for(&leather, "minecraft:fly_into_wall").is_empty());
    }

    #[test]
    fn a_slime_lining_carries_bounce_level_one() {
        // Upstream `TraitHelper.getHighestLevelArmorOrCurio(..., BOUNCE)`:
        // the slime lining's instance is level 1; a leather lining carries
        // none.
        assert_eq!(worn_bounce_level(&helmet_record("iron", "slime")), 1);
        assert_eq!(worn_bounce_level(&helmet_record("iron", "leather")), 0);
    }

    #[test]
    fn bounce_cancels_a_fall_only_past_three_blocks() {
        // Upstream `GearEvents.onLivingFall`: distance > 3, bounce worn,
        // not suppressing bounce (sneaking), not elytra-flying.
        assert!(fall_cancelled(1, 9.0, false, false));
        assert!(
            !fall_cancelled(1, 3.0, false, false),
            "the gate is strict >"
        );
        assert!(fall_cancelled(1, 3.0001, false, false));
        assert!(!fall_cancelled(0, 9.0, false, false), "no bounce worn");
        assert!(
            !fall_cancelled(1, 9.0, true, false),
            "sneaking suppresses bounce"
        );
        assert!(
            !fall_cancelled(1, 9.0, false, true),
            "elytra flight suppresses bounce"
        );
    }
}

#[cfg(test)]
mod station_recipe_tests {
    use super::*;

    fn pickaxe_head_recipe() -> StationRecipe {
        decode_station_recipe(
            StationKind::CompoundPart,
            r#"{"type":"silentgear:compound_part","category":"equipment","ingredients":[{"type":"silentgear:blueprint","gear_type":"silentgear:pickaxe","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:pickaxe","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:pickaxe","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:pickaxe","part_type":"silentgear:main"}],"result":{"count":1,"id":"silentgear:pickaxe_head"}}"#,
        )
        .unwrap()
    }

    fn pickaxe_recipe() -> StationRecipe {
        decode_station_recipe(
            StationKind::GearCrafting,
            r#"{"type":"silentgear:gear_crafting","category":"equipment","ingredients":[{"item":"silentgear:pickaxe_head"},{"type":"silentgear:part_type","part_type":"silentgear:rod"}],"result":{"count":1,"id":"silentgear:pickaxe"}}"#,
        )
        .unwrap()
    }

    fn iron_part(part_type: &str) -> PartData {
        fold_part(&["silentgear:iron".to_owned()], part_type).unwrap()
    }

    #[test]
    fn json_reads_the_jar_recipe_shape() {
        let text = r#"{
          "type": "silentgear:gear_crafting",
          "ingredients": [{"item": "silentgear:pickaxe_head"},
                          {"type": "silentgear:part_type", "part_type": "silentgear:rod"}],
          "result": {"count": 1, "id": "silentgear:pickaxe"}
        }"#;
        let value = parse_json(text).unwrap();
        assert_eq!(
            value.get("type").and_then(Json::as_str),
            Some("silentgear:gear_crafting")
        );
        assert_eq!(
            value
                .get("ingredients")
                .and_then(Json::as_array)
                .map(<[Json]>::len),
            Some(2)
        );
        assert_eq!(
            value
                .get("result")
                .and_then(|result| result.get("count"))
                .and_then(Json::as_u32),
            Some(1)
        );
        assert!(parse_json("{\"a\": }").is_none());
        assert!(parse_json("[1, 2] trailing").is_none());
    }

    #[test]
    fn a_gear_crafting_recipe_decodes_item_and_part_type_ingredients() {
        let recipe = pickaxe_recipe();
        assert_eq!(recipe.kind, StationKind::GearCrafting);
        assert_eq!(
            recipe.ingredients,
            vec![
                StationIngredient::Item("silentgear:pickaxe_head".to_owned()),
                StationIngredient::PartType("silentgear:rod".to_owned()),
            ]
        );
        assert_eq!(recipe.result, "silentgear:pickaxe");
        assert_eq!(recipe.count, 1);
    }

    #[test]
    fn a_compound_part_recipe_decodes_blueprint_and_material_ingredients() {
        let recipe = pickaxe_head_recipe();
        assert_eq!(recipe.kind, StationKind::CompoundPart);
        assert_eq!(recipe.ingredients.len(), 4);
        assert_eq!(
            recipe.ingredients[0],
            StationIngredient::Blueprint {
                gear_type: "silentgear:pickaxe".to_owned(),
                part_type: "silentgear:main".to_owned(),
            }
        );
        assert_eq!(
            recipe.ingredients[1],
            StationIngredient::Material {
                gear_type: "silentgear:pickaxe".to_owned(),
                part_type: "silentgear:main".to_owned(),
            }
        );
    }

    #[test]
    fn an_unknown_ingredient_type_is_refused() {
        let json = r#"{"ingredients":[{"type":"silentgear:unknown","part_type":"silentgear:main"}],"result":{"id":"silentgear:pickaxe","count":1}}"#;
        assert!(decode_station_recipe(StationKind::CompoundPart, json).is_err());
        assert!(decode_station_recipe(StationKind::CompoundPart, "not json").is_err());
        assert!(
            decode_station_recipe(
                StationKind::CompoundPart,
                r#"{"ingredients":[],"result":{"id":"x","count":1}}"#
            )
            .is_err()
        );
    }

    #[test]
    fn the_blueprint_is_matched_by_the_gear_it_makes() {
        assert_eq!(
            blueprint_gear_type("silentgear:pickaxe_blueprint").as_deref(),
            Some("silentgear:pickaxe")
        );
        assert_eq!(blueprint_gear_type("silentgear:rod"), None);
        let ingredient = StationIngredient::Blueprint {
            gear_type: "silentgear:pickaxe".to_owned(),
            part_type: "silentgear:main".to_owned(),
        };
        assert!(ingredient_matches(
            &ingredient,
            &GridItem::new("silentgear:pickaxe_blueprint", None)
        ));
        assert!(!ingredient_matches(
            &ingredient,
            &GridItem::new("silentgear:axe_blueprint", None)
        ));
    }

    #[test]
    fn the_grid_must_be_exactly_the_recipes_multiset() {
        let recipe = pickaxe_head_recipe();
        let blueprint = GridItem::new("silentgear:pickaxe_blueprint", None);
        let iron = GridItem::new("minecraft:iron_ingot", None);
        let grid = [
            Some(blueprint.clone()),
            Some(iron.clone()),
            Some(iron.clone()),
            Some(iron.clone()),
        ];
        assert!(match_recipe(&recipe, &grid).is_some());
        // one material short
        assert!(match_recipe(&recipe, &grid[..3]).is_none());
        // a non-material in a material cell
        let wrong = [
            Some(blueprint.clone()),
            Some(iron.clone()),
            Some(iron.clone()),
            Some(GridItem::new("minecraft:dirt", None)),
        ];
        assert!(match_recipe(&recipe, &wrong).is_none());
        // an extra cell
        let extra = [
            Some(blueprint),
            Some(iron.clone()),
            Some(iron.clone()),
            Some(iron.clone()),
            Some(iron),
        ];
        assert!(match_recipe(&recipe, &extra).is_none());
    }

    #[test]
    fn the_compound_part_folds_its_materials() {
        let recipe = pickaxe_head_recipe();
        let blueprint = GridItem::new("silentgear:pickaxe_blueprint", None);
        let iron = GridItem::new("minecraft:iron_ingot", None);
        let part = compound_part(
            &recipe,
            &[
                Some(blueprint.clone()),
                Some(iron.clone()),
                Some(iron.clone()),
                Some(iron),
            ],
        )
        .unwrap();
        assert_eq!(part.part_type, "silentgear:main");
        assert_eq!(part.materials, vec!["silentgear:iron".to_owned(); 3]);
        assert_eq!(part.durability, 250);
        assert_eq!(part.harvest_speed, 6.0);
        assert_eq!(part.enchantment_value, 14);
        assert_eq!(part.harvest_tier, HarvestTier::Iron);
        let diamond = GridItem::new("minecraft:diamond", None);
        let part = compound_part(
            &recipe,
            &[
                Some(blueprint),
                Some(diamond.clone()),
                Some(diamond.clone()),
                Some(diamond),
            ],
        )
        .unwrap();
        assert_eq!(part.durability, 1561);
        assert_eq!(part.harvest_speed, 8.0);
    }

    #[test]
    fn a_crafted_head_and_rod_assemble_the_pickaxe() {
        let recipe = pickaxe_recipe();
        let head = GridItem::new(
            "silentgear:pickaxe_head",
            Some(iron_part("silentgear:main")),
        );
        let rod = GridItem::new("silentgear:rod", None);
        let record = station_gear(&recipe, &[Some(head.clone()), Some(rod.clone())]).unwrap();
        assert_eq!(record.gear_type, "silentgear:pickaxe");
        assert_eq!(record.stats.durability, 250);
        assert_eq!(record.stats.harvest_speed, 6.0);
        assert_eq!(record.stats.harvest_tier, HarvestTier::Iron);
        assert_eq!(
            record.parts,
            vec![
                (PartType::Main, "silentgear:iron".to_owned()),
                (PartType::Rod, "silentgear:wood".to_owned()),
            ]
        );
        // an axe head is not a pickaxe head
        let axe = GridItem::new("silentgear:axe_head", Some(iron_part("silentgear:main")));
        assert!(station_gear(&recipe, &[Some(axe), Some(rod.clone())]).is_none());
        // a head without part data cannot fold
        let bare = GridItem::new("silentgear:pickaxe_head", None);
        assert!(station_gear(&recipe, &[Some(bare), Some(rod)]).is_none());
    }

    #[test]
    fn part_data_round_trips_through_its_component_fields() {
        let part = iron_part("silentgear:main");
        assert_eq!(PartData::decode(&part.encode()), Ok(part));
    }

    // The sword chain (gap 4's remaining half): the station's second family.
    // The jar's `gear/sword_head.json` is a compound part of a blueprint and
    // TWO materials (not the pickaxe's three); `gear/sword.json` is the gear
    // recipe of a blade + a rod.
    fn sword_head_recipe() -> StationRecipe {
        decode_station_recipe(
            StationKind::CompoundPart,
            r#"{"type":"silentgear:compound_part","category":"equipment","ingredients":[{"type":"silentgear:blueprint","gear_type":"silentgear:sword","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:sword","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:sword","part_type":"silentgear:main"}],"result":{"count":1,"id":"silentgear:sword_blade"}}"#,
        )
        .unwrap()
    }

    fn sword_recipe() -> StationRecipe {
        decode_station_recipe(
            StationKind::GearCrafting,
            r#"{"type":"silentgear:gear_crafting","category":"equipment","ingredients":[{"item":"silentgear:sword_blade"},{"type":"silentgear:part_type","part_type":"silentgear:rod"}],"result":{"count":1,"id":"silentgear:sword"}}"#,
        )
        .unwrap()
    }

    #[test]
    fn a_sword_chain_decodes_blueprint_material_and_part_type_ingredients() {
        let head = sword_head_recipe();
        assert_eq!(head.kind, StationKind::CompoundPart);
        assert_eq!(head.ingredients.len(), 3);
        assert_eq!(
            head.ingredients[0],
            StationIngredient::Blueprint {
                gear_type: "silentgear:sword".to_owned(),
                part_type: "silentgear:main".to_owned(),
            }
        );
        assert_eq!(
            head.ingredients[1],
            StationIngredient::Material {
                gear_type: "silentgear:sword".to_owned(),
                part_type: "silentgear:main".to_owned(),
            }
        );
        assert_eq!(head.result, "silentgear:sword_blade");
        let gear = sword_recipe();
        assert_eq!(
            gear.ingredients,
            vec![
                StationIngredient::Item("silentgear:sword_blade".to_owned()),
                StationIngredient::PartType("silentgear:rod".to_owned()),
            ]
        );
        assert_eq!(gear.result, "silentgear:sword");
    }

    #[test]
    fn the_sword_station_chain_assembles_from_its_parts() {
        let blueprint = GridItem::new("silentgear:sword_blueprint", None);
        let iron = GridItem::new("minecraft:iron_ingot", None);
        let blade = compound_part(
            &sword_head_recipe(),
            &[Some(blueprint), Some(iron.clone()), Some(iron)],
        )
        .expect("two iron ingots fold into a sword blade");
        assert_eq!(blade.part_type, "silentgear:main");
        assert_eq!(blade.materials, vec!["silentgear:iron".to_owned(); 2]);
        assert_eq!(blade.durability, 250);
        assert_eq!(blade.harvest_speed, 6.0);
        assert_eq!(blade.enchantment_value, 14);
        assert_eq!(blade.harvest_tier, HarvestTier::Iron);
        let blade = GridItem::new("silentgear:sword_blade", Some(blade));
        let rod = GridItem::new("silentgear:rod", None);
        let record = station_gear(&sword_recipe(), &[Some(blade), Some(rod)])
            .expect("the sword assembles at the station");
        assert_eq!(record.gear_type, "silentgear:sword");
        assert_eq!(record.stats.durability, 250);
        assert_eq!(record.stats.harvest_speed, 6.0);
        assert_eq!(record.stats.enchantment_value, 14);
        assert_eq!(record.stats.harvest_tier, HarvestTier::Iron);
        assert_eq!(
            record.parts,
            vec![
                (PartType::Main, "silentgear:iron".to_owned()),
                (PartType::Rod, "silentgear:wood".to_owned()),
            ]
        );
    }

    #[test]
    fn the_sword_gear_recipe_refuses_a_pickaxe_head() {
        let head = GridItem::new(
            "silentgear:pickaxe_head",
            Some(iron_part("silentgear:main")),
        );
        let rod = GridItem::new("silentgear:rod", None);
        assert!(station_gear(&sword_recipe(), &[Some(head), Some(rod)]).is_none());
    }

    // The bow chain (gap 4's third station family): the jar's
    // `gear/bow_main.json` is a compound part of a bow blueprint and THREE
    // materials; `gear/bow.json` is the gear recipe of the limbs + a rod + a
    // CORD - the first station gear that folds three different part types.
    fn bow_main_recipe() -> StationRecipe {
        decode_station_recipe(
            StationKind::CompoundPart,
            r#"{"type":"silentgear:compound_part","category":"equipment","ingredients":[{"type":"silentgear:blueprint","gear_type":"silentgear:bow","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:bow","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:bow","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:bow","part_type":"silentgear:main"}],"result":{"count":1,"id":"silentgear:bow_limbs"}}"#,
        )
        .unwrap()
    }

    fn bow_recipe() -> StationRecipe {
        decode_station_recipe(
            StationKind::GearCrafting,
            r#"{"type":"silentgear:gear_crafting","category":"equipment","ingredients":[{"item":"silentgear:bow_limbs"},{"type":"silentgear:part_type","part_type":"silentgear:rod"},{"type":"silentgear:part_type","part_type":"silentgear:cord"}],"result":{"count":1,"id":"silentgear:bow"}}"#,
        )
        .unwrap()
    }

    #[test]
    fn a_bow_chain_decodes_blueprint_material_and_three_part_types() {
        let limbs = bow_main_recipe();
        assert_eq!(limbs.kind, StationKind::CompoundPart);
        assert_eq!(limbs.ingredients.len(), 4);
        assert_eq!(
            limbs.ingredients[0],
            StationIngredient::Blueprint {
                gear_type: "silentgear:bow".to_owned(),
                part_type: "silentgear:main".to_owned(),
            }
        );
        assert_eq!(limbs.result, "silentgear:bow_limbs");
        let gear = bow_recipe();
        assert_eq!(
            gear.ingredients,
            vec![
                StationIngredient::Item("silentgear:bow_limbs".to_owned()),
                StationIngredient::PartType("silentgear:rod".to_owned()),
                StationIngredient::PartType("silentgear:cord".to_owned()),
            ]
        );
        assert_eq!(gear.result, "silentgear:bow");
    }

    #[test]
    fn a_uniform_part_material_keeps_the_materials_operations() {
        // Three iron ingots fold to one main part; the gear fold must still see
        // iron's own AVERAGE modifiers (not only the folded readback), and a
        // bare cord stands for string's MULTIPLY_BASE draw modifier.
        let iron = vec!["silentgear:iron".to_owned(); 3];
        let limbs = fold_part(&iron, "silentgear:main").unwrap();
        let material = part_material(&limbs);
        assert_eq!(material.main.draw_speed, Some(Modifier::average(0.1)));
        assert_eq!(material.main.ranged_damage, Some(Modifier::average(1.0)));
        let cord = part_material(&bare_part(PartType::Cord));
        assert_eq!(
            cord.cord.draw_speed,
            Some(Modifier::new(0.1, Operation::MultiplyBase))
        );
    }

    #[test]
    fn the_bow_station_chain_assembles_from_its_parts() {
        let blueprint = GridItem::new("silentgear:bow_blueprint", None);
        let iron = GridItem::new("minecraft:iron_ingot", None);
        let limbs = compound_part(
            &bow_main_recipe(),
            &[
                Some(blueprint),
                Some(iron.clone()),
                Some(iron.clone()),
                Some(iron),
            ],
        )
        .expect("three iron ingots fold into bow limbs");
        assert_eq!(limbs.part_type, "silentgear:main");
        assert_eq!(limbs.materials, vec!["silentgear:iron".to_owned(); 3]);
        assert_eq!(limbs.durability, 250);
        let limbs = GridItem::new("silentgear:bow_limbs", Some(limbs));
        let rod = GridItem::new("silentgear:rod", None);
        let cord = GridItem::new("silentgear:cord", None);
        let record = station_gear(&bow_recipe(), &[Some(limbs), Some(rod), Some(cord)])
            .expect("the bow assembles at the station");
        assert_eq!(record.gear_type, "silentgear:bow");
        assert_eq!(record.stats.durability, 250);
        assert!(
            (record.stats.draw_speed - 1.11).abs() < 1e-4,
            "draw speed was {}",
            record.stats.draw_speed
        );
        assert!(
            (record.stats.ranged_damage - 2.0).abs() < 1e-4,
            "ranged damage was {}",
            record.stats.ranged_damage
        );
    }

    #[test]
    fn the_bow_gear_recipe_refuses_crossbow_limbs() {
        let limbs = GridItem::new(
            "silentgear:crossbow_limbs",
            Some(iron_part("silentgear:main")),
        );
        let rod = GridItem::new("silentgear:rod", None);
        let cord = GridItem::new("silentgear:cord", None);
        assert!(station_gear(&bow_recipe(), &[Some(limbs), Some(rod), Some(cord)]).is_none());
    }

    #[test]
    fn the_material_ingredient_accepts_material_items_only() {
        // `silentgear:material` is the jar's PartMaterialIngredient, an
        // INGREDIENT type (SgIngredientTypes.MATERIAL), not a recipe type:
        // it accepts a stack the material's `crafting.ingredient` holds.
        let ingredient = StationIngredient::Material {
            gear_type: "silentgear:sword".to_owned(),
            part_type: "silentgear:main".to_owned(),
        };
        assert!(ingredient_matches(
            &ingredient,
            &GridItem::new("minecraft:iron_ingot", None)
        ));
        assert!(ingredient_matches(
            &ingredient,
            &GridItem::new("minecraft:diamond", None)
        ));
        assert!(!ingredient_matches(
            &ingredient,
            &GridItem::new("minecraft:stick", None)
        ));
        assert!(!ingredient_matches(
            &ingredient,
            &GridItem::new("silentgear:sword_blueprint", None)
        ));
    }

    // The helmet chain (the station's first armour family): the jar's
    // `gear/helmet_plates.json` is a compound part of a helmet blueprint and
    // FIVE materials (the most any chain folds); `gear/helmet_with_lining.json`
    // is the gear recipe of the plates + a LINING part type - the first part
    // type the station stands for by its bare item.
    fn helmet_plates_recipe() -> StationRecipe {
        decode_station_recipe(
            StationKind::CompoundPart,
            r#"{"type":"silentgear:compound_part","category":"equipment","ingredients":[{"type":"silentgear:blueprint","gear_type":"silentgear:helmet","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:helmet","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:helmet","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:helmet","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:helmet","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:helmet","part_type":"silentgear:main"}],"result":{"count":1,"id":"silentgear:helmet_plates"}}"#,
        )
        .unwrap()
    }

    fn helmet_recipe() -> StationRecipe {
        decode_station_recipe(
            StationKind::GearCrafting,
            r#"{"type":"silentgear:gear_crafting","category":"equipment","ingredients":[{"item":"silentgear:helmet_plates"},{"type":"silentgear:part_type","part_type":"silentgear:lining"}],"result":{"count":1,"id":"silentgear:helmet"}}"#,
        )
        .unwrap()
    }

    #[test]
    fn a_helmet_chain_decodes_blueprint_materials_and_lining() {
        let plates = helmet_plates_recipe();
        assert_eq!(plates.kind, StationKind::CompoundPart);
        assert_eq!(plates.ingredients.len(), 6);
        assert_eq!(
            plates.ingredients[0],
            StationIngredient::Blueprint {
                gear_type: "silentgear:helmet".to_owned(),
                part_type: "silentgear:main".to_owned(),
            }
        );
        assert_eq!(plates.result, "silentgear:helmet_plates");
        let gear = helmet_recipe();
        assert_eq!(
            gear.ingredients,
            vec![
                StationIngredient::Item("silentgear:helmet_plates".to_owned()),
                StationIngredient::PartType("silentgear:lining".to_owned()),
            ]
        );
        assert_eq!(gear.result, "silentgear:helmet");
    }

    #[test]
    fn a_bare_lining_stands_for_leather() {
        // The lining item carries no `silentgear:part` component; the jar's
        // lining part is the leather one for every recipe this port carries,
        // so a bare lining must contribute leather's lining section (traits
        // only numerically), not nothing.
        let lining = bare_part(PartType::Lining);
        assert_eq!(lining.materials, vec!["silentgear:leather".to_owned()]);
        assert_eq!(lining.part_type, "silentgear:lining");
        // The rod and cord defaults are unchanged.
        assert_eq!(
            bare_part(PartType::Rod).materials,
            vec!["silentgear:wood".to_owned()]
        );
        assert_eq!(
            bare_part(PartType::Cord).materials,
            vec!["silentgear:string".to_owned()]
        );
    }

    #[test]
    fn the_helmet_station_chain_assembles_from_its_parts() {
        let blueprint = GridItem::new("silentgear:helmet_blueprint", None);
        let iron = GridItem::new("minecraft:iron_ingot", None);
        let plates = compound_part(
            &helmet_plates_recipe(),
            &[
                Some(blueprint),
                Some(iron.clone()),
                Some(iron.clone()),
                Some(iron.clone()),
                Some(iron.clone()),
                Some(iron),
            ],
        )
        .expect("five iron ingots fold into helmet plates");
        assert_eq!(plates.part_type, "silentgear:main");
        assert_eq!(plates.materials, vec!["silentgear:iron".to_owned(); 5]);
        assert_eq!(plates.durability, 250);
        let plates = GridItem::new("silentgear:helmet_plates", Some(plates));
        let lining = GridItem::new("silentgear:lining", None);
        let record = station_gear(&helmet_recipe(), &[Some(plates), Some(lining)])
            .expect("the helmet assembles at the station");
        assert_eq!(record.gear_type, "silentgear:helmet");
        assert_eq!(record.stats.durability, 165);
        assert_eq!(record.stats.armor, 2.0);
        assert_eq!(record.stats.armor_toughness, 0.0);
        assert_eq!(
            record.parts,
            vec![
                (PartType::Main, "silentgear:iron".to_owned()),
                (PartType::Lining, "silentgear:leather".to_owned()),
            ]
        );
    }

    #[test]
    fn the_helmet_gear_recipe_refuses_a_sword_blade() {
        let blade = GridItem::new("silentgear:sword_blade", Some(iron_part("silentgear:main")));
        let lining = GridItem::new("silentgear:lining", None);
        assert!(station_gear(&helmet_recipe(), &[Some(blade), Some(lining)]).is_none());
    }

    // The chestplate chain (the station's second armour family): the jar's
    // `gear/chestplate_plates.json` folds a chestplate blueprint and EIGHT
    // materials into `silentgear:chestplate_plates`;
    // `gear/chestplate_with_lining.json` turns those plates + a LINING into
    // `silentgear:chestplate` (240 = 16x15 durability, armor 6, toughness 0).
    fn chestplate_plates_recipe() -> StationRecipe {
        decode_station_recipe(
            StationKind::CompoundPart,
            r#"{"type":"silentgear:compound_part","category":"equipment","ingredients":[{"type":"silentgear:blueprint","gear_type":"silentgear:chestplate","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:chestplate","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:chestplate","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:chestplate","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:chestplate","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:chestplate","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:chestplate","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:chestplate","part_type":"silentgear:main"},{"type":"silentgear:material","gear_type":"silentgear:chestplate","part_type":"silentgear:main"}],"result":{"count":1,"id":"silentgear:chestplate_plates"}}"#,
        )
        .unwrap()
    }

    fn chestplate_recipe() -> StationRecipe {
        decode_station_recipe(
            StationKind::GearCrafting,
            r#"{"type":"silentgear:gear_crafting","category":"equipment","ingredients":[{"item":"silentgear:chestplate_plates"},{"type":"silentgear:part_type","part_type":"silentgear:lining"}],"result":{"count":1,"id":"silentgear:chestplate"}}"#,
        )
        .unwrap()
    }

    #[test]
    fn a_chestplate_chain_decodes_blueprint_eight_materials_and_lining() {
        let plates = chestplate_plates_recipe();
        assert_eq!(plates.kind, StationKind::CompoundPart);
        assert_eq!(plates.ingredients.len(), 9);
        assert_eq!(
            plates.ingredients[0],
            StationIngredient::Blueprint {
                gear_type: "silentgear:chestplate".to_owned(),
                part_type: "silentgear:main".to_owned(),
            }
        );
        assert_eq!(plates.result, "silentgear:chestplate_plates");
        let gear = chestplate_recipe();
        assert_eq!(
            gear.ingredients,
            vec![
                StationIngredient::Item("silentgear:chestplate_plates".to_owned()),
                StationIngredient::PartType("silentgear:lining".to_owned()),
            ]
        );
        assert_eq!(gear.result, "silentgear:chestplate");
    }

    #[test]
    fn the_chestplate_station_chain_assembles_from_its_parts() {
        let blueprint = GridItem::new("silentgear:chestplate_blueprint", None);
        let iron = GridItem::new("minecraft:iron_ingot", None);
        let plates = compound_part(
            &chestplate_plates_recipe(),
            &[
                Some(blueprint),
                Some(iron.clone()),
                Some(iron.clone()),
                Some(iron.clone()),
                Some(iron.clone()),
                Some(iron.clone()),
                Some(iron.clone()),
                Some(iron.clone()),
                Some(iron),
            ],
        )
        .expect("eight iron ingots fold into chestplate plates");
        assert_eq!(plates.part_type, "silentgear:main");
        assert_eq!(plates.materials, vec!["silentgear:iron".to_owned(); 8]);
        // Eight iron materials average to iron's `main.durability` 250, exactly
        // as the helmet's five-material plates do; the chestplate's 240 arises
        // later as 16 x iron's `armor_durability` 15 on gear assembly.
        assert_eq!(plates.durability, 250);
        assert_eq!(plates.harvest_speed, 6.0);
        assert_eq!(plates.enchantment_value, 14);
        let plates = GridItem::new("silentgear:chestplate_plates", Some(plates));
        let lining = GridItem::new("silentgear:lining", None);
        let record = station_gear(&chestplate_recipe(), &[Some(plates), Some(lining)])
            .expect("the chestplate assembles at the station");
        assert_eq!(record.gear_type, "silentgear:chestplate");
        assert_eq!(record.stats.durability, 240);
        assert_eq!(record.stats.armor, 6.0);
        assert_eq!(record.stats.armor_toughness, 0.0);
        assert_eq!(
            record.parts,
            vec![
                (PartType::Main, "silentgear:iron".to_owned()),
                (PartType::Lining, "silentgear:leather".to_owned()),
            ]
        );
    }

    #[test]
    fn the_chestplate_gear_recipe_refuses_a_sword_blade() {
        let blade = GridItem::new("silentgear:sword_blade", Some(iron_part("silentgear:main")));
        let lining = GridItem::new("silentgear:lining", None);
        assert!(station_gear(&chestplate_recipe(), &[Some(blade), Some(lining)]).is_none());
    }
}
