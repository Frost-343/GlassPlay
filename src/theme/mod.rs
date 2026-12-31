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
    pub const ALL: [ThemeId; 22] = [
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
}
