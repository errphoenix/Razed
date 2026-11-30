use gui::DropdownOptions;
use gui::UiEnv;

#[derive(Clone, Debug, Default)]
pub struct Settings {
    pub profiler: ProfilerSettings,
    pub display: DisplaySettings,
    pub render: RenderSettings,
    pub sim: SimSettings,
}

#[repr(u32)]
#[derive(DropdownOptions, Clone, Copy, Debug, Default)]
pub enum ShadingMode {
    BarycentricWeights = 0,
    TangentFrame = 1,
    UvScreenDerivatives = 2,
    VisibilityBuffer = 3,
    #[default]
    StandardPbr = 4,
}

gui::wrap_property!({
    const DBG_SHADING_MODE: ShadingMode = ShadingMode::StandardPbr;

    #[map(range = ..3.4)]
    const GFX_GAMMA: f32 = 2.20f32;

    const DBG_SHADING_BIAS_ROUGH: f32 = 0.0;
    const DBG_SHADING_BIAS_METAL: f32 = 0.0;

    const SIM_RUNNING: bool = true;
    const SIM_SPEED: f32 = 1.0;

    const DISPLAY_VSYNC: bool = true;

    const DBG_DRAW_LATTICE: bool = false;
    const DBG_DRAW_CAGE: bool = false;
    const DBG_DRAW_GROUND: bool = true;

    #[map(range = ..256.0)]
    const DBG_GROUND_SCALE: f32 = 64.0f32;
    #[map(range = ..64.0)]
    const DBG_GROUND_UV_SCALE: f32 = 4.0f32;

    const PROFILER_RUNNING: bool = false;
    const PROFILER_COMMAND: i32 = 0;

    const DAMAGE_TOGGLE: bool = false;
    #[map(range = ..32.0)]
    const DAMAGE_RADIUS: f32 = 8.0f32;
    #[map(range = ..16.0)]
    const DAMAGE_STRENGTH: f32 = 5.0f32;
});

#[derive(Clone, Debug, Default)]
pub struct DisplaySettings {
    pub vsync: DisplayVsync,
}
impl DisplaySettings {
    pub fn sync_fetch(&mut self, env: &UiEnv) {
        self.vsync.sync_fetch(env);
    }

    pub fn sync_push(&self, env: &mut UiEnv) {
        self.vsync.sync_push(env);
    }
}

#[derive(Clone, Debug, Default)]
pub struct SimSettings {
    pub running: SimRunning,
    pub speed: SimSpeed,
    pub damage: DamageSettings,
}
impl SimSettings {
    pub fn sync_fetch(&mut self, env: &UiEnv) {
        self.running.sync_fetch(env);
        self.speed.sync_fetch(env);
        self.damage.sync_fetch(env);
    }

    pub fn sync_push(&self, env: &mut UiEnv) {
        self.running.sync_push(env);
        self.speed.sync_push(env);
        self.damage.sync_push(env);
    }
}

#[derive(Clone, Debug, Default)]
pub struct DamageSettings {
    pub toggle: DamageToggle,
    pub radius: DamageRadius,
    pub strength: DamageStrength,
}
impl DamageSettings {
    pub fn sync_fetch(&mut self, env: &UiEnv) {
        self.toggle.sync_fetch(env);
        self.radius.sync_fetch(env);
        self.strength.sync_fetch(env);
    }

    pub fn sync_push(&self, env: &mut UiEnv) {
        self.toggle.sync_push(env);
        self.radius.sync_push(env);
        self.strength.sync_push(env);
    }
}

#[derive(Clone, Debug, Default)]
pub struct ProfilerSettings {
    pub running: ProfilerRunning,
    pub command: ProfilerCommand,
}
impl ProfilerSettings {
    pub fn sync_fetch(&mut self, env: &UiEnv) {
        self.running.sync_fetch(env);
        self.command.sync_fetch(env);
    }

    pub fn sync_push(&self, env: &mut UiEnv) {
        self.running.sync_push(env);
        self.command.sync_push(env);
    }
}

#[derive(Clone, Debug, Default)]
pub struct RenderSettings {
    pub shading_mode: DbgShadingMode,

    pub bias_roughness: DbgShadingBiasRough,
    pub bias_metallic: DbgShadingBiasMetal,

    pub gamma: GfxGamma,

    pub draw_lattice: DbgDrawLattice,
    pub draw_cage: DbgDrawCage,
    pub draw_ground: DbgDrawGround,

    pub ground_scale: DbgGroundScale,
    pub ground_uvscale: DbgGroundUvScale,
}
impl RenderSettings {
    pub fn sync_fetch(&mut self, env: &UiEnv) {
        self.shading_mode.sync_fetch(env);
        self.bias_roughness.sync_fetch(env);
        self.bias_metallic.sync_fetch(env);
        self.gamma.sync_fetch(env);
        self.draw_lattice.sync_fetch(env);
        self.draw_cage.sync_fetch(env);
        self.draw_ground.sync_fetch(env);
        self.ground_scale.sync_fetch(env);
        self.ground_uvscale.sync_fetch(env);
    }

    pub fn sync_push(&self, env: &mut UiEnv) {
        self.shading_mode.sync_push(env);
        self.bias_roughness.sync_push(env);
        self.bias_metallic.sync_push(env);
        self.gamma.sync_push(env);
        self.draw_lattice.sync_push(env);
        self.draw_cage.sync_push(env);
        self.draw_ground.sync_push(env);
        self.ground_scale.sync_push(env);
        self.ground_uvscale.sync_push(env);
    }
}
