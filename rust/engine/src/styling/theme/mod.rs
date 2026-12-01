mod adapt;
mod color_space;
pub mod hoff;
pub mod hoff_core;
mod intent;
pub mod legibility;
pub(crate) mod roles;
pub(crate) mod scales;
mod tests;
mod text_scale;
pub(crate) mod tokens;

pub use self::adapt::{Contrast, Prefs};
pub use self::color_space::Oklch;
pub use self::intent::{Intent, MotionPhysics};
pub use self::legibility::Bar;
pub use self::roles::{FLUID_RANGE, RoleSpec, TypeRole, TypeRoles, TypeRun};
pub use self::scales::{
    Breakpoint, ControlSize, ControlTokens, Density, DurationScale, Elevation, IconSize,
    LayoutTokens, ShadowSpec, ShadowTokens, ShapeTokens, SidebarMode, SizeTokens, fluid,
};
pub use self::text_scale::TextScale;
pub use self::tokens::{
    ColorTokens, EffectTokens, GlassTokens, MONO_FAMILY, RadiusScale, SpacingScale, SwatchGroup,
    TypographyScale,
};
pub use crate::widgets::buttons::tokens::{
    ButtonMetrics, ButtonRecipe, ButtonSurface, ButtonTokens, IconButtonMetrics, SubmitRecipe,
};
// task-104: one token slot per front (A fields, B overlays, C conversation,
// D disclosure, E selection, G navigation and data), each in its front's
// `tokens.rs`.
pub use crate::widgets::content::tokens::DisclosureTokens;
pub use crate::widgets::form::tokens::FormTokens;
pub use crate::widgets::header::tokens::HeaderTokens;
pub use crate::widgets::message::tokens::MessageTokens;
pub use crate::widgets::nav::tokens::NavigationTokens;
pub use crate::widgets::overlay::tokens::OverlayTokens;
pub use crate::widgets::selection::tokens::SelectionTokens;

// ============================================================================
// Theme -- the root struct (RULE-08)
// ============================================================================

use crate::styling::color::Color;

#[derive(Clone, Debug)]
pub struct Theme {
    pub colors: ColorTokens,
    pub typography: TypographyScale,
    pub spacing: SpacingScale,
    pub radius: RadiusScale,
    pub motion: MotionPhysics,
    pub effects: EffectTokens,
    /// Translucent surface recipe (HOFF dark-glass language).
    pub glass: GlassTokens,
    /// Corner radius by role (card, pill, nav, tooltip...).
    pub shape: ShapeTokens,
    /// Control heights, paddings, icon sizes, rims and focus ring.
    pub control: ControlTokens,
    /// Container widths the design fixes (menu, modal max, sidebar...).
    pub size: SizeTokens,
    /// Timed transition durations (fades, slides).
    pub duration: DurationScale,
    /// Breakpoints, gutters, grid columns, sidebar mode per viewport.
    pub layout: LayoutTokens,
    /// Shadow stacks by elevation.
    pub shadows: ShadowTokens,
    /// Button surfaces per variant and the button size ladders. Boxed, as
    /// every slot past a few hundred bytes: a theme travels by value, and
    /// its size is every test's stack (`theme_stays_small`).
    pub button: Box<ButtonTokens>,
    // task-104: one slot per front; `hoff_core()` copies the kit and every
    // other theme derives it from the finished theme (`derive_front_slots`),
    // since the hoff glass is written by hand.
    /// Front A: field, label, input group, input OTP, textarea, combobox,
    /// command. Boxed, as the navigation: a theme travels by value, and its
    /// size is every test's stack.
    pub form: Box<FormTokens>,
    /// Front B: popover, hover card, dropdown menu, alert dialog, menubar,
    /// sheet, drawer. Boxed, as the navigation.
    pub overlay: Box<OverlayTokens>,
    /// Front C: message, bubble, message scroller, alert, attachment,
    /// marker, toast. Boxed, as the navigation: a theme travels by value,
    /// and its size is every test's stack.
    pub message: Box<MessageTokens>,
    /// Front D: accordion, collapsible, item, kbd, aspect ratio, carousel,
    /// pagination, table. Boxed, as the navigation.
    pub disclosure: Box<DisclosureTokens>,
    /// Front E: toggle, toggle group, button group, radio group, calendar,
    /// date picker. Boxed, as the navigation: a theme travels by value,
    /// and its size is every test's stack.
    pub selection: Box<SelectionTokens>,
    /// Front G: breadcrumb, navigation menu, the sidebar's links, stat,
    /// code block, chart, graph. Boxed: a theme travels by value, and its
    /// size is every test's stack.
    pub navigation: Box<NavigationTokens>,
    /// Front F: the kit's top bars and its logo. Boxed, as the
    /// navigation.
    pub header: Box<HeaderTokens>,
}

