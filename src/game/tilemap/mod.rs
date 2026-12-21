pub mod surroundings;
pub mod tileset;

use std::num::NonZeroU8;

use bevy::{
    asset::{AssetPath, LoadState, RenderAssetUsages, embedded_asset, embedded_path},
    ecs::system::{SystemParamItem, lifetimeless},
    image::{ImageSampler, ToExtents},
    material::descriptor::BindGroupLayoutDescriptor,
    platform::collections::HashSet,
    render::{
        material_bind_groups::FallbackBuffer,
        render_asset::RenderAssets,
        render_resource::{
            AsBindGroup, AsBindGroupError, BindGroupBuilder, BindGroupEntries, BindGroupLayout,
            BindGroupLayoutEntry, BindingResources, BindingType, BufferBindingType,
            BufferInitDescriptor, BufferUsages, OwnedBindingResource, PipelineCache,
            PreparedBindGroup, ShaderStages, ShaderType, TextureDataOrder, TextureDescriptor,
            TextureDimension, TextureFormat, TextureSampleType, TextureUsages,
            TextureViewDimension, encase::StorageBuffer,
        },
        renderer::RenderDevice,
        storage::GpuShaderBuffer,
        texture::{FallbackImage, GpuImage},
    },
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dPlugin},
};

use crate::prelude::*;

pub struct TilemapPlugin;
impl Plugin for TilemapPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "tilemap_material.wesl");

        app.init_asset::<tileset::Tileset>()
            .register_asset_loader(tileset::TilesetLoader)
            .add_plugins((
                Material2dPlugin::<TilemapMaterial>::default(),
                RegistryPlugin::<tileset::Tileset>::default(),
            ))
            .add_systems(Update, Tilemap::update);
    }
}

#[derive(Component, Debug, PartialEq, Reflect, Clone)]
#[require(Position)]
pub struct Tilemap {
    pub tilesets: HashMap<NonZeroU8, Handle<Tileset>>,
    /// The tiles present. Note that this is from the bottom left to the
    /// top right, ie
    /// ```text
    /// 678
    /// 345
    /// 012
    /// ```
    ///
    /// Each index is an entry into [`tiles`](Self::tiles).
    pub blocks: Arc<[u8]>,
    /// The size of the room, in tiles.
    pub size: TileCoords,
    /// Whether the edges of the bounding box should act like solid tiles for
    /// the purpose of choosing tiles to render.
    pub outside_is_solid: bool,
    pub seed: u32,
}
impl Tilemap {
    pub fn update(
        mut commands: Commands,
        tilemaps: Query<(Entity, Ref<Tilemap>)>,
        mut prev_loaded_tilesets: Local<HashSet<Handle<Tileset>>>,
        mut images: ResMut<Assets<Image>>,
        mut meshes: ResMut<Assets<Mesh>>,
        tilesets: Res<Assets<Tileset>>,
        asset_server: Res<AssetServer>,
        mut materials: ResMut<Assets<TilemapMaterial>>,
    ) {
        let all_handles = tilemaps
            .iter()
            .fold(HashSet::new(), |mut set, (_, tilemap)| {
                for tileset in tilemap.tilesets.values() {
                    set.insert(tileset.clone());
                }
                set
            });
        let current_loaded_tilesets = all_handles
            .into_iter()
            .filter(|id| matches!(asset_server.get_load_state(id), Some(LoadState::Loaded)))
            .collect::<HashSet<_>>();

        let changed = prev_loaded_tilesets
            .symmetric_difference(&current_loaded_tilesets)
            .collect::<HashSet<_>>();

        for (entity, tilemap) in tilemaps {
            if tilemap.is_changed()
                || tilemap
                    .tilesets
                    .values()
                    .any(|handle| changed.contains(handle))
            {
                Self::update_single(
                    commands.reborrow(),
                    entity,
                    &tilemap,
                    &mut images,
                    &mut meshes,
                    &tilesets,
                    &mut materials,
                );
            }
        }
        // not sure why i need to be explicit with this??
        drop(changed);

        *prev_loaded_tilesets = current_loaded_tilesets;
    }

