//! Docked panels on the right and the Properties inspector at the bottom.

use crate::i18n::tr;
use crate::app::{App, BottomPanel, TopPanel, ViewMode};
use crate::css::{self, Sheet};
use crate::data;
use crate::preview::parse_color;
use crate::settings::UserSnippet;
use crate::tools;
use egui::{Align, Color32, Layout, RichText, Vec2};
use std::path::{Path, PathBuf};

fn tab_row<T: PartialEq + Copy>(ui: &mut egui::Ui, current: &mut T, tabs: &[(T, &str, bool)], accent: Color32) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        for (t, label, visible) in tabs {
            if !visible {
                continue;
            }
            let on = *current == *t;
            let txt = RichText::new(*label).size(12.5);
            let r = ui.add(egui::Button::new(if on { txt.strong() } else { txt }).frame(false));
            if on {
                let rr = r.rect;
                ui.painter().hline(rr.left()..=rr.right(), rr.bottom() + 2.0, egui::Stroke::new(2.0, accent));
            }
            if r.clicked() {
                *current = *t;
            }
        }
    });
    ui.add_space(3.0);
    ui.separator();
}

pub fn side_panels(app: &mut App, ui: &mut egui::Ui) {
    let accent = app.accent();
    let s = &app.settings;
    let top_any = s.panel_files || s.panel_assets || s.panel_snippets;
    let bottom_any = s.panel_insert || s.panel_css || s.panel_dom || s.panel_history;
    // keep the current tabs visible
    if !match app.top_panel {
        TopPanel::Files => s.panel_files,
        TopPanel::Assets => s.panel_assets,
        TopPanel::Snippets => s.panel_snippets,
    } {
        app.top_panel = if s.panel_files { TopPanel::Files } else if s.panel_assets { TopPanel::Assets } else { TopPanel::Snippets };
    }
    if !match app.bottom_panel {
        BottomPanel::Insert => s.panel_insert,
        BottomPanel::Css => s.panel_css,
        BottomPanel::Dom => s.panel_dom,
        BottomPanel::History => s.panel_history,
    } {
        app.bottom_panel = if s.panel_insert { BottomPanel::Insert } else if s.panel_css { BottomPanel::Css } else if s.panel_dom { BottomPanel::Dom } else { BottomPanel::History };
    }
    let total = ui.available_height();
    if top_any {
        let h = if bottom_any { total * 0.42 } else { total };
        egui::TopBottomPanel::top("top_group").resizable(bottom_any).default_height(h).height_range(120.0..=total - 120.0).frame(egui::Frame::NONE).show_inside(ui, |ui| {
            let tabs = [
                (TopPanel::Files, tr("Files"), app.settings.panel_files),
                (TopPanel::Assets, tr("Assets"), app.settings.panel_assets),
                (TopPanel::Snippets, tr("Snippets"), app.settings.panel_snippets),
            ];
            let mut cur = app.top_panel;
            tab_row(ui, &mut cur, &tabs, accent);
            app.top_panel = cur;
            match app.top_panel {
                TopPanel::Files => files_panel(app, ui),
                TopPanel::Assets => assets_panel(app, ui),
                TopPanel::Snippets => snippets_panel(app, ui),
            }
        });
    }
    if bottom_any {
        egui::CentralPanel::default().frame(egui::Frame::NONE.inner_margin(egui::Margin { left: 0, right: 0, top: 6, bottom: 0 })).show_inside(ui, |ui| {
            let tabs = [
                (BottomPanel::Insert, tr("Insert"), app.settings.panel_insert),
                (BottomPanel::Css, tr("CSS Designer"), app.settings.panel_css),
                (BottomPanel::Dom, tr("DOM"), app.settings.panel_dom),
                (BottomPanel::History, tr("History"), app.settings.panel_history),
            ];
            let mut cur = app.bottom_panel;
            tab_row(ui, &mut cur, &tabs, accent);
            app.bottom_panel = cur;
            match app.bottom_panel {
                BottomPanel::Insert => insert_panel(app, ui),
                BottomPanel::Css => css_panel(app, ui),
                BottomPanel::Dom => dom_panel(app, ui),
                BottomPanel::History => history_panel(app, ui),
            }
        });
    }
}

// ---------------- Files ----------------

fn files_panel(app: &mut App, ui: &mut egui::Ui) {
    let root = app.settings.site_root();
    ui.horizontal(|ui| {
        let current = app.settings.current_site.and_then(|i| app.settings.sites.get(i)).map(|s| s.name.clone()).unwrap_or(tr("No site").into());
        egui::ComboBox::from_id_salt("site_pick").selected_text(format!("🌐 {current}")).width(150.0).show_ui(ui, |ui| {
            for (i, s) in app.settings.sites.clone().iter().enumerate() {
                if ui.selectable_label(app.settings.current_site == Some(i), &s.name).clicked() {
                    app.settings.current_site = Some(i);
                    app.assets = None;
                    app.settings.save();
                }
            }
            ui.separator();
            if ui.button(tr("New Site...")).clicked() {
                app.dialogs.site = true;
                app.dialogs.site_edit = None;
                app.dialogs.site_name = tr("My Site").into();
            }
            if ui.button(tr("Manage Sites...")).clicked() {
                app.dialogs.manage_sites = true;
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(r) = &root {
                if ui.small_button("📁+").on_hover_text(tr("New folder")).clicked() {
                    app.dialogs.new_item = Some((app.selected_dir(r), true));
                    app.dialogs.new_item_text = "folder".into();
                }
                if ui.small_button("🗋+").on_hover_text(tr("New file")).clicked() {
                    app.dialogs.new_item = Some((app.selected_dir(r), false));
                    app.dialogs.new_item_text = "untitled.html".into();
                }
                if ui.small_button("⟳").on_hover_text(tr("Refresh")).clicked() {
                    app.assets = None;
                }
            }
        });
    });
    let Some(root) = root else {
        ui.add_space(20.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(tr("Set up a site to see its files here.")).weak());
            ui.add_space(6.0);
            if ui.button(tr("🌐  New Site...")).clicked() {
                app.dialogs.site = true;
                app.dialogs.site_edit = None;
                app.dialogs.site_name = tr("My Site").into();
            }
            ui.add_space(4.0);
            if ui.button(tr("📂  Use a folder...")).clicked() {
                if let Some(f) = rfd::FileDialog::new().pick_folder() {
                    app.dialogs.site_name = f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or(tr("Site").into());
                    app.dialogs.site_root = f.to_string_lossy().to_string();
                    app.dialogs.site_edit = None;
                    app.add_or_update_site();
                }
            }
        });
        return;
    };
    ui.label(RichText::new(root.to_string_lossy()).small().weak());
    egui::ScrollArea::vertical().id_salt("files_scroll").auto_shrink([false; 2]).show(ui, |ui| {
        app.expanded.insert(root.clone());
        file_tree(app, ui, &root, 0);
    });
}

