use crate::Color;
use crate::resource_manager::Handle;
use crate::texture::GpuTexture;

#[derive(Copy, Clone, Default)]
pub struct Paint {
    pub color: Color,
    pub texture_id: Option<Handle<GpuTexture>>,
}
