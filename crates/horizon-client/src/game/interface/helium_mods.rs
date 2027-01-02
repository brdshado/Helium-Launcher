//! Helium Command Deck (`Screen::HeliumMods` & Title Screen studio):
//! Floating Top Command Bar + Priority-Ordered Bento Grid + Always-Live Right Inspector,
//! interactive previews, keybind recorder, `Ctrl+K` command search, and portable `HELIUM1:` profiles.
use super::{Game, Screen};
use horizon_client::{
    clipboard::{Clipboard, EditShortcut},
    hud::HudBatch,
    keybinds,
    pvp::{Corner, Opt, Pvp, ViewTime, ViewWeather},
    settings::Settings,
    ui::EditBox,
    ui_theme::{Face, Ui},
};
use horizon_client_render::profiles::{self, HeliumProfile};
use std::path::Path;
use winit::keyboard::KeyCode;

const MAX_PANEL_W: f32 = 920.0;
const MAX_PANEL_H: f32 = 600.0;
const WIDE_BREAKPOINT: f32 = 740.0;
const PAD: f32 = 16.0;
const TOP_BAR_H: f32 = 46.0;
const TABS_H: f32 = 26.0;
const CARD_H: f32 = 44.0;
const CARD_GAP: f32 = 7.0;
const FOOTER_H: f32 = 30.0;

// Obsidian glass + cyan/amber accent palette (distinct from Dawn Client)
const C_SCRIM: u32 = 0xAA_04_07_0D;
const C_PANEL: u32 = 0xF5_0A_0E_17;
const C_SURFACE: u32 = 0xFF_10_16_24;
const C_CARD: u32 = 0xFF_13_1B_2C;
const C_CARD_HOVER: u32 = 0xFF_1B_27_3F;
const C_CARD_ON: u32 = 0xFF_12_2B_40;
const C_CARD_SEL: u32 = 0xFF_17_31_4B;
const C_ACCENT: u32 = 0xFF_38_BD_F8;
const C_AMBER: u32 = 0xFF_F5_9E_0B;
const C_OK: u32 = 0xFF_34_D3_99;
const C_ERR: u32 = 0xFF_F8_71_71;
const C_ON_ACCENT: u32 = 0xFF_05_13_20;
const C_BORDER: u32 = 0x66_38_BD_F8;
const C_BORDER_DIM: u32 = 0x26_E2_E8_F0;
const C_INK: u32 = 0xFF_F1_F5_F9;
const C_MUTED: u32 = 0xFF_94_A3_B8;
const C_OFF_PILL: u32 = 0xFF_1E_29_3B;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::game) enum Tab {
    #[default]
    All,
    Pinned,
    Core,
    Combat,
    Hud,
    Visual,
    System,
}

impl Tab {
    const ALL: [Tab; 7] = [
        Tab::All,
        Tab::Pinned,
        Tab::Core,
        Tab::Combat,
        Tab::Hud,
        Tab::Visual,
        Tab::System,
    ];