impl App {
    pub fn selected_dir(&self, root: &Path) -> PathBuf {
        match &self.selected_file {
            Some(p) if p.is_dir() => p.clone(),
            Some(p) => p.parent().map(|x| x.to_path_buf()).unwrap_or(root.to_path_buf()),
            None => root.to_path_buf(),
        }
    }
}

fn file_icon(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
        "html" | "htm" | "dwt" | "php" | "shtml" => "🌐",
        "css" | "scss" | "less" | "sass" => "🎨",
        "js" | "json" | "mjs" => "⚙",
        "png" | "jpg" | "jpeg" | "gif" | "svg" | "webp" | "ico" | "bmp" => "🖼",
        "mp4" | "webm" | "mp3" | "wav" | "ogg" => "🎞",
        "md" | "txt" => "📝",
        _ => "🗋",
    }
}

fn file_tree(app: &mut App, ui: &mut egui::Ui, dir: &Path, depth: usize) {
    if depth > 12 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| !p.file_name().map(|n| n.to_string_lossy().starts_with('.')).unwrap_or(false)).collect();
    entries.sort_by_key(|p| (!p.is_dir(), p.file_name().map(|n| n.to_string_lossy().to_lowercase())));
    for p in entries {
        let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let is_dir = p.is_dir();
        let open = app.expanded.contains(&p);
        let selected = app.selected_file.as_ref() == Some(&p);
        let label = if is_dir { format!("{} 📁 {name}", if open { "▼" } else { "▶" }) } else { format!("   {} {name}", file_icon(&p)) };
        let r = ui.horizontal(|ui| {
            ui.add_space(depth as f32 * 14.0);
            ui.selectable_label(selected, label)
        }).inner;
        if r.clicked() {
            app.selected_file = Some(p.clone());
            if is_dir {
                if open {
                    app.expanded.remove(&p);
                } else {
                    app.expanded.insert(p.clone());
                }
            }
        }
        if r.double_clicked() && !is_dir {
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
            if ["png", "jpg", "jpeg", "gif", "webp", "bmp", "ico", "mp4", "mp3"].contains(&ext.as_str()) {
                ui.ctx().open_url(egui::OpenUrl::new_tab(format!("file:///{}", p.to_string_lossy().replace('\\', "/"))));
            } else {
                app.open_path(&p);
            }
        }
        r.context_menu(|ui| {
            if !is_dir && ui.button(tr("Open")).clicked() {
                app.open_path(&p);
                ui.close_menu();
            }
            let folder = if is_dir { p.clone() } else { p.parent().map(|x| x.to_path_buf()).unwrap_or_default() };
            if ui.button(tr("New File...")).clicked() {
                app.dialogs.new_item = Some((folder.clone(), false));
                app.dialogs.new_item_text = "untitled.html".into();
                ui.close_menu();
            }
            if ui.button(tr("New Folder...")).clicked() {
                app.dialogs.new_item = Some((folder.clone(), true));
                app.dialogs.new_item_text = "folder".into();
                ui.close_menu();
            }
            if ui.button(tr("Rename...")).clicked() {
                app.dialogs.rename = Some(p.clone());
                app.dialogs.rename_text = name.clone();
                ui.close_menu();
            }
            if ui.button(tr("Delete...")).clicked() {
                app.dialogs.delete_path = Some(p.clone());
                ui.close_menu();
            }
            ui.separator();
            if !is_dir {
                let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                if app.active.is_some() && ui.button(tr("Insert link to this file")).clicked() {
                    let dir = app.doc().and_then(|d| d.dir());
                    let rel = tools::relative_url(dir.as_deref(), &p);
                    let code = if ["png", "jpg", "jpeg", "gif", "svg", "webp"].contains(&ext.as_str()) { format!("<img src=\"{rel}\" alt=\"\">|") } else if ext == "css" { format!("<link href=\"{rel}\" rel=\"stylesheet\">|") } else if ext == "js" { format!("<script src=\"{rel}\"></script>|") } else { format!("<a href=\"{rel}\">{{sel}}|</a>") };
                    app.insert_code(&code, tr("Insert Link"));
                    ui.close_menu();
                }
            }
            if ui.button(tr("Copy Path")).clicked() {
                ui.ctx().copy_text(p.to_string_lossy().to_string());
                ui.close_menu();
            }
        });
        if is_dir && open {
            file_tree(app, ui, &p, depth + 1);
        }
    }
}

// ---------------- Assets ----------------

fn assets_panel(app: &mut App, ui: &mut egui::Ui) {
    let Some(root) = app.site_root() else {
        ui.label(RichText::new(tr("Set up a site (or save the page) to list its assets.")).weak());
        return;
    };
    if app.assets.as_ref().map(|(r, _)| r != &root).unwrap_or(true) {
        let a = tools::collect_assets(&root);
        app.assets = Some((root.clone(), a));
    }
    ui.horizontal(|ui| {
        for (i, l) in [tr("🖼 Images"), tr("🎨 Colors"), tr("🔗 URLs"), tr("🎞 Media"), tr("⚙ Scripts")].iter().enumerate() {
            ui.selectable_value(&mut app.asset_tab, i, RichText::new(*l).size(12.0));
        }
        if ui.small_button("⟳").clicked() {
            app.assets = None;
        }
    });
    ui.separator();
    let Some((_, assets)) = &app.assets else { return };
    let mut insert: Option<String> = None;
    let dir = app.doc().and_then(|d| d.dir());
    egui::ScrollArea::vertical().id_salt("assets_scroll").auto_shrink([false; 2]).show(ui, |ui| {
        match app.asset_tab {
            0 | 3 | 4 => {
                let list = match app.asset_tab {
                    0 => &assets.images,
                    3 => &assets.media,
                    _ => &assets.scripts,
                };
                if list.is_empty() {
                    ui.label(RichText::new(tr("None found in this site.")).weak());
                }
                for p in list {
                    let rel = p.strip_prefix(&root).unwrap_or(p).to_string_lossy().replace('\\', "/");
                    let r = ui.selectable_label(false, format!("{} {rel}", file_icon(p))).on_hover_text(tr("Double-click to insert"));
                    if r.double_clicked() {
                        let url = tools::relative_url(dir.as_deref(), p);
                        insert = Some(match app.asset_tab {
                            0 => format!("<img src=\"{url}\" alt=\"\">|"),
                            3 => format!("<video src=\"{url}\" controls></video>|"),
                            _ => format!("<script src=\"{url}\"></script>|"),
                        });
                    }
                }
            }
            1 => {
                if assets.colors.is_empty() {
                    ui.label(RichText::new(tr("No colours found.")).weak());
                }
                for c in &assets.colors {
                    ui.horizontal(|ui| {
                        let col = parse_color(c).unwrap_or(Color32::GRAY);
                        let (r, _) = ui.allocate_exact_size(Vec2::new(16.0, 16.0), egui::Sense::hover());
                        ui.painter().rect_filled(r, 3.0, col);
                        if ui.selectable_label(false, RichText::new(c).monospace()).on_hover_text(tr("Click to insert")).clicked() {
                            insert = Some(format!("{c}|"));
                        }
                    });
                }
            }
            _ => {
                if assets.urls.is_empty() {
                    ui.label(RichText::new(tr("No web addresses found.")).weak());
                }
                for u in &assets.urls {
                    if ui.selectable_label(false, RichText::new(u).small()).on_hover_text(tr("Click to insert a link")).clicked() {
                        insert = Some(format!("<a href=\"{u}\">{{sel}}|</a>"));
                    }
                }
            }
        }
    });
    if let Some(code) = insert {
        app.insert_code(&code, tr("Insert Asset"));
    }
}