/// The default plev theme is HOFF (see [`Theme::hoff`]).
impl Default for Theme {
    fn default() -> Self {
        Self::hoff()
    }
}

/// What a theme name names of the colors: the palette itself and the glass
/// written beside it (the design languages) or derived from it (a flat
/// palette). Everything else a theme carries is its style.
struct Palette {
    colors: ColorTokens,
    glass: GlassTokens,
}

impl Theme {
    /// Dark theme matching the pre-HOFF showcase palette.
    pub fn dark() -> Self {
        let colors = ColorTokens {
            bg: Color::hex(0x000000),
            surface: Color::hex(0x0a0a0a),
            bg_panel: Color::hex(0x111111),
            bg_hover: Color::hex(0x1a1a1a),
            text: Color::hex(0xe0e0e0),
            text_dim: Color::hex(0x555555),
            text_mid: Color::hex(0x888888),
            accent: Color::hex(0xffffff),
            accent_dim: Color::hex(0x444444),
            success: Color::rgb(0.20, 0.80, 0.45),
            danger: Color::rgb(1.0, 0.30, 0.25),
            warning: Color::rgb(1.0, 0.85, 0.20),
            info: Color::rgb(0.0, 0.85, 0.95),
            divider: Color::hex(0x222222),
            border_active: Color::hex(0x444444),
            swatches: &[],
        };
        let radius = RadiusScale {
            none: 0.0,
            sm: 2.0,
            md: 4.0,
            lg: 8.0,
            xl: 12.0,
            full: 9999.0,
        };
        let control = ControlTokens::hoff();
        let shape = ShapeTokens::derive(&radius, control.tabs_pad);
        let mut theme = Self {
            glass: GlassTokens::derive(&colors),
            button: Box::new(ButtonTokens::derive(&colors)),
            // placeholders: derived from the finished theme below
            form: Box::new(FormTokens::hoff_core()),
            overlay: Box::new(OverlayTokens::hoff_core()),
            message: Box::new(MessageTokens::hoff_core()),
            disclosure: Box::new(DisclosureTokens::hoff_core()),
            selection: Box::new(SelectionTokens::hoff_core()),
            navigation: Box::new(NavigationTokens::hoff_core()),
            header: Box::new(HeaderTokens::hoff_core()),
            colors,
            typography: TypographyScale {
                small: 10.0,
                caption: 11.0,
                body_sm: 13.0,
                body: 16.0,
                title_sm: 20.0,
                title: 28.0,
                display: 36.0,
                family: None,
                mono_family: MONO_FAMILY,
                tracking_em: 0.0,
                roles: TypeRoles::derive([10.0, 11.0, 13.0, 16.0, 20.0, 28.0, 36.0], 0.0),
                text_scale: TextScale::IDENTITY,
            },
            spacing: SpacingScale {
                xs: 4.0,
                sm: 8.0,
                md: 16.0,
                lg: 24.0,
                xl: 32.0,
                xxl: 48.0,
            },
            radius,
            motion: MotionPhysics {
                mass: 1.0,
                stiffness: 170.0,
                damping: 26.0,
            },
            effects: EffectTokens {
                shadow_sigma: 4.0,
                shadow_color: Color::rgba(0.0, 0.0, 0.0, 0.5),
                blur_sigma: 8.0,
            },
            shape,
            control,
            size: SizeTokens::hoff(),
            duration: DurationScale::hoff(),
            layout: LayoutTokens::hoff(),
            shadows: ShadowTokens::derive(Color::rgba(0.0, 0.0, 0.0, 0.5)),
        };
        theme.settle_colors(Bar::AA);
        *theme.button = ButtonTokens::derive(&theme.colors);
        theme.derive_front_slots();
        theme.hold_edges(Bar::AA);
        theme
    }