    fn label(self) -> &'static str {
        match self {
            Tab::All => "All",
            Tab::Pinned => "Pinned",
            Tab::Core => "Core & Cam",
            Tab::Combat => "Combat",
            Tab::Hud => "HUD",
            Tab::Visual => "World",
            Tab::System => "System",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum InspectorView {
    #[default]
    Module,
    Profiles,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeySlot {
    Freelook,
    Zoom,
    Snaplook,
    HudEditor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::game) enum ModId {
    Freelook,
    OptiZoom,
    BetterHurtCam,
    AttackBar,
    HealthInd,
    DamageInd,
    LegacyPose,
    Crosshair,
    ToggleSprint,
    StaticFov,
    DropPrevention,
    TntTimer,
    LowFire,
    HitColor,
    Hitboxes,
    Fps,
    Ping,
    Keystrokes,
    Cps,
    Armour,
    AppleSkin,
    Coords,
    DirectionHud,
    Effects,
    ShieldStatus,
    Reach,
    Combo,
    HeldItem,
    Speed,
    Clock,
    PlaytimeHud,
    ServerAddr,
    HudBoxes,
    Fullbright,
    ToggleSneak,
    SneakSnap,
    ShieldSize,
    TotemSize,
    ClearWater,
    ClearLava,
    NumericEnchants,
    ItemDespawn,
    NickHider,
    OrbitalHome,
    MergeMenuButtons,
    LegacyRules,
    TimeChanger,
    WeatherChanger,
    CompactChat,
    DynamicLights,
    HideBlockParticles,
    AutoReconnect,
    ChatAnimation,
    ChatIndicator,
    UiSoundReserve,
    WheelCyclesSettings,
    PackBrowser,
    ReloadAnimation,
    TitleBannerMode,
    NoAi,
}

impl ModId {
    fn key(self) -> &'static str {
        match self {
            ModId::Freelook => "freelook",
            ModId::OptiZoom => "optizoom",
            ModId::BetterHurtCam => "hurtcam",
            ModId::AttackBar => "attackbar",
            ModId::HealthInd => "healthind",
            ModId::DamageInd => "damageind",
            ModId::LegacyPose => "legacypose",
            ModId::Crosshair => "crosshair",
            ModId::ToggleSprint => "togglesprint",
            ModId::StaticFov => "staticfov",
            ModId::DropPrevention => "dropprev",
            ModId::TntTimer => "tnttimer",
            ModId::LowFire => "lowfire",
            ModId::HitColor => "hitcolor",
            ModId::Hitboxes => "hitboxes",
            ModId::Fps => "fps",
            ModId::Ping => "ping",
            ModId::Keystrokes => "keystrokes",
            ModId::Cps => "cps",
            ModId::Armour => "armour",
            ModId::AppleSkin => "appleskin",
            ModId::Coords => "coords",
            ModId::DirectionHud => "directionhud",
            ModId::Effects => "effects",
            ModId::ShieldStatus => "shieldstatus",
            ModId::Reach => "reach",
            ModId::Combo => "combo",
            ModId::HeldItem => "helditem",
            ModId::Speed => "speed",
            ModId::Clock => "clock",
            ModId::PlaytimeHud => "playtimehud",
            ModId::ServerAddr => "serveraddr",
            ModId::HudBoxes => "hudboxes",
            ModId::Fullbright => "fullbright",
            ModId::ToggleSneak => "togglesneak",
            ModId::SneakSnap => "sneaksnap",
            ModId::ShieldSize => "shieldsize",
            ModId::TotemSize => "totemsize",
            ModId::ClearWater => "clearwater",
            ModId::ClearLava => "clearlava",
            ModId::NumericEnchants => "numericenchants",
            ModId::ItemDespawn => "itemdespawn",
            ModId::NickHider => "nickhider",
            ModId::OrbitalHome => "orbitalhome",
            ModId::MergeMenuButtons => "mergemenus",
            ModId::LegacyRules => "legacyrules",
            ModId::TimeChanger => "timechanger",
            ModId::WeatherChanger => "weatherchanger",
            ModId::CompactChat => "compactchat",
            ModId::DynamicLights => "dynlights",
            ModId::HideBlockParticles => "noblockpart",
            ModId::AutoReconnect => "autoreconnect",
            ModId::ChatAnimation => "chatanim",
            ModId::ChatIndicator => "chatbar",
            ModId::UiSoundReserve => "soundreserve",
            ModId::WheelCyclesSettings => "wheelcycle",
            ModId::PackBrowser => "packbrowser",
            ModId::ReloadAnimation => "reloadanim",
            ModId::TitleBannerMode => "bannermode",
            ModId::NoAi => "noai",
        }
    }

    fn key_slot(self) -> Option<KeySlot> {
        match self {
            ModId::Freelook => Some(KeySlot::Freelook),
            ModId::OptiZoom => Some(KeySlot::Zoom),
            _ => None,
        }
    }

    fn opt(self) -> Option<Opt> {
        match self {
            ModId::Crosshair => Some(Opt::Crosshair),
            ModId::HitColor => Some(Opt::Hit),
            ModId::Fps => Some(Opt::HudFps),
            ModId::Ping => Some(Opt::HudPing),
            ModId::Coords => Some(Opt::HudCoords),
            ModId::Keystrokes => Some(Opt::HudKeys),
            ModId::Cps => Some(Opt::HudCps),
            ModId::Armour => Some(Opt::HudArmour),
            ModId::Effects => Some(Opt::HudEffects),
            ModId::HeldItem => Some(Opt::HudHeld),
            ModId::Combo => Some(Opt::HudCombo),
            ModId::Reach => Some(Opt::HudReach),
            ModId::Speed => Some(Opt::HudSpeed),
            ModId::Clock => Some(Opt::HudClock),
            ModId::ServerAddr => Some(Opt::HudServer),
            ModId::HudBoxes => Some(Opt::HudBackground),
            ModId::LowFire => Some(Opt::FireLower),
            ModId::ShieldSize => Some(Opt::ShieldSize),
            ModId::TotemSize => Some(Opt::TotemSize),
            ModId::TimeChanger => Some(Opt::ViewTime),
            ModId::WeatherChanger => Some(Opt::ViewWeather),
            _ => None,
        }
    }

    fn corner_opt(self) -> Option<Opt> {
        match self {
            ModId::Fps => Some(Opt::HudFpsCorner),
            ModId::Ping => Some(Opt::HudPingCorner),
            ModId::Coords => Some(Opt::HudCoordsCorner),
            ModId::Keystrokes => Some(Opt::HudKeysCorner),
            ModId::Cps => Some(Opt::HudCpsCorner),
            ModId::Armour => Some(Opt::HudArmourCorner),
            ModId::Effects => Some(Opt::HudEffectsCorner),
            ModId::HeldItem => Some(Opt::HudHeldCorner),
            ModId::Combo => Some(Opt::HudComboCorner),
            ModId::Reach => Some(Opt::HudReachCorner),
            ModId::Speed => Some(Opt::HudSpeedCorner),
            ModId::Clock => Some(Opt::HudClockCorner),
            ModId::ServerAddr => Some(Opt::HudServerCorner),
            _ => None,
        }
    }
}

struct ModEntry {
    id: ModId,
    name: &'static str,
    subtitle: &'static str,
    tab: Tab,
    hero: bool,
}

const fn entry(
    id: ModId,
    name: &'static str,
    subtitle: &'static str,
    tab: Tab,
    hero: bool,
) -> ModEntry {
    ModEntry {
        id,
        name,
        subtitle,
        tab,
        hero,
    }
}

/// Arranged strictly by real gameplay importance (Tier 1 Core Controls -> Combat -> HUD -> World).
const MODS: &[ModEntry] = &[
    entry(
        ModId::Freelook,
        "FreeLook 360",
        "3rd-person orbit without moving aim",
        Tab::Core,
        true,
    ),
    entry(
        ModId::OptiZoom,
        "Scroll Zoom",
        "Hold key + wheel up/down to 20x",
        Tab::Core,
        true,
    ),
    entry(
        ModId::BetterHurtCam,
        "Better Hurt Cam",
        "Reduce or zero damage camera tilt",
        Tab::Core,
        true,
    ),
    entry(
        ModId::AttackBar,
        "Attack Bar",
        "Wide cooldown progress bar under aim",
        Tab::Combat,
        true,
    ),
    entry(
        ModId::HealthInd,
        "Health Indicator",
        "Live HP readout under player/target",
        Tab::Combat,
        false,
    ),
    entry(
        ModId::DamageInd,
        "Damage Indicator",
        "Target HP bar + hit damage delta",
        Tab::Combat,
        false,
    ),
    entry(
        ModId::LegacyPose,
        "1.8 Swing & Block",
        "Classic block-hit and swing feel",
        Tab::Combat,
        false,
    ),
    entry(
        ModId::Crosshair,
        "Custom Crosshair",
        "Custom shape, gap, outline & dot",
        Tab::Combat,
        false,
    ),
    entry(
        ModId::ToggleSprint,
        "Toggle Sprint",
        "Sticky sprint without holding Ctrl",
        Tab::Core,
        false,
    ),
    entry(
        ModId::StaticFov,
        "Static FOV",
        "Lock FOV against sprint & speed",
        Tab::Core,
        false,
    ),
    entry(
        ModId::LowFire,
        "Low Fire",
        "Lower first-person fire clutter",
        Tab::Combat,
        false,
    ),
    entry(
        ModId::HitColor,
        "Hit Color",
        "Custom damage flash tint & alpha",
        Tab::Combat,
        false,
    ),
    entry(
        ModId::Hitboxes,
        "Hitboxes (F3+B)",
        "Entity bounding boxes & eye line",
        Tab::Combat,
        false,
    ),
    entry(
        ModId::DropPrevention,
        "Drop Guard",
        "Double-press Q to drop key gear",
        Tab::Combat,
        false,
    ),
    entry(
        ModId::TntTimer,
        "TNT Timer",
        "Fuse countdown above primed TNT",
        Tab::Combat,
        false,
    ),
    entry(
        ModId::Fps,
        "FPS Counter",
        "Live frames per second readout",
        Tab::Hud,
        false,
    ),
    entry(
        ModId::Ping,
        "Ping Display",
        "Server latency in milliseconds",
        Tab::Hud,
        false,
    ),
    entry(
        ModId::Keystrokes,
        "Keystrokes",
        "WASD, mouse & jump live overlay",
        Tab::Hud,
        false,
    ),
    entry(
        ModId::Cps,
        "CPS Counter",
        "Left & right clicks per second",
        Tab::Hud,
        false,
    ),
    entry(
        ModId::Armour,
        "Armor Status",
        "Equipped durability & % readout",
        Tab::Hud,
        false,
    ),
    entry(
        ModId::AppleSkin,
        "AppleSkin HUD",
        "Saturation bar & food gain preview",
        Tab::Hud,
        false,
    ),
    entry(
        ModId::Coords,
        "Coordinates",
        "Compact XYZ block & facing HUD",
        Tab::Hud,
        false,
    ),
    entry(
        ModId::DirectionHud,
        "Direction HUD",
        "Compass facing badge on HUD",
        Tab::Hud,
        false,
    ),
    entry(
        ModId::Effects,
        "Potion Effects",
        "Timers & levels in compact corner",
        Tab::Hud,
        false,
    ),
    entry(
        ModId::ShieldStatus,
        "Shield Status",
        "Blocking / cooldown / ready status",
        Tab::Hud,
        false,
    ),
    entry(
        ModId::Reach,
        "Reach Display",
        "Last hit distance in blocks",
        Tab::Hud,
        false,
    ),
    entry(
        ModId::Combo,
        "Combo Counter",
        "Unbroken melee hit streak count",
        Tab::Hud,
        false,
    ),
    entry(
        ModId::HeldItem,
        "Held Count",
        "Total matching items / arrows",
        Tab::Hud,
        false,
    ),
    entry(
        ModId::Speed,
        "Speedometer",
        "Ground movement speed in b/s",
        Tab::Hud,
        false,
    ),
    entry(
        ModId::Clock,
        "Clock",
        "System local time on HUD",
        Tab::Hud,
        false,
    ),
    entry(
        ModId::PlaytimeHud,
        "Playtime HUD",
        "Session timer in compact corner",
        Tab::Hud,
        false,
    ),
    entry(
        ModId::ServerAddr,
        "Server IP",
        "Connected server address badge",
        Tab::Hud,
        false,
    ),
    entry(
        ModId::HudBoxes,
        "HUD Boxes",
        "Translucent plate behind widgets",
        Tab::Hud,
        false,
    ),
    entry(
        ModId::Fullbright,
        "Fullbright",
        "Maximum gamma for dark caves",
        Tab::Visual,
        false,
    ),
    entry(
        ModId::ToggleSneak,
        "Toggle Sneak",
        "Toggle crouch cleanly on keybind",
        Tab::Core,
        false,
    ),
    entry(
        ModId::SneakSnap,
        "1.8 Sneak Snap",
        "Instant 1.8 eye-height crouch",
        Tab::Combat,
        false,
    ),
    entry(
        ModId::ShieldSize,
        "Shield Size",
        "Shrink first-person offhand shield",
        Tab::Visual,
        false,
    ),
    entry(
        ModId::TotemSize,
        "Totem Size",
        "Smaller pop-animation overlay",
        Tab::Visual,
        false,
    ),
    entry(
        ModId::ClearWater,
        "Clear Water",
        "Full underwater sight immediately",
        Tab::Visual,
        false,
    ),
    entry(
        ModId::ClearLava,
        "Clear Lava",
        "Clearer lava visibility tweak",
        Tab::Visual,
        false,
    ),
    entry(
        ModId::NumericEnchants,
        "Numeric Enchants",
        "Sharpness 5 instead of Roman V",
        Tab::Visual,
        false,
    ),
    entry(
        ModId::ItemDespawn,
        "Item Despawn",
        "Countdown above dropped items",
        Tab::Visual,
        false,
    ),
    entry(
        ModId::NickHider,
        "Nick Hider",
        "Mask own name as HeliumPlayer",
        Tab::Visual,
        false,
    ),
    entry(
        ModId::OrbitalHome,
        "Orbital Home",
        "Left-dock glass title screen",
        Tab::System,
        false,
    ),
    entry(
        ModId::MergeMenuButtons,
        "Merge Menu Buttons",
        "Put Account & Helium inside menus",
        Tab::System,
        true,
    ),
    entry(
        ModId::DynamicLights,
        "Dynamic Lights",
        "Held & dropped light sources",
        Tab::System,
        false,
    ),
    entry(
        ModId::HideBlockParticles,
        "Hide Break Debris",
        "Suppress block-break particles",
        Tab::System,
        false,
    ),
    entry(
        ModId::AutoReconnect,
        "Auto Reconnect",
        "Retry dropped server links",
        Tab::System,
        false,
    ),
    entry(
        ModId::ChatAnimation,
        "Smooth Chat",
        "Slide and fade incoming chat",
        Tab::System,
        false,
    ),
    entry(
        ModId::ChatIndicator,
        "Chat Bar Accent",
        "Coloured stripe beside messages",
        Tab::System,
        false,
    ),
    entry(
        ModId::UiSoundReserve,
        "Reserve UI Audio",
        "Keep channels free for menu SFX",
        Tab::System,
        false,
    ),
    entry(
        ModId::WheelCyclesSettings,
        "Wheel Cycles Opts",
        "Scroll wheel steps options",
        Tab::System,
        false,
    ),
    entry(
        ModId::PackBrowser,
        "Modrinth Packs",
        "Add button in Resource Packs",
        Tab::System,
        false,
    ),
    entry(
        ModId::ReloadAnimation,
        "Reload Animation",
        "Smooth pack/shader reload veil",
        Tab::System,
        false,
    ),
    entry(
        ModId::TitleBannerMode,
        "3D Banner Style",
        "Classic banner idle tilt/rust",
        Tab::System,
        false,
    ),
    entry(
        ModId::NoAi,
        "Disable AI Control",
        "Block external agent control",
        Tab::System,
        false,
    ),
    entry(
        ModId::LegacyRules,
        "1.8 Combat Rules",
        "Host worlds use 1.8 melee rules",
        Tab::Combat,
        false,
    ),
    entry(
        ModId::TimeChanger,
        "Time Changer",
        "Client-side Morning/Noon/Night",
        Tab::Visual,
        false,
    ),
    entry(
        ModId::WeatherChanger,
        "Weather Changer",
        "Client-side Clear/Rain/Storm",
        Tab::Visual,
        false,
    ),
    entry(
        ModId::CompactChat,
        "Compact Chat",
        "Stack repeated chat lines cleanly",
        Tab::Visual,
        false,
    ),
];

#[derive(Clone, Copy)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Rect {
    fn contains(self, (cx, cy): (f32, f32)) -> bool {
        cx >= self.x && cx < self.x + self.w && cy >= self.y && cy < self.y + self.h
    }
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}

fn fill_r(ui: &mut Ui<'_>, r: Rect, rad: f32, col: u32) {
    ui.rounded(r.x, r.y, r.w, r.h, rad, col);
}

fn border_r(ui: &mut Ui<'_>, r: Rect, rad: f32, col: u32) {
    ui.border(r.x, r.y, r.w, r.h, rad, col);
}

pub(in crate::game) struct HeliumDeckState {
    pub(super) tab: Tab,
    selected: ModId,
    inspector: InspectorView,
    narrow_detail: bool,
    search: EditBox,
    profile_input: EditBox,
    capturing_key: Option<KeySlot>,
    scroll: f32,
    profile_names: Vec<String>,
    status: Option<(bool, String)>,
}

impl Default for HeliumDeckState {
    fn default() -> Self {
        let mut search = EditBox::new(0.0, 0.0, 200.0, 24.0);
        search.edit.max_length = 48;
        let mut profile_input = EditBox::new(0.0, 0.0, 200.0, 24.0);
        profile_input.edit.max_length = 4096;
        Self {
            tab: Tab::All,
            selected: ModId::Freelook,
            inspector: InspectorView::Module,
            narrow_detail: false,
            search,
            profile_input,
            capturing_key: None,
            scroll: 0.0,
            profile_names: vec![profiles::DEFAULT_PROFILE.to_owned()],
            status: None,
        }
    }
}

impl HeliumDeckState {
    pub(in crate::game) fn on_open(&mut self, game_dir: &Path) {
        self.capturing_key = None;
        self.narrow_detail = false;
        self.status = None;
        self.profile_names = profiles::list_profiles(game_dir);
    }
}

pub(in crate::game) enum DeckEvent {
    None,
    Close,
    OpenHudEditor,
    OpenPage(horizon_client::options_ui::Page),
    PlayClick,
}

pub(in crate::game) struct DeckKey<'a> {
    pub key: KeyCode,
    pub text: Option<&'a str>,
    pub ctrl: bool,
    pub shift: bool,
    pub shortcut: Option<EditShortcut>,
}

pub(in crate::game) struct HeliumDeckHost<'a> {
    pub settings: &'a mut Settings,
    pub atlas: &'a horizon_client::hud::HudAtlas,
    pub clipboard: &'a mut dyn Clipboard,
    pub game_dir: &'a Path,
    pub in_world: bool,
    pub hitboxes_on: bool,
    pub toggle_hitboxes: Option<&'a mut dyn FnMut()>,
    pub fullbright_on: bool,
    pub toggle_fullbright: Option<&'a mut dyn FnMut()>,
    pub on_pvp_reset: Option<&'a mut dyn FnMut()>,
    pub on_freelook_disabled: Option<&'a mut dyn FnMut()>,
    pub on_damage_ind_disabled: Option<&'a mut dyn FnMut()>,
}

#[derive(Clone, Copy)]
struct CardSlot {
    entry: &'static ModEntry,
    card: Rect,
    pin: Rect,
    toggle: Rect,
}

struct DeckGeo {
    px: f32,
    py: f32,
    pw: f32,
    ph: f32,
    wide: bool,
    profile_pill: Rect,
    search_box: Rect,
    edit_hud: Rect,
    close: Rect,
    reset: Rect,
    tabs: [(Tab, Rect); 7],
    list_area: Rect,
    cards: Vec<CardSlot>,
    max_scroll: f32,
    insp_area: Rect,
    narrow_back: Option<Rect>,
    insp_toggle: Rect,
    insp_key: Option<Rect>,
    insp_alt_key: Option<Rect>,
    insp_controls: Vec<(InspAction, Rect)>,
    profile_rows: Vec<(String, Rect)>,
    profile_input: Rect,
    prof_save: Rect,
    prof_copy: Rect,
    prof_import: Rect,
    prof_delete: Rect,
}