    fn update_single(
        mut commands: Commands,
        entity: Entity,
        tilemap: &Tilemap,
        images: &mut Assets<Image>,
        meshes: &mut Assets<Mesh>,
        tilesets: &Assets<Tileset>,
        materials: &mut Assets<TilemapMaterial>,
    ) {
        let expected_tile_data_length = tilemap.size.element_product() as usize;
        if tilemap.blocks.len() != expected_tile_data_length {
            warn!(
                "Invalid tile data length for tilemap {} of size {:?}. Expected {}, got {}",
                entity,
                tilemap.size,
                expected_tile_data_length,
                tilemap.blocks.len(),
            );
            return;
        }

        let tile_data_image = Image {
            data: Some((&*tilemap.blocks).into()),
            data_order: TextureDataOrder::default(),
            texture_descriptor: TextureDescriptor {
                size: tilemap.size.as_uvec2().to_extents(),
                dimension: TextureDimension::D2,
                format: TextureFormat::R8Uint,
                label: Some("bg tile"),
                mip_level_count: 1,
                sample_count: 1,
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                view_formats: &[],
            },
            sampler: ImageSampler::nearest(),
            texture_view_descriptor: None,
            asset_usage: RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
            copy_on_resize: false,
        };
        let tile_data = images.add(tile_data_image);

        let mesh = meshes.add(bevy::shape::Rectangle::from_size(
            tilemap.size.to_pixel_position().as_raw(),
        ));

        let material = materials.add(TilemapMaterial {
            tile_data,
            tilesets: tilemap
                .tilesets
                .iter()
                .filter_map(|(idx, handle)| tilesets.get(handle).map(|data| (*idx, data.clone())))
                .collect(),
            seed: tilemap.seed,
            outside_is_solid: if tilemap.outside_is_solid { 1 } else { 0 },
        });

        commands
            .entity(entity)
            .insert((Mesh2d(mesh), MeshMaterial2d(material)));
    }
}

#[derive(Asset, TypePath, Debug, Clone)]
pub struct TilemapMaterial {
    tile_data: Handle<Image>,
    tilesets: HashMap<NonZeroU8, Tileset>,
    seed: u32,
    outside_is_solid: u32,
}
impl AsBindGroup for TilemapMaterial {
    type Data = ();

    type Param = (
        lifetimeless::SRes<RenderAssets<GpuImage>>,
        lifetimeless::SRes<FallbackImage>,
    );

