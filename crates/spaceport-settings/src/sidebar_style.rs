//! The `[sidebar]` table beyond its font: spacing that overrides the layout
//! preset, a colour per host, how a selection marks its host's group, when
//! the device footer is drawn, the ambient scene behind the rows, what it
//! draws around its figure, whose change counts a row shows, and whether the
//! activity bar leads it.

use super::Error;
use super::fonts::FontSettings;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Spacing the config file sets over the active layout's numbers. Unset keys
/// keep the preset's value, so a layout still looks like itself. The card
/// layouts, superset and orca, copy another app's rows and read only the keys
/// that fit them: `row_padding` has no effect there, and orca keeps its own
/// gap too.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SidebarOverrides {
    /// Pixels each nesting level steps in: workspaces under their host,
    /// worktrees under their repository.
    pub indent: Option<f32>,
    /// Vertical padding around a row's text.
    pub row_padding: Option<f32>,
    /// Space between a row's status dot and its label.
    pub gap: Option<f32>,
    /// Space between a host header's parts.
    pub host_gap: Option<f32>,
}

impl SidebarOverrides {
    /// Every key with the most it may be set to; the least is always 0.
    pub const BANDS: [(&'static str, f32); 4] = [
        ("indent", 48.),
        ("row_padding", 16.),
        ("gap", 32.),
        ("host_gap", 48.),
    ];

    /// Refuses a value outside `key`'s band, for the parser and the
    /// settings writer alike.
    pub fn check(key: &'static str, value: f32) -> crate::Result<()> {
        let max = Self::BANDS
            .iter()
            .find_map(|(name, max)| (*name == key).then_some(*max))
            .unwrap_or(0.);
        if !value.is_finite() || !(0.0..=max).contains(&value) {
            return Err(Error::InvalidSidebarMetric { key, max });
        }
        Ok(())
    }

    fn validate(&self) -> crate::Result<()> {
        Self::BANDS
            .into_iter()
            .zip([self.indent, self.row_padding, self.gap, self.host_gap])
            .filter_map(|((key, _), value)| Some((key, value?)))
            .try_for_each(|(key, value)| Self::check(key, value))
    }
}

/// What selecting a workspace marks beyond its own row.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub enum SelectMode {
    /// Only the row, as before.
    #[default]
    #[serde(rename = "row")]
    Row,
    /// The row, and a stronger wash over its whole host group.
    #[serde(rename = "group")]
    Group,
    /// As `group`, with every other host's rows dimmed.
    #[serde(rename = "group-dim")]
    GroupDim,
}

/// When the sidebar draws its device footer: the device picker, the
/// connection mark, and the Sessions and Settings buttons.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceFooter {
    #[default]
    Always,
    /// Only while the picker has a choice to offer: two or more devices, or
    /// a cloud machine still being added, whose count the footer carries.
    Auto,
    Never,
}

impl DeviceFooter {
    pub fn shown(self, devices: usize) -> bool {
        match self {
            Self::Always => true,
            Self::Auto => devices > 1,
            Self::Never => false,
        }
    }
}

