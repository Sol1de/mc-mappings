# Minecraft v1 symbol catalog

`data_version` 4 of the [bundled tables](../data/README.md) declares the symbols below: those
required by the mc-bridge API v1 catalog (`mc_bridge/spec/api-v1.md`, appendix), operation by
operation. Every [target configuration](configurations.md) resolves all the symbols of its
Minecraft version; no configuration has partial support.

The list is maintained as the `mc_mappings_generator` input
`consumers/mc_mappings/catalog-v1.json`, which names each symbol by its Mojang name (1.21,
1.21.11), its MCP name (1.7.10, 1.8, 1.8.9) and its semantic types. Adding, removing or renaming a symbol means editing that file, regenerating the
tables and publishing a new `data_version`; published identifiers are never reused for another
meaning. Every identifier of `data_version` 1 (19 classes, 13 fields, 36 methods) is kept.

| | Classes | Fields | Methods |
| --- | --- | --- | --- |
| Catalog | 79 | 90 | 185 |
| Minecraft 1.21 | 77 | 90 | 175 |
| Minecraft 1.21.11 | 79 | 90 | 177 |
| Minecraft 1.8.9 | 51 | 70 | 87 |
| Minecraft 1.8 | 51 | 70 | 86 |
| Minecraft 1.7.10 | 45 | 67 | 60 |

A member identifier is its class identifier, a dot and the name below
(`minecraft.entity` + `get_id` → `minecraft.entity.get_id`). ¹ exists in 1.21 only, ² in
1.21.11 only (`catalog.scoped`), ³ has a different type in the two versions.