#[derive(Clone, Copy)]
enum InspAction {
    FreelookMode,
    ZoomReset,
    HurtSet(u8),
    ToggleSecondary,
    CycleOpt(Opt, bool),
    CycleCorner(Opt),
    CycleCustomCorner(ModId),
    OpenPage(horizon_client::options_ui::Page, &'static str),
    BackToModule,
}

fn next_corner(c: Corner) -> Corner {
    let i = Corner::ALL.iter().position(|&x| x == c).unwrap_or(0);
    Corner::ALL[(i + 1) % Corner::ALL.len()]
}

fn filtered_indices(pvp: &Pvp, tab: Tab, query: &str) -> Vec<usize> {
    let q = query.trim().to_ascii_lowercase();
    let mut out = Vec::with_capacity(MODS.len());
    for (idx, item) in MODS.iter().enumerate() {
        let pinned = pvp.pinned.iter().any(|p| p == item.id.key());
        if tab == Tab::Pinned && !pinned {
            continue;
        }
        if !matches!(tab, Tab::All | Tab::Pinned) && item.tab != tab {
            continue;
        }
        if !q.is_empty() {
            if let Some(k) = q.strip_prefix("key:") {
                let bound = bound_key_label(pvp, item.id).to_ascii_lowercase();
                if bound.is_empty() || !bound.contains(k.trim()) {
                    continue;
                }
            } else {
                let bound = bound_key_label(pvp, item.id).to_ascii_lowercase();
                let matches_name = item.name.to_ascii_lowercase().contains(&q)
                    || item.subtitle.to_ascii_lowercase().contains(&q)
                    || (!bound.is_empty() && bound.contains(&q));
                if !matches_name {
                    continue;
                }
            }
        }
        out.push(idx);
    }
    out
}

fn bound_key_label(pvp: &Pvp, id: ModId) -> String {
    match id {
        ModId::Freelook => short_key_label(&pvp.freelook_key),
        ModId::OptiZoom => short_key_label(&pvp.zoom_key),
        _ => String::new(),
    }
}

fn short_key_label(raw: &str) -> String {
    if raw == "key.keyboard.unknown" || raw.is_empty() {
        return String::new();
    }
    let text = keybinds::display_name(raw).plain();
    if text.len() > 8 {
        raw.strip_prefix("key.keyboard.").unwrap_or(raw).to_owned()
    } else {
        text
    }
}

fn mod_status(
    settings: &Settings,
    zoom_off: bool,
    hitboxes_on: bool,
    fullbright_on: bool,
    id: ModId,
) -> (bool, &'static str) {
    let pvp = &settings.extras.pvp;
    let on_off = |on: bool| (on, if on { "ON" } else { "OFF" });
    match id {
        ModId::Freelook => on_off(pvp.freelook),
        ModId::OptiZoom => on_off(!zoom_off),
        ModId::BetterHurtCam => {
            if pvp.tweaks.hurt_cam_shake == 0 {
                (true, "0% SHAKE")
            } else if pvp.tweaks.hurt_cam_shake < 100 {
                (true, "REDUCED")
            } else {
                (false, "OFF")
            }
        }
        ModId::AttackBar => on_off(pvp.tweaks.attack_indicator_bar),
        ModId::HealthInd => on_off(pvp.tweaks.health_indicator),
        ModId::DamageInd => on_off(pvp.tweaks.damage_indicator),
        ModId::Fps => on_off(pvp.hud.fps),
        ModId::Ping => on_off(pvp.hud.ping),
        ModId::Coords => on_off(pvp.hud.coords),
        ModId::DirectionHud => on_off(pvp.hud.direction),
        ModId::Keystrokes => on_off(pvp.hud.keys),
        ModId::Cps => on_off(pvp.hud.cps),
        ModId::Armour => on_off(pvp.hud.armour),
        ModId::Effects => on_off(pvp.hud.effects),
        ModId::HeldItem => on_off(pvp.hud.held),
        ModId::Combo => on_off(pvp.hud.combo),
        ModId::Reach => on_off(pvp.hud.reach),
        ModId::Speed => on_off(pvp.hud.speed),
        ModId::Clock => on_off(pvp.hud.clock),
        ModId::PlaytimeHud => on_off(pvp.hud.playtime),
        ModId::ServerAddr => on_off(pvp.hud.server),
        ModId::HudBoxes => on_off(pvp.hud.background),
        ModId::AppleSkin => on_off(pvp.hud.apple_skin),
        ModId::ShieldStatus => on_off(pvp.hud.shield),
        ModId::ToggleSprint => on_off(settings.toggle_sprint),
        ModId::StaticFov => on_off(pvp.tweaks.static_fov),
        ModId::ToggleSneak => on_off(settings.toggle_crouch),
        ModId::LegacyPose => on_off(pvp.combat.legacy),
        ModId::LegacyRules => on_off(pvp.combat.rules),
        ModId::Crosshair => on_off(pvp.crosshair.custom),
        ModId::HitColor => on_off(pvp.hit.custom),
        ModId::Hitboxes => on_off(hitboxes_on),
        ModId::DropPrevention => on_off(pvp.tweaks.drop_prevention),
        ModId::TntTimer => on_off(pvp.tweaks.tnt_timer),
        ModId::SneakSnap => on_off(pvp.tweaks.sneak_snap),
        ModId::Fullbright => on_off(fullbright_on),
        ModId::ClearWater => on_off(pvp.tweaks.clear_water),
        ModId::ClearLava => on_off(pvp.tweaks.clear_lava),
        ModId::LowFire => on_off(pvp.tweaks.fire_lower > 0),
        ModId::ShieldSize => on_off(pvp.tweaks.shield_size < 100),
        ModId::TotemSize => on_off(pvp.tweaks.totem_size < 100),
        ModId::NumericEnchants => on_off(pvp.tweaks.numeric_enchants),
        ModId::ItemDespawn => on_off(pvp.tweaks.item_despawn),
        ModId::NickHider => on_off(pvp.tweaks.nick_hider),
        ModId::OrbitalHome => on_off(pvp.tweaks.orbital_home),
        ModId::MergeMenuButtons => on_off(pvp.tweaks.merge_menu_buttons),
        ModId::DynamicLights => on_off(settings.extras.dynamic_lights),
        ModId::HideBlockParticles => on_off(settings.extras.hide_block_particles),
        ModId::AutoReconnect => on_off(settings.extras.auto_reconnect),
        ModId::ChatAnimation => on_off(settings.extras.chat_animation),
        ModId::ChatIndicator => on_off(settings.extras.chat_indicator),
        ModId::UiSoundReserve => on_off(settings.extras.ui_sound_reserve),
        ModId::WheelCyclesSettings => on_off(settings.extras.wheel_cycles_settings),
        ModId::PackBrowser => on_off(settings.extras.pack_browser),
        ModId::ReloadAnimation => on_off(settings.extras.reload_animation),
        ModId::TitleBannerMode => (
            settings.extras.title_banner_mode.active(),
            match settings.extras.title_banner_mode {
                horizon_client_render::extras::TitleBannerMode::Off => "OFF",
                horizon_client_render::extras::TitleBannerMode::Tilt => "TILT",
                horizon_client_render::extras::TitleBannerMode::Rust => "RUST",
                horizon_client_render::extras::TitleBannerMode::Both => "BOTH",
            },
        ),
        ModId::NoAi => on_off(settings.extras.no_ai),
        ModId::TimeChanger => (pvp.tweaks.time.is_some(), time_label(pvp.tweaks.time)),
        ModId::WeatherChanger => (
            pvp.tweaks.weather.is_some(),
            weather_label(pvp.tweaks.weather),
        ),
        ModId::CompactChat => on_off(pvp.chat.compact),
    }
}

fn deck_geometry(
    w: f32,
    h: f32,
    state: &HeliumDeckState,
    pvp: &Pvp,
) -> DeckGeo {
    let pw = MAX_PANEL_W.min(w - 28.0).max(320.0);
    let ph = MAX_PANEL_H.min(h - 28.0).max(260.0);
    let px = ((w - pw) * 0.5).floor();
    let py = ((h - ph) * 0.5).floor();
    let wide = pw >= WIDE_BREAKPOINT;

    let close = rect(px + pw - PAD - 26.0, py + 11.0, 26.0, 24.0);
    let edit_hud = rect(close.x - 6.0 - 82.0, py + 11.0, 82.0, 24.0);
    let prof_w = if wide { 142.0 } else { 112.0 };
    let profile_pill = rect(px + PAD + 94.0, py + 11.0, prof_w, 24.0);
    let search_x = profile_pill.x + profile_pill.w + 8.0;
    let search_w = (edit_hud.x - 8.0 - search_x).max(80.0);
    let search_box = rect(search_x, py + 11.0, search_w, 24.0);
    let reset = rect(px + pw - PAD - 78.0, py + ph - FOOTER_H + 3.0, 78.0, 22.0);

    let body_top = py + TOP_BAR_H + 6.0;
    let body_h = (py + ph - FOOTER_H - 6.0 - body_top).max(140.0);
    let left_w = if wide {
        ((pw - PAD * 2.0 - 12.0) * 0.58).floor()
    } else {
        pw - PAD * 2.0
    };
    let left_x = px + PAD;

    let mut tx = left_x;
    let tab_widths = [38.0, 52.0, 74.0, 54.0, 40.0, 48.0, 56.0];
    let tabs = std::array::from_fn(|i| {
        let tw = tab_widths[i];
        let r = rect(tx, body_top, tw, TABS_H);
        tx += tw + 4.0;
        (Tab::ALL[i], r)
    });

    let list_top = body_top + TABS_H + 8.0;
    let list_area = rect(left_x, list_top, left_w, (body_top + body_h - list_top).max(80.0));
    let cols = if left_w >= 430.0 { 2 } else { 1 };
    let card_w = ((left_w - (cols as f32 - 1.0) * CARD_GAP) / cols as f32).floor();

    let indices = filtered_indices(pvp, state.tab, &state.search.value);
    let rows = indices.len().div_ceil(cols);
    let content_h = rows as f32 * (CARD_H + CARD_GAP);
    let max_scroll = (content_h - list_area.h).max(0.0);
    let scroll = state.scroll.clamp(0.0, max_scroll);

    let mut cards = Vec::with_capacity(indices.len());
    for (pos, &idx) in indices.iter().enumerate() {
        let col = pos % cols;
        let row = pos / cols;
        let cx = list_area.x + col as f32 * (card_w + CARD_GAP);
        let cy = list_area.y + row as f32 * (CARD_H + CARD_GAP) - scroll;
        if cy + CARD_H < list_area.y || cy > list_area.y + list_area.h {
            continue;
        }
        let card = rect(cx, cy, card_w, CARD_H);
        let toggle = rect(cx + card_w - 42.0, cy + 13.0, 34.0, 18.0);
        let pin = rect(toggle.x - 22.0, cy + 12.0, 20.0, 20.0);
        cards.push(CardSlot {
            entry: &MODS[idx],
            card,
            pin,
            toggle,
        });
    }

    let insp_area = if wide {
        rect(
            left_x + left_w + 12.0,
            body_top,
            px + pw - PAD - (left_x + left_w + 12.0),
            body_h,
        )
    } else {
        rect(left_x, body_top, left_w, body_h)
    };

    let narrow_back = (!wide && state.narrow_detail).then_some(rect(
        insp_area.x + 10.0,
        insp_area.y + 10.0,
        62.0,
        22.0,
    ));
    let header_off = if narrow_back.is_some() { 68.0 } else { 0.0 };
    let insp_toggle = rect(insp_area.x + insp_area.w - 76.0, insp_area.y + 10.0, 66.0, 24.0);
    let _ = header_off;

    let ctrl_y = insp_area.y + 150.0;
    let cw = insp_area.w - 20.0;
    let cx = insp_area.x + 10.0;

    let insp_key = state
        .selected
        .key_slot()
        .map(|_| rect(cx, ctrl_y, cw, 26.0));
    let insp_alt_key = (state.selected == ModId::Freelook)
        .then_some(rect(cx, ctrl_y + 32.0, cw, 26.0));

    let mut insp_controls = Vec::new();
    let mut oy = ctrl_y
        + if insp_alt_key.is_some() {
            64.0
        } else if insp_key.is_some() {
            32.0
        } else {
            0.0
        };

    let half = ((cw - 6.0) * 0.5).floor();
    let mut push_opt = |opt, rx, rw, ry| {
        insp_controls.push((InspAction::CycleOpt(opt, false), rect(rx, ry, rw, 24.0)));
    };
    match state.selected {
        ModId::Freelook => {
            insp_controls.push((InspAction::FreelookMode, rect(cx, oy, cw, 24.0)));
        }
        ModId::OptiZoom => {
            insp_controls.push((InspAction::ZoomReset, rect(cx, oy, cw, 24.0)));
        }
        ModId::BetterHurtCam => {
            let bw = ((cw - 16.0) / 5.0).floor();
            for (i, pct) in [0u8, 25, 50, 75, 100].into_iter().enumerate() {
                insp_controls.push((
                    InspAction::HurtSet(pct),
                    rect(cx + i as f32 * (bw + 4.0), oy, bw, 24.0),
                ));
            }
        }
        ModId::MergeMenuButtons
        | ModId::OrbitalHome
        | ModId::DynamicLights
        | ModId::HideBlockParticles
        | ModId::AutoReconnect
        | ModId::ChatAnimation
        | ModId::ChatIndicator
        | ModId::UiSoundReserve
        | ModId::WheelCyclesSettings
        | ModId::PackBrowser
        | ModId::ReloadAnimation
        | ModId::TitleBannerMode
        | ModId::NoAi => {
            use horizon_client::options_ui::Page;
            let row1_y = oy;
            let row2_y = oy + 30.0;
            insp_controls.push((
                InspAction::OpenPage(Page::SplitSetup, "Splitscreen..."),
                rect(cx, row1_y, half, 24.0),
            ));
            insp_controls.push((
                InspAction::OpenPage(Page::ModBrowser, "Browse Mods..."),
                rect(cx + half + 6.0, row1_y, half, 24.0),
            ));
            insp_controls.push((
                InspAction::OpenPage(Page::Agent, "AI Agent..."),
                rect(cx, row2_y, half, 24.0),
            ));
            insp_controls.push((
                InspAction::OpenPage(Page::Graphics, "Video Settings..."),
                rect(cx + half + 6.0, row2_y, half, 24.0),
            ));
        }
        ModId::LowFire => push_opt(Opt::FireLower, cx, cw, oy),
        ModId::ShieldSize => push_opt(Opt::ShieldSize, cx, cw, oy),
        ModId::TotemSize => push_opt(Opt::TotemSize, cx, cw, oy),
        ModId::Crosshair => {
            let pairs = [
                (Opt::CrosshairShape, Opt::CrosshairColour),
                (Opt::CrosshairGap, Opt::CrosshairSize),
                (Opt::CrosshairDot, Opt::CrosshairOutline),
            ];
            for (a, b) in pairs {
                push_opt(a, cx, half, oy);
                push_opt(b, cx + half + 6.0, half, oy);
                oy += 30.0;
            }
        }
        ModId::HitColor => {
            push_opt(Opt::HitColour, cx, half, oy);
            push_opt(Opt::HitOpacity, cx + half + 6.0, half, oy);
        }
        ModId::Hitboxes => {
            push_opt(Opt::HitboxEyeLine, cx, half, oy);
            push_opt(Opt::HitboxLookLine, cx + half + 6.0, half, oy);
        }
        ModId::LegacyPose => {
            push_opt(Opt::CombatIndicator, cx, cw, oy);
            push_opt(Opt::LegacyCrouchPose, cx, cw, oy + 30.0);
        }
        ModId::Armour => {
            insp_controls.push((
                InspAction::CycleCorner(Opt::HudArmourCorner),
                rect(cx, oy, cw, 24.0),
            ));
            insp_controls.push((InspAction::ToggleSecondary, rect(cx, oy + 30.0, cw, 24.0)));
        }
        ModId::HudBoxes => {
            push_opt(Opt::HudOpacity, cx, cw, oy);
            push_opt(Opt::HudTextColour, cx, cw, oy + 30.0);
        }
        ModId::DirectionHud | ModId::PlaytimeHud => {
            insp_controls.push((
                InspAction::CycleCustomCorner(state.selected),
                rect(cx, oy, cw, 24.0),
            ));
        }
        id => {
            if let Some(corner_opt) = id.corner_opt() {
                insp_controls.push((InspAction::CycleCorner(corner_opt), rect(cx, oy, cw, 24.0)));
            }
        }
    }

    // Profiles view inside Inspector
    let mut profile_rows = Vec::new();
    let ptop = insp_area.y + 44.0;
    for (i, name) in state.profile_names.iter().take(5).enumerate() {
        profile_rows.push((name.clone(), rect(cx, ptop + i as f32 * 28.0, cw, 24.0)));
    }
    let pinp_y = insp_area.y + insp_area.h - 104.0;
    let profile_input = rect(cx, pinp_y, cw, 24.0);
    let half = ((cw - 6.0) * 0.5).floor();
    let prof_save = rect(cx, pinp_y + 30.0, half, 24.0);
    let prof_copy = rect(cx + half + 6.0, pinp_y + 30.0, half, 24.0);
    let prof_import = rect(cx, pinp_y + 60.0, half, 24.0);
    let prof_delete = rect(cx + half + 6.0, pinp_y + 60.0, half, 24.0);
    if state.inspector == InspectorView::Profiles {
        insp_controls.push((
            InspAction::BackToModule,
            rect(insp_area.x + insp_area.w - 66.0, insp_area.y + 10.0, 56.0, 22.0),
        ));
    }

    DeckGeo {
        px,
        py,
        pw,
        ph,
        wide,
        profile_pill,
        search_box,
        edit_hud,
        close,
        reset,
        tabs,
        list_area,
        cards,
        max_scroll,
        insp_area,
        narrow_back,
        insp_toggle,
        insp_key,
        insp_alt_key,
        insp_controls,
        profile_rows,
        profile_input,
        prof_save,
        prof_copy,
        prof_import,
        prof_delete,
    }
}

fn time_label(t: Option<ViewTime>) -> &'static str {
    match t {
        None => "WORLD",
        Some(ViewTime::Morning) => "MORNING",
        Some(ViewTime::Noon) => "NOON",
        Some(ViewTime::Sunset) => "SUNSET",
        Some(ViewTime::Midnight) => "NIGHT",
    }
}

