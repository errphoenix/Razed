# Changelog

## Unreleased

### Added

- Additional builds for varying CPU-supported features (sse2, sse4.2, avx2, avx512)

- Core damage systems and prototype user interactions

- Delete useless cages after associated fragment is deleted

- Visualize cursor 3D position in world (spatial hash grid)

- Create interface panel to interact with internal profiler

- GUI: vertically oriented slider widgets

- GUI: created new 'checkbox' widget

- GUI: created new 'dropdown-menu' widget

- GUI: new 'Looks' systems to define broader widget appearance/styling

- (internal) GUI: macro helpers to generate layout properties (various enums, relative/absolute values, points, rectangles...)

- (internal) GUI: new hierarchical UI builder to define UI trees

- (internal) GUI: `<Widget>Options` builder structs for widget parameters

- (internal) GUI: added new `visible` field to common widget data, applicable to all widgets.  
  `visible` set to `true` will effectively set the internal widget's style `display` property to `none`.

- (internal) GUI: created new `Property` type for less tedious UI-state synchronisation

- (internal) GUI: implemented widget removal/deletion

- (internal) GUI: create `gui_macros::wrap_property!` procedural macro to generate typed `Property<T>` types

- (internal) GUI: create `derive(gui_macros::DropdownOptions)` procedural macro to generate `HasDropdownOptions` impl for enum types.

### Changed

- Profiler can now be enabled/disabled, rather than be running at all times

- Reworked geometry submission path for fragments:  
  Fragments that are not actively deforming are rendered through instancing, like debris.  
  Fragments are only submitted as dynamic geometry if their deformation displacement is above a certain 
  threshold.  
  This severely improves performance: as it greatly reduces vertex fetching cost during dynamic geometry 
  rasterization.

- (internal) Updated `build.sh` build script to support additional builds

- (internal) GUI: add `hidden` property to panel widgets

- (internal) GUI: remove all color-related properties from widget options

- (internal) GUI: unconstrained `LAYERS` generic constant parameter from `BatchingLayerCompositor` and `InterfaceSystem`  
  The layers list of `BatchingLayerCompositor` is now heap-allocated

- (internal) GUI: added `*WithData` variants to `InteractionCallback` enum for runtime selection/mutation of env IDs and
  increased flexibility for interactable elements.

### Fixed

- Crash during debris simulation due to missing check(s)

- Restored dezbug lines rendering under `devmode` feature flag

- GUI: correctly select only the top-most floating panel when grabbing a panel that overlays another floating panel, avoiding conflict

- Crash during debris upload to the GPU due to incorrect offset calculation
  (fixed by [ethel/5a3d0d9](https://github.com/errphoenix/ethel/commit/5a3d0d99351e83ba453550d332a179c22588d88b))

- Crash during debris physics resolution due to indices becoming invalid over time 
  (fixed by [ethel/43c29ba](https://github.com/errphoenix/ethel/commit/43c29bac8c1240caa0de7a191082561ff497fac3))

- Corrected TPS calculation on high frame times

## 0.1.0 - 2026/10/29
Base pre-changelog state
