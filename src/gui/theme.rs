//! Light and dark appearance. The chrome palette lives here; Focus reading
//! colors are in `focus`, and documents keep their own presentation.
//!
//! The browser frame is liquid glass over an olive grove: translucent panes
//! float on a soft backdrop of sage and sunlight (see `glass`), with
//! leaf-green actions and an olive-oil gold for saved pages.
use eframe::egui::{self, Color32, Id, Shadow, Stroke};

pub const DOCUMENT_PAPER: Color32 = Color32::from_rgb(250, 250, 246);
pub const DEFAULT_GLASS_TINT: f32 = 0.35;

#[derive(Clone, Copy, Debug, PartialEq)]
struct GlassPrefs {
    tint: f32,
    reduce_transparency: bool,
}

impl Default for GlassPrefs {
    fn default() -> Self {
        Self {
            tint: DEFAULT_GLASS_TINT,
            reduce_transparency: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Theme {
    #[default]
    Light,
    Dark,
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub canvas: Color32,
    /// The tab strip, one step darker than the toolbar the active tab joins.
    pub strip: Color32,
    pub chrome: Color32,
    pub surface: Color32,
    pub hover: Color32,
    pub selection: Color32,
    pub border: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    /// Olive-oil gold for bookmarked pages.
    pub oil: Color32,
    pub error: Color32,
    pub error_bg: Color32,
    pub warning: Color32,
    pub warning_bg: Color32,
    /// The ambient backdrop behind the glass: top left, top right, bottom
    /// right and bottom left.
    pub backdrop: [Color32; 4],
    /// Light falling on the backdrop from above the tab strip.
    pub glow: Color32,
    /// Glass appearance slider (0.0 = Clear, 1.0 = Tinted) and accessibility mode.
    pub glass_tint: f32,
    pub reduce_transparency: bool,
    /// Glass panes, and the brighter glass of the active tab and pressed controls.
    pub glass: Color32,
    pub glass_strong: Color32,
    /// Directional specular light along a pane's top edge, softer bottom bounce,
    /// darker edge diffusion for contrast, and the faint hairline outside it.
    pub rim: Color32,
    pub rim_bottom: Color32,
    pub edge_diffusion: Color32,
    pub hairline: Color32,
    pub glass_shadow: Color32,
    /// The specular sheen across the top of a pane.
    pub sheen: Color32,
    /// Recessed glass for fields, such as the address field.
    pub well: Color32,
    /// Glass panes over a page, and the brighter glass of the active tab
    /// there: tinted enough for the frame's text to read over any page.
    pub page_glass: Color32,
    pub page_glass_strong: Color32,
    /// Glass fill for floating menus and popovers over the browser.
    pub overlay_glass: Color32,
    /// The veil that softens the page under the frame toward the window edge.
    pub veil: Color32,
    /// Frosted surface and edge stroke for floating windows.
    pub window_fill: Color32,
    pub window_stroke: Color32,
}

fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t)
        .round()
        .clamp(0.0, 255.0) as u8
}

fn rgba_lerp(rgb: [u8; 3], a_clear: u8, a_tinted: u8, t: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], lerp_u8(a_clear, a_tinted, t))
}

impl Theme {
    pub fn from_visuals(visuals: &egui::Visuals) -> Self {
        if visuals.dark_mode {
            Self::Dark
        } else {
            Self::Light
        }
    }

    pub fn active_palette(ui: &egui::Ui) -> Palette {
        let prefs = ui
            .ctx()
            .data(|data| data.get_temp::<GlassPrefs>(Id::unique("olive-glass-prefs")))
            .unwrap_or_default();
        Self::from_visuals(ui.visuals()).palette_with(prefs.tint, prefs.reduce_transparency)
    }

