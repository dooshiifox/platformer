pub mod surroundings;
pub mod tileset;

use std::num::NonZeroU8;

use bevy::{
    asset::{AssetPath, RenderAssetUsages, embedded_asset, embedded_path},
    ecs::system::{SystemParamItem, lifetimeless},
    image::{ImageSampler, ToExtents},
    render::{
        render_asset::RenderAssets,
        render_resource::{
            AsBindGroup, AsBindGroupError, BindGroupBuilder, BindGroupLayout, BindGroupLayoutEntry,
            BindingType, BufferBindingType, BufferInitDescriptor, BufferUsages, ShaderStages,
            ShaderType, TextureDataOrder, TextureDescriptor, TextureDimension, TextureFormat,
            TextureSampleType, TextureUsages, TextureViewDimension, UnpreparedBindingResource,
            encase::UniformBuffer,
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
            .add_plugins(Material2dPlugin::<TilemapMaterial>::default())
            .add_systems(Update, Tilemap::update);
    }
}

#[derive(Component, Debug, PartialEq, Reflect, Clone)]
#[require(Position)]
pub struct Tilemap {
    pub tilesets: HashMap<NonZeroU8, Handle<tileset::Tileset>>,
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
}
impl Tilemap {
    fn update(
        mut commands: Commands,
        changed: Query<(Entity, &Tilemap, &GlobalPosition), Changed<Tilemap>>,
        mut images: ResMut<Assets<Image>>,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<TilemapMaterial>>,
    ) {
        for (entity, tilemap, pos) in changed {
            Self::update_single(
                commands.reborrow(),
                entity,
                tilemap,
                *pos,
                &mut images,
                &mut meshes,
                &mut materials,
            );
        }
    }

    fn update_single(
        mut commands: Commands,
        entity: Entity,
        tilemap: &Tilemap,
        position: GlobalPosition,
        images: &mut Assets<Image>,
        meshes: &mut Assets<Mesh>,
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
            tilesets: tilemap.tilesets.clone(),
            position: position.as_raw(),
            outside_is_solid: if tilemap.outside_is_solid { 1 } else { 0 },
        });

        commands
            .entity(entity)
            .insert((Mesh2d(mesh), MeshMaterial2d(material)));
    }
}

#[derive(Asset, TypePath, Debug, Clone)]
struct TilemapMaterial {
    tile_data: Handle<Image>,
    tilesets: HashMap<NonZeroU8, Handle<tileset::Tileset>>,
    position: Vec2,
    outside_is_solid: u32,
}
impl AsBindGroup for TilemapMaterial {
    type Data = ();

    type Param = (
        lifetimeless::SRes<RenderAssets<GpuImage>>,
        lifetimeless::SRes<FallbackImage>,
        lifetimeless::SRes<RenderAssets<GpuShaderBuffer>>,
    );

    fn label() -> &'static str {
        "TilemapMaterial"
    }

    fn bind_group_data(&self) -> Self::Data {}

    fn build_bind_group(
        &self,
        _layout: &BindGroupLayout,
        render_device: &RenderDevice,
        (images, fallback_image, _storage_buffers): &mut SystemParamItem<'_, '_, Self::Param>,
        _force_no_bindless: bool,
        output: &mut BindGroupBuilder,
    ) -> Result<(), AsBindGroupError> {
        output.binding_resources.push((
            0,
            UnpreparedBindingResource::TextureView(TextureViewDimension::D2, {
                let handle: Option<&Handle<Image>> = (&self.tile_data).into();
                if let Some(handle) = handle {
                    images
                        .get(handle)
                        .ok_or(AsBindGroupError::RetryNextUpdate)?
                        .texture_view
                        .clone()
                } else {
                    match TextureViewDimension::D2 {
                        TextureViewDimension::D1 => &fallback_image.d1,
                        TextureViewDimension::D2 => &fallback_image.d2,
                        TextureViewDimension::D2Array => &fallback_image.d2_array,
                        TextureViewDimension::Cube => &fallback_image.cube,
                        TextureViewDimension::CubeArray => &fallback_image.cube_array,
                        TextureViewDimension::D3 => &fallback_image.d3,
                    }
                    .texture_view
                    .clone()
                }
            }),
        ));

        output.binding_resources.push({
            let mut buffer = UniformBuffer::new(Vec::new());
            buffer.write(&self.position).unwrap();
            (
                1,
                UnpreparedBindingResource::Buffer(render_device.create_buffer_with_data(
                    &BufferInitDescriptor {
                        label: None,
                        usage: BufferUsages::UNIFORM,
                        contents: buffer.as_ref(),
                    },
                )),
            )
        });

        output.binding_resources.push({
            let mut buffer = UniformBuffer::new(Vec::new());
            buffer.write(&self.outside_is_solid).unwrap();
            (
                2,
                UnpreparedBindingResource::Buffer(render_device.create_buffer_with_data(
                    &BufferInitDescriptor {
                        label: None,
                        usage: BufferUsages::UNIFORM,
                        contents: buffer.as_ref(),
                    },
                )),
            )
        });

        Ok(())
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
                visibility: ShaderStages::VERTEX | ShaderStages::FRAGMENT,
                ty: BindingType::Texture {
                    multisampled: false,
                    sample_type: TextureSampleType::Uint,
                    view_dimension: TextureViewDimension::D2,
                },
                count: None,
            },
            BindGroupLayoutEntry {
                binding: 1,
                visibility: ShaderStages::FRAGMENT | ShaderStages::VERTEX | ShaderStages::COMPUTE,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: Some(<Vec2 as ShaderType>::min_size()),
                },
                count: None,
            },
            BindGroupLayoutEntry {
                binding: 2,
                visibility: ShaderStages::FRAGMENT | ShaderStages::VERTEX | ShaderStages::COMPUTE,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: Some(<u32 as ShaderType>::min_size()),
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
