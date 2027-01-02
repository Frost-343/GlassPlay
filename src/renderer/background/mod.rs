mod classic;
mod dmc5;
mod gaming;
mod os_apps;
mod rim;
mod stylized;
mod vocaloid;

use super::{FrameCtx, GlassRenderer};
use crate::theme::BgStyle;
use crate::ui_layout::{lerp, UiState};

#[derive(Clone, Copy)]
pub(super) struct BgCtx {
    pub breath: f32,
    pub op_norm: f32,
    pub wash_op: f32,
    pub glow_op: f32,
    pub panel_op: f32,
    pub tex_op: f32,
}

impl GlassRenderer {
    pub(super) unsafe fn draw_background(&self, f: &FrameCtx, ui: &UiState) {
        let rx_int = ui.reactive_intensity();
        let breath = if ui.media.playing {
            if rx_int > 0.0 {
                (0.86 + 0.44 * ui.reactive_fx(ui.audio_bass * 0.55 + ui.audio_beat * 0.55)).min(1.36)
            } else {
                0.9 + 0.16 * (ui.anim_epoch.elapsed().as_secs_f32() * 0.75).sin()
            }
        } else {
            0.92
        };
        let op_norm = ((f.op - 0.10) / 0.85).clamp(0.0, 1.0);
        // When Cristal FX refraction is active on non-Aurora themes, soften surface washes
        // slightly so the real optical glass refraction shines cleanly through each theme's artwork.
        let themed_refract = f.refract_active && f.design.bg != BgStyle::Aurora;
        let b = BgCtx {
            breath,
            op_norm,
            wash_op: lerp(0.24, 1.10, op_norm) * if themed_refract { 0.72 } else { 1.0 },
            glow_op: lerp(0.42, 1.08, op_norm),
            panel_op: lerp(0.32, 1.05, op_norm) * if themed_refract { 0.82 } else { 1.0 },
            tex_op: lerp(0.55, 1.00, op_norm),
        };

        match f.design.bg {
            BgStyle::Aurora
            | BgStyle::Bento
            | BgStyle::VinylDeck
            | BgStyle::FrostSlab
            | BgStyle::Stealth => self.draw_bg_classic(f, ui, b),
            BgStyle::HyperOs
            | BgStyle::VintageDeck
            | BgStyle::AeroGlass
            | BgStyle::WhatsApp
            | BgStyle::YtMusic
            | BgStyle::DiscordClient => self.draw_bg_os_apps(f, ui, b),
            BgStyle::CyberHud
            | BgStyle::Horizon
            | BgStyle::SilverFiligree
            | BgStyle::ZzzStreet
            | BgStyle::AstralExpress => self.draw_bg_stylized(f, ui, b),
            BgStyle::VocaloidStage
            | BgStyle::ChimeraStage
            | BgStyle::NeruPhone => self.draw_bg_vocaloid(f, ui, b),
            BgStyle::MinecraftGui
            | BgStyle::TacticalHud
            | BgStyle::LifeHud
            | BgStyle::MythicCrest => self.draw_bg_gaming(f, ui, b),
            BgStyle::YamatoRift | BgStyle::RebellionHell => self.draw_bg_dmc5(f, ui, b),
        }
    }
}