    /// Light theme.
    pub fn light() -> Self {
        let colors = ColorTokens {
            bg: Color::rgb(0.98, 0.98, 0.99),
            surface: Color::rgb(1.0, 1.0, 1.0),
            bg_panel: Color::hex(0xf0f0f0),
            bg_hover: Color::hex(0xe8e8ec),
            text: Color::rgba(0.10, 0.10, 0.12, 1.0),
            text_dim: Color::rgba(0.45, 0.45, 0.50, 1.0),
            text_mid: Color::rgba(0.30, 0.30, 0.35, 1.0),
            accent: Color::rgb(0.22, 0.45, 0.95),
            accent_dim: Color::rgb(0.15, 0.30, 0.65),
            success: Color::rgb(0.15, 0.65, 0.35),
            danger: Color::rgb(0.90, 0.22, 0.18),
            warning: Color::rgb(0.85, 0.65, 0.05),
            info: Color::rgb(0.0, 0.65, 0.80),
            divider: Color::rgba(0.85, 0.85, 0.88, 1.0),
            border_active: Color::hex(0x9699a3),
            swatches: &[],
        };
        let mut theme = Self {
            glass: GlassTokens::derive(&colors),
            button: Box::new(ButtonTokens::derive(&colors)),
            colors,
            ..Self::dark()
        };
        theme.settle_colors(Bar::AA);
        *theme.button = ButtonTokens::derive(&theme.colors);
        theme.derive_front_slots();
        theme.hold_edges(Bar::AA);
        theme
    }

