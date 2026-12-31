//! Vulkan bridge contract for external post passes (DLSS-NR). See `docs/PLAYER_MODS.md` §7.
//!
//! **The interop is asymmetric, in our favour.** The DLSS-NR Vulkan *implicit layer*
//! (`/usr/lib64/dlssnr/layer/libVkLayer_NV_dlssnr.so`, manifests in
//! `/usr/share/vulkan/implicit_layer.d/VK_LAYER_NV_dlssnr.*.json`) adds its own device extensions
//! when it intercepts `vkCreateDevice` (`VK_NVX_binary_import`, `VK_NVX_image_view_handle`,
//! `VK_NV_optical_flow`, dma-buf, timeline semaphores). wgpu never has to ask for them, and it
//! cannot: wgpu-hal has no extension passthrough. So our side of the contract is only:
//!
//! 1. render an opaque scene through a depth attachment and a **motion-vector attachment**
//!    ([`crate::frame`] adds both prepasses);
//! 2. publish their formats/sizes so a pass that wants to bind them knows what it is looking at.
//!
//! Verified: with `VKLayer_DLSS5=1`, running `play` makes the layer allocate
//! `/tmp/dlssnr-1000/shm.bin` and record `width=1280 height=720 seq_req=<frames>` — it is already
//! reading our frames with no code change. What it does not have is the model helper running
//! (`helper_state` ≠ running under Wine), and depth/velocity are only used if the layer's own
//! `mvec` setting is on and it can tell them apart; it defaults to NVIDIA Optical Flow otherwise.
//!
//! Env: `RE6_BRIDGE=1` logs the raw `VkInstance`/`VkPhysicalDevice`/`VkDevice` handles (via
//! `wgpu`'s `as_hal`); `RE6_BRIDGE_TRACE=1` logs the per-frame attachment set.

use bevy::{
    core_pipeline::prepass::ViewPrepassTextures,
    prelude::*,
    render::{
        Render, RenderSet,
        renderer::{RenderAdapter, RenderDevice},
        RenderApp,
    },
};

/// What the renderer hands to an external pass this frame (one per camera).
#[derive(Resource, Debug, Default, Clone)]
pub struct FrameAttachments {
    pub size: (u32, u32),
    /// `(format, texture id)`; the id is wgpu's opaque asset handle, not a `VkImage` (see `bridge`
    /// module docs for how to reach the real one from the same view).
    pub depth: Option<(String, String)>,
    pub motion_vectors: Option<(String, String)>,
    pub normals: Option<(String, String)>,
}

/// Same cell in both worlds: [`publish`] fills it in the render world, gameplay code reads it.
#[derive(Resource, Clone, Default)]
pub struct BridgeShared(pub std::sync::Arc<std::sync::Mutex<FrameAttachments>>);

pub struct Re6BridgePlugin;

impl Plugin for Re6BridgePlugin {
    fn build(&self, app: &mut App) {
        if std::env::var("RE6_BRIDGE").is_err() {
            return;
        }
        // The render world is a sub-app: the `Render` schedule only exists there.
        let shared = BridgeShared::default();
        app.insert_resource(shared.clone()).add_systems(Startup, log_handles);
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else { return };
        render_app.insert_resource(shared).add_systems(Render, publish.after(RenderSet::Prepare));
    }
}

fn log_handles(
    device: Res<RenderDevice>,
    adapter: Res<RenderAdapter>,
) {
    let info = adapter.0.get_info();
    info!("bridge: {} ({:?}, {:?}) driver {}", info.name, info.device_type, info.backend, info.driver_info);
    // SAFETY: only reads the native handles; they outlive `RenderDevice`, and nothing is
    // created, submitted or destroyed here. The `VkInstance` is reachable the same way from
    // Bevy's `RenderInstance` (`as_hal` returns the hal instance; wgpu 24 keeps the ash handle
    // private, and bevy 0.16 does not insert `RenderInstance` as a resource).
    unsafe {
        use ash::vk::Handle as _;
        let phys = adapter.as_hal::<wgpu::hal::api::Vulkan, _, _>(|a| {
            a.map(|a| format!("0x{:x}", a.raw_physical_device().as_raw()))
        });
        // `ash::Device` has no `Debug`; log its raw handle instead.
        let dev = device.wgpu_device().as_hal::<wgpu::hal::api::Vulkan, _, _>(|d| {
            d.map(|d| format!("0x{:x}", d.raw_device().handle().as_raw()))
        });
        info!("bridge: VkPhysicalDevice {phys:?} VkDevice {dev:?}");
    }
}

fn publish(
    out: Res<BridgeShared>,
    views: Query<(&ViewPrepassTextures, Option<&bevy::render::camera::ExtractedCamera>)>,
    mut frame: Local<u32>,
) {
    for (p, cam) in &views {
        let tex = |a: Option<&bevy::render::texture::ColorAttachment>| {
            a.map(|a| (format!("{:?}", a.texture.texture.format()), format!("{:?}", a.texture.texture.id())))
        };
        let attachments = FrameAttachments {
            size: (p.size.width, p.size.height),
            depth: tex(p.depth.as_ref()),
            motion_vectors: tex(p.motion_vectors.as_ref()),
            normals: tex(p.normal.as_ref()),
        };
        *out.0.lock().unwrap() = attachments.clone();
        *frame += 1;
        if *frame == 1 {
            info!("bridge: render world sees {} prepass view(s)", views.iter().count());
        }
        if std::env::var("RE6_BRIDGE_TRACE").is_ok() && *frame % 60 == 0 {
            let a = &attachments;
            let (w, h) = a.size;
            info!(
                "bridge: {w}x{h} cam={:?} depth={:?} mvec={:?} normal={:?}",
                cam.map(|c| c.target.clone()), a.depth, a.motion_vectors, a.normals
            );
        }
        break; // ponytail: first camera only (a split-screen pass would iterate all)
    }
}
