# gpui-pre-wgpu, Washi's copy

`gpui-pre-wgpu` 0.3.14 from crates.io (Zed's `gpui_wgpu`, zed@f126950,
Apache-2.0), used by `[patch.crates-io]` in the workspace `Cargo.toml`.

Changes, all for Android (`crates/android`):

- `WgpuContext::instance` reads `WGPU_BACKEND` (`wgpu::Backends::from_env`);
  without it the backends are Vulkan and GL as before. `gpui-android` sets
  `gl` in the Android emulator, whose Vulkan driver (gfxstream) crashes in
  `vkQueueSubmit`.
- On Android the GL backend is handled like WebGL2: WebGL2 limits (no
  compute), instance data without storage buffers, RGBA atlas textures.
- `cosmic_text_system.rs`: variable faces draw at the requested weight. A family with one variable file (Android's Roboto) had a single `FontId`, so bold and semibold drew as regular. `font_id` now returns an instance per weight (`weight_instance`) whose `LoadedFont` keeps the weight and the `wght` coordinates; shaping asks cosmic-text for that weight, and the swash scaler, metrics and advances use the coordinates.
