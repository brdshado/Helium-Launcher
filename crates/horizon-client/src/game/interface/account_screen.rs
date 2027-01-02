//! Pause-menu Account Switcher (`Screen::AccountSwitcher`): switch, add, or remove
//! offline usernames cleanly without closing the game.
use super::{Game, Screen};
use horizon_client::account_switcher;
use horizon_client::hud::HudBatch;
use horizon_client::ui::EditBox;
use horizon_client::ui_theme::{Face, Ui};
use winit::event::{ElementState, KeyEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

const PANEL_W: f32 = 460.0;
const PANEL_H: f32 = 340.0;
const PAD: f32 = 20.0;
const PER_PAGE: usize = 5;

const C_SCRIM: u32 = 0xAA_03_07_11;
const C_PANEL: u32 = 0xF5_07_11_20;
const C_CARD: u32 = 0xFF_0D_1B_30;
const C_CARD_HOVER: u32 = 0xFF_14_29_47;
const C_CARD_ON: u32 = 0xFF_10_2A_46;
const C_ACCENT: u32 = 0xFF_38_BD_F8;
const C_ON_ACCENT: u32 = 0xFF_04_13_22;
const C_BORDER: u32 = 0x55_38_BD_F8;
const C_BORDER_DIM: u32 = 0x26_E2_E8_F0;
const C_INK: u32 = 0xFF_F1_F5_F9;
const C_MUTED: u32 = 0xFF_94_A3_B8;
const C_OK: u32 = 0xFF_34_D3_99;
const C_ERR: u32 = 0xFF_F8_71_71;
const C_OFF_PILL: u32 = 0xFF_1E_29_3B;

pub(in crate::game) struct AccountUi {
    pub(super) accounts: Vec<String>,
    pub(super) input: EditBox,
    pub(super) status: Option<(bool, String)>,
    pub(super) page: usize,
}

impl Default for AccountUi {
    fn default() -> Self {
        let mut input = EditBox::new(0.0, 0.0, 200.0, 24.0);
        input.edit.max_length = 16;
        input.focused = false;
        Self {
            accounts: Vec::new(),
            input,
            status: None,
            page: 0,
        }
    }
}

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

struct Geo {
    px: f32,
    py: f32,
    pw: f32,
    ph: f32,
    close: Rect,
    input: Rect,
    add: Rect,
    random: Rect,
    rows_top: f32,
    row_h: f32,
    prev: Rect,
    next: Rect,
    done: Rect,
}

fn geometry(w: f32, h: f32) -> Geo {
    let pw = PANEL_W.min(w - 24.0).max(300.0);
    let ph = PANEL_H.min(h - 24.0).max(260.0);
    let px = ((w - pw) * 0.5).floor();
    let py = ((h - ph) * 0.5).floor();
    let close = rect(px + pw - PAD - 26.0, py + 14.0, 26.0, 24.0);
    let inner = pw - 2.0 * PAD;
    let input_w = (inner - 148.0).max(110.0);
    let input = rect(px + PAD, py + 68.0, input_w, 24.0);
    let add = rect(input.x + input.w + 6.0, py + 68.0, 76.0, 24.0);
    let random = rect(add.x + add.w + 6.0, py + 68.0, 60.0, 24.0);
    let rows_top = py + 104.0;
    let row_h = 30.0;
    let foot_y = py + ph - 36.0;
    let prev = rect(px + PAD, foot_y, 62.0, 22.0);
    let next = rect(px + PAD + 68.0, foot_y, 62.0, 22.0);
    let done = rect(px + pw - PAD - 88.0, foot_y, 88.0, 22.0);
    Geo {
        px,
        py,
        pw,
        ph,
        close,
        input,
        add,
        random,
        rows_top,
        row_h,
        prev,
        next,
        done,
    }
}

impl Game<'_> {
    pub(super) fn open_account_switcher(&mut self) {
        let active = self.options.player_name();
        let accounts = account_switcher::load_accounts(&Game::game_dir(), Some(&active));
        self.account_ui.accounts = accounts;
        self.account_ui.input = EditBox::new(0.0, 0.0, 200.0, 24.0);
        self.account_ui.input.edit.max_length = 16;
        self.account_ui.input.focused = true;
        self.account_ui.status = None;
        self.account_ui.page = 0;
        self.set_screen(Screen::AccountSwitcher);
    }

    pub(super) fn close_account_switcher(&mut self) {
        self.pause_focus = None;
        self.set_screen(Screen::Paused);
    }

    fn apply_switched_offline(&mut self, raw: &str) {
        match account_switcher::add_and_select(&Game::game_dir(), raw) {
            Ok(name) => {
                self.options.player_name = Some(name.clone());
                self.account_ui.accounts =
                    account_switcher::load_accounts(&Game::game_dir(), Some(&name));
                self.account_ui.input.edit.value.clear();
                self.account_ui.input.edit.cursor = 0;
                self.account_ui.input.edit.highlight = 0;
                self.account_ui.status = Some((
                    false,
                    format!("Switched to {name} (reconnect or open a server to use it)"),
                ));
            }
            Err(err) => {
                self.account_ui.status = Some((true, err));
            }
        }
    }

    pub(super) fn draw_account_switcher(&mut self, batch: &mut HudBatch) {
        self.draw_screen_phase(batch, horizon_client::screen_draw::RenderPhase::Background);
        let active = self.options.player_name();
        let active_uuid = account_switcher::short_uuid(&active);
        let accounts = self.account_ui.accounts.clone();
        let input_val = self.account_ui.input.value.clone();
        let input_focused = self.account_ui.input.focused;
        let status = self.account_ui.status.clone();
        let total = accounts.len();
        let pages = total.div_ceil(PER_PAGE).max(1);
        let page = self.account_ui.page.min(pages - 1);
        let start = page * PER_PAGE;
        let end = (start + PER_PAGE).min(total);

        let mut ui = Ui::new(&self.gui.atlas, batch, self.cursor.input());
        let g = geometry(ui.w, ui.h);
        ui.rounded(0.0, 0.0, ui.w, ui.h, 0.0, C_SCRIM);
        ui.rounded(g.px, g.py, g.pw, g.ph, 12.0, C_PANEL);
        ui.border(g.px, g.py, g.pw, g.ph, 12.0, C_BORDER);

        ui.rounded(g.px + PAD, g.py + 14.0, 26.0, 26.0, 7.0, C_ACCENT);
        ui.text_centered(
            Face::SemiBold,
            12.0,
            g.px + PAD + 13.0,
            g.py + 19.0,
            C_ON_ACCENT,
            "He",
        );
        ui.text(
            Face::SemiBold,
            14.5,
            g.px + PAD + 34.0,
            g.py + 15.0,
            C_INK,
            "ACCOUNT SWITCHER",
        );
        ui.text(
            Face::Mono,
            10.0,
            g.px + PAD,
            g.py + 46.0,
            C_ACCENT,
            &format!("Active: {active}  (Offline · {active_uuid})"),
        );

        let close_bg = if g.close.contains(ui.cursor) {
            C_CARD_HOVER
        } else {
            C_OFF_PILL
        };
        ui.rounded(g.close.x, g.close.y, g.close.w, g.close.h, 6.0, close_bg);
        ui.text_centered(
            Face::SemiBold,
            11.5,
            g.close.x + g.close.w * 0.5,
            g.close.y + 4.5,
            C_INK,
            "X",
        );

        ui.rounded(g.input.x, g.input.y, g.input.w, g.input.h, 6.0, C_CARD);
        ui.border(
            g.input.x,
            g.input.y,
            g.input.w,
            g.input.h,
            6.0,
            if input_focused { C_ACCENT } else { C_BORDER_DIM },
        );
        if input_val.is_empty() && !input_focused {
            ui.text(
                Face::Regular,
                11.0,
                g.input.x + 8.0,
                g.input.y + 6.0,
                C_MUTED,
                "Enter username (3-16 chars)...",
            );
        } else {
            let shown = if input_focused {
                format!("{input_val}_")
            } else {
                input_val
            };
            ui.text(
                Face::Mono,
                11.0,
                g.input.x + 8.0,
                g.input.y + 6.0,
                C_INK,
                &shown,
            );
        }

        let draw_btn = |ui: &mut Ui, r: Rect, label: &str, primary: bool| {
            let bg = if r.contains(ui.cursor) {
                if primary { C_ACCENT } else { C_CARD_HOVER }
            } else if primary {
                C_CARD_ON
            } else {
                C_OFF_PILL
            };
            let fg = if primary && r.contains(ui.cursor) {
                C_ON_ACCENT
            } else {
                C_INK
            };
            ui.rounded(r.x, r.y, r.w, r.h, 6.0, bg);
            ui.border(r.x, r.y, r.w, r.h, 6.0, C_BORDER_DIM);
            ui.text_centered(
                Face::Medium,
                10.5,
                r.x + r.w * 0.5,
                r.y + (r.h - 11.0) * 0.5,
                fg,
                label,
            );
        };
        draw_btn(&mut ui, g.add, "Add & Use", true);
        draw_btn(&mut ui, g.random, "Random", false);

        for (slot, name) in accounts[start..end].iter().enumerate() {
            let y = g.rows_top + slot as f32 * g.row_h;
            let row = rect(g.px + PAD, y, g.pw - 2.0 * PAD, 26.0);
            let is_active = name.eq_ignore_ascii_case(&active);
            ui.rounded(
                row.x,
                row.y,
                row.w,
                row.h,
                7.0,
                if is_active { C_CARD_ON } else { C_CARD },
            );
            ui.border(
                row.x,
                row.y,
                row.w,
                row.h,
                7.0,
                if is_active { C_BORDER } else { C_BORDER_DIM },
            );
            let short = account_switcher::short_uuid(name);
            ui.text(
                Face::Medium,
                11.0,
                row.x + 10.0,
                row.y + 6.5,
                if is_active { C_ACCENT } else { C_INK },
                &format!("{name}  ({short})"),
            );
            let del_r = rect(row.x + row.w - 32.0, row.y + 3.0, 26.0, 20.0);
            let use_r = rect(del_r.x - 62.0, row.y + 3.0, 56.0, 20.0);
            if is_active {
                ui.rounded(use_r.x, use_r.y, use_r.w, use_r.h, 5.0, C_ACCENT);
                ui.text_centered(
                    Face::Mono,
                    9.5,
                    use_r.x + use_r.w * 0.5,
                    use_r.y + 5.0,
                    C_ON_ACCENT,
                    "ACTIVE",
                );
            } else {
                draw_btn(&mut ui, use_r, "Switch", false);
            }
            if total > 1 {
                draw_btn(&mut ui, del_r, "X", false);
            }
        }

        if let Some((is_err, msg)) = &status {
            ui.text(
                Face::Regular,
                10.0,
                g.px + PAD,
                g.rows_top + PER_PAGE as f32 * g.row_h + 6.0,
                if *is_err { C_ERR } else { C_OK },
                msg,
            );
        }

        if pages > 1 {
            if page > 0 {
                draw_btn(&mut ui, g.prev, "< Prev", false);
            }
            if page + 1 < pages {
                draw_btn(&mut ui, g.next, "Next >", false);
            }
        }
        draw_btn(&mut ui, g.done, "Back [Esc]", false);
        ui.finish();
        self.draw_screen_phase(batch, horizon_client::screen_draw::RenderPhase::Foreground);
    }

    pub(super) fn account_switcher_click(&mut self) {
        let Some(metrics) = self.pointer_metrics() else {
            return;
        };
        let scale = metrics.scale;
        let pw = metrics.width * scale;
        let ph = metrics.height * scale;
        let density = (pw / 1040.0).min(ph / 700.0).clamp(1.0, 4.0);
        let (uw, uh) = (pw / density, ph / density);
        let raw_cursor = self.cursor.input();
        let cursor = (raw_cursor.0 * scale / density, raw_cursor.1 * scale / density);
        let g = geometry(uw, uh);

        if g.close.contains(cursor) || g.done.contains(cursor) {
            self.audio.play_button_click();
            self.close_account_switcher();
            return;
        }
        if g.input.contains(cursor) {
            self.account_ui.input.focused = true;
            return;
        }
        self.account_ui.input.focused = false;
        if g.add.contains(cursor) {
            self.audio.play_button_click();
            let raw = self.account_ui.input.value.clone();
            self.apply_switched_offline(&raw);
            return;
        }
        if g.random.contains(cursor) {
            self.audio.play_button_click();
            let fresh = account_switcher::generate_fresh(&self.account_ui.accounts);
            self.apply_switched_offline(&fresh);
            return;
        }
        let total = self.account_ui.accounts.len();
        let pages = total.div_ceil(PER_PAGE).max(1);
        let page = self.account_ui.page.min(pages - 1);
        if pages > 1 {
            if page > 0 && g.prev.contains(cursor) {
                self.audio.play_button_click();
                self.account_ui.page = page - 1;
                return;
            }
            if page + 1 < pages && g.next.contains(cursor) {
                self.audio.play_button_click();
                self.account_ui.page = page + 1;
                return;
            }
        }
        let start = page * PER_PAGE;
        let end = (start + PER_PAGE).min(total);
        let active = self.options.player_name();
        let rows: Vec<String> = self.account_ui.accounts[start..end].to_vec();
        for (slot, name) in rows.into_iter().enumerate() {
            let y = g.rows_top + slot as f32 * g.row_h;
            let row = rect(g.px + PAD, y, g.pw - 2.0 * PAD, 26.0);
            let del_r = rect(row.x + row.w - 32.0, row.y + 3.0, 26.0, 20.0);
            let use_r = rect(del_r.x - 62.0, row.y + 3.0, 56.0, 20.0);
            if !name.eq_ignore_ascii_case(&active) && use_r.contains(cursor) {
                self.audio.play_button_click();
                self.apply_switched_offline(&name);
                return;
            }
            if total > 1 && del_r.contains(cursor) {
                self.audio.play_button_click();
                account_switcher::remove_name(&Game::game_dir(), &name);
                self.account_ui.accounts =
                    account_switcher::load_accounts(&Game::game_dir(), Some(&active));
                let max_p = self.account_ui.accounts.len().div_ceil(PER_PAGE).saturating_sub(1);
                self.account_ui.page = self.account_ui.page.min(max_p);
                self.account_ui.status = Some((false, format!("Removed {name}")));
                return;
            }
        }
    }

    pub(super) fn account_switcher_key_code(
        &mut self,
        key: KeyCode,
        shortcut: Option<crate::game::EditShortcut>,
        text: Option<&str>,
    ) {
        if key == KeyCode::Escape {
            self.close_account_switcher();
            return;
        }
        if matches!(key, KeyCode::Enter | KeyCode::NumpadEnter) {
            let raw = self.account_ui.input.value.clone();
            if !raw.trim().is_empty() {
                self.apply_switched_offline(&raw);
            }
            return;
        }
        let ctrl = self.has_control_down_with_quirk();
        let shift = self.has_shift_down();
        let types_text = self.types_text();
        if !self.account_ui.input.focused {
            return;
        }
        if let Some(shortcut) = shortcut {
            self.account_ui.input.shortcut(shortcut, &mut self.clipboard);
        } else if !self.account_ui.input.key(key, ctrl, shift)
            && types_text
            && let Some(text) = text
        {
            self.account_switcher_type(text);
        }
    }

    pub(super) fn account_switcher_type(&mut self, typed: &str) {
        let allowed: String = typed
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if self.account_ui.input.focused && !allowed.is_empty() {
            self.account_ui.input.insert_text(&allowed);
        }
    }
}
