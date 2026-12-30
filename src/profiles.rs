//! Graphics controls based on Roblox's published local Fast Flag allowlist.
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::path::PathBuf;
use std::collections::BTreeMap;

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Graphics {
    pub sky_guard: bool,
    pub texture_enabled: bool,
    pub texture: u8,
    pub msaa_enabled: bool,
    pub msaa: u8,
    pub grass_enabled: bool,
    pub grass_distance: u16,
    pub sky_gray: bool,
    pub quality_enabled: bool,
    pub quality: u8,
    pub custom_json: String,
    pub options: BTreeMap<String, Value>,
}
impl Default for Graphics {
    fn default() -> Self {
        Self { sky_guard: false, texture_enabled: false, texture: 1, msaa_enabled: false, msaa: 0,
            grass_enabled: false, grass_distance: 0, sky_gray: false,
            quality_enabled: false, quality: 3, custom_json: "{}".into(), options: BTreeMap::new() }
    }
}
const ALLOWED: &[&str] = &[
    "DFIntCSGLevelOfDetailSwitchingDistance", "DFIntCSGLevelOfDetailSwitchingDistanceL12",
    "DFIntCSGLevelOfDetailSwitchingDistanceL23", "DFIntCSGLevelOfDetailSwitchingDistanceL34",
    "FFlagHandleAltEnterFullscreenManually", "DFFlagTextureQualityOverrideEnabled",
    "DFIntTextureQualityOverride", "FIntDebugForceMSAASamples", "DFFlagDisableDPIScale",
    "FFlagDebugGraphicsPreferD3D11", "FFlagDebugSkyGray", "DFFlagDebugPauseVoxelizer",
    "DFIntDebugFRMQualityLevelOverride", "FIntFRMMaxGrassDistance", "FIntFRMMinGrassDistance",
    "FFlagDebugGraphicsPreferVulkan", "FFlagDebugGraphicsPreferOpenGL", "FIntGrassMovementReducedMotionFactor",
];