/// The ambient animation drawn behind the sidebar's rows, filling the whole
/// panel rather than only the rows. Off unless asked for, so the sidebar paints
/// exactly as it did without it. Off comes first, then the two scenes that read
/// the fleet rather than an instrument the handoff drew — the blocked beacon and
/// the fleet garden; the ten alien instruments, the sixteen Exo Array studies,
/// the Duty Cycle's seven decorative studies and the Night Shift's ten fleet
/// studies follow them in the handoff's order.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Ambient {
    #[default]
    Off,
    /// One small lamp in the gap the rows leave, lit in the theme's blocked ink
    /// only while some agent is blocked, and nothing at all while none is, or
    /// while the gap has no room for it: the scene answers whether anything
    /// needs you from across the room.
    Beacon,
    /// One creature for each agent in the gap the rows leave, drawn in the
    /// status the agent's row announces: working ones scurry, idle ones doze,
    /// blocked ones raise a paw, and done ones fade. The pointer takes them —
    /// hovering one highlights it and clicking one opens its row — and nothing
    /// else of an agent reaches the scene: no name, no title, no terminal text.
    Garden,
    /// Three segmented rotors hunt for the same bearing, and when they align
    /// an iris closes around the central seal.
    Lock,
    /// A scan plane moves through a translucent four-winged specimen, and each
    /// membrane lights where it intersects the plane.
    Xenotype,
    /// A navigation computer folds a survey grid into a gravitational sink,
    /// and a probe falls through the mesh and returns on the far side.
    Fold,
    /// A vertical writing system resolves into one large, shifting ideograph,
    /// and the keys around it show fragments of its construction.
    Rosetta,
    /// A cluster of tracks converges in three dimensions, and drop lines show
    /// each contact's altitude above the swept plane.
    Intercept,
    /// An exploded reactor turns around a suspended core, its decks sliding
    /// together while the fuel column pulses.
    Flux,
    /// Two carrier waves beat against each other, and their interference
    /// pattern appears in the spectrum beneath them.
    Sideband,
    /// A four-dimensional cage turns through itself, and its interior cells
    /// pass through the outer frame to expose the next projection.
    Hypercage,
    /// A bifurcating neural circuit traces a signal through two lobes, and the
    /// illuminated path splits and returns to the spine.
    Mind,
    /// A survey front crosses an isometric city of data columns, and the tall
    /// returns lift out of the field to leave a moving section trace.
    Strata,
    /// A survey globe turns beneath three arcing routes, and tracking points
    /// pass over the illuminated coastlines.
    Wayfinder,
    /// A synthetic iris samples the field in narrow radial strips, and two
    /// calipers measure the pupil as it contracts.
    Vigil,
    /// A dark transit cuts a sharp crescent out of the illuminated disc, and a
    /// comb below records how much light remains.
    Occultation,
    /// Successive frames of a rotating corridor converge on a distant vanishing
    /// point, and depth marks travel toward the observer.
    Parallax,
    /// A biometric scanner reconstructs a long, unfamiliar face out of stacked
    /// sections that turn with the loop.
    Facsimile,
    /// Two linked molecular rails wind round a common axis while a reader
    /// advances along their rungs.
    Splice,
    /// A field of moving nuclei repartitions a translucent membrane, each
    /// nucleus keeping the convex cell its distance to every neighbour gives
    /// it.
    Colony,
    /// A chain of articulated plates bends round a travelling contraction, and
    /// light races along the nerve cords either side of it.
    Peristalsis,
    /// Packets cross a dense bundle of curved signal paths between two banks of
    /// sockets, and the output meters answer each arrival.
    Switchyard,
    /// Three curved drums carry a constructed alphabet past a reading gate, and
    /// one glyph from each drum is enlarged along the centreline.
    Lexicon,
    /// A rosette of standing waves splits into lobes and recombines, while a
    /// second trace shows the counter-rotating harmonic.
    Cymatics,
    /// A wave of activations crosses an addressable hexagonal array, and a
    /// second front intersects it and lights the coincidence cells.
    Hive,
    /// An exploded plan drawing of a survey craft, its paired structures
    /// sliding out along their guides around the hull's centreline.
    Shipwright,
    /// Field lines arc between two opposed magnetic poles, and a charge runs
    /// along each line.
    Bridge,
    /// A closed trefoil cable winds over and under itself, turned in three
    /// dimensions so the crossings read as depth.
    Knot,
    /// A faceted mineral turns inside a scanning frame, and a narrow band of
    /// light marks the section plane where it crosses the surface.
    Cleavage,
    /// A gill graft opens rib by rib, each one a little later than its
    /// neighbour, and two return vessels fill with the lag between the banks.
    Branchia,
    /// Three shoes follow an iris seal as it opens, and the short bright arcs
    /// mark the travel left in each bearing.
    Detent,
    /// A collar travels along a twisted specimen and widens as the warming
    /// front passes, the extra combs showing where the culture has separated.
    Caduceus,
    /// A stylus rides a pressure wave across a bed of silt, and the lateral
    /// traces record the two banks it passes between.
    Sounding,
    /// A tension pulse travels between two opposed combs, the brightest
    /// filament following the carriage.
    Selvage,
    /// An occulting plate rocks across a lamp, and petals of scattered light
    /// reveal the unclean edge of the shade.
    Umbra,
    /// A thin sheet of light crosses a tilted lattice, and each facet sends a
    /// sample to the receiving comb.
    Assay,
    /// Five residential towers over a distant skyline, one lit apartment for
    /// every agent the fleet lists, and a rain that falls harder as the fleet
    /// takes up work.
    Rainfall,
    /// A cable shuttle crossing a ring ferry's shaft, one lit window for every
    /// passenger the fleet lists, the brake lamps and the barrier down whenever
    /// anyone is blocked.
    Nightline,
    /// A school of glass rays in a dark water column, one ray for every agent
    /// the fleet lists, each banking on two articulated fins.
    Shoal,
    /// A folding barge's manifest split across an articulated rack, one crate
    /// for every agent the fleet lists, with a crane travelling to the next bay.
    Dunnage,
    /// A watch tower on a headland sweeps its beam across an anchorage, one
    /// tender for every agent the fleet lists.
    Landfall,
    /// A relay carrier seen from above, its forks read clockwise from the crown,
    /// with one berth for every agent the fleet lists.
    Muster,
    /// A hive ferry's incubation trays, each occupied cup counting one agent the
    /// fleet lists, with the clutch drawn in that agent's own state.
    Brood,
    /// A continuous fanfold of pressure-printed receipts, one embossed mark for
    /// every assignment the fleet lists, the printhead running further down the
    /// paper as the load rises.
    Dispatch,
    /// A trellised fruit tree carries one graft for every agent the fleet lists,
    /// its crown and taproot sharing one stem.
    Orchard,
    /// A line of stockpots on a foundry tender's range, one dumpling in the
    /// broth for every agent the fleet lists, the vats heating as they work.
    Galley,
}

