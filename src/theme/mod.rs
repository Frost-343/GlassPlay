mod designs;
mod palettes;

use crate::ui_layout::Rgb;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeId {
    #[default]
    LiquidDark,
    LiquidLight,
    Spotify,
    Nord,
    Catppuccin,
    Tokyo,
    Sunset,
    Oled,
    Xiaomi,
    Vintage,
    Aero,
    WhatsApp,
    YouTubeMusic,
    SilverPalace,
    Zenless,
    StarRail,
    Discord,
    Minecraft,
    Warzone,
    Prism,
    Mythic,
    Miku,
    Teto,
    Neru,
    Vergil,
    Dante,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BgStyle {
    /// Classic Liquid Glass dual-tone refraction + breathing aurora
    Aurora,
    /// Studio dark deck with subtle radial spotlight behind artwork
    VinylDeck,
    /// Matte Nordic slab with top frost accent bar & crisp inner frame
    FrostSlab,
    /// Cozy pastel Bento with inner tinted sub-cards
    Bento,
    /// Cyberpunk HUD with subtle scanlines & glowing corner L-brackets
    CyberHud,
    /// Warm synthwave horizon gradient + glowing top sun arc
    Horizon,
    /// Pure pitch-black OLED stealth with 0 aurora & razor hairline rim
    Stealth,
    /// Xiaomi HyperOS frosted graphite with Mi Orange glow & Control Center pill-dock
    HyperOs,
    /// Retro 70s/80s Analog Hi-Fi / Cassette deck with brass corner rivets & recessed amber VFD
    VintageDeck,
    /// Windows 7 Frutiger Aero glass with top specular sheen & diagonal light streaks
    AeroGlass,
    /// WhatsApp dark chat canvas with subtle wallpaper micro-dots, voice-note bubble & blue checkmarks
    WhatsApp,
    /// YouTube Music studio dark deck with crimson radial spotlight, top red hairline & bottom player bar
    YtMusic,
    /// Silver Palace Victorian steampunk filigree frame with golden gaslamp glow & corner diamonds
    SilverFiligree,
    /// Zenless Zone Zero street CRT scanlines, diagonal acid-lime/orange hazard stripes & beveled tray
    ZzzStreet,
    /// Honkai: Star Rail deep nebula warp glow, starfield & 4-point gold/cyan starbursts
    AstralExpress,
    /// Discord slate client with left-edge Blurple server pill & dark #1E1F22 bottom dock
    DiscordClient,
    /// Minecraft GUI grass-top strip, 12px pixel block grid & 3D stone bevel frame
    MinecraftGui,
    /// Warzone tactical matte HUD with cross-grid, UAV green dot, amber corner L-brackets & armored tray
    TacticalHud,
    /// Bright life-sim sky-white frosted HUD with faceted emerald crystal watermark & clean white dock
    LifeHud,
    /// Midnight-sapphire MOBA crest with ornate gold filigree, crown chevron & diamond arena minimap
    MythicCrest,
    /// Hatsune Miku Vocaloid 01 digital concert stage with #39C5BB teal & #E12885 magenta glow, synth grid & 01 emblem
    VocaloidStage,
    /// Kasane Teto UTAU / SynthV 0401 Chimera crimson-gold stage with frequency waveform & 0401 LED badge
    ChimeraStage,
    /// Akita Neru electric-yellow & graphite cyber flip-phone stage with keypad matrix, DTMF wave & signal bars
    NeruPhone,
    /// DMC5 Vergil Yamato storm-navy & spectral ice-blue dimensional rift stage with Judgment Cut & Concentration gauge
    YamatoRift,
    /// DMC5 Dante charred-crimson gothic leather & hellfire magma stage with SSS Style badge & Ebony/Ivory pips
    RebellionHell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtStyle {
    /// Rounded squircle (r=13)
    Squircle,
    /// Full circle even in Card mode with luminous pearl ring
    Circle,
    /// Spinning vinyl record with grooves & center spindle in Pill, sharp sleeve in Card
    Vinyl,
    /// Crisp framed square (r=6) with hairline border
    Framed,
    /// Sharp cyber frame (r=4) with neon glow border
    NeonFrame,
    /// Signature Xiaomi super-squircle (r=17) with warm Mi Orange sheen
    HyperSquircle,
    /// Vintage tape reel with 3-spoke hub in Pill & recessed brass cassette frame in Card
    CassetteReel,
    /// Windows 7 jewel glass cover with top specular gloss highlight
    AeroJewel,
    /// Circular WhatsApp profile avatar with green online/voice badge dot
    WaAvatar,
    /// Spinning disc with crisp white concentric inner ring in Pill, clean album sleeve in Card
    YtDisc,
    /// Victorian pocket-watch bezel with golden hairline ring & 4 cardinal tick marks
    PocketWatch,
    /// ZZZ spinning tape disc with bold acid-lime center hub ring
    ZzzTape,
    /// Star Rail celestial orb with golden orbital ring in Pill & clean frame in Card
    StellarOrb,
    /// Circular Discord avatar with green voice-speaking ring & Online badge dot
    DiscordAvatar,
    /// Sharp square recessed Minecraft inventory item slot (never rotates)
    ItemSlot,
    /// Tactical Warzone reticle frame with radar crosshairs / corner ticks
    TacReticle,
    /// Clean rounded life-sim portrait frame with hovering faceted emerald crystal
    CrystalPortrait,
    /// Gilded MOBA hero portrait frame with corner diamond studs, cyan aura & crown chevron
    HeroFrame,
    /// Hatsune Miku teal-framed cover with twin magenta hairtie corner clips
    TwinRibbon,
    /// Kasane Teto crimson-framed cover with animated twin-drill spirals & gold-trimmed hair ribbons
    TwinDrills,
    /// Akita Neru electric-yellow cover with animated asymmetric side-ponytail, dark clip & flip-phone LED
    SidePonytail,
    /// DMC5 Vergil dark-steel cover with spectral cyan diagonal Yamato katana slashes & reactive Mirage Blades
    YamatoSlash,
    /// DMC5 Dante gothic crimson-steel cover with twin Devil Trigger horn spurs & reactive Royal Guard blaze
    DevilCrest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    /// Classic translucent glass circles
    GlassCircle,
    /// Iconic solid bright Spotify Green Play/Pause with dark icon
    SpotifySolid,
    /// Architectural rounded squares (r=7)
    RoundedSquare,
    /// Plush pastel circles with thicker tinted border
    SoftPill,
    /// Sharp chamfered/tech squares (r=4) with neon border
    CyberSquare,
    /// Borderless minimalist ghost icons with subtle hairline ring on hover/play
    MinimalGhost,
    /// Xiaomi HyperOS solid Mi Orange squircle Play/Pause + frosted rounded-square controls
    HyperPill,
    /// Physical 3D mechanical cassette-deck push-keys with top bevel & amber LED
    TactileKey,
    /// Glossy Windows 7 / WMP 12 glass orb with inner glow & white dome highlight
    AeroOrb,
    /// Solid WhatsApp Green circular Play/Pause & dark chat-bar secondary circles
    WaCircle,
    /// Solid pure white circular Play/Pause with dark icon & dark studio secondary circles
    YtPlayer,
    /// Brushed silver Play/Pause medallion with gold rim & inner hairline ring
    FiligreeMedallion,
    /// Chunky acid-lime ZZZ square Play/Pause with jet-black icon
    ZzzChunky,
    /// Radiant Astral Gold circular Play/Pause with starlight border
    AstralGold,
    /// Flat Discord Blurple rounded-square Play/Pause & dark #383A40 controls
    DiscordFlat,
    /// Beveled Minecraft emerald-grass / stone block push buttons
    StoneBlock,
    /// High-vis tactical amber Warzone switch plates with left indicator bar
    TacSwitch,
    /// Vibrant emerald circular Play/Pause & glossy white frosted secondary bubbles
    LifeBubble,
    /// Imperial gold ultimate Play skill button with cyan mana halo & sapphire armored secondary keys
    SkillHex,
    /// Hatsune Miku glowing teal-cyan synth orb Play button with magenta inner ring & dark synth pad keys
    MikuSynth,
    /// Kasane Teto crimson-rose SynthV Play medallion with warm gold orbiting drill pips & velvet keys
    TetoDrill,
    /// Akita Neru electric-yellow backlit flip-phone Play key with charcoal keypad secondary keys
    NeruKey,
    /// DMC5 Vergil forged-steel Yamato Tsuba guard Play medallion with spectral cyan ring & dark-navy keys
    YamatoHilt,
    /// DMC5 Dante Devil Trigger crimson core Play medallion with magma bevel & Ebony/Ivory gothic keys
    DevilTrigger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgressStyle {
    SmoothGradient,
    SolidSpotify,
    Ticked,
    ThickPill,
    LedSegments,
    HairlineTick,
    /// Signature HyperOS animated squiggly wave progress + vertical capsule thumb
    HyperWave,
    /// Retro AM/FM radio tuning dial scale with brass calibration ticks & red needle
    AnalogScale,
    /// Classic Windows 7 3D split-gloss cylindrical glass progress bar
    AeroGloss,
    /// Iconic WhatsApp Voice Note waveform scrubber with blue circular thumb
    WaVoiceWave,
    /// Signature YouTube Music thin red progress bar with always-visible red circular scrub dot
    YtRedBar,
    /// Silver-to-gold ornate rail with rotated golden diamond thumb
    OrnateRail,
    /// Chunky ZZZ acid-lime bar with dark hazard notches & blazing-orange vertical thumb
    ZzzHazard,
    /// Star Rail cyan-to-gold warp gradient with bright 4-point starburst thumb
    WarpTrail,
    /// Clean Discord Blurple bar with pure white circular thumb
    DiscordBar,
    /// Authentic Minecraft segmented XP bar with black border & glowing lime fill
    XpBar,
    /// 3 tactical Warzone armor-plate segments with UAV-green position pip
    ArmorPlates,
    /// Glossy lime-to-emerald life-sim mood capsule bar with quarter ticks & crystal diamond thumb
    MoodBar,
    /// Armored sapphire & gold segmented mana/EXP gauge with cyan-to-gold fill & crystal diamond thumb
    ManaBar,
    /// Hatsune Miku Vocaloid pitch-bend / piano-roll ribbon (teal -> cyan -> magenta) with diamond playhead
    VocaloidPitch,
    /// Kasane Teto UTAU / SynthV vocal formant envelope track (crimson -> gold) with spiral drill playhead
    UtauWave,
    /// Akita Neru flip-phone DTMF beep-pulse LCD track (yellow -> amber) with bolt-diamond playhead
    NeruBeep,
    /// DMC5 Vergil Yamato scabbard rail (spectral ice-blue -> royal violet) with Judgment Cut slash-star playhead
    JudgmentCut,
    /// DMC5 Dante gothic Devil Trigger flame gauge (molten crimson -> magma orange) with DSD diamond playhead
    StyleGauge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EqStyle {
    Bars3,
    Bars5,
    Bars4Flat,
    Dots3,
    ThinLines,
    /// HyperOS Super Island 4 smooth rounded pill capsules
    HyperCapsules,
    /// Classic segmented amber-to-red analog VU meter
    VuMeter,
    /// 4 glossy Aero cyan bars with crisp white top specular cap
    AeroBars,
    /// 5 centered symmetric WhatsApp voice-recording waveform pills
    WaWave,
    /// 3 YouTube Red bars with crisp white top peak caps
    YtBars,
    /// 4 slender silver bars topped with golden dot finials
    SilverChimes,
    /// 4 chunky ZZZ acid-lime blocks with orange peak caps
    ZzzBlocks,
    /// 5 centered Star Rail gold/cyan starlight needles
    StarlightSpikes,
    /// 4 smooth Discord Online-Green voice-activity capsules
    DiscordVoice,
    /// 4 stepped blocky Minecraft XP-lime/diamond-cyan pixel columns
    PixelBars,
    /// 4 tactical UAV-green bars with amber top target pips & baseline
    RadarPing,
    /// 4 rounded emerald-to-mint vertical mood capsules with crisp top highlights
    MoodBars,
    /// 4 tapered arcane crystal blades alternating Imperial Gold & Arcane Cyan
    MythicBlades,
    /// 5 Hatsune Miku teal-cyan LED synth bars with vivid magenta floating peak caps
    MikuBars,
    /// Kasane Teto crimson-rose harmonic bars with warm gold diamond/pill peak caps
    TetoDrills,
    /// Akita Neru segmented electric-yellow cellular/DTMF signal bars with amber peak caps
    NeruSignal,
    /// DMC5 Vergil razor-sharp spectral ice-blue Mirage Blade swords with violet-silver tips
    MirageBlades,
    /// DMC5 Dante blazing crimson-to-orange hellfire flame spikes with bright gold-white peak embers
    HellfireBars,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomTheme {
    pub name: String,
    pub palette: ThemeId,
    pub bg: ThemeId,
    pub art: ThemeId,
    pub button: ThemeId,
    pub progress: ThemeId,
    pub eq: ThemeId,
    #[serde(default)]
    pub pixel_font: bool,
    /// Optional RGB override for card/pill base body color (`[r, g, b]` 0..=255).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_base: Option<[u8; 3]>,
    /// Optional RGB override for primary accent color (`[r, g, b]` 0..=255).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_accent1: Option<[u8; 3]>,
    /// Optional RGB override for secondary accent color (`[r, g, b]` 0..=255).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_accent2: Option<[u8; 3]>,
    /// Optional RGB override for font/text color (`[r, g, b]` 0..=255).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_text: Option<[u8; 3]>,
    /// Optional corner radius override for Card (`4..=30` DIP; Pill/chip/capsule scale harmoniously).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_radius: Option<u8>,
}

impl CustomTheme {
    pub fn from_base(name: impl Into<String>, base: ThemeId) -> Self {
        Self {
            name: name.into(),
            palette: base,
            bg: base,
            art: base,
            button: base,
            progress: base,
            eq: base,
            pixel_font: base == ThemeId::Minecraft,
            custom_base: None,
            custom_accent1: None,
            custom_accent2: None,
            custom_text: None,
            custom_radius: None,
        }
    }

    pub fn design(&self) -> ThemeDesign {
        let bg_d = self.bg.design();
        let (pill_radius, card_radius, chip_radius, capsule_radius) =
            if let Some(rad) = self.custom_radius {
                let cr = (rad as f32).clamp(4.0, 30.0);
                let pr = (cr * 1.15).clamp(4.0, 26.0);
                let chr = (cr * 0.42).clamp(2.0, 12.5);
                let capr = (cr * 0.60).clamp(2.5, 17.0);
                (pr, cr, chr, capr)
            } else {
                (
                    bg_d.pill_radius,
                    bg_d.card_radius,
                    bg_d.chip_radius,
                    bg_d.capsule_radius,
                )
            };
        ThemeDesign {
            pill_radius,
            card_radius,
            chip_radius,
            capsule_radius,
            bg: bg_d.bg,
            art: self.art.design().art,
            button: self.button.design().button,
            progress: self.progress.design().progress,
            eq: self.eq.design().eq,
        }
    }

    pub fn palette(&self) -> ThemePalette {
        let mut p = self.palette.palette();
        let has_override = self.custom_base.is_some()
            || self.custom_accent1.is_some()
            || self.custom_accent2.is_some()
            || self.custom_text.is_some();
        if !has_override {
            return p;
        }

        if let Some([r, g, b]) = self.custom_base {
            let base = Rgb::from_u8(r, g, b);
            p.base_rgb = base;
            let luma = 0.299 * base.r + 0.587 * base.g + 0.114 * base.b;
            let is_light = luma > 0.58;
            p.is_light = is_light;
            if is_light {
                p.text_main = [0.06, 0.08, 0.12, 0.96];
                p.text_sub = [0.14, 0.18, 0.24, 0.80];
                p.text_muted = [0.22, 0.27, 0.34, 0.66];
                p.surface_bg = [1.0, 1.0, 1.0, 0.44];
                p.rail_bg = [0.08, 0.12, 0.18, 0.18];
                p.rim_bevel = [1.0, 1.0, 1.0, 0.58];
                p.wm_col = [0.12, 0.16, 0.24, 0.54];
                p.toast_bg = [0.08, 0.10, 0.14, 0.88];
            } else {
                p.text_main = [0.96, 0.98, 1.0, 0.99];
                p.text_sub = [0.78, 0.84, 0.92, 0.84];
                p.text_muted = [0.58, 0.65, 0.76, 0.68];
                p.surface_bg = [
                    (base.r * 0.75 + 0.03).clamp(0.0, 1.0),
                    (base.g * 0.75 + 0.03).clamp(0.0, 1.0),
                    (base.b * 0.75 + 0.04).clamp(0.0, 1.0),
                    0.78,
                ];
                p.rail_bg = [
                    (base.r * 0.65 + 0.02).clamp(0.0, 1.0),
                    (base.g * 0.65 + 0.02).clamp(0.0, 1.0),
                    (base.b * 0.65 + 0.03).clamp(0.0, 1.0),
                    0.84,
                ];
                p.rim_bevel = [0.90, 0.95, 1.0, 0.30];
                p.wm_col = [0.78, 0.84, 0.92, 0.52];
                p.toast_bg = [
                    (base.r * 0.70).clamp(0.02, 0.18),
                    (base.g * 0.70).clamp(0.02, 0.18),
                    (base.b * 0.70).clamp(0.02, 0.20),
                    0.95,
                ];
            }
            p.acrylic_tint = (0x0A_u32 << 24) | ((b as u32) << 16) | ((g as u32) << 8) | (r as u32);
        }

        if let Some([r, g, b]) = self.custom_accent1 {
            let c1 = Rgb::from_u8(r, g, b);
            p.accent1 = c1;
            p.divider = [c1.r, c1.g, c1.b, 0.30];
            p.surface_bg_hover = [c1.r, c1.g, c1.b, 0.24];
            p.surface_bd = [c1.r, c1.g, c1.b, 0.44];
            p.rail_fg = [c1.r, c1.g, c1.b, 0.98];
            p.rim_mid_hi = [c1.r, c1.g, c1.b, 0.78];
        }

        if let Some([r, g, b]) = self.custom_accent2 {
            let c2 = Rgb::from_u8(r, g, b);
            p.accent2 = c2;
            p.surface_bd_hover = [c2.r, c2.g, c2.b, 0.90];
            p.thumb = [c2.r, c2.g, c2.b, 0.99];
            p.rim_mid_lo = [c2.r, c2.g, c2.b, 0.68];
        }

        if let Some([r, g, b]) = self.custom_text {
            let t = Rgb::from_u8(r, g, b);
            let sub = t.lerp(p.base_rgb, 0.20);
            let muted = t.lerp(p.base_rgb, 0.38);
            p.text_main = [t.r, t.g, t.b, 0.99];
            p.text_sub = [sub.r, sub.g, sub.b, 0.86];
            p.text_muted = [muted.r, muted.g, muted.b, 0.72];
            p.wm_col = [sub.r, sub.g, sub.b, 0.56];
        }

        p
    }

    #[inline]
    pub fn is_light(&self) -> bool {
        self.palette().is_light
    }

    #[inline]
    pub fn has_advanced_overrides(&self) -> bool {
        self.custom_base.is_some()
            || self.custom_accent1.is_some()
            || self.custom_accent2.is_some()
            || self.custom_text.is_some()
            || self.custom_radius.is_some()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThemeDesign {
    pub pill_radius: f32,
    pub card_radius: f32,
    pub chip_radius: f32,
    pub capsule_radius: f32,
    pub bg: BgStyle,
    pub art: ArtStyle,
    pub button: ButtonStyle,
    pub progress: ProgressStyle,
    pub eq: EqStyle,
}

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub is_light: bool,
    pub base_rgb: Rgb,
    pub base_alpha_scale: f32,
    pub base_alpha_bias: f32,
    pub base_alpha_min: f32,
    pub base_alpha_max: f32,
    pub accent1: Rgb,
    pub accent2: Rgb,
    pub text_main: [f32; 4],
    pub text_sub: [f32; 4],
    pub text_muted: [f32; 4],
    pub divider: [f32; 4],
    pub surface_bg: [f32; 4],
    pub surface_bg_hover: [f32; 4],
    pub surface_bd: [f32; 4],
    pub surface_bd_hover: [f32; 4],
    pub rail_bg: [f32; 4],
    pub rail_fg: [f32; 4],
    pub thumb: [f32; 4],
    pub rim_bevel: [f32; 4],
    pub rim_mid_hi: [f32; 4],
    pub rim_mid_lo: [f32; 4],
    pub wm_col: [f32; 4],
    pub toast_bg: [f32; 4],
    pub tint_scale: f32,
    /// Windows AccentPolicy.gradient_color (0xAA_BB_GG_RR)
    pub acrylic_tint: u32,
}

impl ThemeId {
    pub const ALL: [ThemeId; 26] = [
        ThemeId::LiquidDark,
        ThemeId::LiquidLight,
        ThemeId::Spotify,
        ThemeId::Nord,
        ThemeId::Catppuccin,
        ThemeId::Tokyo,
        ThemeId::Sunset,
        ThemeId::Oled,
        ThemeId::Xiaomi,
        ThemeId::Vintage,
        ThemeId::Aero,
        ThemeId::WhatsApp,
        ThemeId::YouTubeMusic,
        ThemeId::SilverPalace,
        ThemeId::Zenless,
        ThemeId::StarRail,
        ThemeId::Discord,
        ThemeId::Minecraft,
        ThemeId::Warzone,
        ThemeId::Prism,
        ThemeId::Mythic,
        ThemeId::Miku,
        ThemeId::Teto,
        ThemeId::Neru,
        ThemeId::Vergil,
        ThemeId::Dante,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            ThemeId::LiquidDark => "Oscuro",
            ThemeId::LiquidLight => "Claro",
            ThemeId::Spotify => "Vinyl",
            ThemeId::Nord => "Nord",
            ThemeId::Catppuccin => "Mocha",
            ThemeId::Tokyo => "Tokyo",
            ThemeId::Sunset => "Sunset",
            ThemeId::Oled => "OLED",
            ThemeId::Xiaomi => "Pulse",
            ThemeId::Vintage => "Vintage",
            ThemeId::Aero => "Aero",
            ThemeId::WhatsApp => "Chat",
            ThemeId::YouTubeMusic => "Crimson",
            ThemeId::SilverPalace => "Clockwork",
            ThemeId::Zenless => "Hazard",
            ThemeId::StarRail => "Astral",
            ThemeId::Discord => "Lounge",
            ThemeId::Minecraft => "Voxel",
            ThemeId::Warzone => "Tactical",
            ThemeId::Prism => "Prism",
            ThemeId::Mythic => "Mythic",
            ThemeId::Miku => "Miku",
            ThemeId::Teto => "Teto",
            ThemeId::Neru => "Neru",
            ThemeId::Vergil => "Vergil",
            ThemeId::Dante => "Dante",
        }
    }

    pub const fn config_key(self) -> &'static str {
        match self {
            ThemeId::LiquidDark => "liquid_dark",
            ThemeId::LiquidLight => "liquid_light",
            ThemeId::Spotify => "spotify",
            ThemeId::Nord => "nord",
            ThemeId::Catppuccin => "catppuccin",
            ThemeId::Tokyo => "tokyo",
            ThemeId::Sunset => "sunset",
            ThemeId::Oled => "oled",
            ThemeId::Xiaomi => "xiaomi",
            ThemeId::Vintage => "vintage",
            ThemeId::Aero => "aero",
            ThemeId::WhatsApp => "whatsapp",
            ThemeId::YouTubeMusic => "yt_music",
            ThemeId::SilverPalace => "silver_palace",
            ThemeId::Zenless => "zzz",
            ThemeId::StarRail => "star_rail",
            ThemeId::Discord => "discord",
            ThemeId::Minecraft => "minecraft",
            ThemeId::Warzone => "warzone",
            ThemeId::Prism => "prism",
            ThemeId::Mythic => "mythic",
            ThemeId::Miku => "miku",
            ThemeId::Teto => "teto",
            ThemeId::Neru => "neru",
            ThemeId::Vergil => "vergil",
            ThemeId::Dante => "dante",
        }
    }

    pub fn from_config_key(key: &str) -> Option<Self> {
        match key {
            "liquid_dark" => Some(ThemeId::LiquidDark),
            "liquid_light" => Some(ThemeId::LiquidLight),
            "spotify" => Some(ThemeId::Spotify),
            "nord" => Some(ThemeId::Nord),
            "catppuccin" => Some(ThemeId::Catppuccin),
            "tokyo" => Some(ThemeId::Tokyo),
            "sunset" => Some(ThemeId::Sunset),
            "oled" => Some(ThemeId::Oled),
            "xiaomi" => Some(ThemeId::Xiaomi),
            "vintage" => Some(ThemeId::Vintage),
            "aero" => Some(ThemeId::Aero),
            "whatsapp" => Some(ThemeId::WhatsApp),
            "yt_music" => Some(ThemeId::YouTubeMusic),
            "silver_palace" => Some(ThemeId::SilverPalace),
            "zzz" => Some(ThemeId::Zenless),
            "star_rail" => Some(ThemeId::StarRail),
            "discord" => Some(ThemeId::Discord),
            "minecraft" => Some(ThemeId::Minecraft),
            "warzone" => Some(ThemeId::Warzone),
            "prism" => Some(ThemeId::Prism),
            "mythic" => Some(ThemeId::Mythic),
            "miku" => Some(ThemeId::Miku),
            "teto" => Some(ThemeId::Teto),
            "neru" => Some(ThemeId::Neru),
            "vergil" => Some(ThemeId::Vergil),
            "dante" => Some(ThemeId::Dante),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_light(self) -> bool {
        matches!(self, ThemeId::LiquidLight | ThemeId::Prism)
    }

}

#[cfg(test)]
mod tests {
    use super::ThemeId;

    fn base_alpha(id: ThemeId, op: f32) -> f32 {
        let pal = id.palette();
        (op * pal.base_alpha_scale + pal.base_alpha_bias)
            .clamp(pal.base_alpha_min, pal.base_alpha_max)
    }

    #[test]
    fn transparency_scales_cleanly_across_all_themes() {
        for id in ThemeId::ALL {
            let pal = id.palette();
            assert!(
                pal.base_alpha_min > 0.0
                    && pal.base_alpha_min < pal.base_alpha_max
                    && pal.base_alpha_max <= 0.97,
                "{id:?} invalid alpha bounds: min={} max={}",
                pal.base_alpha_min,
                pal.base_alpha_max
            );
            let low = base_alpha(id, 0.10);
            let high = base_alpha(id, 0.95);
            assert!(
                low <= 0.25,
                "{id:?} too opaque at 10% opacity: {low:.3}"
            );
            assert!(
                high - low >= 0.40,
                "{id:?} insufficient opacity dynamic range: low={low:.3} high={high:.3}"
            );
        }
    }

    #[test]
    fn custom_theme_mixes_independent_parts_and_roundtrips_json() {
        let mix = super::CustomTheme {
            name: "Teto x Neru".to_string(),
            palette: ThemeId::Miku,
            bg: ThemeId::Zenless,
            art: ThemeId::Teto,
            button: ThemeId::Neru,
            progress: ThemeId::StarRail,
            eq: ThemeId::Minecraft,
            pixel_font: true,
            custom_base: Some([12, 16, 28]),
            custom_accent1: Some([0, 245, 212]),
            custom_accent2: Some([255, 46, 147]),
            custom_text: Some([255, 232, 160]),
            custom_radius: Some(22),
        };
        let d = mix.design();
        assert_eq!(d.bg, ThemeId::Zenless.design().bg);
        assert_eq!(d.art, ThemeId::Teto.design().art);
        assert_eq!(d.button, ThemeId::Neru.design().button);
        assert_eq!(d.progress, ThemeId::StarRail.design().progress);
        assert_eq!(d.eq, ThemeId::Minecraft.design().eq);
        assert!((d.card_radius - 22.0).abs() < 1e-3);
        let pal = mix.palette();
        assert_eq!(pal.accent1, super::Rgb::from_u8(0, 245, 212));
        assert_eq!(pal.accent2, super::Rgb::from_u8(255, 46, 147));
        assert_eq!(pal.base_rgb, super::Rgb::from_u8(12, 16, 28));
        let expected_txt = super::Rgb::from_u8(255, 232, 160);
        assert!((pal.text_main[0] - expected_txt.r).abs() < 1e-4);
        assert!((pal.text_main[1] - expected_txt.g).abs() < 1e-4);
        assert!((pal.text_main[2] - expected_txt.b).abs() < 1e-4);

        let json = serde_json::to_string(&mix).expect("serialize CustomTheme");
        let back: super::CustomTheme = serde_json::from_str(&json).expect("deserialize CustomTheme");
        assert_eq!(back, mix);

        // Legacy JSON without custom_* fields must still deserialize cleanly
        let legacy = r#"{"name":"Legacy","palette":"vergil","bg":"vergil","art":"vergil","button":"vergil","progress":"vergil","eq":"vergil","pixel_font":false}"#;
        let parsed: super::CustomTheme = serde_json::from_str(legacy).expect("legacy json");
        assert_eq!(parsed.custom_text, None);
        assert!(!parsed.has_advanced_overrides());
    }
}
