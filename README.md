# openstranded-common

**Meta-crate** for the [OpenStranded](https://github.com/OpenStranded) project.

Re-exports all `openstranded-common-*` domain types so you can add everything
with a single dependency:

```toml
[dependencies]
openstranded-common = "0.1"
```

```rust
use openstranded_common::*;
// ItemDef, ItemStack, RecipeDef, BuildingDef,
// SurvivalParams, ObjectDef, UnitDef, …
```

## Included crates

| Crate | Version | Description | Repository |
|-------|---------|-------------|------------|
| `openstranded-common-items` | 0.1 | Item types: ItemDef, ItemStack, ItemGroup, Material | [github](https://github.com/OpenStranded/common-items) · [codeberg](https://codeberg.org/OpenStranded/common-items) |
| `openstranded-common-crafting` | 0.1 | Crafting types: RecipeDef, RecipeRequirement, RecipeResult | [github](https://github.com/OpenStranded/common-crafting) · [codeberg](https://codeberg.org/OpenStranded/common-crafting) |
| `openstranded-common-building` | 0.1 | Building types: BuildingDef, BuildingGroup, BuildSpace | [github](https://github.com/OpenStranded/common-building) · [codeberg](https://codeberg.org/OpenStranded/common-building) |
| `openstranded-common-survival` | 0.1 | Survival types: SurvivalParams, HealthSystem, ExhaustRate | [github](https://github.com/OpenStranded/common-survival) · [codeberg](https://codeberg.org/OpenStranded/common-survival) |
| `openstranded-common-objects` | 0.1 | World object types: ObjectDef, CollisionMode, SpawnDef | [github](https://github.com/OpenStranded/common-objects) · [codeberg](https://codeberg.org/OpenStranded/common-objects) |
| `openstranded-common-units` | 0.1 | Unit types: UnitDef, AnimFrame, LootEntry, VehicleParams | [github](https://github.com/OpenStranded/common-units) · [codeberg](https://codeberg.org/OpenStranded/common-units) |

## Dependencies

Only `serde` (transitively through the sub-crates). All sub-crates are pure
data types with no engine or WASM runtime dependencies.

## License

GPL-3.0-or-later