fn next_view_time(t: Option<ViewTime>) -> Option<ViewTime> {
    match t {
        None => Some(ViewTime::Morning),
        Some(ViewTime::Morning) => Some(ViewTime::Noon),
        Some(ViewTime::Noon) => Some(ViewTime::Sunset),
        Some(ViewTime::Sunset) => Some(ViewTime::Midnight),
        Some(ViewTime::Midnight) => None,
    }
}

fn weather_label(w: Option<ViewWeather>) -> &'static str {
    match w {
        None => "WORLD",
        Some(ViewWeather::Clear) => "CLEAR",
        Some(ViewWeather::Rain) => "RAIN",
        Some(ViewWeather::Thunder) => "STORM",
    }
}

fn next_view_weather(w: Option<ViewWeather>) -> Option<ViewWeather> {
    match w {
        None => Some(ViewWeather::Clear),
        Some(ViewWeather::Clear) => Some(ViewWeather::Rain),
        Some(ViewWeather::Rain) => Some(ViewWeather::Thunder),
        Some(ViewWeather::Thunder) => None,
    }
}

impl HeliumDeckState {
    pub(in crate::game) fn draw(
        &self,
        host: &HeliumDeckHost<'_>,
        zoom_off: bool,
        batch: &mut HudBatch,
        cursor: (f32, f32),
    ) {
        let mut ui = Ui::new(host.atlas, batch, cursor);
        let pvp = &host.settings.extras.pvp;
        let g = deck_geometry(ui.w, ui.h, self, pvp);

        ui.rounded(0.0, 0.0, ui.w, ui.h, 0.0, C_SCRIM);
        ui.rounded(g.px, g.py, g.pw, g.ph, 12.0, C_PANEL);
        ui.border(g.px, g.py, g.pw, g.ph, 12.0, C_BORDER);

        // Top Command Bar (NO Player Name!)
        ui.rounded(g.px + PAD, g.py + 10.0, 26.0, 26.0, 7.0, C_ACCENT);
        ui.text_centered(
            Face::SemiBold,
            12.0,
            g.px + PAD + 13.0,
            g.py + 15.0,
            C_ON_ACCENT,
            "He",
        );
        ui.text(Face::SemiBold, 15.0, g.px + PAD + 34.0, g.py + 13.0, C_INK, "HELIUM");

        let prof_bg = if self.inspector == InspectorView::Profiles
            || g.profile_pill.contains(ui.cursor)
        {
            C_CARD_SEL
        } else {
            C_SURFACE
        };
        fill_r(&mut ui, g.profile_pill, 6.0, prof_bg);
        border_r(&mut ui, g.profile_pill, 6.0, C_BORDER_DIM);
        let prof_label = format!("Profile: {}", pvp.active_profile);
        let pp = g.profile_pill;
        ui.text(Face::Medium, 10.5, pp.x + 8.0, pp.y + 5.5, C_INK, &prof_label);

        // Command Search Pill
        ui.rounded(g.search_box.x, g.search_box.y, g.search_box.w, g.search_box.h, 6.0, C_SURFACE);
        ui.border(
            g.search_box.x,
            g.search_box.y,
            g.search_box.w,
            g.search_box.h,
            6.0,
            if self.search.focused { C_ACCENT } else { C_BORDER_DIM },
        );
        if self.search.value.is_empty() && !self.search.focused {
            ui.text(
                Face::Regular,
                10.5,
                g.search_box.x + 8.0,
                g.search_box.y + 5.5,
                C_MUTED,
                "Search features or key:z (Ctrl+K)",
            );
        } else {
            let txt = if self.search.focused {
                format!("{}_", self.search.value)
            } else {
                self.search.value.clone()
            };
            ui.text(Face::Mono, 10.5, g.search_box.x + 8.0, g.search_box.y + 5.5, C_INK, &txt);
        }

        // Top-right HUD Studio + Close buttons
        let hud_bg = if g.edit_hud.contains(ui.cursor) { C_CARD_HOVER } else { C_OFF_PILL };
        ui.rounded(g.edit_hud.x, g.edit_hud.y, g.edit_hud.w, g.edit_hud.h, 6.0, hud_bg);
        ui.text_centered(
            Face::Medium,
            10.5,
            g.edit_hud.x + g.edit_hud.w * 0.5,
            g.edit_hud.y + 5.5,
            if host.in_world { C_INK } else { C_MUTED },
            "Edit HUD",
        );

        let close_bg = if g.close.contains(ui.cursor) { C_CARD_HOVER } else { C_OFF_PILL };
        ui.rounded(g.close.x, g.close.y, g.close.w, g.close.h, 6.0, close_bg);
        ui.text_centered(
            Face::SemiBold,
            11.0,
            g.close.x + g.close.w * 0.5,
            g.close.y + 5.0,
            C_INK,
            "X",
        );

        let show_list = g.wide || !self.narrow_detail;
        let show_insp = g.wide || self.narrow_detail;

        if show_list {
            for (t, r) in g.tabs {
                let active = t == self.tab;
                let bg = if active {
                    C_ACCENT
                } else if r.contains(ui.cursor) {
                    C_CARD_HOVER
                } else {
                    C_SURFACE
                };
                let fg = if active { C_ON_ACCENT } else { C_INK };
                ui.rounded(r.x, r.y, r.w, r.h, 6.0, bg);
                ui.text_centered(Face::Medium, 10.0, r.x + r.w * 0.5, r.y + 6.5, fg, t.label());
            }

            if g.cards.is_empty() {
                ui.text_centered(
                    Face::Regular,
                    11.0,
                    g.list_area.x + g.list_area.w * 0.5,
                    g.list_area.y + 42.0,
                    C_MUTED,
                    "No matching Helium settings",
                );
            }

            for slot in &g.cards {
                let (on, _) = mod_status(
                    host.settings,
                    zoom_off,
                    host.hitboxes_on,
                    host.fullbright_on,
                    slot.entry.id,
                );
                let sel = slot.entry.id == self.selected && self.inspector == InspectorView::Module;
                let hov = slot.card.contains(ui.cursor);
                let bg = if sel {
                    C_CARD_SEL
                } else if hov {
                    C_CARD_HOVER
                } else if on {
                    C_CARD_ON
                } else {
                    C_CARD
                };
                ui.rounded(slot.card.x, slot.card.y, slot.card.w, slot.card.h, 8.0, bg);
                let bcol = if sel {
                    C_ACCENT
                } else if on || slot.entry.hero {
                    C_BORDER
                } else {
                    C_BORDER_DIM
                };
                ui.border(slot.card.x, slot.card.y, slot.card.w, slot.card.h, 8.0, bcol);

                let c = slot.card;
                ui.text(Face::Medium, 11.0, c.x + 9.0, c.y + 6.0, C_INK, slot.entry.name);
                ui.text(Face::Regular, 9.0, c.x + 9.0, c.y + 23.0, C_MUTED, slot.entry.subtitle);

                let pinned = pvp.pinned.iter().any(|p| p == slot.entry.id.key());
                ui.text_centered(
                    Face::SemiBold,
                    11.0,
                    slot.pin.x + slot.pin.w * 0.5,
                    slot.pin.y + 3.0,
                    if pinned { C_AMBER } else { C_MUTED },
                    if pinned { "★" } else { "☆" },
                );

                // Compact toggle pill
                fill_r(&mut ui, slot.toggle, 9.0, if on { C_ACCENT } else { C_OFF_PILL });
                let knob_x = if on {
                    slot.toggle.x + slot.toggle.w - 15.0
                } else {
                    slot.toggle.x + 3.0
                };
                let kcol = if on { C_ON_ACCENT } else { C_INK };
                ui.rounded(knob_x, slot.toggle.y + 3.0, 12.0, 12.0, 6.0, kcol);
            }
        }

        if show_insp {
            let ia = g.insp_area;
            ui.rounded(ia.x, ia.y, ia.w, ia.h, 10.0, C_SURFACE);
            ui.border(ia.x, ia.y, ia.w, ia.h, 10.0, C_BORDER_DIM);

            match self.inspector {
                InspectorView::Module => self.draw_module_inspector(&mut ui, &g, host, zoom_off),
                InspectorView::Profiles => self.draw_profile_inspector(&mut ui, &g, pvp),
            }
        }

        // Footer bar
        let foot_text = if let Some((ok, msg)) = &self.status {
            let _ = ok;
            msg.as_str()
        } else {
            "Right-Shift / Esc close  •  Hold Z FreeLook  •  Hold C + Wheel Zoom"
        };
        let foot_col = match &self.status {
            Some((true, _)) => C_OK,
            Some((false, _)) => C_ERR,
            None => C_MUTED,
        };
        ui.text(Face::Regular, 10.0, g.px + PAD, g.py + g.ph - FOOTER_H + 8.0, foot_col, foot_text);

        let rbg = if g.reset.contains(ui.cursor) { C_CARD_HOVER } else { C_OFF_PILL };
        ui.rounded(g.reset.x, g.reset.y, g.reset.w, g.reset.h, 6.0, rbg);
        ui.text_centered(
            Face::Medium,
            10.5,
            g.reset.x + g.reset.w * 0.5,
            g.reset.y + 4.5,
            C_INK,
            "Reset All",
        );

        ui.finish();
    }