// ---------------- Snippets ----------------

fn snippets_panel(app: &mut App, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut app.snip_filter).hint_text(tr("🔍 Filter snippets")).desired_width(ui.available_width() - 70.0));
        if ui.small_button("➕").on_hover_text(tr("New snippet")).clicked() {
            let sel = app.doc().map(|d| d.selected_text()).unwrap_or_default();
            app.dialogs.new_snippet = true;
            app.dialogs.snip_edit = None;
            app.dialogs.snip_name = tr("New Snippet").into();
            app.dialogs.snip_desc.clear();
            app.dialogs.snip_before = sel;
            app.dialogs.snip_after.clear();
            app.dialogs.snip_wrap = false;
        }
        let can_insert = app.snip_selected.is_some();
        if ui.add_enabled(can_insert, egui::Button::new(tr("Insert")).small()).on_hover_text(tr("Insert")).clicked() {
            insert_snippet(app);
        }
    });
    let f = app.snip_filter.to_lowercase();
    // preview area height
    let total = ui.available_height();
    let list_h = (total - 110.0).max(80.0);
    let mut chosen = None;
    let mut insert_now = false;
    egui::ScrollArea::vertical().id_salt("snip_scroll").max_height(list_h).auto_shrink([false; 2]).show(ui, |ui| {
        let mut folders: Vec<String> = data::SNIPPET_FOLDERS.iter().map(|s| s.to_string()).collect();
        for u in &app.settings.user_snippets {
            if !folders.contains(&u.folder) {
                folders.insert(0, u.folder.clone());
            }
        }
        for folder in folders {
            let builtin: Vec<(usize, &data::Snippet)> = data::SNIPPETS.iter().enumerate().filter(|(_, s)| s.folder == folder && (f.is_empty() || s.name.to_lowercase().contains(&f) || s.description.to_lowercase().contains(&f))).collect();
            let user: Vec<(usize, &UserSnippet)> = app.settings.user_snippets.iter().enumerate().filter(|(_, s)| s.folder == folder && (f.is_empty() || s.name.to_lowercase().contains(&f))).collect();
            if builtin.is_empty() && user.is_empty() {
                continue;
            }
            egui::CollapsingHeader::new(format!("📁 {}", crate::i18n::tr_dyn(&folder))).id_salt(("snipf", &folder)).default_open(!f.is_empty()).show(ui, |ui| {
                for (i, s) in user {
                    let sel = app.snip_selected == Some((true, i));
                    let r = ui.selectable_label(sel, format!("✏ {}", s.name));
                    if r.clicked() {
                        chosen = Some((true, i));
                    }
                    if r.double_clicked() {
                        chosen = Some((true, i));
                        insert_now = true;
                    }
                }
                for (i, s) in builtin {
                    let sel = app.snip_selected == Some((false, i));
                    let r = ui.selectable_label(sel, format!("{} {}", if s.after.is_empty() { "≡" } else { "⎘" }, tr(s.name))).on_hover_text(tr(s.description));
                    if r.clicked() {
                        chosen = Some((false, i));
                    }
                    if r.double_clicked() {
                        chosen = Some((false, i));
                        insert_now = true;
                    }
                }
            });
        }
    });
    if let Some(c) = chosen {
        app.snip_selected = Some(c);
    }
    if insert_now {
        insert_snippet(app);
    }
    ui.separator();
    if let Some((user, i)) = app.snip_selected {
        let (name, desc, code) = if user {
            match app.settings.user_snippets.get(i) {
                Some(s) => (s.name.clone(), s.description.clone(), format!("{}{}", s.before, s.after)),
                None => return,
            }
        } else {
            let s = &data::SNIPPETS[i];
            (tr(s.name).to_string(), tr(s.description).to_string(), format!("{}{}", s.before, s.after))
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new(name).strong());
            if user {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.small_button("🗑").on_hover_text(tr("Delete snippet")).clicked() {
                        app.settings.user_snippets.remove(i);
                        app.snip_selected = None;
                        app.settings.save();
                    }
                    if ui.small_button("✏").on_hover_text(tr("Edit snippet")).clicked() {
                        let s = app.settings.user_snippets[i].clone();
                        app.dialogs.new_snippet = true;
                        app.dialogs.snip_edit = Some(i);
                        app.dialogs.snip_name = s.name;
                        app.dialogs.snip_desc = s.description;
                        app.dialogs.snip_folder = s.folder;
                        app.dialogs.snip_before = s.before;
                        app.dialogs.snip_wrap = !s.after.is_empty();
                        app.dialogs.snip_after = s.after;
                    }
                });
            }
        });
        if !desc.is_empty() {
            ui.label(RichText::new(desc).small().weak());
        }
        egui::ScrollArea::vertical().id_salt("snip_preview").max_height(70.0).show(ui, |ui| {
            ui.label(RichText::new(code).monospace().size(11.0));
        });
    } else {
        ui.label(RichText::new(tr("Pick a snippet to preview it. Double-click inserts it.")).small().weak());
    }
}

fn insert_snippet(app: &mut App) {
    let Some((user, i)) = app.snip_selected else { return };
    let (before, after) = if user {
        match app.settings.user_snippets.get(i) {
            Some(s) => (s.before.clone(), s.after.clone()),
            None => return,
        }
    } else {
        (data::SNIPPETS[i].before.to_string(), data::SNIPPETS[i].after.to_string())
    };
    let code = if after.is_empty() { format!("{}|", before.replace('|', "¦")) } else { format!("{}{{sel}}|{}", before.replace('|', "¦"), after.replace('|', "¦")) };
    app.insert_code(&code, tr("Insert Snippet"));
    // restore any literal bars the snippet contained
    if let Some(d) = app.doc_mut() {
        if d.text.contains('¦') {
            let t = d.text.replace('¦', "|");
            d.text = t;
            d.refresh_dom();
        }
    }
}

// ---------------- Insert ----------------