#[derive(Clone, Copy)]
pub struct FlagSpec {
    pub name: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub default: i64,
    pub range: Option<(i64,i64)>,
}
macro_rules! toggle {
    ($name:literal,$label:literal,$group:literal,$default:literal) => {
        FlagSpec { name:$name,label:$label,group:$group,default:$default,range:None }
    };
}
macro_rules! number {
    ($name:literal,$label:literal,$group:literal,$default:literal,$min:literal,$max:literal) => {
        FlagSpec { name:$name,label:$label,group:$group,default:$default,range:Some(($min,$max)) }
    };
}
pub const FLAG_OPTIONS: &[FlagSpec] = &[
    toggle!("FFlagDisableShadows","Disable shadows","Lighting",1),
    toggle!("FFlagDisableGlobalShadows","Disable global shadows","Lighting",1),
    toggle!("FFlagDisableBloom","Disable bloom","Lighting",1),
    toggle!("FFlagRenderFixFog","Fog rendering fix","Lighting",1),
    toggle!("FFlagRenderOptimizedShadows","Optimized shadows","Lighting",1),
    toggle!("FFlagDebugSkyGray","Gray sky","Lighting",1),
    toggle!("DFFlagTextureQualityOverrideEnabled","Texture override","Textures",1),
    number!("DFIntTextureQualityOverride","Texture quality","Textures",1,0,3),
    number!("FIntDebugForceMSAASamples","MSAA samples","Textures",0,0,8),
    number!("FIntFRMMaxGrassDistance","Maximum grass distance","Geometry",0,0,500),
    number!("FIntFRMMinGrassDistance","Minimum grass distance","Geometry",0,0,500),
    number!("DFIntCSGLevelOfDetailSwitchingDistance","CSG detail distance","Geometry",50,0,1000),
    number!("DFIntCSGLevelOfDetailSwitchingDistanceL12","CSG distance L12","Geometry",50,0,1000),
    number!("DFIntCSGLevelOfDetailSwitchingDistanceL23","CSG distance L23","Geometry",100,0,1000),
    number!("DFIntCSGLevelOfDetailSwitchingDistanceL34","CSG distance L34","Geometry",200,0,1000),
    number!("DFIntDebugFRMQualityLevelOverride","Rendering quality","Geometry",3,1,10),
    number!("DFIntTaskSchedulerTargetFps","Target FPS","Performance",240,30,1000),
    number!("DFIntPhysicsStepsPerFrame","Physics steps per frame","Performance",1,1,16),
    number!("DFIntGCJobFrequencyMs","GC job frequency (ms)","Performance",250,10,10000),
    toggle!("FFlagLuaAppEnableLowMemoryMode","Low memory mode","Performance",1),
    toggle!("FFlagDebugDisplayFPS","Display FPS","Performance",1),
    number!("DFIntNetworkPrediction","Network prediction","Latency",1,0,10),
    number!("DFIntNetworkLatencyTolerance","Latency tolerance","Latency",1,0,1000),
    toggle!("DFFlagDisableDPIScale","Disable DPI scaling","Graphics API",1),
    toggle!("FFlagDebugGraphicsPreferD3D11","Prefer Direct3D 11","Graphics API",1),
    toggle!("FFlagDebugGraphicsPreferVulkan","Prefer Vulkan","Graphics API",1),
    toggle!("FFlagDebugGraphicsPreferOpenGL","Prefer OpenGL","Graphics API",1),
    toggle!("DFFlagDebugPauseVoxelizer","Pause voxelizer","Graphics API",1),
    toggle!("FFlagHandleAltEnterFullscreenManually","Manual fullscreen toggle","Graphics API",1),
];
pub fn visible(spec: &FlagSpec) -> bool {
    // Texture quality controls its companion enable flag automatically.
    spec.name != "DFFlagTextureQualityOverrideEnabled"
}
pub fn explanation(name: &str) -> &'static str {
    match name {
        "FFlagDisableShadows" => "Requests shadows off generally. Global shadows is a separate lighting setting; effects can overlap.",
        "FFlagDisableGlobalShadows" => "Targets global lighting shadows. The general shadows flag may overlap, while optimized shadows changes the rendering path.",
        "FFlagDisableBloom" => "Removes the glow around bright surfaces. Unlike shadows, bloom affects bright highlights.",
        "FFlagRenderFixFog" => "Requests a fog rendering fix. Fog controls distant haze and is separate from bloom.",
        "FFlagRenderOptimizedShadows" => "Requests a shadow optimization. Disabling shadows may leave little for this to optimize.",
        "FFlagDebugSkyGray" => "Requests a gray sky. This changes the sky appearance, unlike fog or bloom.",
        "DFFlagTextureQualityOverrideEnabled" => "Enables the texture quality override used by Texture quality.",
        "DFIntTextureQualityOverride" => "Sets texture detail and enables the override. Rendering quality controls a broader set of visual settings.",
        "FIntDebugForceMSAASamples" => "Controls edge smoothing samples. Texture quality changes surface detail instead.",
        "FIntFRMMaxGrassDistance" => "Sets the far grass distance. Minimum grass distance controls the near end of the range.",
        "FIntFRMMinGrassDistance" => "Sets the near grass distance. Maximum grass distance controls the far end.",
        "DFIntCSGLevelOfDetailSwitchingDistance" => "General CSG detail switching distance. L12, L23 and L34 target individual detail transitions.",
        "DFIntCSGLevelOfDetailSwitchingDistanceL12" => "Targets the transition from CSG detail level 1 to 2. L23 and L34 affect later transitions.",
        "DFIntCSGLevelOfDetailSwitchingDistanceL23" => "Targets the transition from CSG detail level 2 to 3. L12 affects the earlier transition.",
        "DFIntCSGLevelOfDetailSwitchingDistanceL34" => "Targets the transition from CSG detail level 3 to 4. L12 and L23 affect earlier transitions.",
        "DFIntDebugFRMQualityLevelOverride" => "Requests a broad rendering quality level. Texture and grass controls target specific details.",
        "DFIntTaskSchedulerTargetFps" => "Requests a frame-rate target. The in-game frame-rate setting and client support may take precedence.",
        "DFIntPhysicsStepsPerFrame" => "Requests physics steps per frame. Changing simulation timing can affect behavior.",
        "DFIntGCJobFrequencyMs" => "Requests garbage collection job timing in milliseconds. Low memory mode is a separate setting.",
        "FFlagLuaAppEnableLowMemoryMode" => "Requests a low-memory mode. GC timing changes a separate part of memory management.",
        "FFlagDebugDisplayFPS" => "Requests an FPS display. This shows a measurement and does not set the FPS target.",
        "DFIntNetworkPrediction" => "Requests a network prediction setting. Latency tolerance controls a different timing value.",
        "DFIntNetworkLatencyTolerance" => "Requests network latency tolerance. Neither network option changes your server location.",
        "DFFlagDisableDPIScale" => "Requests disabling DPI scaling. This affects display scaling rather than the graphics API.",
        "FFlagDebugGraphicsPreferD3D11" => "Requests Direct3D 11. Choose only one graphics API preference at a time.",
        "FFlagDebugGraphicsPreferVulkan" => "Requests Vulkan. This is an alternative to Direct3D 11 or OpenGL.",
        "FFlagDebugGraphicsPreferOpenGL" => "Requests OpenGL. This is an alternative to Direct3D 11 or Vulkan.",
        "DFFlagDebugPauseVoxelizer" => "Requests pausing voxelization. This can change lighting and is separate from selecting a graphics API.",
        "FFlagHandleAltEnterFullscreenManually" => "Requests manual Alt+Enter fullscreen handling. DPI scaling controls display size.",
        _ => "",
    }
}
pub const RENDERERS: &[&str] = &["FFlagDebugGraphicsPreferD3D11","FFlagDebugGraphicsPreferVulkan","FFlagDebugGraphicsPreferOpenGL"];

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Preset { Potato, Low, Normal, High, Ultra }
impl Preset {
    pub const ALL: [Self;5] = [Self::Potato,Self::Low,Self::Normal,Self::High,Self::Ultra];
    pub fn label(self) -> &'static str {
        match self { Self::Potato=>"Potato",Self::Low=>"Low",Self::Normal=>"Normal",Self::High=>"High",Self::Ultra=>"Ultra" }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Potato=>"Very low visual detail for older devices.",
            Self::Low=>"Reduced textures and grass with some visual detail retained.",
            Self::Normal=>"Use Roblox's own defaults without Rusttrap overrides.",
            Self::High=>"Prioritize performance with lower detail and fewer lighting effects.",
            Self::Ultra=>"Most aggressive performance profile, including an FPS target request.",
        }
    }
    pub fn graphics(self) -> Graphics {
        let mut g = Graphics::default();
        if self == Self::Normal { return g; }
        g.texture_enabled = true; g.msaa_enabled = true; g.grass_enabled = true; g.quality_enabled = true;
        let (texture,grass,quality) = match self {
            Self::Potato => (0,0,1), Self::Low => (1,25,3),
            Self::High => (1,10,2), Self::Ultra => (0,0,1), Self::Normal => unreachable!(),
        };
        g.texture = texture; g.grass_distance = grass; g.quality = quality; g.msaa = 0;
        if matches!(self,Self::Potato|Self::High|Self::Ultra) {
            g.options.insert("FFlagDisableGlobalShadows".into(),json!(true));
        }
        if matches!(self,Self::Low|Self::High|Self::Ultra) {
            g.options.insert("FFlagDisableBloom".into(),json!(true));
        }
        if self == Self::Ultra {
            g.options.insert("DFIntTaskSchedulerTargetFps".into(),json!(240));
        }
        g
    }
}
pub fn published(name: &str) -> bool { ALLOWED.contains(&name) }
fn recognized(name: &str) -> bool { published(name) || FLAG_OPTIONS.iter().any(|s| s.name == name) }
impl Graphics {
    const SKY_CONFLICTS: &'static [&'static str] = &[
        "FFlagDebugSkyGray", "DFFlagTextureQualityOverrideEnabled", "DFIntTextureQualityOverride",
        "DFIntDebugFRMQualityLevelOverride", "FFlagDisableBloom", "FFlagDisableShadows",
        "FFlagDisableGlobalShadows", "FFlagRenderFixFog", "DFFlagDebugPauseVoxelizer",
    ];
    pub fn sky_conflict(name:&str) -> bool { Self::SKY_CONFLICTS.contains(&name) }
    pub fn protect_sky(&mut self) {
        self.sky_guard=true;
        self.natural_sky();
        for key in Self::SKY_CONFLICTS { self.options.remove(*key); }
        if let Ok(Value::Object(mut custom))=serde_json::from_str::<Value>(&self.custom_json) {
            for key in Self::SKY_CONFLICTS { custom.remove(*key); }
            self.custom_json=serde_json::to_string_pretty(&custom).unwrap_or_else(|_|"{}".into());
        }
    }
    pub fn natural_sky(&mut self) {
        self.sky_gray=false;
        self.texture_enabled=false;
        self.quality_enabled=false;
        for key in ["FFlagDebugSkyGray","DFFlagTextureQualityOverrideEnabled",
            "DFIntTextureQualityOverride","DFIntDebugFRMQualityLevelOverride"] {
            self.options.remove(key);
        }
        if let Ok(Value::Object(mut custom))=serde_json::from_str::<Value>(&self.custom_json) {
            for key in ["FFlagDebugSkyGray","DFFlagTextureQualityOverrideEnabled",
                "DFIntTextureQualityOverride","DFIntDebugFRMQualityLevelOverride"] { custom.remove(key); }
            self.custom_json=serde_json::to_string_pretty(&custom).unwrap_or_else(|_|"{}".into());
        }
    }
    pub fn flags(&self) -> Result<Map<String, Value>, String> {
        let custom: Value = serde_json::from_str(&self.custom_json).map_err(|e| format!("Invalid JSON: {e}"))?;
        let mut flags = custom.as_object().ok_or("Custom flags must be a JSON object")?.clone();
        for (key, value) in &flags {
            if !recognized(key) { return Err(format!("Unknown flag: {key}")); }
            if !(value.is_boolean() || value.is_number() || value.is_string()) {
                return Err(format!("Unsupported value for {key}"));
            }
        }
        if self.texture_enabled {
            flags.insert("DFFlagTextureQualityOverrideEnabled".into(), json!(true));
            flags.insert("DFIntTextureQualityOverride".into(), json!(self.texture.min(3)));
        }
        if self.msaa_enabled { flags.insert("FIntDebugForceMSAASamples".into(), json!(self.msaa)); }
        if self.grass_enabled {
            flags.insert("FIntFRMMaxGrassDistance".into(), json!(self.grass_distance));
            flags.insert("FIntFRMMinGrassDistance".into(), json!(0));
        }
        if self.sky_gray { flags.insert("FFlagDebugSkyGray".into(), json!(true)); }
        if self.quality_enabled { flags.insert("DFIntDebugFRMQualityLevelOverride".into(), json!(self.quality.clamp(1, 10))); }
        for (name,value) in &self.options {
            let spec = FLAG_OPTIONS.iter().find(|s| s.name == name).ok_or_else(|| format!("Unknown option: {name}"))?;
            let valid = match spec.range {
                Some((min,max)) => value.as_i64().is_some_and(|n| (min..=max).contains(&n)),
                None => value.is_boolean(),
            };
            if !valid { return Err(format!("Invalid value for {name}")); }
            flags.insert(name.clone(),value.clone());
        }
        if self.options.contains_key("DFIntTextureQualityOverride") {
            flags.insert("DFFlagTextureQualityOverrideEnabled".into(),json!(true));
        }
        if self.sky_guard { for key in Self::SKY_CONFLICTS { flags.remove(*key); } }
        Ok(flags)
    }
    pub fn apply(&self, root: &std::path::Path) -> Result<usize, String> {
        let flags = self.flags()?;
        let relative = PathBuf::from("ClientSettings").join("ClientAppSettings.json");
        let mut existing = if let Some(bytes) = crate::changes::original(root, &relative)? {
            serde_json::from_slice::<Value>(&bytes).map_err(|e| format!("Existing settings are invalid: {e}"))?
                .as_object().cloned().ok_or("Existing settings are not an object")?
        } else { Map::new() };
        if self.sky_guard { for key in Self::SKY_CONFLICTS { existing.remove(*key); } }
        existing.extend(flags);
        let bytes = serde_json::to_vec_pretty(&existing).map_err(|e| e.to_string())?;
        crate::changes::apply(root, vec![(relative, bytes)])
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_published_flags_are_accepted() {
        let mut g = Graphics::default();
        g.texture_enabled = true;
        assert!(g.flags().unwrap().contains_key("DFIntTextureQualityOverride"));
        g.custom_json = r#"{"UnlistedFlag":true}"#.into();
        assert!(g.flags().is_err());
    }
    #[test]
    fn individual_options_are_unique_and_override_profiles() {
        let mut seen = std::collections::HashSet::new();
        for spec in FLAG_OPTIONS {
            assert!(seen.insert(spec.name));
            assert!(!explanation(spec.name).is_empty());
            if let Some((min,max)) = spec.range { assert!((min..=max).contains(&spec.default)); }
        }
        let mut g = Graphics::default();
        g.sky_gray = true;
        g.options.insert("FFlagDebugSkyGray".into(),json!(false));
        assert_eq!(g.flags().unwrap()["FFlagDebugSkyGray"],json!(false));
        g.options.insert("DFIntTaskSchedulerTargetFps".into(),json!(1));
        assert!(g.flags().is_err());
    }
    #[test]
    fn presets_generate_valid_profiles_and_normal_has_no_overrides() {
        for preset in Preset::ALL { assert!(preset.graphics().flags().is_ok()); }
        assert!(Preset::Normal.graphics().flags().unwrap().is_empty());
        assert!(!Preset::Ultra.graphics().flags().unwrap().is_empty());
    }
    #[test]
    fn natural_sky_keeps_unrelated_settings() {
        let mut g=Preset::Ultra.graphics();
        g.sky_gray=true;
        g.natural_sky();
        assert!(!g.sky_gray && !g.texture_enabled && !g.quality_enabled);
        assert!(g.options.contains_key("DFIntTaskSchedulerTargetFps"));
        assert!(!g.flags().unwrap().contains_key("FFlagDebugSkyGray"));
    }
    #[test]
    fn sky_guard_removes_conflicts_from_profiles_and_existing_file() {
        let root=std::env::temp_dir().join(format!("rusttrap-guard-test-{}",std::process::id()));
        let dir=root.join("ClientSettings");
        std::fs::create_dir_all(&dir).unwrap();
        let file=dir.join("ClientAppSettings.json");
        let original=br#"{"FFlagDebugSkyGray":true,"FFlagDisableBloom":true,"OtherSetting":7}"#;
        std::fs::write(&file,original).unwrap();
        let mut g=Preset::Ultra.graphics();
        g.protect_sky();
        assert!(g.sky_guard);
        assert!(!g.flags().unwrap().contains_key("FFlagDisableBloom"));
        g.sky_gray=true;
        g.options.insert("FFlagDisableBloom".into(),json!(true));
        assert!(!g.flags().unwrap().contains_key("FFlagDebugSkyGray"));
        g.apply(&root).unwrap();
        let saved:Value=serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        assert!(saved.get("FFlagDebugSkyGray").is_none());
        assert!(saved.get("FFlagDisableBloom").is_none());
        assert_eq!(saved["OtherSetting"],json!(7));
        crate::changes::restore(&root).unwrap();
        assert_eq!(std::fs::read(&file).unwrap(),original);
        crate::changes::remove_test_journal(&root);
        std::fs::remove_dir_all(root).unwrap();
    }
}