    fn draw_module_inspector(
        &self,
        ui: &mut Ui<'_>,
        g: &DeckGeo,
        host: &HeliumDeckHost<'_>,
        zoom_off: bool,
    ) {
        let pvp = &host.settings.extras.pvp;
        let ia = g.insp_area;
        let entry = MODS.iter().find(|m| m.id == self.selected).unwrap_or(&MODS[0]);
        let (on, badge) = mod_status(
            host.settings,
            zoom_off,
            host.hitboxes_on,
            host.fullbright_on,
            entry.id,
        );

        let mut hx = ia.x + 12.0;
        if let Some(back) = g.narrow_back {
            fill_r(ui, back, 5.0, C_OFF_PILL);
            ui.text_centered(
                Face::Medium,
                10.0,
                back.x + back.w * 0.5,
                back.y + 4.5,
                C_INK,
                "< Back",
            );
            hx += 68.0;
        }
        ui.text(Face::SemiBold, 14.0, hx, ia.y + 11.0, C_INK, entry.name);
        ui.text(Face::Regular, 10.0, ia.x + 12.0, ia.y + 32.0, C_MUTED, entry.subtitle);

        ui.rounded(
            g.insp_toggle.x,
            g.insp_toggle.y,
            g.insp_toggle.w,
            g.insp_toggle.h,
            6.0,
            if on { C_ACCENT } else { C_OFF_PILL },
        );
        ui.text_centered(
            Face::SemiBold,
            10.5,
            g.insp_toggle.x + g.insp_toggle.w * 0.5,
            g.insp_toggle.y + 5.5,
            if on { C_ON_ACCENT } else { C_INK },
            badge,
        );

        // Live visual preview card inside Inspector
        let pv = rect(ia.x + 10.0, ia.y + 52.0, ia.w - 20.0, 86.0);
        ui.rounded(pv.x, pv.y, pv.w, pv.h, 8.0, C_PANEL);
        ui.border(pv.x, pv.y, pv.w, pv.h, 8.0, C_BORDER_DIM);
        self.draw_live_preview(ui, pv, pvp, entry.id, on);

        // Hotkey buttons
        if let Some(kr) = g.insp_key {
            let slot = entry.id.key_slot().unwrap_or(KeySlot::Freelook);
            let raw = match slot {
                KeySlot::Freelook => &pvp.freelook_key,
                KeySlot::Zoom => &pvp.zoom_key,
                KeySlot::Snaplook => &pvp.snaplook_key,
                KeySlot::HudEditor => &pvp.editor_key,
            };
            let waiting = self.capturing_key == Some(slot);
            ui.rounded(kr.x, kr.y, kr.w, kr.h, 6.0, if waiting { C_CARD_SEL } else { C_CARD });
            ui.border(kr.x, kr.y, kr.w, kr.h, 6.0, if waiting { C_ACCENT } else { C_BORDER_DIM });
            let ktxt = if waiting {
                "Press any key (Esc clears)...".to_owned()
            } else {
                let lbl = short_key_label(raw);
                let shown = if lbl.is_empty() { "Unbound" } else { &lbl };
                format!("Hotkey: {shown}")
            };
            ui.text(Face::Mono, 10.5, kr.x + 10.0, kr.y + 6.5, C_INK, &ktxt);
        }
        if let Some(ar) = g.insp_alt_key {
            let waiting = self.capturing_key == Some(KeySlot::Snaplook);
            ui.rounded(ar.x, ar.y, ar.w, ar.h, 6.0, if waiting { C_CARD_SEL } else { C_CARD });
            ui.border(ar.x, ar.y, ar.w, ar.h, 6.0, if waiting { C_ACCENT } else { C_BORDER_DIM });
            let ktxt = if waiting {
                "Press Snaplook key (Esc clears)...".to_owned()
            } else {
                let lbl = short_key_label(&pvp.snaplook_key);
                let shown = if lbl.is_empty() { "Unbound" } else { &lbl };
                format!("Snaplook Peek Key: {shown}")
            };
            ui.text(Face::Mono, 10.0, ar.x + 10.0, ar.y + 6.5, C_INK, &ktxt);
        }

        // Keybind conflict notice
        let conflict = pvp.freelook_key != "key.keyboard.unknown"
            && (pvp.freelook_key == pvp.zoom_key || pvp.freelook_key == pvp.snaplook_key);
        if conflict && matches!(entry.id, ModId::Freelook | ModId::OptiZoom) {
            ui.text(
                Face::Regular,
                9.5,
                ia.x + 12.0,
                ia.y + ia.h - 22.0,
                C_AMBER,
                "Warning: two Helium camera bindings use the same key.",
            );
        }

        for &(act, r) in &g.insp_controls {
            let hov = r.contains(ui.cursor);
            ui.rounded(r.x, r.y, r.w, r.h, 6.0, if hov { C_CARD_HOVER } else { C_CARD });
            ui.border(r.x, r.y, r.w, r.h, 6.0, C_BORDER_DIM);
            let label = match act {
                InspAction::FreelookMode => format!(
                    "Mode: {}",
                    if pvp.freelook_toggle { "Toggle on press" } else { "Hold to orbit" }
                ),
                InspAction::ZoomReset => format!(
                    "Reset 4x on release: {}",
                    if pvp.zoom_reset_on_release { "ON" } else { "OFF" }
                ),
                InspAction::HurtSet(pct) => format!("{pct}%"),
                InspAction::ToggleSecondary => format!(
                    "Durability as %: {}",
                    if pvp.hud.armour_percent { "ON" } else { "OFF" }
                ),
                InspAction::CycleOpt(opt, _) => {
                    let val = opt
                        .switch(pvp)
                        .map(|b| if b { "ON".into() } else { "OFF".into() })
                        .or_else(|| opt.value(pvp))
                        .unwrap_or_default();
                    format!("{}: {val}", opt.caption())
                }
                InspAction::CycleCorner(opt) => {
                    let c = opt.value(pvp).unwrap_or_default();
                    format!("Corner: {c}")
                }
                InspAction::CycleCustomCorner(id) => {
                    let c = match id {
                        ModId::DirectionHud => pvp.hud.direction_corner,
                        ModId::PlaytimeHud => pvp.hud.playtime_corner,
                        _ => Corner::TopLeft,
                    };
                    format!("Corner: {}", c.label())
                }
                InspAction::OpenPage(_, title) => title.to_owned(),
                InspAction::BackToModule => "Module".into(),
            };
            ui.text_centered(Face::Medium, 10.0, r.x + r.w * 0.5, r.y + 5.5, C_INK, &label);
        }
    }

    fn draw_live_preview(
        &self,
        ui: &mut Ui<'_>,
        pv: Rect,
        pvp: &Pvp,
        id: ModId,
        on: bool,
    ) {
        let cx = pv.x + pv.w * 0.5;
        let cy = pv.y + pv.h * 0.5;
        match id {
            ModId::Freelook => {
                ui.border(cx - 46.0, cy - 22.0, 92.0, 44.0, 22.0, C_ACCENT);
                ui.rounded(cx - 7.0, cy - 11.0, 14.0, 22.0, 4.0, C_INK);
                ui.rounded(cx + 38.0, cy - 5.0, 10.0, 10.0, 5.0, C_ACCENT);
                ui.text(Face::Mono, 9.5, pv.x + 10.0, pv.y + 6.0, C_MUTED, "360° 3rd-Person Orbit");
            }
            ModId::OptiZoom => {
                ui.border(cx - 24.0, cy - 24.0, 48.0, 48.0, 24.0, C_ACCENT);
                ui.text_centered(Face::Mono, 12.0, cx, cy - 7.0, C_INK, "1.2x - 20x");
                ui.text(Face::Mono, 9.5, pv.x + 10.0, pv.y + 6.0, C_MUTED, "Scroll Zoom Preview");
            }
            ModId::BetterHurtCam => {
                let shake = pvp.tweaks.hurt_cam_shake;
                let col = if shake == 0 {
                    C_OK
                } else if shake < 100 {
                    C_AMBER
                } else {
                    C_ERR
                };
                let tilt_deg = 14.0 * f32::from(shake) / 100.0;
                ui.rounded(pv.x + 16.0, cy + 8.0, pv.w - 32.0, 8.0, 4.0, C_OFF_PILL);
                let fw = ((pv.w - 32.0) * f32::from(shake) / 100.0).max(6.0);
                ui.rounded(pv.x + 16.0, cy + 8.0, fw, 8.0, 4.0, col);
                let txt = format!("Hurt Shake: {shake}%  (±{tilt_deg:.1}° roll)");
                ui.text_centered(Face::SemiBold, 11.0, cx, cy - 16.0, col, &txt);
            }
            ModId::AttackBar => {
                ui.rounded(cx - 42.0, cy + 6.0, 84.0, 7.0, 3.0, C_OFF_PILL);
                ui.rounded(cx - 42.0, cy + 6.0, 68.0, 7.0, 3.0, C_ACCENT);
                ui.text_centered(Face::Mono, 10.5, cx, cy - 14.0, C_INK, "Attack Cooldown Bar");
            }
            ModId::HealthInd | ModId::DamageInd => {
                ui.text_centered(Face::SemiBold, 12.0, cx, cy - 16.0, C_OK, "18.5 / 20 HP");
                ui.text_centered(Face::Mono, 10.5, cx, cy + 6.0, C_ERR, "-4.5 Hit Delta");
            }
            ModId::Crosshair => {
                let c = &pvp.crosshair;
                let col = c.colour.argb();
                let gap = f32::from(c.gap) + 1.0;
                let len = f32::from(c.size).max(2.0);
                let th = f32::from(c.thickness).max(1.0);
                ui.rounded(cx - gap - len, cy - th * 0.5, len, th, 0.0, col);
                ui.rounded(cx + gap, cy - th * 0.5, len, th, 0.0, col);
                ui.rounded(cx - th * 0.5, cy - gap - len, th, len, 0.0, col);
                ui.rounded(cx - th * 0.5, cy + gap, th, len, 0.0, col);
                if c.dot {
                    ui.rounded(cx - 1.5, cy - 1.5, 3.0, 3.0, 1.0, col);
                }
            }
            ModId::StaticFov => {
                ui.text_centered(Face::Mono, 11.5, cx, cy - 8.0, C_ACCENT, "FOV Effect Scale: 0%");
            }
            ModId::DropPrevention => {
                ui.text_centered(
                    Face::Mono,
                    10.5,
                    cx,
                    cy - 8.0,
                    C_AMBER,
                    "Double-press Q to drop gear",
                );
            }
            ModId::TntTimer => {
                ui.text_centered(Face::Mono, 12.0, cx, cy - 8.0, C_ERR, "TNT 2.4s");
            }
            ModId::ItemDespawn => {
                ui.text_centered(Face::Mono, 11.5, cx, cy - 8.0, C_OK, "Despawn 4:52");
            }
            ModId::NickHider => {
                ui.text_centered(Face::SemiBold, 11.5, cx, cy - 8.0, C_ACCENT, "HeliumPlayer");
            }
            ModId::DirectionHud => {
                ui.text_centered(Face::Mono, 11.5, cx, cy - 8.0, C_INK, "Facing: North (-Z)");
            }
            ModId::PlaytimeHud => {
                ui.text_centered(Face::Mono, 11.5, cx, cy - 8.0, C_OK, "Session: 01:12:04");
            }
            ModId::OrbitalHome => {
                ui.rounded(cx - 56.0, cy - 18.0, 34.0, 36.0, 5.0, C_ACCENT);
                ui.border(cx - 16.0, cy - 18.0, 72.0, 36.0, 5.0, C_BORDER_DIM);
                ui.text(Face::Mono, 9.5, cx - 8.0, cy - 6.0, C_MUTED, "Left-Dock Home");
            }
            _ => {
                ui.text_centered(
                    Face::SemiBold,
                    12.0,
                    cx,
                    cy - 8.0,
                    if on { C_ACCENT } else { C_MUTED },
                    if on { "Active in Profile" } else { "Disabled in Profile" },
                );
            }
        }
    }