fn insert_panel(app: &mut App, ui: &mut egui::Ui) {
    let n_cats = data::INSERT.len();
    ui.horizontal(|ui| {
        let name = if app.insert_cat >= n_cats { tr("Favorites") } else { tr(data::INSERT[app.insert_cat].name) };
        egui::ComboBox::from_id_salt("insert_cat").selected_text(name).width(170.0).show_ui(ui, |ui| {
            for (i, c) in data::INSERT.iter().enumerate() {
                ui.selectable_value(&mut app.insert_cat, i, tr(c.name));
            }
            ui.selectable_value(&mut app.insert_cat, n_cats, tr("Favorites"));
        });
        ui.add(egui::TextEdit::singleline(&mut app.insert_filter).hint_text("🔍").desired_width(ui.available_width()));
    });
    ui.add_space(2.0);
    let f = app.insert_filter.to_lowercase();
    let mut do_insert: Option<(&'static str, &'static str)> = None;
    let mut fav_toggle: Option<String> = None;
    egui::ScrollArea::vertical().id_salt("insert_scroll").auto_shrink([false; 2]).show(ui, |ui| {
        let items: Vec<(&data::InsertItem, &str)> = if app.insert_cat >= n_cats {
            data::INSERT.iter().flat_map(|c| c.items.iter().map(move |i| (i, c.name))).filter(|(i, c)| app.settings.favorites.contains(&format!("{c}/{}", i.label))).collect()
        } else {
            let c = &data::INSERT[app.insert_cat];
            c.items.iter().map(|i| (i, c.name)).collect()
        };
        if items.is_empty() {
            ui.label(RichText::new(tr("Right-click any object in the other categories to add it to Favorites.")).weak());
        }
        for (it, cat) in items {
            if !f.is_empty() && !it.label.to_lowercase().contains(&f) && !tr(it.label).to_lowercase().contains(&f) {
                continue;
            }
            let key = format!("{cat}/{}", it.label);
            let fav = app.settings.favorites.contains(&key);
            let r = ui.add_sized(
                [ui.available_width(), 26.0],
                egui::Button::new(RichText::new(format!("{:<3}  {}{}", it.icon, tr(it.label), if fav { "  ★" } else { "" }))).frame(false).wrap_mode(egui::TextWrapMode::Truncate),
            );
            let r = if it.tip.is_empty() { r } else { r.on_hover_text(tr(it.tip)) };
            if r.clicked() {
                do_insert = Some((it.code, it.label));
            }
            r.context_menu(|ui| {
                if ui.button(if fav { tr("Remove from Favorites") } else { tr("Add to Favorites") }).clicked() {
                    fav_toggle = Some(key.clone());
                    ui.close_menu();
                }
            });
        }
    });
    if let Some(k) = fav_toggle {
        if let Some(p) = app.settings.favorites.iter().position(|x| x == &k) {
            app.settings.favorites.remove(p);
        } else {
            app.settings.favorites.push(k);
        }
        app.settings.save();
    }
    if let Some((code, label)) = do_insert {
        match label {
            "Image" => app.insert_image_dialog(),
            "Table" => app.dialogs.table = true,
            _ => app.insert_code(code, &format!("Insert {label}")),
        }
    }
}

// ---------------- CSS Designer ----------------

#[derive(Clone)]
struct CssSource {
    label: String,
    text: String,
    file: Option<PathBuf>,
    base: usize, // byte offset of the sheet inside the page (embedded styles)
}

fn css_sources(app: &mut App) -> Vec<CssSource> {
    let mut v = vec![];
    let Some(d) = app.doc() else { return v };
    if d.lang == crate::highlight::Lang::Css {
        v.push(CssSource { label: d.title(), text: d.text.clone(), file: None, base: 0 });
        return v;
    }
    let styles: Vec<(usize, String)> = d.dom.all_tags("style").into_iter().map(|s| (d.dom.nodes[s].open_end, d.dom.nodes[s].text.clone())).collect();
    for (k, (base, text)) in styles.into_iter().enumerate() {
        v.push(CssSource { label: format!("<style> {}", k + 1), text, file: None, base });
    }
    for (p, t) in app.linked_css() {
        v.push(CssSource { label: p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default(), text: t, file: Some(p), base: 0 });
    }
    v
}

fn apply_css_edit(app: &mut App, src: &CssSource, f: impl FnOnce(&str) -> String) {
    match &src.file {
        Some(p) => {
            let p = p.clone();
            app.edit_stylesheet(&p, f);
            app.style_cache = None;
        }
        None => {
            let Some(d) = app.doc_mut() else { return };
            let end = src.base + src.text.len();
            if end > d.text.len() {
                return;
            }
            let new = f(&src.text);
            let mut t = d.text.clone();
            t.replace_range(src.base..end, &new);
            let before = std::mem::take(&mut d.text);
            d.checkpoint(tr("CSS Designer"), &before, d.cursor);
            d.text = t;
            d.refresh_dom();
        }
    }
}