    /// Named palette lookup.
    ///
    /// `dark`, `light`, `hoff`, `hoff-light`, `core` and `plev` are design
    /// languages, each with the palette it was drawn in; the rest are
    /// palettes [`recolor`](Self::recolor) lays over a style.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "dark" | "plev" => Some(Self::dark()),
            "light" => Some(Self::light()),
            "hoff" => Some(Self::hoff()),
            "hoff-light" => Some(Self::hoff_light()),
            "core" => Some(Self::hoff_core()),
            _ => Self::dark().recolor(name),
        }
    }

    /// This design language wearing another palette: shape, type, spacing,
    /// motion and layout stay; every color, the glass, the buttons and the
    /// fronts derived from them come from `name`. `None` for a name no
    /// palette has.
    ///
    /// A style's own palette is not a no-op on the buttons: the `core`
    /// kit writes its own, so a caller that wants the style as it was
    /// drawn keeps its theme (`Theme::named`) rather than recoloring it.
    pub fn recolor(&self, name: &str) -> Option<Self> {
        let palette = Self::palette(name)?;
        let mut theme = Self {
            glass: palette.glass,
            button: Box::new(ButtonTokens::derive(&palette.colors)),
            colors: palette.colors,
            ..self.clone()
        };
        theme.derive_front_slots();
        Some(theme)
    }

    /// The colors, and the glass that goes with them, that a theme name
    /// names: the design languages' own, a flat palette's derived.
    fn palette(name: &str) -> Option<Palette> {
        let lit = |theme: Theme| Palette {
            colors: theme.colors,
            glass: theme.glass,
        };
        match name {
            "dark" | "plev" => return Some(lit(Self::dark())),
            "light" => return Some(lit(Self::light())),
            "hoff" => return Some(lit(Self::hoff())),
            "hoff-light" => return Some(lit(Self::hoff_light())),
            "core" => return Some(lit(Self::hoff_core())),
            _ => {}
        }
        let base = || ColorTokens {
            success: Color::rgb(0.20, 0.80, 0.45),
            danger: Color::rgb(1.0, 0.30, 0.25),
            warning: Color::rgb(1.0, 0.85, 0.20),
            info: Color::rgb(0.0, 0.85, 0.95),
            ..Self::dark().colors
        };
        let colors = match name {
            "catppuccin" => ColorTokens {
                bg: Color::hex(0x11111b),
                surface: Color::hex(0x181825),
                bg_panel: Color::hex(0x1e1e2e),
                bg_hover: Color::hex(0x313244),
                text: Color::hex(0xcdd6f4),
                text_mid: Color::hex(0xbac2de),
                text_dim: Color::hex(0x6c7086),
                accent: Color::hex(0xcba6f7),
                accent_dim: Color::hex(0x585b70),
                divider: Color::hex(0x313244),
                border_active: Color::hex(0x585b70),
                ..base()
            },
            "dracula" => ColorTokens {
                bg: Color::hex(0x141119),
                surface: Color::hex(0x1c1d26),
                bg_panel: Color::hex(0x282a36),
                bg_hover: Color::hex(0x504364),
                text: Color::hex(0xf8f8f2),
                text_mid: Color::hex(0xa186c7),
                text_dim: Color::hex(0x6272a4),
                accent: Color::hex(0xbd93f9),
                accent_dim: Color::hex(0x3c324b),
                divider: Color::hex(0x3c324b),
                border_active: Color::hex(0x6272a4),
                ..base()
            },
            "tokyo-night" => ColorTokens {
                bg: Color::hex(0x1a1b26),
                surface: Color::hex(0x1e2030),
                bg_panel: Color::hex(0x24283b),
                bg_hover: Color::hex(0x292e42),
                text: Color::hex(0xc0caf5),
                text_mid: Color::hex(0xa9b1d6),
                text_dim: Color::hex(0x565f89),
                accent: Color::hex(0x7aa2f7),
                accent_dim: Color::hex(0x3b4261),
                divider: Color::hex(0x3b4261),
                border_active: Color::hex(0x545c7e),
                ..base()
            },
            "rose-pine" => ColorTokens {
                bg: Color::hex(0x191724),
                surface: Color::hex(0x1f1d2e),
                bg_panel: Color::hex(0x26233a),
                bg_hover: Color::hex(0x2a2738),
                text: Color::hex(0xe0def4),
                text_mid: Color::hex(0x908caa),
                text_dim: Color::hex(0x6e6a86),
                accent: Color::hex(0xc4a7e7),
                accent_dim: Color::hex(0x403d52),
                divider: Color::hex(0x403d52),
                border_active: Color::hex(0x524f67),
                ..base()
            },
            "nord" => ColorTokens {
                bg: Color::hex(0x2e3440),
                surface: Color::hex(0x2e3440),
                bg_panel: Color::hex(0x3b4252),
                bg_hover: Color::hex(0x434c5e),
                text: Color::hex(0xeceff4),
                text_mid: Color::hex(0xd8dee9),
                text_dim: Color::hex(0x4c566a),
                accent: Color::hex(0x88c0d0),
                accent_dim: Color::hex(0x3b4252),
                divider: Color::hex(0x3b4252),
                border_active: Color::hex(0x4c566a),
                ..base()
            },
            "gruvbox" => ColorTokens {
                bg: Color::hex(0x1d2021),
                surface: Color::hex(0x282828),
                bg_panel: Color::hex(0x292828),
                bg_hover: Color::hex(0x3c3836),
                text: Color::hex(0xd4be98),
                text_mid: Color::hex(0xc5b18d),
                text_dim: Color::hex(0x7c6f64),
                accent: Color::hex(0x89b482),
                accent_dim: Color::hex(0x444343),
                divider: Color::hex(0x444343),
                border_active: Color::hex(0x665c54),
                ..base()
            },
            "github-dark" => ColorTokens {
                bg: Color::hex(0x010409),
                surface: Color::hex(0x0d1117),
                bg_panel: Color::hex(0x0d1117),
                bg_hover: Color::hex(0x161b22),
                text: Color::hex(0xe6edf3),
                text_mid: Color::hex(0xcbced3),
                text_dim: Color::hex(0x484f58),
                accent: Color::hex(0x58a6ff),
                accent_dim: Color::hex(0x30363d),
                divider: Color::hex(0x30363d),
                border_active: Color::hex(0x484f58),
                ..base()
            },
            "one-dark" => ColorTokens {
                bg: Color::hex(0x1e2227),
                surface: Color::hex(0x23272e),
                bg_panel: Color::hex(0x23272e),
                bg_hover: Color::hex(0x2c313a),
                text: Color::hex(0xabb2bf),
                text_mid: Color::hex(0x828997),
                text_dim: Color::hex(0x5c6370),
                accent: Color::hex(0x61afef),
                accent_dim: Color::hex(0x3e4452),
                divider: Color::hex(0x3e4452),
                border_active: Color::hex(0x4b5263),
                ..base()
            },
            "kanagawa" => ColorTokens {
                bg: Color::hex(0x181820),
                surface: Color::hex(0x1a1a22),
                bg_panel: Color::hex(0x1f1f28),
                bg_hover: Color::hex(0x2a2a37),
                text: Color::hex(0xdcd7ba),
                text_mid: Color::hex(0x9cabca),
                text_dim: Color::hex(0x727169),
                accent: Color::hex(0x7e9cd8),
                accent_dim: Color::hex(0x2a2a37),
                divider: Color::hex(0x2a2a37),
                border_active: Color::hex(0x4f4f66),
                ..base()
            },
            "moonlight" => ColorTokens {
                bg: Color::hex(0x1e2030),
                surface: Color::hex(0x212337),
                bg_panel: Color::hex(0x212337),
                bg_hover: Color::hex(0x373c5c),
                text: Color::hex(0xc8d3f5),
                text_mid: Color::hex(0x828bb8),
                text_dim: Color::hex(0x758096),
                accent: Color::hex(0x82aaff),
                accent_dim: Color::hex(0x191a2a),
                divider: Color::hex(0x191a2a),
                border_active: Color::hex(0x444a73),
                ..base()
            },
            _ => return None,
        };
        Some(Palette {
            glass: GlassTokens::derive(&colors),
            colors,
        })
    }

    /// The root colors held to `bar` (`legibility::settle`): each color of
    /// the palette and of the glass moved the least it must, none that
    /// already reads. The four built-in themes take it before their
    /// buttons and front slots derive from the palette.
    pub(crate) fn settle_colors(&mut self, bar: Bar) {
        legibility::settle(&mut self.colors, &mut self.glass, bar);
    }

    /// The edges of the fields (Brenner's decision B, task-104): at rest
    /// the theme's own (the kit's pale gray), or `bar.edge` where the bar
    /// holds the edges (more contrast); focused, strong enough to find the
    /// field in use (3:1 on the card, WCAG 1.4.11); hovered, where the
    /// design keeps the rest's, halfway between the two (the kit's step,
    /// #E2E2E2 to #C4C4C4). The field fades between them
    /// (`text_field::edge`). A border the design leaves out (transparent)
    /// stays out. The form's own tokens already hold the focus and the
    /// hover (`FormTokens::hold_edges`); this adds the rest where `bar`
    /// holds the edges.
    pub(crate) fn hold_edges(&mut self, bar: Bar) {
        let ground = [self.colors.bg, self.colors.surface];
        self.form.hold_edges(ground, bar.edge);
    }

    /// task-104: each front's slot derived from the theme built so far
    /// (palette, glass, shapes), the last step of every constructor but
    /// `hoff_core`, which copies the kit.
    pub(crate) fn derive_front_slots(&mut self) {
        self.layout.gutter = LayoutTokens::gutter_of(&self.spacing);
        *self.form = FormTokens::derive(self);
        *self.overlay = OverlayTokens::derive(self);
        *self.message = MessageTokens::derive(self);
        *self.disclosure = DisclosureTokens::derive(self);
        *self.selection = SelectionTokens::derive(self);
        *self.navigation = NavigationTokens::derive(self);
        *self.header = HeaderTokens::derive(self);
    }

    /// Resolve intent to a semantic color.
    pub fn intent_color(&self, intent: Intent) -> Color {
        match intent {
            Intent::Neutral => self.colors.text,
            Intent::Constructive => self.colors.success,
            Intent::Destructive => self.colors.danger,
            Intent::Informational => self.colors.info,
        }
    }

    /// Resolve intent to motion physics.
    pub fn intent_motion(&self, intent: Intent) -> MotionPhysics {
        self.motion.for_intent(intent)
    }
}