| Class | Fields | Methods |
| --- | --- | --- |
| `minecraft.client` | `player`, `level`, `game_mode`, `game_renderer`, `hit_result`, `options`, `screen`, `right_click_delay`, `miss_time`, `timer`, `mouse_handler` | `get_instance`, `get_user`, `tick`, `get_connection`, `get_window` |
| `minecraft.blockable_event_loop` | — | `execute`, `is_same_thread` |
| `minecraft.user` | — | `get_name`, `get_profile_id` |
| `minecraft.entity` | `xo`, `yo`, `zo`, `tick_count`, `y_rot`, `x_rot`, `y_rot_o`, `x_rot_o`, `fall_distance` ³ | `get_id`, `get_uuid`, `get_type`, `get_x`, `get_y`, `get_z`, `get_y_rot`, `get_x_rot`, `set_y_rot`, `set_x_rot`, `get_delta_movement`, `set_delta_movement`, `is_alive`, `is_removed`, `on_ground`, `get_bounding_box`, `get_eye_height`, `is_shift_key_down`, `is_sprinting`, `is_swimming`, `is_invisible`, `is_currently_glowing`, `get_custom_name`, `get_vehicle`, `set_pos`, `set_on_ground`, `get_position_codec` |
| `minecraft.entity_type` | — | `get_description_id` |
| `minecraft.living_entity` | `hurt_time` | `get_health`, `get_max_health`, `is_fall_flying`, `get_item_by_slot`, `get_absorption_amount`, `is_using_item`, `get_use_item_remaining_ticks`, `get_main_hand_item`, `get_active_effects`, `get_attributes`, `swing` |
| `minecraft.player` | `container_menu` | `get_inventory`, `get_game_profile`, `get_food_data`, `get_abilities`, `get_attack_strength_scale`, `get_cooldowns` |
| `minecraft.local_player` | — | `send_position`, `set_sprinting`, `drop`, `respawn` |
| `minecraft.inventory` | `selected` | `get_item`, `get_container_size` |
| `minecraft.item_stack` | — | `is_empty`, `get_count`, `get_item`, `get_damage_value`, `get_max_damage`, `get_enchantments` |
| `minecraft.item` | — | `get_description_id` |
| `minecraft.level` | — | `dimension`, `get_block_state`, `clip` |
| `minecraft.client_level` | — | `entities_for_rendering`, `tick_rate_manager`, `get_entity` |
| `minecraft.resource_key` | — | `location` |
| `minecraft.resource_location` | — | — |
| `minecraft.vec3` | `x`, `y`, `z` | `new` |
| `minecraft.multi_player_game_mode` | `destroy_progress` | `handle_inventory_mouse_click`, `get_player_mode`, `is_destroying`, `attack`, `use_item`, `use_item_on`, `release_using_item`, `interact`, `start_destroy_block`, `continue_destroy_block`, `stop_destroy_block` |
| `minecraft.abstract_container_menu` | `container_id`, `slots` | `get_carried` |
| `minecraft.click_type` | `pickup`, `quick_move`, `swap`, `throw` | — |
| `minecraft.aabb` | `min_x`, `min_y`, `min_z`, `max_x`, `max_y`, `max_z` | — |
| `minecraft.component` | — | `get_string` |
| `minecraft.equipment_slot` | `mainhand`, `offhand`, `feet`, `legs`, `chest`, `head` | — |
| `minecraft.food_data` | — | `get_food_level`, `get_saturation_level` |
| `minecraft.game_type` | `survival`, `creative`, `adventure`, `spectator` | — |
| `minecraft.abilities` | `flying`, `mayfly`, `instabuild` | — |
| `minecraft.item_enchantments` | — | `entry_set` |
| `minecraft.holder` | — | `get_registered_name` |
| `minecraft.game_renderer` | — | `pick`, `get_main_camera`, `get_fov` ³ |
| `minecraft.hit_result` | — | `get_type`, `get_location` |
| `minecraft.hit_result_type` | `miss`, `block`, `entity` | — |
| `minecraft.block_hit_result` | — | `get_block_pos`, `get_direction`, `is_inside`, `new` |
| `minecraft.block_pos` | — | `new`, `get_x`, `get_y`, `get_z` |
| `minecraft.direction` | — | `get_3d_data_value`, `from_3d_data_value` |
| `minecraft.entity_hit_result` | — | `get_entity` |
| `minecraft.vec3i` | — | — |
| `minecraft.block_state` | — | `is_air`, `can_be_replaced`, `get_collision_shape`, `get_fluid_state`, `get_block` |
| `minecraft.block_state_base` | — | — |
| `minecraft.block_getter` | — | — |
| `minecraft.voxel_shape` | — | `is_empty` |
| `minecraft.fluid_state` | — | `is_empty` |
| `minecraft.block` | — | `get_description_id` |
| `minecraft.block_behaviour` | — | — |
| `minecraft.clip_context` | — | `new` |
| `minecraft.clip_context_block` | `collider`, `outline` | — |
| `minecraft.clip_context_fluid` | `none`, `any` | — |
| `minecraft.camera` | — | `get_position`, `get_y_rot`, `get_x_rot`, `is_detached` |
| `minecraft.options` | `key_attack`, `key_use`, `key_up`, `key_down`, `key_left`, `key_right`, `key_jump`, `key_shift`, `key_sprint`, `key_drop`, `key_swap_offhand`, `key_hotbar_slots` | `fov`, `gamma`, `sensitivity` |
| `minecraft.option_instance` | `value` | `get` |
| `minecraft.screen` | — | — |
| `minecraft.chat_screen` | — | — |
| `minecraft.inventory_screen` | — | — |
| `minecraft.creative_mode_inventory_screen` | — | — |
| `minecraft.abstract_container_screen` | — | — |
| `minecraft.non_null_list` | — | — |
| `minecraft.slot` | — | `get_item` |
| `minecraft.mob_effect_instance` | — | `get_effect`, `get_amplifier`, `get_duration` |
| `minecraft.attribute_map` | `attributes` | — |
| `minecraft.attribute_instance` | — | `get_attribute`, `get_base_value`, `get_value`, `set_base_value` |
| `minecraft.client_packet_listener` | — | `get_online_players`, `send_chat`, `send_command`, `send`, `handle_set_entity_motion`, `handle_teleport_entity`, `handle_move_entity`, `handle_entity_position_sync` ² |
| `minecraft.player_info` | — | `get_profile`, `get_latency`, `get_game_mode`, `get_tab_list_display_name` |
| `minecraft.key_mapping` | `click_count`, `down`, `key` | `is_down`, `set_down` |
| `minecraft.input_constants_key` | — | `get_value`, `get_type` |
| `minecraft.input_constants_type` | `mouse` | — |
| `minecraft.window` | — | `get_window` |
| `minecraft.item_cooldowns` | — | `get_cooldown_percent` ³ |
| `minecraft.delta_tracker_timer` | `ms_per_tick` | — |
| `minecraft.tick_rate_manager` | — | `tickrate`, `set_tick_rate` |
| `minecraft.mouse_handler` | `accumulated_dx`, `accumulated_dy` | `turn_player` |
| `minecraft.interaction_hand` | `main_hand`, `off_hand` | — |
| `minecraft.interaction_result` | — | — |
| `minecraft.client_common_packet_listener_impl` | — | — |
| `minecraft.packet` | — | — |
| `minecraft.set_entity_motion_packet` | — | `get_id`, `new`, `get_xa` ¹, `get_ya` ¹, `get_za` ¹, `get_movement` ² |
| `minecraft.teleport_entity_packet` | — | `get_id`, `is_on_ground`, `get_x` ¹, `get_y` ¹, `get_z` ¹, `get_y_rot` ¹, `get_x_rot` ¹, `change` ², `relatives` ² |
| `minecraft.move_entity_packet` | — | `get_entity`, `get_xa`, `get_ya`, `get_za`, `has_position`, `has_rotation`, `is_on_ground`, `get_y_rot` ³, `get_x_rot` ³ |
| `minecraft.vec_delta_codec` | — | `decode` |
| `minecraft.move_player_packet` | `x`, `y`, `z`, `y_rot`, `x_rot`, `on_ground`, `has_pos`, `has_rot` | — |
| `minecraft.position_move_rotation` ² | — | `position` ², `y_rot` ², `x_rot` ² |
| `minecraft.entity_position_sync_packet` ² | — | `id` ², `values` ², `on_ground` ² |