fn css_panel(app: &mut App, ui: &mut egui::Ui) {
    if app.active.is_none() {
        ui.label(RichText::new(tr("Open a page to see its styles.")).weak());
        return;
    }
    let sources = css_sources(app);
    if app.css.source >= sources.len().max(1) {
        app.css.source = 0;
    }
    let accent = app.accent();
    let head = |ui: &mut egui::Ui, t: &str| {
        ui.label(RichText::new(t).small().strong().color(accent));
    };
    // Sources
    ui.horizontal(|ui| {
        head(ui, tr("SOURCES"));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.menu_button("➕", |ui| {
                if ui.button(tr("Create a new CSS file...")).clicked() {
                    ui.close_menu();
                    app.dialogs.new_css_file = true;
                }
                if ui.button(tr("Attach existing CSS file...")).clicked() {
                    ui.close_menu();
                    let mut dlg = rfd::FileDialog::new().add_filter(tr("CSS"), &["css"]);
                    if let Some(r) = app.doc().and_then(|d| d.dir()) {
                        dlg = dlg.set_directory(r);
                    }
                    if let Some(p) = dlg.pick_file() {
                        let dir = app.doc().and_then(|d| d.dir());
                        let rel = tools::relative_url(dir.as_deref(), &p);
                        crate::ui_main::add_to_head(app, &format!("<link href=\"{rel}\" rel=\"stylesheet\" type=\"text/css\">"));
                    }
                }
                if ui.button(tr("Define in page")).clicked() {
                    ui.close_menu();
                    crate::ui_main::add_to_head(app, "<style>\n</style>");
                }
            });
        });
    });
    if sources.is_empty() {
        ui.label(RichText::new(tr("No styles yet — use ➕ to add a style sheet.")).weak());
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for (i, s) in sources.iter().enumerate() {
            if ui.selectable_label(app.css.source == i, &s.label).clicked() {
                app.css.source = i;
                app.css.selector = None;
                app.css.media = None;
            }
        }
    });
    let src = sources[app.css.source].clone();
    let sheet = Sheet::parse(&src.text);
    ui.separator();
    // @Media
    ui.horizontal(|ui| {
        head(ui, tr("@MEDIA"));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.small_button("➕").on_hover_text(tr("Add media query")).clicked() {
                app.dialogs.new_media = true;
                app.dialogs.new_media_text = "(max-width: 768px)".into();
            }
        });
    });
    ui.horizontal_wrapped(|ui| {
        if ui.selectable_label(app.css.media.is_none(), tr("GLOBAL")).clicked() {
            app.css.media = None;
            app.css.selector = None;
        }
        for m in &sheet.medias {
            if ui.selectable_label(app.css.media.as_ref() == Some(m), RichText::new(m).small()).clicked() {
                app.css.media = Some(m.clone());
                app.css.selector = None;
            }
        }
    });
    ui.separator();
    // Selectors
    ui.horizontal(|ui| {
        head(ui, tr("SELECTORS"));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.small_button("➖").on_hover_text(tr("Remove selector")).clicked() {
                if let Some(si) = app.css.selector {
                    if let Some(r) = sheet.rules.get(si) {
                        let (s0, e0) = (r.sel_start, r.body_end + 1);
                        apply_css_edit(app, &src, |t| {
                            let mut t = t.to_string();
                            t.replace_range(s0..e0.min(t.len()), "");
                            t
                        });
                        app.css.selector = None;
                    }
                }
            }
            if ui.small_button("➕").on_hover_text(tr("Add selector")).clicked() {
                // suggest one for the selected element
                let sug = app.current_element().and_then(|e| {
                    let n = &app.doc()?.dom.nodes[e];
                    Some(n.attr("id").map(|i| format!("#{i}")).or_else(|| n.classes().first().map(|c| format!(".{c}"))).unwrap_or_else(|| n.tag.clone()))
                });
                app.dialogs.new_selector = true;
                app.dialogs.new_selector_text = sug.unwrap_or_else(|| ".new-class".into());
            }
        });
    });
    ui.add(egui::TextEdit::singleline(&mut app.css.filter).hint_text(tr("🔍 Filter CSS rules")).desired_width(f32::INFINITY));
    let f = app.css.filter.to_lowercase();
    let sel_el = app.current_element();
    let rules: Vec<(usize, &css::Rule)> = sheet.rules.iter().enumerate().filter(|(_, r)| r.media == app.css.media && (f.is_empty() || r.selector.to_lowercase().contains(&f))).collect();
    egui::ScrollArea::vertical().id_salt("css_sel").max_height(110.0).auto_shrink([false, true]).show(ui, |ui| {
        for (i, r) in &rules {
            let applies = match (sel_el, app.doc()) {
                (Some(e), Some(d)) => css::selector_list_matches(&d.dom, e, &r.selector).is_some(),
                _ => false,
            };
            let mut txt = RichText::new(&r.selector).monospace().size(12.0);
            if applies {
                txt = txt.color(accent);
            }
            if ui.selectable_label(app.css.selector == Some(*i), txt).on_hover_text(if applies { tr("Applies to the selected element") } else { "" }).clicked() {
                app.css.selector = Some(*i);
            }
        }
        if rules.is_empty() {
            ui.label(RichText::new(tr("No rules here.")).weak());
        }
    });
    ui.separator();
    // Properties
    ui.horizontal(|ui| {
        head(ui, tr("PROPERTIES"));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.checkbox(&mut app.css.show_set, tr("Show Set"));
        });
    });
    let Some(si) = app.css.selector.filter(|&s| s < sheet.rules.len()) else {
        ui.label(RichText::new(tr("Pick a selector to edit its properties.")).weak());
        return;
    };
    let rule = sheet.rules[si].clone();
    let mut edit: Option<(String, String)> = None;
    egui::ScrollArea::vertical().id_salt("css_props").auto_shrink([false; 2]).show(ui, |ui| {
        ui.label(RichText::new(format!("{} {{ }}", rule.selector)).monospace().weak());
        let set: Vec<&css::Decl> = rule.decls.iter().collect();
        let mut shown = std::collections::HashSet::new();
        for (group, props) in css::PROPERTY_GROUPS {
            let in_group: Vec<&str> = props.iter().copied().filter(|p| !app.css.show_set || set.iter().any(|d| d.prop == *p)).collect();
            if in_group.is_empty() {
                continue;
            }
            egui::CollapsingHeader::new(RichText::new(*group).strong()).id_salt(("cssg", *group)).default_open(true).show(ui, |ui| {
                egui::Grid::new(("cssgrid", *group)).num_columns(2).spacing([8.0, 3.0]).show(ui, |ui| {
                    for p in in_group {
                        shown.insert(p.to_string());
                        let cur = set.iter().find(|d| d.prop == p).map(|d| d.value.clone()).unwrap_or_default();
                        prop_row(ui, p, &cur, &mut edit);
                        ui.end_row();
                    }
                });
            });
        }
        let others: Vec<&&css::Decl> = set.iter().filter(|d| !shown.contains(&d.prop)).collect();
        if !others.is_empty() {
            egui::CollapsingHeader::new(RichText::new(tr("Other")).strong()).default_open(true).show(ui, |ui| {
                egui::Grid::new("cssgrid_other").num_columns(2).spacing([8.0, 3.0]).show(ui, |ui| {
                    for d in others {
                        prop_row(ui, &d.prop, &d.value, &mut edit);
                        ui.end_row();
                    }
                });
            });
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut app.css.add_prop).hint_text("property").desired_width(110.0));
            ui.label(":");
            ui.add(egui::TextEdit::singleline(&mut app.css.add_value).hint_text("value").desired_width(100.0));
            if ui.button(tr("Add")).clicked() && !app.css.add_prop.trim().is_empty() {
                edit = Some((app.css.add_prop.trim().to_string(), app.css.add_value.trim().to_string()));
                app.css.add_prop.clear();
                app.css.add_value.clear();
            }
        });
    });
    if let Some((prop, value)) = edit {
        let (bs, be) = (rule.body_start, rule.body_end);
        apply_css_edit(app, &src, |t| {
            let mut t = t.to_string();
            if be <= t.len() {
                let body = t[bs..be].to_string();
                let nb = css::set_decl_in_body(&body, &prop, &value);
                t.replace_range(bs..be, &nb);
            }
            t
        });
    }
}

fn prop_row(ui: &mut egui::Ui, prop: &str, cur: &str, edit: &mut Option<(String, String)>) {
    ui.label(RichText::new(prop).monospace().size(12.0));
    ui.horizontal(|ui| {
        let mut v = cur.to_string();
        if prop.contains("color") || prop == "background" {
            let mut c = parse_color(&v).unwrap_or(Color32::TRANSPARENT);
            if ui.color_edit_button_srgba(&mut c).changed() {
                v = format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b());
                *edit = Some((prop.to_string(), v.clone()));
            }
        }
        let id = ui.id().with(("cssv", prop));
        let mut buf = ui.data_mut(|d| d.get_temp::<String>(id)).unwrap_or_else(|| cur.to_string());
        let r = ui.add(egui::TextEdit::singleline(&mut buf).desired_width(130.0).font(egui::TextStyle::Monospace));
        if r.has_focus() {
            ui.data_mut(|d| d.insert_temp(id, buf.clone()));
        } else {
            ui.data_mut(|d| d.remove::<String>(id));
        }
        if r.lost_focus() && buf != cur {
            *edit = Some((prop.to_string(), buf.clone()));
            ui.data_mut(|d| d.remove::<String>(id));
        }
        if !cur.is_empty() && ui.small_button("×").on_hover_text(tr("Remove")).clicked() {
            *edit = Some((prop.to_string(), String::new()));
        }
    });
}