    fn draw_profile_inspector(&self, ui: &mut Ui<'_>, g: &DeckGeo, pvp: &Pvp) {
        let ia = g.insp_area;
        ui.text(Face::SemiBold, 13.5, ia.x + 12.0, ia.y + 12.0, C_INK, "PROFILE HUB");
        for &(act, r) in &g.insp_controls {
            if matches!(act, InspAction::BackToModule) {
                ui.rounded(r.x, r.y, r.w, r.h, 5.0, C_OFF_PILL);
                ui.text_centered(Face::Medium, 10.0, r.x + r.w * 0.5, r.y + 5.0, C_INK, "Done");
            }
        }

        for (name, r) in &g.profile_rows {
            let active = name.eq_ignore_ascii_case(&pvp.active_profile);
            let bg = if active {
                C_CARD_SEL
            } else if r.contains(ui.cursor) {
                C_CARD_HOVER
            } else {
                C_CARD
            };
            ui.rounded(r.x, r.y, r.w, r.h, 6.0, bg);
            ui.border(r.x, r.y, r.w, r.h, 6.0, if active { C_ACCENT } else { C_BORDER_DIM });
            ui.text(Face::Medium, 10.5, r.x + 10.0, r.y + 5.5, C_INK, name);
            if active {
                ui.text(Face::Mono, 9.5, r.x + r.w - 48.0, r.y + 6.0, C_ACCENT, "ACTIVE");
            }
        }

        let pi = g.profile_input;
        fill_r(ui, pi, 6.0, C_CARD);
        border_r(
            ui,
            pi,
            6.0,
            if self.profile_input.focused {
                C_ACCENT
            } else {
                C_BORDER_DIM
            },
        );
        if self.profile_input.value.is_empty() && !self.profile_input.focused {
            ui.text(
                Face::Regular,
                10.0,
                pi.x + 8.0,
                pi.y + 6.0,
                C_MUTED,
                "New profile name or HELIUM1:... code",
            );
        } else {
            let shown = if self.profile_input.focused {
                format!("{}_", self.profile_input.value)
            } else {
                self.profile_input.value.clone()
            };
            ui.text(Face::Mono, 10.0, pi.x + 8.0, pi.y + 6.0, C_INK, &shown);
        }

        for (r, label, accent) in [
            (g.prof_save, "Save Profile", false),
            (g.prof_copy, "Copy Code", true),
            (g.prof_import, "Import Code", true),
            (g.prof_delete, "Delete", false),
        ] {
            let bg = if accent {
                C_ACCENT
            } else if r.contains(ui.cursor) {
                C_CARD_HOVER
            } else {
                C_OFF_PILL
            };
            ui.rounded(r.x, r.y, r.w, r.h, 6.0, bg);
            ui.text_centered(
                Face::Medium,
                10.0,
                r.x + r.w * 0.5,
                r.y + 5.5,
                if accent { C_ON_ACCENT } else { C_INK },
                label,
            );
        }
    }

    pub(in crate::game) fn scroll(&mut self, delta: f32, uw: f32, uh: f32, pvp: &Pvp) {
        let g = deck_geometry(uw, uh, self, pvp);
        self.scroll = (self.scroll - delta * 36.0).clamp(0.0, g.max_scroll);
    }

    pub(in crate::game) fn click(
        &mut self,
        host: &mut HeliumDeckHost<'_>,
        zoom_off: &mut bool,
        zoom_factor: &mut f32,
        cursor: (f32, f32),
        uw: f32,
        uh: f32,
    ) -> DeckEvent {
        let g = deck_geometry(uw, uh, self, &host.settings.extras.pvp);
        self.search.focused = g.search_box.contains(cursor);
        self.profile_input.focused = self.inspector == InspectorView::Profiles
            && g.profile_input.contains(cursor);

        if g.close.contains(cursor) {
            self.capturing_key = None;
            return DeckEvent::Close;
        }
        if g.edit_hud.contains(cursor) {
            if host.in_world {
                return DeckEvent::OpenHudEditor;
            }
            self.status = Some((false, "Join a world to drag HUD widgets live".into()));
            return DeckEvent::PlayClick;
        }
        if g.profile_pill.contains(cursor) {
            self.capturing_key = None;
            self.inspector = match self.inspector {
                InspectorView::Module => InspectorView::Profiles,
                InspectorView::Profiles => InspectorView::Module,
            };
            if !g.wide {
                self.narrow_detail = self.inspector == InspectorView::Profiles;
            }
            return DeckEvent::PlayClick;
        }
        if g.reset.contains(cursor) {
            host.settings.extras.pvp = Pvp::default();
            *zoom_off = false;
            *zoom_factor = 4.0;
            if let Some(f) = host.on_pvp_reset.as_deref_mut() {
                f();
            }
            self.status = Some((true, "Reset Helium settings to defaults".into()));
            return DeckEvent::PlayClick;
        }

        let show_list = g.wide || !self.narrow_detail;
        let show_insp = g.wide || self.narrow_detail;

        if show_list {
            for (t, r) in g.tabs {
                if r.contains(cursor) {
                    self.tab = t;
                    self.scroll = 0.0;
                    return DeckEvent::PlayClick;
                }
            }
            for slot in g.cards {
                if slot.pin.contains(cursor) {
                    let key = slot.entry.id.key();
                    let pinned = &mut host.settings.extras.pvp.pinned;
                    if let Some(pos) = pinned.iter().position(|p| p == key) {
                        pinned.remove(pos);
                    } else {
                        pinned.push(key.to_owned());
                    }
                    return DeckEvent::PlayClick;
                }
                if slot.toggle.contains(cursor) {
                    self.selected = slot.entry.id;
                    toggle_mod_in_host(host, zoom_off, slot.entry.id);
                    return DeckEvent::PlayClick;
                }
                if slot.card.contains(cursor) {
                    self.selected = slot.entry.id;
                    self.inspector = InspectorView::Module;
                    self.capturing_key = None;
                    if !g.wide {
                        self.narrow_detail = true;
                    }
                    return DeckEvent::PlayClick;
                }
            }
        }

        if show_insp {
            if let Some(back) = g.narrow_back
                && back.contains(cursor)
            {
                self.narrow_detail = false;
                self.capturing_key = None;
                return DeckEvent::PlayClick;
            }
            match self.inspector {
                InspectorView::Module => {
                    if g.insp_toggle.contains(cursor) {
                        toggle_mod_in_host(host, zoom_off, self.selected);
                        return DeckEvent::PlayClick;
                    }
                    if let Some(kr) = g.insp_key
                        && kr.contains(cursor)
                    {
                        self.capturing_key = self.selected.key_slot();
                        return DeckEvent::PlayClick;
                    }
                    if let Some(ar) = g.insp_alt_key
                        && ar.contains(cursor)
                    {
                        self.capturing_key = Some(KeySlot::Snaplook);
                        return DeckEvent::PlayClick;
                    }
                    for &(act, r) in &g.insp_controls {
                        if r.contains(cursor) {
                            let pvp = &mut host.settings.extras.pvp;
                            match act {
                                InspAction::FreelookMode => {
                                    pvp.freelook_toggle = !pvp.freelook_toggle;
                                }
                                InspAction::ZoomReset => {
                                    pvp.zoom_reset_on_release = !pvp.zoom_reset_on_release;
                                }
                                InspAction::HurtSet(pct) => pvp.tweaks.hurt_cam_shake = pct,
                                InspAction::ToggleSecondary => {
                                    pvp.hud.armour_percent = !pvp.hud.armour_percent;
                                }
                                InspAction::CycleOpt(opt, back) => opt.cycle(pvp, back),
                                InspAction::CycleCorner(opt) => opt.cycle(pvp, false),
                                InspAction::CycleCustomCorner(id) => match id {
                                    ModId::DirectionHud => {
                                        pvp.hud.direction_corner =
                                            next_corner(pvp.hud.direction_corner);
                                    }
                                    ModId::PlaytimeHud => {
                                        pvp.hud.playtime_corner =
                                            next_corner(pvp.hud.playtime_corner);
                                    }
                                    _ => {}
                                }
                                InspAction::OpenPage(page, _) => {
                                    if matches!(
                                        page,
                                        horizon_client::options_ui::Page::Agent
                                    ) && host.settings.extras.no_ai
                                    {
                                        self.status = Some((
                                            false,
                                            "Turn off Disable AI Control to open AI Agent".into(),
                                        ));
                                        return DeckEvent::PlayClick;
                                    }
                                    return DeckEvent::OpenPage(page);
                                }
                                InspAction::BackToModule => {}
                            }
                            return DeckEvent::PlayClick;
                        }
                    }
                }
                InspectorView::Profiles => {
                    for &(act, r) in &g.insp_controls {
                        if matches!(act, InspAction::BackToModule) && r.contains(cursor) {
                            self.inspector = InspectorView::Module;
                            if !g.wide {
                                self.narrow_detail = false;
                            }
                            return DeckEvent::PlayClick;
                        }
                    }
                    for (name, r) in &g.profile_rows {
                        if r.contains(cursor) {
                            if name == profiles::DEFAULT_PROFILE {
                                host.settings.extras.pvp.active_profile =
                                    profiles::DEFAULT_PROFILE.to_owned();
                                self.status = Some((true, "Switched to default profile".into()));
                            } else {
                                match profiles::load_profile(host.game_dir, name) {
                                    Ok(prof) => {
                                        let mut sprint = host.settings.toggle_sprint;
                                        let mut crouch = host.settings.toggle_crouch;
                                        prof.apply(
                                            &mut host.settings.extras.pvp,
                                            &mut sprint,
                                            &mut crouch,
                                        );
                                        host.settings.toggle_sprint = sprint;
                                        host.settings.toggle_crouch = crouch;
                                        self.status = Some((
                                            true,
                                            format!("Loaded profile {name}"),
                                        ));
                                    }
                                    Err(err) => self.status = Some((false, err)),
                                }
                            }
                            return DeckEvent::PlayClick;
                        }
                    }
                    if g.prof_save.contains(cursor) {
                        let name = profiles::sanitize_display_name(&self.profile_input.value);
                        let prof = HeliumProfile::capture(
                            &name,
                            &host.settings.extras.pvp,
                            host.settings.toggle_sprint,
                            host.settings.toggle_crouch,
                            &host.settings.extras.pvp.pinned,
                        );
                        match profiles::save_profile(host.game_dir, &prof) {
                            Ok(_) => {
                                host.settings.extras.pvp.active_profile = prof.name.clone();
                                self.profile_names = profiles::list_profiles(host.game_dir);
                                self.profile_input.edit.value.clear();
                                self.profile_input.edit.cursor = 0;
                                self.profile_input.edit.highlight = 0;
                                self.status = Some((true, format!("Saved profile {}", prof.name)));
                            }
                            Err(err) => self.status = Some((false, err)),
                        }
                        return DeckEvent::PlayClick;
                    }
                    if g.prof_copy.contains(cursor) {
                        let prof = HeliumProfile::capture(
                            &host.settings.extras.pvp.active_profile,
                            &host.settings.extras.pvp,
                            host.settings.toggle_sprint,
                            host.settings.toggle_crouch,
                            &host.settings.extras.pvp.pinned,
                        );
                        match prof.encode_share_code() {
                            Ok(code) => {
                                host.clipboard.set(&code);
                                self.status = Some((
                                    true,
                                    "Copied HELIUM1: profile code to clipboard!".into(),
                                ));
                            }
                            Err(err) => self.status = Some((false, err)),
                        }
                        return DeckEvent::PlayClick;
                    }
                    if g.prof_import.contains(cursor) {
                        let raw = if self.profile_input.value.trim().is_empty() {
                            host.clipboard.get()
                        } else {
                            self.profile_input.value.clone()
                        };
                        match HeliumProfile::decode_share_code(&raw) {
                            Ok(prof) => {
                                let mut sprint = host.settings.toggle_sprint;
                                let mut crouch = host.settings.toggle_crouch;
                                prof.apply(
                                    &mut host.settings.extras.pvp,
                                    &mut sprint,
                                    &mut crouch,
                                );
                                host.settings.toggle_sprint = sprint;
                                host.settings.toggle_crouch = crouch;
                                let _ = profiles::save_profile(host.game_dir, &prof);
                                self.profile_names = profiles::list_profiles(host.game_dir);
                                self.profile_input.edit.value.clear();
                                self.profile_input.edit.cursor = 0;
                                self.profile_input.edit.highlight = 0;
                                self.status = Some((
                                    true,
                                    format!("Imported profile {}", prof.name),
                                ));
                            }
                            Err(err) => self.status = Some((false, err)),
                        }
                        return DeckEvent::PlayClick;
                    }
                    if g.prof_delete.contains(cursor) {
                        let name = host.settings.extras.pvp.active_profile.clone();
                        match profiles::delete_profile(host.game_dir, &name) {
                            Ok(()) => {
                                host.settings.extras.pvp.active_profile =
                                    profiles::DEFAULT_PROFILE.to_owned();
                                self.profile_names = profiles::list_profiles(host.game_dir);
                                self.status = Some((true, format!("Deleted profile {name}")));
                            }
                            Err(err) => self.status = Some((false, err)),
                        }
                        return DeckEvent::PlayClick;
                    }
                }
            }
        }
        DeckEvent::None
    }