    fn label() -> &'static str {
        "TilemapMaterial"
    }

    fn bind_group_data(&self) -> Self::Data {}

    fn build_bind_group(
        &self,
        _: &BindGroupLayout,
        _: &RenderDevice,
        _: &mut SystemParamItem<'_, '_, Self::Param>,
        _: bool,
        _: &mut BindGroupBuilder,
    ) -> Result<(), AsBindGroupError> {
        Err(AsBindGroupError::CreateBindGroupDirectly)
    }

    fn as_bind_group(
        &self,
        layout_descriptor: &BindGroupLayoutDescriptor,
        render_device: &RenderDevice,
        pipeline_cache: &PipelineCache,
        _fallback_buffer: &FallbackBuffer,
        _shader_buffer_assets: &RenderAssets<GpuShaderBuffer>,
        (image_assets, fallback_image): &mut SystemParamItem<'_, '_, Self::Param>,
    ) -> Result<PreparedBindGroup, AsBindGroupError> {
        let fallback = &fallback_image.d2;
        let mut textures: [&wgpu::TextureView; 255] = [&*fallback.texture_view; _];
        let mut tileset_info: Vec<[[u32; 16]; 256]> = vec![];
        let mut tileset_info_indexes: [u32; 255] = [0xFF; _];
        for i in 1..=255 {
            let Some(tileset) = self.tilesets.get(&NonZeroU8::new(i).unwrap()) else {
                continue;
            };

            tileset_info.push(
                tileset
                    .set
                    .0
                    .iter()
                    .map(|random_tiles| {
                        let mut set: [u32; 16] = [0xFFFFFFFF; _];
                        for (i, tile_location) in random_tiles.iter().enumerate() {
                            set[i] = (tile_location.x as u32) << 8 | (tile_location.y as u32);
                        }
                        set
                    })
                    .collect_array()
                    .unwrap(),
            );
            tileset_info_indexes[i as usize - 1] = tileset_info.len() as u32 - 1;
            let Some(image) = image_assets.get(&tileset.sprite) else {
                return Err(AsBindGroupError::RetryNextUpdate);
            };
            textures[i as usize - 1] = &*image.texture_view;
        }

        let data_img = image_assets
            .get(&self.tile_data)
            .ok_or(AsBindGroupError::RetryNextUpdate)?;

        let seed = {
            let mut buffer = StorageBuffer::new(Vec::new());
            buffer.write(&self.seed).unwrap();
            render_device.create_buffer_with_data(&BufferInitDescriptor {
                label: None,
                usage: BufferUsages::STORAGE,
                contents: buffer.as_ref(),
            })
        };
        let outside_is_solid = {
            let mut buffer = StorageBuffer::new(Vec::new());
            buffer.write(&self.outside_is_solid).unwrap();
            render_device.create_buffer_with_data(&BufferInitDescriptor {
                label: None,
                usage: BufferUsages::STORAGE,
                contents: buffer.as_ref(),
            })
        };
        let tileset_info = {
            let mut buffer = StorageBuffer::new(Vec::new());
            buffer.write(&tileset_info).unwrap();
            render_device.create_buffer_with_data(&BufferInitDescriptor {
                label: None,
                usage: BufferUsages::STORAGE,
                contents: buffer.as_ref(),
            })
        };
        let tileset_info_indexes = {
            let mut buffer = StorageBuffer::new(Vec::new());
            buffer.write(&tileset_info_indexes).unwrap();
            render_device.create_buffer_with_data(&BufferInitDescriptor {
                label: None,
                usage: BufferUsages::STORAGE,
                contents: buffer.as_ref(),
            })
        };

        let bind_group_entries = BindGroupEntries::with_indices((
            (0, &data_img.texture_view),
            (1, seed.as_entire_binding()),
            (2, outside_is_solid.as_entire_binding()),
            (3, &textures[..]),
            (4, tileset_info.as_entire_binding()),
            (5, tileset_info_indexes.as_entire_binding()),
        ));
        let bind_group = render_device.create_bind_group(
            Self::label(),
            &pipeline_cache.get_bind_group_layout(layout_descriptor),
            &bind_group_entries,
        );

        Ok(PreparedBindGroup {
            bindings: BindingResources(vec![
                (1, OwnedBindingResource::Buffer(seed)),
                (2, OwnedBindingResource::Buffer(outside_is_solid)),
                (4, OwnedBindingResource::Buffer(tileset_info)),
                (5, OwnedBindingResource::Buffer(tileset_info_indexes)),
            ]),
            bind_group,
        })
    }

    fn bind_group_layout_entries(
        _render_device: &RenderDevice,
        _force_no_bindless: bool,
    ) -> Vec<BindGroupLayoutEntry>
    where
        Self: Sized,
    {
        vec![
            BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Texture {
                    multisampled: false,
                    sample_type: TextureSampleType::Uint,
                    view_dimension: TextureViewDimension::D2,
                },
                count: None,
            },
            BindGroupLayoutEntry {
                binding: 1,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: Some(<u32 as ShaderType>::min_size()),
                },
                count: None,
            },
            BindGroupLayoutEntry {
                binding: 2,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: Some(<u32 as ShaderType>::min_size()),
                },
                count: None,
            },
            BindGroupLayoutEntry {
                binding: 3,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Texture {
                    sample_type: TextureSampleType::Float { filterable: true },
                    view_dimension: TextureViewDimension::D2,
                    multisampled: false,
                },
                count: std::num::NonZeroU32::new(255),
            },
            BindGroupLayoutEntry {
                binding: 4,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: Some(<Vec<[[u32; 16]; 256]> as ShaderType>::min_size()),
                },
                count: None,
            },
            BindGroupLayoutEntry {
                binding: 5,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: Some(<[u32; 255] as ShaderType>::min_size()),
                },
                count: None,
            },
        ]
    }
}
impl Material2d for TilemapMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("tilemap_material.wesl"))
                .with_source("embedded"),
        )
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}