// ---------------- DOM ----------------

fn dom_panel(app: &mut App, ui: &mut egui::Ui) {
    let Some(d) = app.doc() else {
        ui.label(RichText::new(tr("Open a page to see its structure.")).weak());
        return;
    };
    if !d.is_markup() {
        ui.label(RichText::new(tr("The DOM panel works with HTML pages.")).weak());
        return;
    }
    let sel = app.current_element();
    let mut action: Option<(u8, usize)> = None; // 0 select, 1 delete, 2 duplicate, 3 unwrap, 4 wrap div
    egui::ScrollArea::both().id_salt("dom_scroll").auto_shrink([false; 2]).show(ui, |ui| {
        let root_kids: Vec<usize> = d.dom.nodes[0].children.clone();
        for c in root_kids {
            dom_node(ui, &d.dom, c, sel, &mut action, 0);
        }
    });
    if let Some((k, i)) = action {
        match k {
            0 => {
                app.select_node(i);
            }
            1 => app.delete_element(i),
            2 => app.duplicate_element(i),
            3 => app.remove_tag_keep_content(i),
            _ => {
                if let Some(d) = app.doc_mut() {
                    let n = d.dom.nodes[i].clone();
                    let inner = d.text[n.start..n.end].to_string();
                    d.replace_range(tr("Wrap Tag"), n.start, n.end, &format!("<div>{inner}</div>"), None);
                }
            }
        }
    }
}

fn dom_node(ui: &mut egui::Ui, dom: &crate::html::Dom, idx: usize, sel: Option<usize>, action: &mut Option<(u8, usize)>, depth: usize) {
    let n = &dom.nodes[idx];
    if !n.is_element() {
        if n.is_text() && !n.text.trim().is_empty() && depth > 0 {
            ui.horizontal(|ui| {
                ui.add_space(depth as f32 * 12.0 + 14.0);
                let t: String = n.text.trim().chars().take(40).collect();
                ui.label(RichText::new(format!("\"{t}\"")).weak().size(11.5));
            });
        }
        return;
    }
    let kids: Vec<usize> = n.children.iter().copied().filter(|&c| dom.nodes[c].is_element() || (dom.nodes[c].is_text() && !dom.nodes[c].text.trim().is_empty())).collect();
    let is_sel = sel == Some(idx);
    let id = ui.make_persistent_id(("dom", idx, &n.tag));
    let open_default = depth < 3 || sel.map(|s| dom.path(s).contains(&idx)).unwrap_or(false);
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, open_default);
    if sel.map(|s| s != idx && dom.path(s).contains(&idx)).unwrap_or(false) {
        state.set_open(true);
    }
    let mut header = |ui: &mut egui::Ui| {
        let mut label = RichText::new(n.label()).monospace().size(12.0);
        if is_sel {
            label = label.strong();
        }
        let r = ui.selectable_label(is_sel, label);
        if r.clicked() {
            *action = Some((0, idx));
        }
        r.context_menu(|ui| {
            if ui.button(tr("Select")).clicked() {
                *action = Some((0, idx));
                ui.close_menu();
            }
            if ui.button(tr("Duplicate")).clicked() {
                *action = Some((2, idx));
                ui.close_menu();
            }
            if ui.button(tr("Wrap with <div>")).clicked() {
                *action = Some((4, idx));
                ui.close_menu();
            }
            if ui.button(tr("Remove tag (keep content)")).clicked() {
                *action = Some((3, idx));
                ui.close_menu();
            }
            if ui.button(tr("Delete")).clicked() {
                *action = Some((1, idx));
                ui.close_menu();
            }
        });
    };
    if kids.is_empty() || matches!(n.tag.as_str(), "script" | "style" | "title") {
        ui.horizontal(|ui| {
            ui.add_space(depth as f32 * 12.0 + 14.0);
            header(ui);
        });
    } else {
        let st = state.show_header(ui, |ui| {
            ui.add_space(depth as f32 * 12.0);
            header(ui);
        });
        st.body_unindented(|ui| {
            for c in kids {
                dom_node(ui, dom, c, sel, action, depth + 1);
            }
        });
    }
}

// ---------------- History ----------------

fn history_panel(app: &mut App, ui: &mut egui::Ui) {
    let Some(d) = app.doc() else {
        ui.label(RichText::new(tr("Open a document to see its history.")).weak());
        return;
    };
    let steps: Vec<String> = d.undo.iter().map(|s| s.label.clone()).collect();
    let redo: Vec<String> = d.redo.iter().rev().map(|s| s.label.clone()).collect();
    let mut go_back: Option<usize> = None;
    let mut go_fwd: Option<usize> = None;
    ui.label(RichText::new(tr("Click a step to go back to it.")).small().weak());
    egui::ScrollArea::vertical().id_salt("hist").auto_shrink([false; 2]).show(ui, |ui| {
        if ui.selectable_label(false, tr("● Opened document")).clicked() {
            go_back = Some(steps.len());
        }
        let n = steps.len();
        for (i, s) in steps.iter().enumerate() {
            // the step label describes the change made after this snapshot
            let is_last = i + 1 == n;
            if ui.selectable_label(is_last, format!("{}  {}", if is_last { "▶" } else { "•" }, crate::i18n::tr_dyn(s))).clicked() {
                go_back = Some(n - 1 - i);
            }
        }
        for (i, s) in redo.iter().enumerate() {
            if ui.selectable_label(false, RichText::new(format!("   {}", crate::i18n::tr_dyn(s))).weak()).clicked() {
                go_fwd = Some(i + 1);
            }
        }
    });
    if let Some(k) = go_back {
        if let Some(d) = app.doc_mut() {
            for _ in 0..k {
                d.undo();
            }
        }
    }
    if let Some(k) = go_fwd {
        if let Some(d) = app.doc_mut() {
            for _ in 0..k {
                d.redo();
            }
        }
    }
}

// ---------------- Properties inspector ----------------