    pub fn toggle(&mut self) {
        *self = match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        };
    }

    pub fn palette(self) -> Palette {
        self.palette_with(DEFAULT_GLASS_TINT, false)
    }

    pub fn palette_with(self, glass_tint: f32, reduce_transparency: bool) -> Palette {
        let t = glass_tint.clamp(0.0, 1.0);
        match self {
            Self::Light => {
                let canvas = Color32::from_rgb(247, 248, 241);
                let strip = Color32::from_rgb(223, 229, 211);
                let chrome = Color32::from_rgb(241, 244, 233);
                let surface = Color32::from_rgb(255, 255, 251);
                let border = Color32::from_rgb(203, 211, 188);
                Palette {
                    canvas,
                    strip,
                    chrome,
                    surface,
                    hover: Color32::from_rgb(226, 233, 214),
                    selection: Color32::from_rgb(210, 225, 188),
                    border,
                    ink: Color32::from_rgb(36, 42, 30),
                    muted: Color32::from_rgb(96, 107, 83),
                    accent: Color32::from_rgb(78, 101, 43),
                    on_accent: Color32::WHITE,
                    oil: Color32::from_rgb(178, 124, 24),
                    error: Color32::from_rgb(155, 49, 35),
                    error_bg: Color32::from_rgb(255, 236, 229),
                    warning: Color32::from_rgb(137, 90, 16),
                    warning_bg: Color32::from_rgb(250, 239, 212),
                    backdrop: [
                        Color32::from_rgb(214, 226, 196),
                        Color32::from_rgb(239, 234, 210),
                        Color32::from_rgb(229, 226, 202),
                        Color32::from_rgb(203, 219, 190),
                    ],
                    glow: Color32::from_rgb(255, 253, 238),
                    glass_tint: t,
                    reduce_transparency,
                    glass: if reduce_transparency {
                        chrome
                    } else {
                        rgba_lerp([255, 255, 253], 122, 216, t)
                    },
                    glass_strong: if reduce_transparency {
                        surface
                    } else {
                        rgba_lerp([255, 255, 252], 204, 246, t)
                    },
                    rim: if reduce_transparency {
                        Color32::from_white_alpha(180)
                    } else {
                        Color32::from_white_alpha(lerp_u8(248, 220, t))
                    },
                    rim_bottom: if reduce_transparency {
                        Color32::TRANSPARENT
                    } else {
                        Color32::from_white_alpha(lerp_u8(116, 72, t))
                    },
                    edge_diffusion: if reduce_transparency {
                        rgba_lerp([48, 62, 28], 52, 52, 0.0)
                    } else {
                        rgba_lerp([42, 56, 24], 34, 58, t)
                    },
                    hairline: if reduce_transparency {
                        rgba_lerp([48, 62, 28], 46, 46, 0.0)
                    } else {
                        rgba_lerp([42, 56, 24], 24, 42, t)
                    },
                    glass_shadow: Color32::from_rgba_unmultiplied(40, 52, 22, lerp_u8(34, 46, t)),
                    sheen: if reduce_transparency {
                        Color32::TRANSPARENT
                    } else {
                        Color32::from_white_alpha(lerp_u8(176, 108, t))
                    },
                    well: if reduce_transparency {
                        surface
                    } else {
                        rgba_lerp([255, 255, 252], 178, 228, t)
                    },
                    page_glass: if reduce_transparency {
                        chrome
                    } else {
                        rgba_lerp([249, 250, 243], 90, 198, t)
                    },
                    page_glass_strong: if reduce_transparency {
                        surface
                    } else {
                        rgba_lerp([252, 253, 247], 178, 238, t)
                    },
                    overlay_glass: if reduce_transparency {
                        surface
                    } else {
                        rgba_lerp([251, 252, 246], 174, 236, t)
                    },
                    veil: if reduce_transparency {
                        strip
                    } else {
                        rgba_lerp([236, 240, 226], 96, 208, t)
                    },
                    window_fill: if reduce_transparency {
                        surface
                    } else {
                        rgba_lerp([252, 252, 246], 224, 248, t)
                    },
                    window_stroke: if reduce_transparency {
                        border
                    } else {
                        rgba_lerp([48, 62, 28], 44, 62, t)
                    },
                }
            }
            Self::Dark => {
                let canvas = Color32::from_rgb(24, 28, 23);
                let strip = Color32::from_rgb(17, 20, 16);
                let chrome = Color32::from_rgb(32, 38, 30);
                let surface = Color32::from_rgb(42, 49, 38);
                let border = Color32::from_rgb(62, 73, 54);
                Palette {
                    canvas,
                    strip,
                    chrome,
                    surface,
                    hover: Color32::from_rgb(52, 63, 45),
                    selection: Color32::from_rgb(64, 82, 47),
                    border,
                    ink: Color32::from_rgb(233, 238, 224),
                    muted: Color32::from_rgb(166, 180, 151),
                    accent: Color32::from_rgb(180, 207, 139),
                    on_accent: Color32::from_rgb(27, 39, 16),
                    oil: Color32::from_rgb(230, 186, 96),
                    error: Color32::from_rgb(255, 173, 153),
                    error_bg: Color32::from_rgb(65, 36, 29),
                    warning: Color32::from_rgb(238, 193, 113),
                    warning_bg: Color32::from_rgb(58, 47, 26),
                    backdrop: [
                        Color32::from_rgb(29, 36, 26),
                        Color32::from_rgb(21, 25, 20),
                        Color32::from_rgb(27, 30, 22),
                        Color32::from_rgb(17, 22, 17),
                    ],
                    glow: Color32::from_rgb(50, 64, 37),
                    glass_tint: t,
                    reduce_transparency,
                    glass: if reduce_transparency {
                        chrome
                    } else {
                        rgba_lerp([40, 48, 36], 88, 186, t)
                    },
                    glass_strong: if reduce_transparency {
                        surface
                    } else {
                        rgba_lerp([54, 65, 48], 136, 214, t)
                    },
                    rim: if reduce_transparency {
                        Color32::from_white_alpha(36)
                    } else {
                        Color32::from_white_alpha(lerp_u8(68, 48, t))
                    },
                    rim_bottom: if reduce_transparency {
                        Color32::TRANSPARENT
                    } else {
                        Color32::from_white_alpha(lerp_u8(26, 14, t))
                    },
                    edge_diffusion: if reduce_transparency {
                        Color32::from_black_alpha(150)
                    } else {
                        Color32::from_rgba_unmultiplied(8, 12, 7, lerp_u8(126, 172, t))
                    },
                    hairline: if reduce_transparency {
                        border
                    } else {
                        Color32::from_black_alpha(lerp_u8(102, 144, t))
                    },
                    glass_shadow: Color32::from_black_alpha(lerp_u8(116, 142, t)),
                    sheen: if reduce_transparency {
                        Color32::TRANSPARENT
                    } else {
                        Color32::from_white_alpha(lerp_u8(34, 16, t))
                    },
                    well: if reduce_transparency {
                        strip
                    } else {
                        rgba_lerp([12, 16, 11], 74, 126, t)
                    },
                    page_glass: if reduce_transparency {
                        chrome
                    } else {
                        rgba_lerp([28, 34, 25], 148, 220, t)
                    },
                    page_glass_strong: if reduce_transparency {
                        surface
                    } else {
                        rgba_lerp([44, 53, 39], 186, 236, t)
                    },
                    overlay_glass: if reduce_transparency {
                        surface
                    } else {
                        rgba_lerp([32, 39, 29], 190, 238, t)
                    },
                    veil: if reduce_transparency {
                        strip
                    } else {
                        rgba_lerp([20, 24, 18], 132, 220, t)
                    },
                    window_fill: if reduce_transparency {
                        surface
                    } else {
                        rgba_lerp([34, 40, 31], 224, 248, t)
                    },
                    window_stroke: if reduce_transparency {
                        border
                    } else {
                        Color32::from_white_alpha(lerp_u8(40, 54, t))
                    },
                }
            }
        }
    }

    pub fn visuals(self) -> egui::Visuals {
        self.visuals_with(DEFAULT_GLASS_TINT, false)
    }

    pub fn visuals_with(self, glass_tint: f32, reduce_transparency: bool) -> egui::Visuals {
        let p = self.palette_with(glass_tint, reduce_transparency);
        let mut v = match self {
            Self::Light => egui::Visuals::light(),
            Self::Dark => egui::Visuals::dark(),
        };
        v.override_text_color = None;
        v.weak_text_color = Some(p.muted);
        v.panel_fill = p.canvas;
        // Windows and menus adapt to the glass appearance slider and Reduce Transparency.
        v.window_fill = p.window_fill;
        v.window_stroke = Stroke::new(1.0, p.window_stroke);
        v.window_corner_radius = 22.into();
        v.menu_corner_radius = 18.into();
        // Shadows take the grove's green-brown rather than neutral gray.
        let shade = |alpha| match self {
            Self::Light => Color32::from_rgba_unmultiplied(40, 52, 22, alpha),
            Self::Dark => Color32::from_black_alpha(alpha.saturating_mul(3)),
        };
        v.window_shadow = Shadow {
            offset: [0, 16],
            blur: 44,
            spread: 0,
            color: shade(42),
        };
        v.popup_shadow = Shadow {
            offset: [0, 10],
            blur: 28,
            spread: 0,
            color: shade(36),
        };
        v.extreme_bg_color = p.canvas;
        v.text_edit_bg_color = Some(p.well);
        v.faint_bg_color = p.chrome;
        v.text_styles.insert(
            egui::TextStyle::Monospace,
            egui::FontId::monospace(14.0),
        );
        v.hyperlink_color = p.accent;
        v.selection.bg_fill = p.selection;
        v.selection.stroke = Stroke::new(1.0, p.accent);
        v.text_cursor.stroke = Stroke::new(2.0, p.accent);
        v.warn_fg_color = p.warning;
        v.error_fg_color = p.error;
        // Controls are glass too: brighter as the pointer reaches them, tinted
        // with leaf green while pressed.
        let hover = match self {
            Self::Light => Color32::from_white_alpha(210),
            Self::Dark => Color32::from_white_alpha(32),
        };
        for (widget, fill, border) in [
            (&mut v.widgets.noninteractive, p.surface, p.border),
            (&mut v.widgets.inactive, p.glass_strong, p.hairline),
            (&mut v.widgets.hovered, hover, p.hairline),
            (&mut v.widgets.active, p.selection, p.accent),
            // Also the title bar of the front window, which should stay quiet.
            (&mut v.widgets.open, hover, p.hairline),
        ] {
            widget.bg_fill = fill;
            widget.weak_bg_fill = fill;
            widget.bg_stroke = Stroke::new(1.0, border);
            widget.fg_stroke = Stroke::new(1.0, p.ink);
            widget.corner_radius = 12.into();
            widget.expansion = 0.0;
        }
        // Sliders and checkboxes need a solid track against the window surface.
        v.widgets.inactive.bg_fill = p.strip;
        v
    }

    /// Round text fields into pills, such as the address and find fields.
    pub fn round_fields(visuals: &mut egui::Visuals, radius: u8) {
        for widget in [
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
        ] {
            widget.corner_radius = radius.into();
        }
    }

    pub fn apply(self, ctx: &egui::Context) {
        self.apply_with(ctx, DEFAULT_GLASS_TINT, false);
    }

    pub fn apply_with(self, ctx: &egui::Context, glass_tint: f32, reduce_transparency: bool) {
        let prefs = GlassPrefs {
            tint: glass_tint.clamp(0.0, 1.0),
            reduce_transparency,
        };
        ctx.data_mut(|data| data.insert_temp(Id::unique("olive-glass-prefs"), prefs));
        ctx.set_theme(match self {
            Self::Light => egui::Theme::Light,
            Self::Dark => egui::Theme::Dark,
        });
        let mut style = egui::Style {
            visuals: self.visuals_with(prefs.tint, prefs.reduce_transparency),
            ..Default::default()
        };
        style.spacing.button_padding = egui::vec2(10.0, 7.0);
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.window_margin = egui::Margin::same(10);
        style.spacing.interact_size.y = 32.0;
        ctx.set_global_style(style);
        ctx.request_repaint();
    }
}
