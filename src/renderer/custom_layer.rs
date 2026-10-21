//! Custom layers that call back into Rust with each frame's render parameters.

/// MapLibre Native's `mln::style::CustomLayerRenderParameters`, field for field (`#[repr(C)]`;
/// the C++ side asserts the layout). Matrices are column-major.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
#[allow(missing_docs)]
pub struct CustomLayerRenderParameters {
    pub width: f64,
    pub height: f64,
    pub latitude: f64,
    pub longitude: f64,
    pub zoom: f64,
    pub bearing: f64,
    pub pitch: f64,
    pub field_of_view: f64,
    /// Mercator projection in world pixels (world size `512 · 2^zoom`).
    pub projection_matrix: [f64; 16],
    pub near_clipped_projection_matrix: [f64; 16],
    /// Whether the map renders as a globe.
    pub globe: bool,
    /// 0 = Mercator, 1 = globe.
    pub projection_transition: f64,
    /// Unit-sphere positions to clip space.
    pub globe_projection_matrix: [f64; 16],
    /// The globe's horizon plane.
    pub globe_clipping_plane: [f64; 4],
}

const _: () = assert!(std::mem::size_of::<CustomLayerRenderParameters>() == 496);

pub(crate) type RenderCallback = Box<dyn FnMut(&CustomLayerRenderParameters)>;

pub(crate) unsafe extern "C" fn render_trampoline(
    user: *mut core::ffi::c_void,
    params: *const CustomLayerRenderParameters,
) {
    // SAFETY: `user` is the `Box<RenderCallback>` leaked by `add_custom_layer`, alive until
    // `drop_trampoline`; MapLibre passes a valid parameter struct for the call.
    let callback = unsafe { &mut *user.cast::<RenderCallback>() };
    callback(unsafe { &*params });
}

pub(crate) unsafe extern "C" fn drop_trampoline(user: *mut core::ffi::c_void) {
    // SAFETY: called once, by the layer host's destructor.
    drop(unsafe { Box::from_raw(user.cast::<RenderCallback>()) });
}