pub fn properties(app: &mut App, ui: &mut egui::Ui) {
    ui.add_space(4.0);
    let Some(e) = app.current_element() else {
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("PROPERTIES")).small().strong().color(app.accent()));
            ui.label(RichText::new(tr("Click an element in the live view, the DOM panel or the code to edit it here.")).weak());
        });
        return;
    };
    let d = app.doc().unwrap();
    let n = d.dom.nodes[e].clone();
    let accent = app.accent();
    let mut changes: Vec<(String, Option<String>)> = vec![];
    let mut retag: Option<String> = None;
    let mut action: Option<&str> = None;
    let classes_known: Vec<String> = {
        let mut v: Vec<String> = vec![];
        for nn in &d.dom.nodes {
            for c in nn.classes() {
                if !v.iter().any(|x| x == c) {
                    v.push(c.to_string());
                }
            }
        }
        // classes from style sheets
        for s in d.dom.all_tags("style") {
            for r in Sheet::parse(&d.dom.nodes[s].text).rules {
                for part in r.selector.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_' || c == '.')) {
                    if let Some(c) = part.strip_prefix('.') {
                        if !c.is_empty() && !v.iter().any(|x| x == c) {
                            v.push(c.to_string());
                        }
                    }
                }
            }
        }
        v.sort();
        v
    };
    egui::ScrollArea::vertical().id_salt("props").auto_shrink([false; 2]).show(ui, |ui| {
        ui.horizontal(|ui| {
            egui::Frame::NONE.fill(accent).corner_radius(4).inner_margin(egui::Margin::symmetric(8, 2)).show(ui, |ui| {
                ui.label(RichText::new(format!("<{}>", n.tag)).monospace().color(Color32::WHITE));
            });
            ui.add_space(6.0);
            // Format
            let fmt_tags = ["p", "h1", "h2", "h3", "h4", "h5", "h6", "pre"];
            if fmt_tags.contains(&n.tag.as_str()) {
                ui.label(tr("Format"));
                let mut cur = n.tag.clone();
                egui::ComboBox::from_id_salt("fmt").selected_text(fmt_name(&cur)).width(110.0).show_ui(ui, |ui| {
                    for t in fmt_tags {
                        ui.selectable_value(&mut cur, t.to_string(), fmt_name(t));
                    }
                });
                if cur != n.tag {
                    retag = Some(cur);
                }
            }
            attr_field(ui, tr("ID"), "id", &n, 110.0, &mut changes);
            ui.label(tr("Class"));
            let cls = n.attr("class").unwrap_or("").to_string();
            let mut cls_edit = cls.clone();
            let r = ui.add(egui::TextEdit::singleline(&mut cls_edit).desired_width(130.0).id_salt(("cls", e)));
            if r.changed() {
                changes.push(("class".into(), if cls_edit.is_empty() { None } else { Some(cls_edit.clone()) }));
            }
            egui::ComboBox::from_id_salt("cls_pick").selected_text("").width(30.0).show_ui(ui, |ui| {
                for c in &classes_known {
                    let has = cls.split_whitespace().any(|x| x == c);
                    if ui.selectable_label(has, c).clicked() {
                        let mut parts: Vec<&str> = cls.split_whitespace().collect();
                        if has {
                            parts.retain(|x| x != c);
                        } else {
                            parts.push(c);
                        }
                        let v = parts.join(" ");
                        changes.push(("class".into(), if v.is_empty() { None } else { Some(v) }));
                    }
                }
            });
            ui.separator();
            if ui.button(RichText::new(tr("B")).strong()).on_hover_text(tr("Bold (Ctrl+B)")).clicked() {
                action = Some("bold");
            }
            if ui.button(RichText::new(tr("I")).italics()).on_hover_text(tr("Italic (Ctrl+I)")).clicked() {
                action = Some("italic");
            }
            if ui.button("☰").on_hover_text(tr("Unordered list")).clicked() {
                action = Some("ul");
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.small_button(tr("Page Properties...")).clicked() {
                    action = Some("page");
                }
                if ui.small_button("🗑").on_hover_text(tr("Delete element")).clicked() {
                    action = Some("delete");
                }
            });
        });
        ui.horizontal_wrapped(|ui| {
            match n.tag.as_str() {
                "a" => {
                    attr_field(ui, tr("Link"), "href", &n, 220.0, &mut changes);
                    if ui.small_button("📂").on_hover_text(tr("Browse for file")).clicked() {
                        action = Some("browse_href");
                    }
                    target_combo(ui, &n, &mut changes);
                    attr_field(ui, tr("Title"), "title", &n, 140.0, &mut changes);
                }
                "img" => {
                    attr_field(ui, tr("Src"), "src", &n, 200.0, &mut changes);
                    if ui.small_button("📂").on_hover_text(tr("Browse for image")).clicked() {
                        action = Some("browse_src");
                    }
                    attr_field(ui, "Alt", "alt", &n, 140.0, &mut changes);
                    attr_field(ui, tr("W"), "width", &n, 50.0, &mut changes);
                    attr_field(ui, tr("H"), "height", &n, 50.0, &mut changes);
                    attr_field(ui, tr("Title"), "title", &n, 110.0, &mut changes);
                }
                "input" | "button" | "textarea" | "select" => {
                    attr_field(ui, tr("Name"), "name", &n, 110.0, &mut changes);
                    if n.tag == "input" {
                        ui.label(tr("Type"));
                        let mut ty = n.attr("type").unwrap_or("text").to_string();
                        egui::ComboBox::from_id_salt("in_type").selected_text(&ty).width(90.0).show_ui(ui, |ui| {
                            for t in ["text", "email", "password", "url", "tel", "search", "number", "range", "color", "date", "time", "datetime-local", "month", "week", "checkbox", "radio", "file", "hidden", "submit", "reset", "button", "image"] {
                                ui.selectable_value(&mut ty, t.to_string(), t);
                            }
                        });
                        if Some(ty.as_str()) != n.attr("type") && !(n.attr("type").is_none() && ty == "text") {
                            changes.push(("type".into(), Some(ty)));
                        }
                    }
                    attr_field(ui, tr("Value"), "value", &n, 110.0, &mut changes);
                    attr_field(ui, tr("Placeholder"), "placeholder", &n, 120.0, &mut changes);
                    bool_attr(ui, tr("Required"), "required", &n, &mut changes);
                    bool_attr(ui, tr("Disabled"), "disabled", &n, &mut changes);
                }
                "form" => {
                    attr_field(ui, tr("Action"), "action", &n, 200.0, &mut changes);
                    ui.label(tr("Method"));
                    let mut m = n.attr("method").unwrap_or("get").to_ascii_lowercase();
                    egui::ComboBox::from_id_salt("form_m").selected_text(&m).width(70.0).show_ui(ui, |ui| {
                        ui.selectable_value(&mut m, "get".into(), tr("GET"));
                        ui.selectable_value(&mut m, "post".into(), tr("POST"));
                    });
                    if Some(m.as_str()) != n.attr("method").map(|x| x.to_ascii_lowercase()).as_deref() && !(n.attr("method").is_none() && m == "get") {
                        changes.push(("method".into(), Some(m)));
                    }
                }
                "table" | "td" | "th" => {
                    attr_field(ui, tr("Width"), "width", &n, 60.0, &mut changes);
                    if n.tag == "table" {
                        attr_field(ui, tr("Border"), "border", &n, 40.0, &mut changes);
                        attr_field(ui, tr("CellPad"), "cellpadding", &n, 40.0, &mut changes);
                        attr_field(ui, tr("CellSpace"), "cellspacing", &n, 40.0, &mut changes);
                        if ui.small_button(tr("➕ Row")).clicked() {
                            action = Some("row");
                        }
                    } else {
                        attr_field(ui, tr("Colspan"), "colspan", &n, 40.0, &mut changes);
                        attr_field(ui, tr("Rowspan"), "rowspan", &n, 40.0, &mut changes);
                        attr_field(ui, tr("Bg"), "bgcolor", &n, 70.0, &mut changes);
                    }
                }
                "video" | "audio" | "source" | "iframe" | "embed" => {
                    attr_field(ui, tr("Src"), "src", &n, 220.0, &mut changes);
                    if n.tag != "iframe" {
                        bool_attr(ui, tr("Controls"), "controls", &n, &mut changes);
                        bool_attr(ui, tr("Autoplay"), "autoplay", &n, &mut changes);
                        bool_attr(ui, tr("Loop"), "loop", &n, &mut changes);
                        bool_attr(ui, tr("Muted"), "muted", &n, &mut changes);
                    }
                    attr_field(ui, tr("W"), "width", &n, 50.0, &mut changes);
                    attr_field(ui, tr("H"), "height", &n, 50.0, &mut changes);
                }
                "link" | "script" => {
                    attr_field(ui, if n.tag == "link" { tr("Href") } else { tr("Src") }, if n.tag == "link" { "href" } else { "src" }, &n, 240.0, &mut changes);
                }
                "meta" => {
                    attr_field(ui, tr("Name"), "name", &n, 120.0, &mut changes);
                    attr_field(ui, tr("Content"), "content", &n, 260.0, &mut changes);
                }
                _ => {
                    attr_field(ui, tr("Title"), "title", &n, 140.0, &mut changes);
                    attr_field(ui, tr("Style"), "style", &n, 260.0, &mut changes);
                }
            }
        });
        // all attributes
        egui::CollapsingHeader::new(RichText::new(crate::i18n::trf("All attributes ({count})", &[("count", (n.attrs.len()).to_string())])).small()).id_salt("allattrs").show(ui, |ui| {
            egui::Grid::new("attrs_grid").num_columns(3).spacing([6.0, 2.0]).show(ui, |ui| {
                for (k, v) in &n.attrs {
                    ui.label(RichText::new(k).monospace());
                    let mut vv = v.clone();
                    if ui.add(egui::TextEdit::singleline(&mut vv).desired_width(260.0).id_salt(("aa", e, k))).changed() {
                        changes.push((k.clone(), Some(vv)));
                    }
                    if ui.small_button("×").clicked() {
                        changes.push((k.clone(), None));
                    }
                    ui.end_row();
                }
                ui.add(egui::TextEdit::singleline(&mut app.prop_attr_name).hint_text("attribute").desired_width(90.0));
                ui.add(egui::TextEdit::singleline(&mut app.prop_attr_value).hint_text("value").desired_width(260.0));
                if ui.small_button(tr("Add")).clicked() && !app.prop_attr_name.trim().is_empty() {
                    changes.push((app.prop_attr_name.trim().to_ascii_lowercase(), Some(app.prop_attr_value.clone())));
                    app.prop_attr_name.clear();
                    app.prop_attr_value.clear();
                }
                ui.end_row();
            });
        });
    });
    if let Some(t) = retag {
        app.retag(e, &t);
        return;
    }
    for (k, v) in changes {
        app.set_attribute(e, &k, v.as_deref());
    }
    match action {
        Some("bold") => app.wrap_selection("<strong>", "</strong>", tr("Bold")),
        Some("italic") => app.wrap_selection("<em>", "</em>", tr("Italic")),
        Some("ul") => app.insert_code("<ul>\n  <li>{sel}|</li>\n</ul>", tr("List")),
        Some("page") => app.open_page_properties(),
        Some("delete") => app.delete_element(e),
        Some("row") => {
            app.select_node(e);
            if let Some(d) = app.doc() {
                // put cursor in last row then add
                if let Some(tr) = d.dom.nodes.iter().enumerate().filter(|(i, x)| x.tag == "tr" && d.dom.path(*i).contains(&e)).map(|(i, _)| i).last() {
                    let n = d.dom.nodes[tr].clone();
                    let cells = n.children.iter().filter(|&&c| matches!(d.dom.nodes[c].tag.as_str(), "td" | "th")).count().max(1);
                    let ls = d.text[..n.start].rfind('\n').map(|p| p + 1).unwrap_or(0);
                    let indent: String = d.text[ls..n.start].chars().take_while(|c| c.is_whitespace()).collect();
                    let row = format!("\n{indent}<tr>{}</tr>", "<td>&nbsp;</td>".repeat(cells));
                    if let Some(dm) = app.doc_mut() {
                        dm.replace_range("Insert Row", n.end, n.end, &row, None);
                        dm.selected_node = Some(e);
                    }
                }
            }
        }
        Some(b @ ("browse_href" | "browse_src")) => {
            let mut dlg = rfd::FileDialog::new();
            if let Some(r) = app.doc().and_then(|d| d.dir()) {
                dlg = dlg.set_directory(r);
            }
            if let Some(p) = dlg.pick_file() {
                let dir = app.doc().and_then(|d| d.dir());
                let rel = tools::relative_url(dir.as_deref(), &p);
                app.set_attribute(e, if b == "browse_href" { "href" } else { "src" }, Some(&rel));
                app.images.clear();
            }
        }
        _ => {}
    }
    if app.view == ViewMode::Code {
        // nothing else: the code view already shows the change
    }
}

