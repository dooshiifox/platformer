use bevy::{
    camera::{RenderTarget, visibility::RenderLayers},
    picking::{
        PickingSystems,
        backend::{HitData, PointerHits, ray::RayMap},
        pointer::{PointerId, PointerLocation},
    },
    window::PrimaryWindow,
};

use crate::prelude::*;

/// Declares that an entity can receive picking events in the editor.
///
/// This means that an entity can check if its hovered, clicked on, etc.
#[derive(Component, Reflect, Clone, PartialEq, Default, Debug)]
#[require(Pickable)]
pub enum PickableRegion {
    #[default]
    Component,
    Custom(Collider),
}

pub struct RegionPickingPlugin;

impl Plugin for RegionPickingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, region_picking.in_set(PickingSystems::Backend));
    }
}

// NOTE: This is largely from bevy's sprite_picking function
fn region_picking(
    pointers: Query<(&PointerId, &PointerLocation)>,
    cameras: Query<(
        Entity,
        &Camera,
        &RenderTarget,
        &GlobalTransform,
        &Projection,
        Option<&RenderLayers>,
    )>,
    primary_window: Query<Entity, With<PrimaryWindow>>,
    sprite_query: Query<(
        Entity,
        &GlobalTransform,
        Option<&Collider>,
        &Pickable,
        &PickableRegion,
        Option<&ViewVisibility>,
        Option<&RenderLayers>,
    )>,
    mut pointer_hits_writer: MessageWriter<PointerHits>,
    ray_map: Res<RayMap>,
) {
    let mut sorted_sprites: Vec<_> = sprite_query
        .iter()
        .filter_map(
            |(entity, transform, collider, pickable, region, vis, render_layers)| {
                if !transform.affine().is_nan() && vis.is_none_or(|vis| vis.get()) {
                    let region = match region {
                        PickableRegion::Component => collider?,
                        PickableRegion::Custom(collider) => collider,
                    };
                    Some((entity, transform, region, pickable, render_layers))
                } else {
                    None
                }
            },
        )
        .collect();

    // radsort is a stable radix sort that performed better than `slice::sort_by_key`
    radsort::sort_by_key(&mut sorted_sprites, |(_, transform, _, _, _)| {
        -transform.translation().z
    });

    let primary_window = primary_window.single().ok();

    let pick_sets = ray_map.iter().flat_map(|(ray_id, ray)| {
        let mut blocked = false;

        let Ok((
            cam_entity,
            camera,
            render_target,
            cam_transform,
            Projection::Orthographic(cam_ortho),
            cam_render_layers,
        )) = cameras.get(ray_id.camera)
        else {
            return None;
        };

        if !camera.is_active {
            return None;
        }

        let location = pointers.iter().find_map(|(id, loc)| {
            if *id == ray_id.pointer {
                return loc.location.as_ref();
            }
            None
        })?;

        if render_target
            .normalize(primary_window)
            .is_none_or(|x| x != location.target)
        {
            return None;
        }

        let viewport_pos = location.position;
        if let Some(viewport) = camera.logical_viewport_rect()
            && !viewport.contains(viewport_pos)
        {
            // The pointer is outside the viewport, skip it
            return None;
        }

        let cursor_ray_len = cam_ortho.far - cam_ortho.near;
        let cursor_ray_end = ray.origin + ray.direction * cursor_ray_len;

        let picks: Vec<(Entity, HitData)> = sorted_sprites
            .iter()
            .filter_map(
                |(entity, transform, region, pickable, sprite_render_layers)| {
                    if blocked {
                        return None;
                    }

                    // Filter out sprites based on whether they share RenderLayers with the current
                    // ray's associated camera.
                    // Any entity without a RenderLayers component will by default be
                    // on RenderLayers::layer(0) only.
                    if !cam_render_layers
                        .unwrap_or_default()
                        .intersects(sprite_render_layers.unwrap_or_default())
                    {
                        return None;
                    }

                    // Transform cursor line segment to sprite coordinate system
                    let world_to_region = transform.affine().inverse();
                    let cursor_start_region = world_to_region.transform_point3(ray.origin);
                    let cursor_end_region = world_to_region.transform_point3(cursor_ray_end);

                    // Find where the cursor segment intersects the plane Z=0 (which is the sprite's
                    // plane in sprite-local space). It may not intersect if, for example, we're
                    // viewing the sprite side-on
                    if cursor_start_region.z == cursor_end_region.z {
                        // Cursor ray is parallel to the sprite and misses it
                        return None;
                    }
                    let lerp_factor =
                        f32::inverse_lerp(cursor_start_region.z, cursor_end_region.z, 0.0);
                    if !(0.0..=1.0).contains(&lerp_factor) {
                        // Lerp factor is out of range, meaning that while an infinite line cast by
                        // the cursor would intersect the sprite, the sprite is not between the
                        // camera's near and far planes
                        return None;
                    }
                    // Otherwise we can interpolate the xy of the start and end positions by the
                    // lerp factor to get the cursor position in sprite space!
                    let cursor_pos_region = cursor_start_region
                        .lerp(cursor_end_region, lerp_factor)
                        .xy();

                    // info!(?cursor_pos_region, ?world_to_region, ?region);

                    if !region.intersects_point(cursor_pos_region) {
                        return None;
                    }

                    blocked = pickable.should_block_lower;

                    let hit_pos_world = transform.transform_point(cursor_pos_region.extend(0.0));
                    // Transform point from world to camera space to get the Z distance
                    let hit_pos_cam = cam_transform
                        .affine()
                        .inverse()
                        .transform_point3(hit_pos_world);
                    // HitData requires a depth as calculated from the camera's near clipping plane
                    let depth = -cam_ortho.near - hit_pos_cam.z;
                    Some((
                        *entity,
                        HitData::new(
                            cam_entity,
                            depth,
                            Some(hit_pos_world),
                            Some(*transform.back()),
                        ),
                    ))
                },
            )
            .collect();

        Some((ray_id.pointer, picks, camera.order))
    });

    pick_sets.for_each(|(pointer, picks, order)| {
        pointer_hits_writer.write(PointerHits::new(pointer, picks, order as f32));
    });
}