impl Ambient {
    /// Every style, in the handoff's display order: off, the fleet's two
    /// scenes, then the ten Alien Instruments studies, the sixteen Exo Array
    /// studies, the seven Duty Cycle ones and the Night Shift's ten.
    pub const ALL: &[Self] = &[
        Self::Off,
        Self::Beacon,
        Self::Garden,
        Self::Lock,
        Self::Xenotype,
        Self::Fold,
        Self::Rosetta,
        Self::Intercept,
        Self::Flux,
        Self::Sideband,
        Self::Hypercage,
        Self::Mind,
        Self::Strata,
        Self::Wayfinder,
        Self::Vigil,
        Self::Occultation,
        Self::Parallax,
        Self::Facsimile,
        Self::Splice,
        Self::Colony,
        Self::Peristalsis,
        Self::Switchyard,
        Self::Lexicon,
        Self::Cymatics,
        Self::Hive,
        Self::Shipwright,
        Self::Bridge,
        Self::Knot,
        Self::Cleavage,
        Self::Branchia,
        Self::Detent,
        Self::Caduceus,
        Self::Sounding,
        Self::Selvage,
        Self::Umbra,
        Self::Assay,
        Self::Rainfall,
        Self::Nightline,
        Self::Shoal,
        Self::Dunnage,
        Self::Landfall,
        Self::Muster,
        Self::Brood,
        Self::Dispatch,
        Self::Orchard,
        Self::Galley,
    ];

    /// The style after this one in [`Self::ALL`], wrapping from the last back
    /// to off, so the `cycle_ambient_style` command steps the whole list
    /// without the gallery.
    pub fn next(self) -> Self {
        let Some(index) = Self::ALL.iter().position(|style| *style == self) else {
            return Self::default();
        };
        Self::ALL[(index + 1) % Self::ALL.len()]
    }