Identifiers are stable across provider renames: `minecraft.resource_location` is Mojang's
`ResourceLocation` in 1.21 and `Identifier` in 1.21.11, and `minecraft.resource_key.location` is
`location()` then `identifier()`. Mojang restructured the entity-motion and teleport packets
between the two versions: their content is read through version-scoped symbols.

## 1.7.10, 1.8 and 1.8.9

These versions have no Mojang mappings. A symbol exists there only when MCP has a member with the
same meaning; it is matched by MCP name and declares its own types where they differ (for
example `minecraft.key_mapping.key` is the `int` key code, `minecraft.mob_effect_instance.get_effect`
the `int` potion id, `minecraft.living_entity.get_item_by_slot` takes an `int` slot,
`minecraft.multi_player_game_mode.handle_inventory_mouse_click` takes an `int` click mode and
returns the item stack). Every other symbol is absent (`catalog.scoped`), including whole concepts
that did not exist yet (`ClickType`, `InteractionHand`, `ResourceKey`, `Holder`, the camera,
option instances, voxel shapes) and values that are fields rather than accessors in MCP (entity
position, hit result content). The list below gives the symbols that exist; ⁴ from 1.8 only,
⁵ in 1.8.9 only. Per-version names and types are in the catalog file.

| Class | MCP class | Fields | Methods |
| --- | --- | --- | --- |
| `minecraft.client` | `Minecraft` | `player`, `level`, `game_mode`, `game_renderer`, `hit_result`, `options`, `screen`, `right_click_delay`, `miss_time`, `timer`, `mouse_handler` | `get_instance`, `get_user`, `tick`, `get_connection` |
| `minecraft.blockable_event_loop` ⁴ | `IThreadListener` | — | `execute` ⁴, `is_same_thread` ⁴ |
| `minecraft.user` | `Session` | — | `get_name` |
| `minecraft.entity` | `Entity` | `xo`, `yo`, `zo`, `tick_count`, `y_rot`, `x_rot`, `y_rot_o`, `x_rot_o`, `fall_distance` | `get_id`, `get_uuid`, `set_delta_movement`, `is_alive`, `get_bounding_box` ⁴, `get_eye_height`, `is_shift_key_down`, `is_sprinting`, `is_invisible`, `get_custom_name` ⁴, `set_pos` |
| `minecraft.living_entity` | `EntityLivingBase` | `hurt_time` | `get_health`, `get_max_health`, `get_item_by_slot`, `get_absorption_amount`, `get_main_hand_item`, `get_active_effects`, `get_attributes`, `swing` |
| `minecraft.player` | `EntityPlayer` | `container_menu` | `get_game_profile`, `get_food_data` |
| `minecraft.local_player` | `EntityPlayerSP` (1.7.10: `EntityClientPlayerMP`) | — | `send_position`, `set_sprinting` ⁴, `respawn` |
| `minecraft.inventory` | `InventoryPlayer` | `selected` | `get_item`, `get_container_size` |
| `minecraft.item_stack` | `ItemStack` | — | `get_item`, `get_damage_value`, `get_max_damage` |
| `minecraft.item` | `Item` | — | `get_description_id` |
| `minecraft.level` | `World` | — | `get_block_state` ⁴ |
| `minecraft.client_level` | `WorldClient` | — | `entities_for_rendering`, `get_entity` |
| `minecraft.resource_location` | `ResourceLocation` | — | — |
| `minecraft.vec3` | `Vec3` | `x`, `y`, `z` | `new` |
| `minecraft.multi_player_game_mode` | `PlayerControllerMP` | `destroy_progress` | `handle_inventory_mouse_click`, `get_player_mode` ⁴, `is_destroying` ⁵, `attack`, `use_item`, `use_item_on` ⁴, `release_using_item`, `interact`, `start_destroy_block` ⁴, `continue_destroy_block` ⁴, `stop_destroy_block` |
| `minecraft.abstract_container_menu` | `Container` | `container_id`, `slots` | — |
| `minecraft.aabb` | `AxisAlignedBB` | `min_x`, `min_y`, `min_z`, `max_x`, `max_y`, `max_z` | — |
| `minecraft.component` | `IChatComponent` | — | `get_string` |
| `minecraft.food_data` | `FoodStats` | — | `get_food_level`, `get_saturation_level` |
| `minecraft.game_type` | `WorldSettings$GameType` | `survival`, `creative`, `adventure`, `spectator` ⁴ | — |
| `minecraft.abilities` | `PlayerCapabilities` | `flying`, `mayfly`, `instabuild` | — |
| `minecraft.game_renderer` | `EntityRenderer` | — | `pick`, `get_fov` |
| `minecraft.hit_result` | `MovingObjectPosition` | — | — |
| `minecraft.hit_result_type` | `MovingObjectPosition$MovingObjectType` | `miss`, `block`, `entity` | — |
| `minecraft.block_pos` ⁴ | `BlockPos` | — | `new` ⁴, `get_x` ⁴, `get_y` ⁴, `get_z` ⁴ |
| `minecraft.direction` | `EnumFacing` | — | `get_3d_data_value` ⁴, `from_3d_data_value` |
| `minecraft.vec3i` ⁴ | `Vec3i` | — | — |
| `minecraft.block_state` ⁴ | `IBlockState` | — | `get_block` ⁴ |
| `minecraft.block_state_base` ⁴ | `BlockStateBase` | — | — |
| `minecraft.block_getter` | `IBlockAccess` | — | — |
| `minecraft.block` | `Block` | — | `get_description_id` |
| `minecraft.options` | `GameSettings` | `key_attack`, `key_use`, `key_up`, `key_down`, `key_left`, `key_right`, `key_jump`, `key_shift`, `key_sprint`, `key_drop`, `key_hotbar_slots` | — |
| `minecraft.screen` | `GuiScreen` | — | — |
| `minecraft.chat_screen` | `GuiChat` | — | — |
| `minecraft.inventory_screen` | `GuiInventory` | — | — |
| `minecraft.creative_mode_inventory_screen` | `GuiContainerCreative` | — | — |
| `minecraft.abstract_container_screen` | `GuiContainer` | — | — |
| `minecraft.slot` | `Slot` | — | `get_item` |
| `minecraft.mob_effect_instance` | `PotionEffect` | — | `get_effect`, `get_amplifier`, `get_duration` |
| `minecraft.attribute_map` | `BaseAttributeMap` | `attributes` | — |
| `minecraft.attribute_instance` | `IAttributeInstance` | — | `get_base_value`, `get_value`, `set_base_value` |
| `minecraft.client_packet_listener` | `NetHandlerPlayClient` | — | `get_online_players` ⁴, `send`, `handle_set_entity_motion`, `handle_teleport_entity`, `handle_move_entity` |
| `minecraft.player_info` ⁴ | `NetworkPlayerInfo` | — | `get_profile` ⁴, `get_latency` ⁴, `get_game_mode` ⁴, `get_tab_list_display_name` ⁴ |
| `minecraft.key_mapping` | `KeyBinding` | `click_count`, `key`, `down` | `is_down` |
| `minecraft.delta_tracker_timer` | `Timer` | — | — |
| `minecraft.mouse_handler` | `MouseHelper` | `accumulated_dx`, `accumulated_dy` | — |
| `minecraft.packet` | `Packet` | — | — |
| `minecraft.set_entity_motion_packet` | `S12PacketEntityVelocity` | — | `get_id` ⁴ |
| `minecraft.teleport_entity_packet` | `S18PacketEntityTeleport` | — | `get_id` ⁴, `is_on_ground` ⁴ |
| `minecraft.move_entity_packet` | `S14PacketEntity` | — | `get_entity` ⁴, `is_on_ground` ⁴ |
| `minecraft.move_player_packet` | `C03PacketPlayer` | `x`, `y`, `z`, `y_rot`, `x_rot`, `on_ground` ⁴, `has_pos` ⁴, `has_rot` | — |