    pub(in crate::game) fn handle_key(
        &mut self,
        host: &mut HeliumDeckHost<'_>,
        input: DeckKey<'_>,
    ) -> DeckEvent {
        if let Some(slot) = self.capturing_key.take() {
            let binding = if input.key == KeyCode::Escape {
                Some("key.keyboard.unknown")
            } else {
                keybinds::key_name(input.key)
            };
            if let Some(name) = binding {
                let pvp = &mut host.settings.extras.pvp;
                match slot {
                    KeySlot::Freelook => pvp.freelook_key = name.to_owned(),
                    KeySlot::Zoom => pvp.zoom_key = name.to_owned(),
                    KeySlot::Snaplook => pvp.snaplook_key = name.to_owned(),
                    KeySlot::HudEditor => pvp.editor_key = name.to_owned(),
                }
                let shown = short_key_label(name);
                self.status = Some((
                    true,
                    if shown.is_empty() {
                        "Cleared shortcut key".into()
                    } else {
                        format!("Bound shortcut to {shown}")
                    },
                ));
            }
            return DeckEvent::PlayClick;
        }

        if input.ctrl && input.key == KeyCode::KeyK {
            self.search.focused = true;
            self.profile_input.focused = false;
            return DeckEvent::PlayClick;
        }
        if matches!(input.key, KeyCode::Escape | KeyCode::ShiftRight) {
            return DeckEvent::Close;
        }

        let active_box = if self.profile_input.focused {
            Some(&mut self.profile_input)
        } else if self.search.focused {
            Some(&mut self.search)
        } else {
            None
        };
        if let Some(box_ref) = active_box {
            if let Some(shortcut) = input.shortcut {
                box_ref.shortcut(shortcut, host.clipboard);
                self.scroll = 0.0;
            } else if !box_ref.key(input.key, input.ctrl, input.shift)
                && !input.ctrl
                && let Some(txt) = input.text
            {
                let filtered: String = txt.chars().filter(|c| !c.is_control()).collect();
                if !filtered.is_empty() {
                    box_ref.insert_text(&filtered);
                    self.scroll = 0.0;
                }
            }
        } else if !input.ctrl
            && let Some(txt) = input.text
            && txt.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        {
            // Type anywhere starts command search instantly
            self.search.focused = true;
            self.search.insert_text(txt);
            self.scroll = 0.0;
        }
        DeckEvent::None
    }
}

fn toggle_mod_in_host(host: &mut HeliumDeckHost<'_>, zoom_off: &mut bool, id: ModId) {
    let settings = &mut host.settings;
    match id {
        ModId::Freelook => {
            settings.extras.pvp.freelook = !settings.extras.pvp.freelook;
            if !settings.extras.pvp.freelook
                && let Some(f) = host.on_freelook_disabled.as_deref_mut()
            {
                f();
            }
        }
        ModId::OptiZoom => *zoom_off = !*zoom_off,
        ModId::BetterHurtCam => {
            settings.extras.pvp.tweaks.hurt_cam_shake =
                if settings.extras.pvp.tweaks.hurt_cam_shake > 0 {
                    0
                } else {
                    100
                };
        }
        ModId::AttackBar => {
            settings.extras.pvp.tweaks.attack_indicator_bar =
                !settings.extras.pvp.tweaks.attack_indicator_bar;
        }
        ModId::HealthInd => {
            settings.extras.pvp.tweaks.health_indicator =
                !settings.extras.pvp.tweaks.health_indicator;
        }
        ModId::DamageInd => {
            settings.extras.pvp.tweaks.damage_indicator =
                !settings.extras.pvp.tweaks.damage_indicator;
            if !settings.extras.pvp.tweaks.damage_indicator
                && let Some(f) = host.on_damage_ind_disabled.as_deref_mut()
            {
                f();
            }
        }
        ModId::Fps => settings.extras.pvp.hud.fps = !settings.extras.pvp.hud.fps,
        ModId::Ping => settings.extras.pvp.hud.ping = !settings.extras.pvp.hud.ping,
        ModId::Coords => settings.extras.pvp.hud.coords = !settings.extras.pvp.hud.coords,
        ModId::DirectionHud => {
            settings.extras.pvp.hud.direction = !settings.extras.pvp.hud.direction;
        }
        ModId::Keystrokes => settings.extras.pvp.hud.keys = !settings.extras.pvp.hud.keys,
        ModId::Cps => settings.extras.pvp.hud.cps = !settings.extras.pvp.hud.cps,
        ModId::Armour => settings.extras.pvp.hud.armour = !settings.extras.pvp.hud.armour,
        ModId::Effects => settings.extras.pvp.hud.effects = !settings.extras.pvp.hud.effects,
        ModId::HeldItem => settings.extras.pvp.hud.held = !settings.extras.pvp.hud.held,
        ModId::Combo => settings.extras.pvp.hud.combo = !settings.extras.pvp.hud.combo,
        ModId::Reach => settings.extras.pvp.hud.reach = !settings.extras.pvp.hud.reach,
        ModId::Speed => settings.extras.pvp.hud.speed = !settings.extras.pvp.hud.speed,
        ModId::Clock => settings.extras.pvp.hud.clock = !settings.extras.pvp.hud.clock,
        ModId::PlaytimeHud => {
            settings.extras.pvp.hud.playtime = !settings.extras.pvp.hud.playtime;
        }
        ModId::ServerAddr => settings.extras.pvp.hud.server = !settings.extras.pvp.hud.server,
        ModId::HudBoxes => settings.extras.pvp.hud.background = !settings.extras.pvp.hud.background,
        ModId::AppleSkin => {
            settings.extras.pvp.hud.apple_skin = !settings.extras.pvp.hud.apple_skin;
        }
        ModId::ShieldStatus => settings.extras.pvp.hud.shield = !settings.extras.pvp.hud.shield,
        ModId::ToggleSprint => settings.toggle_sprint = !settings.toggle_sprint,
        ModId::StaticFov => {
            settings.extras.pvp.tweaks.static_fov = !settings.extras.pvp.tweaks.static_fov;
        }
        ModId::ToggleSneak => settings.toggle_crouch = !settings.toggle_crouch,
        ModId::LegacyPose => {
            settings.extras.pvp.combat.legacy = !settings.extras.pvp.combat.legacy;
        }
        ModId::LegacyRules => {
            settings.extras.pvp.combat.rules = !settings.extras.pvp.combat.rules;
        }
        ModId::Crosshair => {
            settings.extras.pvp.crosshair.custom = !settings.extras.pvp.crosshair.custom;
        }
        ModId::HitColor => settings.extras.pvp.hit.custom = !settings.extras.pvp.hit.custom,
        ModId::Hitboxes => {
            if let Some(f) = host.toggle_hitboxes.as_deref_mut() {
                f();
            }
        }
        ModId::DropPrevention => {
            settings.extras.pvp.tweaks.drop_prevention =
                !settings.extras.pvp.tweaks.drop_prevention;
        }
        ModId::TntTimer => {
            settings.extras.pvp.tweaks.tnt_timer = !settings.extras.pvp.tweaks.tnt_timer;
        }
        ModId::SneakSnap => {
            settings.extras.pvp.tweaks.sneak_snap = !settings.extras.pvp.tweaks.sneak_snap;
        }
        ModId::Fullbright => {
            if let Some(f) = host.toggle_fullbright.as_deref_mut() {
                f();
            }
        }
        ModId::ClearWater => {
            settings.extras.pvp.tweaks.clear_water = !settings.extras.pvp.tweaks.clear_water;
        }
        ModId::ClearLava => {
            settings.extras.pvp.tweaks.clear_lava = !settings.extras.pvp.tweaks.clear_lava;
        }
        ModId::LowFire => {
            settings.extras.pvp.tweaks.fire_lower =
                if settings.extras.pvp.tweaks.fire_lower > 0 { 0 } else { 50 };
        }
        ModId::ShieldSize => {
            settings.extras.pvp.tweaks.shield_size =
                if settings.extras.pvp.tweaks.shield_size < 100 { 100 } else { 60 };
        }
        ModId::TotemSize => {
            settings.extras.pvp.tweaks.totem_size =
                if settings.extras.pvp.tweaks.totem_size < 100 { 100 } else { 50 };
        }
        ModId::NumericEnchants => {
            settings.extras.pvp.tweaks.numeric_enchants =
                !settings.extras.pvp.tweaks.numeric_enchants;
        }
        ModId::ItemDespawn => {
            settings.extras.pvp.tweaks.item_despawn = !settings.extras.pvp.tweaks.item_despawn;
        }
        ModId::NickHider => {
            settings.extras.pvp.tweaks.nick_hider = !settings.extras.pvp.tweaks.nick_hider;
        }
        ModId::OrbitalHome => {
            settings.extras.pvp.tweaks.orbital_home = !settings.extras.pvp.tweaks.orbital_home;
        }
        ModId::MergeMenuButtons => {
            settings.extras.pvp.tweaks.merge_menu_buttons =
                !settings.extras.pvp.tweaks.merge_menu_buttons;
        }
        ModId::DynamicLights => {
            settings.extras.dynamic_lights = !settings.extras.dynamic_lights;
        }
        ModId::HideBlockParticles => {
            settings.extras.hide_block_particles = !settings.extras.hide_block_particles;
        }
        ModId::AutoReconnect => {
            settings.extras.auto_reconnect = !settings.extras.auto_reconnect;
        }
        ModId::ChatAnimation => {
            settings.extras.chat_animation = !settings.extras.chat_animation;
        }
        ModId::ChatIndicator => {
            settings.extras.chat_indicator = !settings.extras.chat_indicator;
        }
        ModId::UiSoundReserve => {
            settings.extras.ui_sound_reserve = !settings.extras.ui_sound_reserve;
        }
        ModId::WheelCyclesSettings => {
            settings.extras.wheel_cycles_settings = !settings.extras.wheel_cycles_settings;
        }
        ModId::PackBrowser => {
            settings.extras.pack_browser = !settings.extras.pack_browser;
        }
        ModId::ReloadAnimation => {
            settings.extras.reload_animation = !settings.extras.reload_animation;
        }
        ModId::TitleBannerMode => {
            settings.extras.title_banner_mode = settings.extras.title_banner_mode.step(false);
        }
        ModId::NoAi => {
            settings.extras.no_ai = !settings.extras.no_ai;
        }
        ModId::TimeChanger => {
            settings.extras.pvp.tweaks.time = next_view_time(settings.extras.pvp.tweaks.time);
        }
        ModId::WeatherChanger => {
            settings.extras.pvp.tweaks.weather =
                next_view_weather(settings.extras.pvp.tweaks.weather);
        }
        ModId::CompactChat => settings.extras.pvp.chat.compact = !settings.extras.pvp.chat.compact,
    }
}