    /// The message naming this style in the settings window.
    pub const fn message(self) -> &'static str {
        match self {
            Self::Off => "settings-sidebar-ambient-off",
            Self::Beacon => "settings-sidebar-ambient-beacon",
            Self::Garden => "settings-sidebar-ambient-garden",
            Self::Lock => "settings-sidebar-ambient-lock",
            Self::Xenotype => "settings-sidebar-ambient-xenotype",
            Self::Fold => "settings-sidebar-ambient-fold",
            Self::Rosetta => "settings-sidebar-ambient-rosetta",
            Self::Intercept => "settings-sidebar-ambient-intercept",
            Self::Flux => "settings-sidebar-ambient-flux",
            Self::Sideband => "settings-sidebar-ambient-sideband",
            Self::Hypercage => "settings-sidebar-ambient-hypercage",
            Self::Mind => "settings-sidebar-ambient-mind",
            Self::Strata => "settings-sidebar-ambient-strata",
            Self::Wayfinder => "settings-sidebar-ambient-wayfinder",
            Self::Vigil => "settings-sidebar-ambient-vigil",
            Self::Occultation => "settings-sidebar-ambient-occultation",
            Self::Parallax => "settings-sidebar-ambient-parallax",
            Self::Facsimile => "settings-sidebar-ambient-facsimile",
            Self::Splice => "settings-sidebar-ambient-splice",
            Self::Colony => "settings-sidebar-ambient-colony",
            Self::Peristalsis => "settings-sidebar-ambient-peristalsis",
            Self::Switchyard => "settings-sidebar-ambient-switchyard",
            Self::Lexicon => "settings-sidebar-ambient-lexicon",
            Self::Cymatics => "settings-sidebar-ambient-cymatics",
            Self::Hive => "settings-sidebar-ambient-hive",
            Self::Shipwright => "settings-sidebar-ambient-shipwright",
            Self::Bridge => "settings-sidebar-ambient-bridge",
            Self::Knot => "settings-sidebar-ambient-knot",
            Self::Cleavage => "settings-sidebar-ambient-cleavage",
            Self::Branchia => "settings-sidebar-ambient-branchia",
            Self::Detent => "settings-sidebar-ambient-detent",
            Self::Caduceus => "settings-sidebar-ambient-caduceus",
            Self::Sounding => "settings-sidebar-ambient-sounding",
            Self::Selvage => "settings-sidebar-ambient-selvage",
            Self::Umbra => "settings-sidebar-ambient-umbra",
            Self::Assay => "settings-sidebar-ambient-assay",
            Self::Rainfall => "settings-sidebar-ambient-rainfall",
            Self::Nightline => "settings-sidebar-ambient-nightline",
            Self::Shoal => "settings-sidebar-ambient-shoal",
            Self::Dunnage => "settings-sidebar-ambient-dunnage",
            Self::Landfall => "settings-sidebar-ambient-landfall",
            Self::Muster => "settings-sidebar-ambient-muster",
            Self::Brood => "settings-sidebar-ambient-brood",
            Self::Dispatch => "settings-sidebar-ambient-dispatch",
            Self::Orchard => "settings-sidebar-ambient-orchard",
            Self::Galley => "settings-sidebar-ambient-galley",
        }
    }

    /// The config spelling, which deserializing reads back.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Beacon => "beacon",
            Self::Garden => "garden",
            Self::Lock => "lock",
            Self::Xenotype => "xenotype",
            Self::Fold => "fold",
            Self::Rosetta => "rosetta",
            Self::Intercept => "intercept",
            Self::Flux => "flux",
            Self::Sideband => "sideband",
            Self::Hypercage => "hypercage",
            Self::Mind => "mind",
            Self::Strata => "strata",
            Self::Wayfinder => "wayfinder",
            Self::Vigil => "vigil",
            Self::Occultation => "occultation",
            Self::Parallax => "parallax",
            Self::Facsimile => "facsimile",
            Self::Splice => "splice",
            Self::Colony => "colony",
            Self::Peristalsis => "peristalsis",
            Self::Switchyard => "switchyard",
            Self::Lexicon => "lexicon",
            Self::Cymatics => "cymatics",
            Self::Hive => "hive",
            Self::Shipwright => "shipwright",
            Self::Bridge => "bridge",
            Self::Knot => "knot",
            Self::Cleavage => "cleavage",
            Self::Branchia => "branchia",
            Self::Detent => "detent",
            Self::Caduceus => "caduceus",
            Self::Sounding => "sounding",
            Self::Selvage => "selvage",
            Self::Umbra => "umbra",
            Self::Assay => "assay",
            Self::Rainfall => "rainfall",
            Self::Nightline => "nightline",
            Self::Shoal => "shoal",
            Self::Dunnage => "dunnage",
            Self::Landfall => "landfall",
            Self::Muster => "muster",
            Self::Brood => "brood",
            Self::Dispatch => "dispatch",
            Self::Orchard => "orchard",
            Self::Galley => "galley",
        }
    }
}

/// Which colours an ambient scene draws in: the theme's own two inks, as every
/// scene has drawn since the port, or the two hues the handoff authored for the
/// study itself.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AmbientColours {
    /// The theme's primary accent and muted colour: one pair of inks for every
    /// scene, and what a config that never names this key draws.
    #[default]
    Theme,
    /// The study's own two hues, which the handoff picked a dark panel's and a
    /// light panel's variant of. The blocked beacon keeps the theme's status
    /// red: its mark is the fleet's state, not an instrument the handoff drew.
    Own,
}

impl AmbientColours {
    /// The config spelling, which deserializing reads back.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Theme => "theme",
            Self::Own => "own",
        }
    }
}

/// What an ambient scene draws around its figure: every part the handoff's
/// instrument adds — the cues down the panel's edges, the backlight and the
/// readouts that fill the room the figure does not use — or the floor and the
/// figure alone. A scene keeps its own figure either way; the key drops the
/// furniture drawn about it.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AmbientOrnaments {
    /// The figure and every ornamental about it, which is what a config that
    /// never names this key draws.
    #[default]
    All,
    /// The floor and the figure alone.
    None,
}

impl AmbientOrnaments {
    /// The config spelling, which deserializing reads back.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::None => "none",
        }
    }
}

