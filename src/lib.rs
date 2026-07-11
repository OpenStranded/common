//! # openstranded-common
//!
//! Meta-crate for all `openstranded-common-*` data types.
//!
//! Re-exports every public type from every `openstranded-common-{domain}`
//! crate, so that consumers can add a single dependency and get everything.
//!
//! ## Usage
//!
//! ```toml
//! [dependencies]
//! openstranded-common = "0.1"
//! ```
//!
//! ```ignore
//! use openstranded_common::*;
//!
//! let item = ItemDef::from_inf_fields(&fields);
//! let recipe = RecipeDef::from_combi_fields(1, &combi_fields);
//! let building = BuildingDef::from_inf_fields(&fields);
//! let survival = SurvivalParams::from_inf_fields(&fields);
//! let object = ObjectDef::from_inf_fields(&fields);
//! let unit = UnitDef::from_inf_fields(&fields);
//! ```
//!
//! ## Included domains
//!
//! | Module | Primary types |
//! |--------|--------------|
//! | [`openstranded_common_items`] | `ItemDef`, `ItemStack`, `ItemGroup`, `Material` |
//! | [`openstranded_common_crafting`] | `RecipeDef`, `RecipeRequirement`, `RecipeResult` |
//! | [`openstranded_common_building`] | `BuildingDef`, `BuildingGroup`, `BuildSpace`, `BuildingRequirement` |
//! | [`openstranded_common_survival`] | `SurvivalParams`, `HealthSystem`, `ExhaustRate`, `DiveParams`, `JumpParams` |
//! | [`openstranded_common_objects`] | `ObjectDef`, `CollisionMode`, `SpawnDef`, `HarvestDef`, `ObjectScale` |
//! | [`openstranded_common_units`] | `UnitDef`, `AnimFrame`, `LootEntry`, `VehicleParams`, `UnitAnimations` |
//!
//! ## Dependency
//!
//! Only `serde` (transitively). This is a pure data crate set with no
//! engine or WASM runtime dependencies.

pub use openstranded_common_building::*;
pub use openstranded_common_crafting::*;
pub use openstranded_common_items::*;
pub use openstranded_common_objects::*;
pub use openstranded_common_survival::*;
pub use openstranded_common_units::*;