fn fmt_name(t: &str) -> &'static str {
    match t {
        "p" => tr("Paragraph"),
        "h1" => tr("Heading 1"),
        "h2" => tr("Heading 2"),
        "h3" => tr("Heading 3"),
        "h4" => tr("Heading 4"),
        "h5" => tr("Heading 5"),
        "h6" => tr("Heading 6"),
        "pre" => tr("Preformatted"),
        _ => tr("None"),
    }
}

fn attr_field(ui: &mut egui::Ui, label: &str, attr: &str, n: &crate::html::Node, w: f32, changes: &mut Vec<(String, Option<String>)>) {
    ui.label(label);
    let cur = n.attr(attr).unwrap_or("").to_string();
    let mut v = cur.clone();
    let r = ui.add(egui::TextEdit::singleline(&mut v).desired_width(w).id_salt(("attr", n.start, attr)));
    if r.changed() {
        changes.push((attr.to_string(), if v.is_empty() && attr != "alt" { None } else { Some(v) }));
    }
}

fn bool_attr(ui: &mut egui::Ui, label: &str, attr: &str, n: &crate::html::Node, changes: &mut Vec<(String, Option<String>)>) {
    let mut on = n.attr(attr).is_some();
    if ui.checkbox(&mut on, label).changed() {
        changes.push((attr.to_string(), if on { Some(String::new()) } else { None }));
    }
}

fn target_combo(ui: &mut egui::Ui, n: &crate::html::Node, changes: &mut Vec<(String, Option<String>)>) {
    ui.label(tr("Target"));
    let cur = n.attr("target").unwrap_or("").to_string();
    let mut v = cur.clone();
    egui::ComboBox::from_id_salt("target").selected_text(if v.is_empty() { "—" } else { &v }).width(80.0).show_ui(ui, |ui| {
        for t in ["", "_blank", "_self", "_parent", "_top"] {
            ui.selectable_value(&mut v, t.to_string(), if t.is_empty() { "—" } else { t });
        }
    });
    if v != cur {
        changes.push(("target".into(), if v.is_empty() { None } else { Some(v) }));
    }
}