impl Game<'_> {
    /// True when the configurable Scroll Zoom key (`C` by default) is held during live play.
    pub(super) fn helium_zoom_active(&self) -> bool {
        !self.pvp.helium_zoom_off
            && self.screen == Screen::Playing
            && !self.screen_over_playing()
            && self.player.is_some()
            && self.helium_hotkey_held(&self.settings.extras.pvp.zoom_key)
    }

    pub(super) fn open_helium_mods(&mut self) {
        if self.player.is_none() && self.title.is_none() {
            return;
        }
        self.pvp.helium_deck.on_open(&Game::game_dir());
        self.set_screen(Screen::HeliumMods);
        if self.screen != Screen::HeliumMods {
            return;
        }
        self.native_input.mappings.release_all();
        self.keys.clear();
        self.left = false;
        self.right = false;
        self.mining = None;
        self.capture(false);
    }

    pub(super) fn close_helium_mods(&mut self) {
        self.settings.save(&Self::options_path());
        if self.title.is_some() {
            self.set_screen(Screen::Playing);
            return;
        }
        self.set_screen(Screen::Playing);
        if self.screen == Screen::Playing {
            self.capture(true);
        }
    }

    fn helium_ui_space(&self) -> Option<((f32, f32), f32, f32)> {
        let metrics = self.pointer_metrics()?;
        let scale = metrics.scale;
        let pw = metrics.width * scale;
        let ph = metrics.height * scale;
        let density = (pw / 1040.0).min(ph / 700.0).clamp(1.0, 4.0);
        let (uw, uh) = (pw / density, ph / density);
        let raw_cursor = self.cursor.input();
        let cursor = (raw_cursor.0 * scale / density, raw_cursor.1 * scale / density);
        Some((cursor, uw, uh))
    }

    pub(super) fn draw_helium_mods(&mut self, batch: &mut HudBatch) {
        self.draw_screen_phase(batch, horizon_client::screen_draw::RenderPhase::Background);
        let hitboxes_on = self.debug_entries.enabled(
            "entity_hitboxes",
            self.debug,
            self.reduced_debug_info(),
        );
        let fullbright_on = self.fullbright();
        let dir = Game::game_dir();
        let host = HeliumDeckHost {
            settings: &mut self.settings,
            atlas: &self.gui.atlas,
            clipboard: &mut self.clipboard,
            game_dir: &dir,
            in_world: self.player.is_some(),
            hitboxes_on,
            toggle_hitboxes: None,
            fullbright_on,
            toggle_fullbright: None,
            on_pvp_reset: None,
            on_freelook_disabled: None,
            on_damage_ind_disabled: None,
        };
        self.pvp
            .helium_deck
            .draw(&host, self.pvp.helium_zoom_off, batch, self.cursor.input());
        self.draw_screen_phase(batch, horizon_client::screen_draw::RenderPhase::Foreground);
    }

    pub(super) fn helium_mods_scroll(&mut self, delta: f32) {
        let Some((_, uw, uh)) = self.helium_ui_space() else {
            return;
        };
        self.pvp
            .helium_deck
            .scroll(delta, uw, uh, &self.settings.extras.pvp);
    }

    pub(super) fn helium_mods_click(&mut self) {
        let Some((cursor, uw, uh)) = self.helium_ui_space() else {
            return;
        };
        let hitboxes_on = self.debug_entries.enabled(
            "entity_hitboxes",
            self.debug,
            self.reduced_debug_info(),
        );
        let mut toggle_hb = false;
        let mut toggle_fb = false;
        let mut reset_pvp = false;
        let mut off_fl = false;
        let mut off_dmg = false;
        let fullbright_on = self.fullbright();
        let dir = Game::game_dir();
        let mut zoom_off = self.pvp.helium_zoom_off;
        let mut zoom_factor = self.pvp.helium_zoom_factor;
        let mut deck = std::mem::take(&mut self.pvp.helium_deck);

        let ev = {
            let mut hb_cb = || toggle_hb = true;
            let mut fb_cb = || toggle_fb = true;
            let mut rs_cb = || reset_pvp = true;
            let mut fl_cb = || off_fl = true;
            let mut dmg_cb = || off_dmg = true;
            let mut host = HeliumDeckHost {
                settings: &mut self.settings,
                atlas: &self.gui.atlas,
                clipboard: &mut self.clipboard,
                game_dir: &dir,
                in_world: self.player.is_some(),
                hitboxes_on,
                toggle_hitboxes: Some(&mut hb_cb),
                fullbright_on,
                toggle_fullbright: Some(&mut fb_cb),
                on_pvp_reset: Some(&mut rs_cb),
                on_freelook_disabled: Some(&mut fl_cb),
                on_damage_ind_disabled: Some(&mut dmg_cb),
            };
            deck.click(&mut host, &mut zoom_off, &mut zoom_factor, cursor, uw, uh)
        };
        self.pvp.helium_deck = deck;
        self.pvp.helium_zoom_off = zoom_off;
        self.pvp.helium_zoom_factor = zoom_factor;

        if toggle_hb {
            let _ = self.debug_entries.toggle_status("entity_hitboxes", self.debug);
        }
        if toggle_fb {
            let _ = self.set_fullbright(!fullbright_on);
        }
        if reset_pvp {
            self.pvp.freelook_toggled_on = false;
            self.pvp.freelook_yaw = None;
            self.pvp.freelook_pitch = None;
            self.pvp.target_last_health = None;
        }
        if off_fl {
            self.pvp.freelook_toggled_on = false;
            self.pvp.freelook_yaw = None;
            self.pvp.freelook_pitch = None;
        }
        if off_dmg {
            self.pvp.target_last_health = None;
        }
        self.settings.save(&Self::options_path());

        match ev {
            DeckEvent::Close => {
                self.audio.play_button_click();
                self.close_helium_mods();
            }
            DeckEvent::OpenHudEditor => {
                self.audio.play_button_click();
                self.open_hud_editor(false);
            }
            DeckEvent::OpenPage(page) => {
                self.audio.play_button_click();
                self.close_helium_mods();
                self.open_options_at(false, page);
            }
            DeckEvent::PlayClick => self.audio.play_button_click(),
            DeckEvent::None => {}
        }
    }

    pub(super) fn helium_mods_key_code(
        &mut self,
        key: winit::keyboard::KeyCode,
        shortcut: Option<crate::game::EditShortcut>,
        text: Option<&str>,
    ) {
        let ctrl = self.has_control_down_with_quirk();
        let shift = self.has_shift_down();
        let hitboxes_on = self.debug_entries.enabled(
            "entity_hitboxes",
            self.debug,
            self.reduced_debug_info(),
        );
        let fullbright_on = self.fullbright();
        let dir = Game::game_dir();
        let mut deck = std::mem::take(&mut self.pvp.helium_deck);
        let ev = {
            let mut host = HeliumDeckHost {
                settings: &mut self.settings,
                atlas: &self.gui.atlas,
                clipboard: &mut self.clipboard,
                game_dir: &dir,
                in_world: self.player.is_some(),
                hitboxes_on,
                toggle_hitboxes: None,
                fullbright_on,
                toggle_fullbright: None,
                on_pvp_reset: None,
                on_freelook_disabled: None,
                on_damage_ind_disabled: None,
            };
            deck.handle_key(
                &mut host,
                DeckKey {
                    key,
                    text,
                    ctrl,
                    shift,
                    shortcut,
                },
            )
        };
        self.pvp.helium_deck = deck;
        self.settings.save(&Self::options_path());
        match ev {
            DeckEvent::Close => self.close_helium_mods(),
            DeckEvent::PlayClick => self.audio.play_button_click(),
            DeckEvent::OpenHudEditor | DeckEvent::OpenPage(_) | DeckEvent::None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deck_geometry_wide_and_narrow_stay_inside_bounds() {
        let pvp = Pvp::default();
        let state = HeliumDeckState::default();
        let sizes = [
            (1280.0, 720.0, true),
            (1040.0, 700.0, true),
            (520.0, 400.0, false),
        ];
        for &(w, h, expect_wide) in &sizes {
            let g = deck_geometry(w, h, &state, &pvp);
            assert_eq!(g.wide, expect_wide);
            assert!(g.pw <= w && g.ph <= h);
            assert!(!g.cards.is_empty());
            for (i, a) in g.cards.iter().enumerate() {
                assert!(a.card.x >= g.list_area.x);
                assert!(a.card.x + a.card.w <= g.list_area.x + g.list_area.w);
                for b in &g.cards[i + 1..] {
                    let apart = a.card.x + a.card.w <= b.card.x
                        || b.card.x + b.card.w <= a.card.x
                        || a.card.y + a.card.h <= b.card.y
                        || b.card.y + b.card.h <= a.card.y;
                    assert!(apart, "overlapping bento cards at ({w}x{h})");
                }
            }
        }
    }

    #[test]
    fn search_matches_feature_name_and_hotkey() {
        let pvp = Pvp::default();
        let by_name = filtered_indices(&pvp, Tab::All, "hurt");
        assert!(by_name.iter().any(|&i| MODS[i].id == ModId::BetterHurtCam));

        let by_key = filtered_indices(&pvp, Tab::All, "key:z");
        assert!(by_key.iter().any(|&i| MODS[i].id == ModId::Freelook));
        assert!(!by_key.iter().any(|&i| MODS[i].id == ModId::OptiZoom));
    }

    #[test]
    fn priority_list_puts_core_features_before_legacy_hud() {
        assert_eq!(MODS[0].id, ModId::Freelook);
        assert_eq!(MODS[1].id, ModId::OptiZoom);
        assert_eq!(MODS[2].id, ModId::BetterHurtCam);
        assert_eq!(MODS[3].id, ModId::AttackBar);
    }

    #[test]
    fn system_tab_holds_merged_menu_and_migrated_extras() {
        let pvp = Pvp::default();
        let sys: Vec<ModId> = filtered_indices(&pvp, Tab::System, "")
            .into_iter()
            .map(|i| MODS[i].id)
            .collect();
        assert!(sys.contains(&ModId::MergeMenuButtons));
        assert!(sys.contains(&ModId::OrbitalHome));
        assert!(sys.contains(&ModId::DynamicLights));
        assert!(sys.contains(&ModId::NoAi));
    }
}