/// Sidebar styling the config file adds to a layout preset.
#[derive(Clone, Debug, PartialEq)]
pub struct SidebarStyle {
    /// `activity_bar`: the icon column that picks what the window shows:
    /// the sidebar and terminals, or a retained section. On unless
    /// turned off.
    pub activity_bar: bool,
    /// The ambient animation behind the sidebar rows. Off by default.
    pub ambient: Ambient,
    /// `ambient_colours`: whose colours the ambient scene draws in.
    pub ambient_colours: AmbientColours,
    /// `ambient_ornaments`: whether the ambient scene draws the ornamentals
    /// its instrument adds around the figure.
    pub ambient_ornaments: AmbientOrnaments,
    pub device_footer: DeviceFooter,
    /// A colour per host, keyed by the host's display name, as `0xRRGGBB`.
    pub hosts: BTreeMap<String, u32>,
    pub overrides: SidebarOverrides,
    pub select: SelectMode,
}

impl Default for SidebarStyle {
    fn default() -> Self {
        Self {
            activity_bar: true,
            ambient: Ambient::default(),
            ambient_colours: AmbientColours::default(),
            ambient_ornaments: AmbientOrnaments::default(),
            device_footer: DeviceFooter::default(),
            hosts: BTreeMap::new(),
            overrides: SidebarOverrides::default(),
            select: SelectMode::default(),
        }
    }
}

/// `#rgb` or `#rrggbb`, in either case.
/// `#RGB` or `#RRGGBB`, as packed RGB, or `None` for anything else.
pub fn parse_hex(value: &str) -> Option<u32> {
    let digits = value.strip_prefix('#')?;
    let expanded: String = match digits.len() {
        3 => digits.chars().flat_map(|c| [c, c]).collect(),
        6 => digits.to_owned(),
        _ => return None,
    };
    if !expanded.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(&expanded, 16).ok()
}

/// The raw `[sidebar]` table: font keys beside the style keys. Deserialized
/// by hand so a key this build does not know is still handed to the ignored
/// key reporter, which a flattened struct would swallow.
#[derive(Default)]
pub struct SidebarSettings {
    pub(super) font: FontSettings,
    pub(super) overrides: SidebarOverrides,
    pub(super) select: SelectMode,
    pub(super) device_footer: DeviceFooter,
    pub(super) ambient: Ambient,
    pub(super) ambient_colours: AmbientColours,
    pub(super) ambient_ornaments: AmbientOrnaments,
    pub(super) hosts: BTreeMap<String, String>,
    pub(super) activity_bar: Option<bool>,
}

impl SidebarSettings {
    /// The validated style, with host colours parsed.
    pub fn style(&self) -> crate::Result<SidebarStyle> {
        self.overrides.validate()?;
        let hosts = self
            .hosts
            .iter()
            .map(|(host, value)| {
                parse_hex(value)
                    .map(|color| (host.clone(), color))
                    .ok_or_else(|| Error::InvalidHostColor {
                        host: host.clone(),
                        value: value.clone(),
                    })
            })
            .collect::<crate::Result<_, Error>>()?;
        Ok(SidebarStyle {
            activity_bar: self.activity_bar.unwrap_or(true),
            ambient: self.ambient,
            ambient_colours: self.ambient_colours,
            ambient_ornaments: self.ambient_ornaments,
            device_footer: self.device_footer,
            hosts,
            overrides: self.overrides,
            select: self.select,
        })
    }
}

impl<'de> Deserialize<'de> for SidebarSettings {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;

        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = SidebarSettings;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a [sidebar] table")
            }

            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<SidebarSettings, A::Error> {
                let mut font = toml::Table::new();
                let mut settings = SidebarSettings::default();
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "family" | "size" | "fallback" | "line_height" => {
                            font.insert(key, map.next_value()?);
                        }
                        "indent" => settings.overrides.indent = Some(map.next_value()?),
                        "row_padding" => settings.overrides.row_padding = Some(map.next_value()?),
                        "gap" => settings.overrides.gap = Some(map.next_value()?),
                        "host_gap" => settings.overrides.host_gap = Some(map.next_value()?),
                        "select" => settings.select = map.next_value()?,
                        "device_footer" => settings.device_footer = map.next_value()?,
                        "ambient" => settings.ambient = map.next_value()?,
                        "ambient_colours" => settings.ambient_colours = map.next_value()?,
                        "ambient_ornaments" => settings.ambient_ornaments = map.next_value()?,
                        "activity_bar" => settings.activity_bar = Some(map.next_value()?),
                        "hosts" => settings.hosts = map.next_value()?,
                        _ => {
                            map.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                settings.font = FontSettings::deserialize(toml::Value::Table(font))
                    .map_err(serde::de::Error::custom)?;
                Ok(settings)
            }
        }

        deserializer.deserialize_map(Visitor)
    }
}
