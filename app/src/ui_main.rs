//! Main window: menu bar, document bar, code view, live view, status bar, start screen.

use crate::i18n::tr;
use crate::app::{App, BottomPanel, TopPanel, ViewMode};
use crate::data;
use crate::doc::{byte_to_char, char_to_byte};
use crate::highlight;
use crate::preview::{self, Preview};
use crate::tools;
use egui::text::{CCursor, CCursorRange};
use egui::{Align, Color32, FontId, Key, Layout, Modifiers, RichText, Stroke, Vec2};

pub fn update(app: &mut App, ctx: &egui::Context) {
    // quitting with unsaved work
    if ctx.input(|i| i.viewport().close_requested()) && app.screenshot.is_none() && !app.quit_ok && app.docs.iter().any(|d| d.modified() && d.path.is_some()) {
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        app.dialogs.confirm_quit = true;
    }
    app.handle_shortcuts(ctx);
    if let Some(d) = app.doc_mut() {
        d.refresh_dom();
    }
    app.update_find_hits();

    menu_bar(app, ctx);
    status_bar(app, ctx);
    if app.settings.show_properties && app.doc().map(|d| d.is_markup()).unwrap_or(false) {
        egui::TopBottomPanel::bottom("properties")
            .resizable(true)
            .default_height(118.0)
            .min_height(60.0)
            .show(ctx, |ui| crate::ui_panels::properties(app, ui));
    }
    if app.results_open {
        egui::TopBottomPanel::bottom("results")
            .resizable(true)
            .default_height(150.0)
            .show(ctx, |ui| results_panel(app, ui));
    }
    if app.settings.show_panels {
        egui::SidePanel::right("panels")
            .resizable(true)
            .default_width(330.0)
            .min_width(240.0)
            .show(ctx, |ui| crate::ui_panels::side_panels(app, ui));
    }
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(ctx.style().visuals.panel_fill))
        .show(ctx, |ui| {
            if app.docs.is_empty() {
                start_screen(app, ui);
            } else {
                document_area(app, ui);
            }
        });
    crate::ui_dialogs::dialogs(app, ctx);
    toasts(app, ctx);
}

fn shortcut_text(s: &str) -> String {
    if cfg!(target_os = "macos") {
        s.replace("Ctrl+", "⌘").replace("Alt+", tr("Option+"))
    } else {
        s.to_string()
    }
}

fn item(ui: &mut egui::Ui, label: &str, sc: &str) -> bool {
    let b = egui::Button::new(label).shortcut_text(shortcut_text(sc));
    let r = ui.add(b);
    if r.clicked() {
        ui.close_menu();
        true
    } else {
        false
    }
}

fn item_on(ui: &mut egui::Ui, enabled: bool, label: &str, sc: &str) -> bool {
    let b = egui::Button::new(label).shortcut_text(shortcut_text(sc));
    let r = ui.add_enabled(enabled, b);
    if r.clicked() {
        ui.close_menu();
        true
    } else {
        false
    }
}

fn planned(ui: &mut egui::Ui, label: &str) {
    ui.add_enabled(false, egui::Button::new(label)).on_disabled_hover_text(tr("Planned for a later version"));
}

fn menu_bar(app: &mut App, ctx: &egui::Context) {
    egui::TopBottomPanel::top("menu").frame(egui::Frame::NONE.fill(ctx.style().visuals.extreme_bg_color).inner_margin(egui::Margin::symmetric(8, 4))).show(ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            logo(app, ui, 18.0);
            ui.add_space(4.0);
            let has_doc = app.active.is_some();
            let markup = app.doc().map(|d| d.is_markup()).unwrap_or(false);
            ui.menu_button(tr("File"), |ui| {
                if item(ui, tr("New..."), "Ctrl+N") { app.dialogs.new_doc = true; }
                if item(ui, tr("Open..."), "Ctrl+O") { app.open_dialog(); }
                ui.menu_button(tr("Open Recent"), |ui| {
                    if app.settings.recent.is_empty() {
                        ui.add_enabled(false, egui::Button::new(tr("No recent files")));
                    }
                    for p in app.settings.recent.clone() {
                        if ui.button(crate::settings::abbreviate_path(&p, crate::settings::RECENT_DISPLAY_LEN)).on_hover_text(p.to_string_lossy()).clicked() {
                            app.open_path(&p);
                            ui.close_menu();
                        }
                    }
                    ui.separator();
                    if ui.button(tr("Clear Recent Files")).clicked() { app.settings.recent.clear(); app.settings.save(); ui.close_menu(); }
                });
                ui.separator();
                if item_on(ui, has_doc, tr("Close"), "Ctrl+W") { if let Some(i) = app.active { app.request_close(i); } }
                if item_on(ui, has_doc, tr("Close All"), "Ctrl+Shift+W") { let n = app.docs.len(); for i in (0..n).rev() { app.request_close(i); } }
                if item_on(ui, has_doc, tr("Save"), "Ctrl+S") { app.save_active(); }
                if item_on(ui, has_doc, tr("Save As..."), "Ctrl+Shift+S") { if let Some(i) = app.active { app.save_doc(i, true); } }
                if item_on(ui, has_doc, tr("Save All"), "") { app.save_all(); }
                if item_on(ui, markup, tr("Save as Template..."), "") { app.dialogs.save_template = true; }
                if item_on(ui, has_doc, tr("Revert"), "") { app.revert(); }
                ui.separator();
                if item_on(ui, markup, tr("Attach Style Sheet..."), "") { attach_stylesheet(app); }
                ui.menu_button(tr("Import"), |ui| {
                    if ui.button(tr("Tabular Data (CSV)...")).clicked() { ui.close_menu(); import_csv(app); }
                    planned(ui, tr("Word Document..."));
                    planned(ui, tr("Excel Document..."));
                });
                ui.menu_button(tr("Export"), |ui| {
                    if ui.add_enabled(markup, egui::Button::new(tr("Table as CSV..."))).clicked() { ui.close_menu(); export_table_csv(app); }
                });
                if item_on(ui, has_doc, tr("Preview in Browser"), "F12") { app.preview_in_browser(ui.ctx()); }
                ui.menu_button(tr("Validate"), |ui| {
                    if ui.add_enabled(markup, egui::Button::new(tr("Validate Current Document"))).clicked() { ui.close_menu(); validate_current(app); }
                });
                planned(ui, tr("Compare with Remote Server"));
                if item_on(ui, markup, tr("Page Properties..."), "") { app.open_page_properties(); }
                ui.separator();
                if item(ui, tr("Exit"), "") { ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close); }
            });
            ui.menu_button(tr("Edit"), |ui| {
                let (can_undo, can_redo) = app.doc().map(|d| (!d.undo.is_empty(), !d.redo.is_empty())).unwrap_or((false, false));
                if item_on(ui, can_undo, tr("Undo"), "Ctrl+Z") { if let Some(d) = app.doc_mut() { d.undo(); } }
                if item_on(ui, can_redo, tr("Redo"), "Ctrl+Y") { if let Some(d) = app.doc_mut() { d.redo(); } }
                ui.separator();
                if item_on(ui, has_doc, tr("Cut"), "Ctrl+X") { cut_copy(app, ui.ctx(), true); }
                if item_on(ui, has_doc, tr("Copy"), "Ctrl+C") { cut_copy(app, ui.ctx(), false); }
                if item_on(ui, has_doc, tr("Paste"), "Ctrl+V") { app.focus_editor = true; app.toast(tr("Press Ctrl+V in the code view to paste")); }
                if item_on(ui, has_doc, tr("Select All"), "Ctrl+A") { if let Some(d) = app.doc_mut() { d.pending_select = Some((0, d.text.len())); } app.focus_editor = true; }
                if item_on(ui, markup, tr("Select Parent Tag"), "Ctrl+[") { app.select_parent_tag(); }
                if item_on(ui, markup, tr("Select Child"), "Ctrl+]") { app.select_child_tag(); }
                if item_on(ui, markup, tr("Delete Tag"), "") { if let Some(e) = app.current_element() { app.remove_tag_keep_content(e); } }
                if item_on(ui, markup, tr("Duplicate"), "") { if let Some(e) = app.current_element() { app.duplicate_element(e); } }
                if item_on(ui, has_doc, tr("Duplicate Line"), "Ctrl+D") { app.duplicate_line(); }
                ui.separator();
                if item_on(ui, has_doc, tr("Go to Line..."), "Ctrl+G") { app.dialogs.goto = true; app.dialogs.goto_text.clear(); }
                if item_on(ui, has_doc, tr("Show Code Hints"), "Ctrl+Space") { app.open_hints(true); }
                if item_on(ui, markup, tr("Quick Tag Editor"), "Ctrl+T") {
                    if let Some(e) = app.current_element() { let d = app.doc().unwrap(); app.dialogs.quick_tag_text = d.text[d.dom.nodes[e].start..d.dom.nodes[e].open_end].to_string(); app.dialogs.quick_tag = true; }
                }
                ui.menu_button(tr("Link"), |ui| {
                    if ui.button(tr("Make Link...")).clicked() { ui.close_menu(); app.dialogs.link = true; app.dialogs.link_text = "#".into(); }
                    if ui.button(tr("Remove Link")).clicked() {
                        ui.close_menu();
                        if let Some(e) = app.current_element() {
                            let d = app.doc().unwrap();
                            let a = d.dom.path(e).into_iter().rev().find(|&x| d.dom.nodes[x].tag == "a");
                            if let Some(a) = a { app.remove_tag_keep_content(a); }
                        }
                    }
                });
                ui.menu_button(tr("Code"), |ui| {
                    if ui.button(tr("Apply Source Formatting")).clicked() { ui.close_menu(); app.apply_source_formatting(false); }
                    if ui.button(tr("Apply Source Formatting to Selection")).clicked() { ui.close_menu(); app.apply_source_formatting(true); }
                    if item(ui, tr("Indent Code"), "Ctrl+Alt+]") { app.indent_lines(false); }
                    if item(ui, tr("Outdent Code"), "Ctrl+Alt+[") { app.indent_lines(true); }
                    if item(ui, tr("Balance Braces"), "Ctrl+'") { app.balance_braces(); }
                    if item(ui, tr("Comment / Uncomment"), "Ctrl+/") { app.toggle_comment(); }
                });
                ui.menu_button(tr("Text"), |ui| {
                    if item(ui, tr("Bold"), "Ctrl+B") { app.wrap_selection("<strong>", "</strong>", tr("Bold")); }
                    if item(ui, tr("Italic"), "Ctrl+I") { app.wrap_selection("<em>", "</em>", tr("Italic")); }
                    if item(ui, tr("Underline"), "") { app.wrap_selection("<u>", "</u>", tr("Underline")); }
                    if item(ui, tr("Strikethrough"), "") { app.wrap_selection("<s>", "</s>", tr("Strikethrough")); }
                    ui.separator();
                    for (t, l) in [("code", tr("Code")), ("kbd", tr("Keyboard")), ("cite", tr("Citation")), ("abbr", tr("Abbreviation")), ("mark", tr("Highlight")), ("small", tr("Small")), ("sub", tr("Subscript")), ("sup", tr("Superscript"))] {
                        if ui.button(l).clicked() { ui.close_menu(); app.wrap_selection(&format!("<{t}>"), &format!("</{t}>"), l); }
                    }
                    ui.separator();
                    if item(ui, tr("Convert to Uppercase"), "") { app.change_case(true); }
                    if item(ui, tr("Convert to Lowercase"), "") { app.change_case(false); }
                });
                ui.menu_button(tr("Paragraph Format"), |ui| {
                    if item(ui, tr("Paragraph"), "Ctrl+Shift+P") { app.apply_format("p"); }
                    for n in 1..=6 {
                        if item(ui, &format!("Heading {n}"), &format!("Ctrl+{n}")) { app.apply_format(&format!("h{n}")); }
                    }
                    if item(ui, tr("Preformatted"), "") { app.apply_format("pre"); }
                    if item(ui, tr("Blockquote"), "") { app.wrap_selection("<blockquote>", "</blockquote>", tr("Blockquote")); }
                });
                ui.menu_button(tr("List"), |ui| {
                    if ui.button(tr("Unordered List")).clicked() { ui.close_menu(); list_from_lines(app, "ul"); }
                    if ui.button(tr("Ordered List")).clicked() { ui.close_menu(); list_from_lines(app, "ol"); }
                    if ui.button(tr("Definition List")).clicked() { ui.close_menu(); app.insert_code("<dl>\n  <dt>|Term</dt>\n  <dd>Definition</dd>\n</dl>", tr("Definition List")); }
                });
                ui.menu_button(tr("Table"), |ui| {
                    if ui.button(tr("Insert Table...")).clicked() { ui.close_menu(); app.dialogs.table = true; }
                    if ui.button(tr("Convert Lines to Table")).clicked() { ui.close_menu(); lines_to_table(app); }
                    if ui.button(tr("Insert Row Below")).clicked() { ui.close_menu(); table_row(app, false); }
                    if ui.button(tr("Delete Row")).clicked() { ui.close_menu(); table_row(app, true); }
                });
                ui.separator();
                if item(ui, tr("Find and Replace..."), "Ctrl+Shift+F") { app.find_dialog.open = true; }
                ui.separator();
                if item(ui, tr("Keyboard Shortcuts..."), "") { app.dialogs.shortcuts = true; }
                if item(ui, tr("Preferences..."), "Ctrl+U") { app.dialogs.prefs = true; }
            });
            ui.menu_button(tr("View"), |ui| {
                if ui.radio(app.view == ViewMode::Code, tr("Code")).clicked() { app.view = ViewMode::Code; ui.close_menu(); }
                if ui.radio(app.view == ViewMode::Split, tr("Split")).clicked() { app.view = ViewMode::Split; ui.close_menu(); }
                if ui.radio(app.view == ViewMode::Live, tr("Live")).clicked() { app.view = ViewMode::Live; ui.close_menu(); }
                if item(ui, tr("Switch Views"), "Ctrl+`") { app.view = if app.view == ViewMode::Code { ViewMode::Live } else { ViewMode::Code }; }
                if ui.radio(app.settings.split_vertical, tr("Split Vertically (side by side)")).clicked() { app.settings.split_vertical = true; app.view = ViewMode::Split; app.settings.save(); ui.close_menu(); }
                if ui.radio(!app.settings.split_vertical, tr("Split Horizontally (top and bottom)")).clicked() { app.settings.split_vertical = false; app.view = ViewMode::Split; app.settings.save(); ui.close_menu(); }
                if ui.checkbox(&mut app.settings.split_live_first, tr("Live View First")).changed() { app.settings.save(); }
                ui.separator();
                ui.menu_button(tr("Window Size"), |ui| {
                    for (label, w) in [(tr("Full width"), None), (tr("Phone (375 px)"), Some(375.0)), (tr("Phone large (414 px)"), Some(414.0)), (tr("Tablet (768 px)"), Some(768.0)), (tr("Laptop (1024 px)"), Some(1024.0)), (tr("Desktop (1280 px)"), Some(1280.0))] {
                        if ui.radio(app.preview_width == w, label).clicked() { app.preview_width = w; ui.close_menu(); }
                    }
                });
                if item(ui, tr("Refresh"), "F5") { app.images.clear(); app.css_files.clear(); app.style_cache = None; app.reload_unmodified(); }
                ui.separator();
                ui.menu_button(tr("Code View Options"), |ui| {
                    ui.checkbox(&mut app.settings.word_wrap, tr("Word Wrap"));
                    ui.checkbox(&mut app.settings.line_numbers, tr("Line Numbers"));
                    ui.checkbox(&mut app.settings.highlight_matching_tags, tr("Highlight Matching Tags"));
                    ui.checkbox(&mut app.settings.syntax_coloring, tr("Syntax Coloring"));
                    ui.checkbox(&mut app.settings.code_hints, tr("Code Hints"));
                });
                if item(ui, tr("Zoom In (code)"), "Ctrl++") { app.settings.code_font_size = (app.settings.code_font_size + 1.0).min(32.0); }
                if item(ui, tr("Zoom Out (code)"), "Ctrl+-") { app.settings.code_font_size = (app.settings.code_font_size - 1.0).max(8.0); }
                ui.separator();
                let mut dark = app.settings.dark;
                if ui.checkbox(&mut dark, tr("Dark Theme")).changed() { app.settings.dark = dark; app.apply_theme(ui.ctx()); app.settings.save(); }
                ui.menu_button(tr("Language / Idioma"), |ui| crate::ui_dialogs::language_menu(app, ui));
                if item(ui, if app.settings.show_panels { tr("Hide Panels") } else { tr("Show Panels") }, "F4") { app.settings.show_panels = !app.settings.show_panels; }
            });
            ui.menu_button(tr("Insert"), |ui| {
                ui.set_min_width(220.0);
                for (label, code, sc) in [
                    (tr("Div"), "<div>|</div>", ""),
                    (tr("Paragraph"), "<p>{sel}|</p>", ""),
                    (tr("Heading 1"), "<h1>{sel}|</h1>", ""),
                    (tr("Heading 2"), "<h2>{sel}|</h2>", ""),
                    (tr("Heading 3"), "<h3>{sel}|</h3>", ""),
                    (tr("Figure"), "<figure>\n  <img src=\"|\" alt=\"\">\n  <figcaption>Caption</figcaption>\n</figure>", ""),
                    (tr("Unordered List"), "<ul>\n  <li>|</li>\n</ul>", ""),
                    (tr("Ordered List"), "<ol>\n  <li>|</li>\n</ol>", ""),
                    (tr("List Item"), "<li>|</li>", ""),
                    (tr("Hyperlink"), "<a href=\"|\">{sel}</a>", ""),
                    (tr("Header"), "<header>|</header>", ""),
                    (tr("Navigation"), "<nav>|</nav>", ""),
                    (tr("Main"), "<main>|</main>", ""),
                    (tr("Aside"), "<aside>|</aside>", ""),
                    (tr("Article"), "<article>|</article>", ""),
                    (tr("Section"), "<section>|</section>", ""),
                    (tr("Footer"), "<footer>|</footer>", ""),
                ] {
                    if item(ui, label, sc) { app.insert_code(code, &format!("Insert {label}")); }
                }
                if item(ui, tr("Image..."), "Ctrl+Alt+I") { app.insert_image_dialog(); }
                if item(ui, tr("Table..."), "Ctrl+Alt+T") { app.dialogs.table = true; }
                ui.separator();
                for cat in data::INSERT.iter().skip(1) {
                    ui.menu_button(tr(cat.name), |ui| {
                        egui::ScrollArea::vertical().max_height(500.0).show(ui, |ui| {
                            for it in cat.items {
                                if ui.button(format!("{}  {}", it.icon, tr(it.label))).clicked() {
                                    ui.close_menu();
                                    app.insert_code(it.code, &format!("Insert {}", it.label));
                                }
                            }
                        });
                    });
                }
                ui.menu_button(tr("Characters"), |ui| {
                    for it in data::INSERT[0].items.iter().filter(|i| i.code.starts_with('&') || i.code == "<br>") {
                        if ui.button(format!("{}  {}", it.icon, tr(it.label))).clicked() { ui.close_menu(); app.insert_code(it.code, tr("Insert Character")); }
                    }
                });
                ui.menu_button(tr("Head"), |ui| {
                    for it in data::INSERT[0].items.iter().filter(|i| i.code.starts_with("<meta")) {
                        if ui.button(tr(it.label)).clicked() { ui.close_menu(); app.insert_code(it.code, tr("Insert Meta")); }
                    }
                });
                if item(ui, tr("Date"), "") { app.insert_code("{date}", tr("Insert Date")); }
                ui.separator();
                if item(ui, tr("Customize Favorites..."), "") { app.insert_cat = data::INSERT.len(); app.bottom_panel = BottomPanel::Insert; app.settings.show_panels = true; }
            });
            ui.menu_button(tr("Tools"), |ui| {
                if item_on(ui, markup, tr("Clean Up HTML"), "") { clean_up(app, false); }
                if item_on(ui, markup, tr("Clean Up Word HTML"), "") { clean_up(app, true); }
                if item_on(ui, has_doc, tr("Apply Source Formatting"), "") { app.apply_source_formatting(false); }
                if item_on(ui, markup, tr("Externalize JavaScript..."), "") { externalize_js(app); }
                planned(ui, tr("Check Spelling"));
                ui.separator();
                ui.menu_button(tr("Templates"), |ui| {
                    if ui.add_enabled(markup, egui::Button::new(tr("Save as Template..."))).clicked() { ui.close_menu(); app.dialogs.save_template = true; }
                    if ui.add_enabled(markup, egui::Button::new(tr("New Editable Region"))).clicked() { ui.close_menu(); app.insert_code(data::INSERT[2].items[0].code, tr("Editable Region")); }
                    if ui.button(tr("Update Pages from Current Template")).clicked() {
                        ui.close_menu();
                        let (root, p) = (app.site_root(), app.doc().and_then(|d| d.path.clone()));
                        match (root, p) {
                            (Some(r), Some(p)) if p.extension().map(|e| e == "dwt").unwrap_or(false) => {
                                app.results = tools::update_pages_from_template(&r, &p);
                                app.results_title = tr("Template: update pages").into();
                                app.results_open = true;
                                app.reload_unmodified();
                            }
                            _ => app.toast(tr("Open a saved template (.dwt) inside a site first")),
                        }
                    }
                });
                ui.separator();
                if item_on(ui, markup, tr("Validate Current Document"), "") { validate_current(app); }
                if item(ui, tr("Check Links Sitewide"), "") {
                    match app.site_root() {
                        Some(r) => { app.results = tools::check_links(&r); app.results_title = crate::i18n::trf("Link Checker: {count} result(s)", &[("count", (app.results.len()).to_string())]); app.results_open = true; }
                        None => app.toast(tr("Set up a site first")),
                    }
                }
            });
            ui.menu_button(tr("Find"), |ui| {
                if item(ui, tr("Find in Current File"), "Ctrl+F") { app.find.open = true; app.find.replace_open = false; app.find.focus = true; }
                if item(ui, tr("Replace in Current File"), "Ctrl+H") { app.find.open = true; app.find.replace_open = true; app.find.focus = true; }
                if item(ui, tr("Find and Replace in Files..."), "Ctrl+Shift+F") { app.find_dialog.open = true; }
                ui.separator();
                if item(ui, tr("Find Next"), "F3") { app.find.open = true; app.find_next(false); }
                if item(ui, tr("Find Previous"), "Shift+F3") { app.find.open = true; app.find_next(true); }
                if item(ui, tr("Find Selection"), "") {
                    if let Some(d) = app.doc() { let s = d.selected_text(); if !s.is_empty() { app.find.query = s; app.find.open = true; app.find.hits_for = 0; app.find_next(false); } }
                }
            });
            ui.menu_button(tr("Site"), |ui| {
                if item(ui, tr("New Site..."), "") { app.dialogs.site = true; app.dialogs.site_edit = None; app.dialogs.site_name = tr("My Site").into(); app.dialogs.site_root.clear(); }
                if item(ui, tr("Manage Sites..."), "") { app.dialogs.manage_sites = true; }
                if !app.settings.sites.is_empty() {
                    ui.separator();
                    for (i, s) in app.settings.sites.clone().iter().enumerate() {
                        if ui.radio(app.settings.current_site == Some(i), &s.name).clicked() { app.settings.current_site = Some(i); app.assets = None; app.settings.save(); ui.close_menu(); }
                    }
                }
                ui.separator();
                if item(ui, tr("Check Links Sitewide"), "") {
                    match app.site_root() {
                        Some(r) => { app.results = tools::check_links(&r); app.results_title = crate::i18n::trf("Link Checker: {count} result(s)", &[("count", (app.results.len()).to_string())]); app.results_open = true; }
                        None => app.toast(tr("Set up a site first")),
                    }
                }
                if item(ui, tr("Locate in Site"), "") { if let Some(p) = app.doc().and_then(|d| d.path.clone()) { app.selected_file = Some(p.clone()); let mut cur = p.parent().map(|x| x.to_path_buf()); while let Some(c) = cur { app.expanded.insert(c.clone()); cur = c.parent().map(|x| x.to_path_buf()); } app.top_panel = TopPanel::Files; } }
                ui.separator();
                planned(ui, tr("Get (download from server)"));
                planned(ui, tr("Put (upload to server)"));
                planned(ui, tr("Check In / Check Out"));
                planned(ui, tr("Git"));
            });
            ui.menu_button(tr("Window"), |ui| {
                ui.checkbox(&mut app.settings.show_panels, tr("Panels  (F4)"));
                ui.checkbox(&mut app.settings.show_properties, tr("Properties  (Ctrl+F3)"));
                ui.checkbox(&mut app.results_open, tr("Results"));
                ui.separator();
                ui.checkbox(&mut app.settings.panel_files, tr("Files  (F8)"));
                ui.checkbox(&mut app.settings.panel_assets, tr("Assets"));
                ui.checkbox(&mut app.settings.panel_snippets, tr("Snippets  (Shift+F9)"));
                ui.checkbox(&mut app.settings.panel_insert, tr("Insert  (Ctrl+F2)"));
                ui.checkbox(&mut app.settings.panel_css, tr("CSS Designer  (Shift+F11)"));
                ui.checkbox(&mut app.settings.panel_dom, tr("DOM  (Ctrl+F7)"));
                ui.checkbox(&mut app.settings.panel_history, tr("History"));
                ui.separator();
                ui.menu_button(tr("Workspace Layout"), |ui| {
                    if ui.button(tr("Standard")).clicked() { ui.close_menu(); app.settings.show_panels = true; app.settings.show_properties = true; app.view = ViewMode::Split; }
                    if ui.button(tr("Developer (code first)")).clicked() { ui.close_menu(); app.settings.show_panels = true; app.settings.show_properties = false; app.view = ViewMode::Code; app.top_panel = TopPanel::Files; }
                    if ui.button(tr("Designer (live first)")).clicked() { ui.close_menu(); app.settings.show_panels = true; app.settings.show_properties = true; app.view = ViewMode::Live; app.bottom_panel = BottomPanel::Css; }
                });
                if !app.docs.is_empty() {
                    ui.separator();
                    for i in 0..app.docs.len() {
                        let t = app.docs[i].title();
                        if ui.radio(app.active == Some(i), t).clicked() { app.active = Some(i); ui.close_menu(); }
                    }
                }
            });
            ui.menu_button(tr("Help"), |ui| {
                if item(ui, tr("Keyboard Shortcuts"), "F1") { app.dialogs.shortcuts = true; }
                if item(ui, tr("About Zahualli Web Studio"), "") { app.dialogs.about = true; }
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let icon = if app.settings.dark { "☀" } else { "🌙" };
                if ui.button(icon).on_hover_text(tr("Switch light / dark")).clicked() {
                    app.settings.dark = !app.settings.dark;
                    app.apply_theme(ui.ctx());
                    app.settings.save();
                }
                if let Some(s) = app.settings.current_site.and_then(|i| app.settings.sites.get(i)) {
                    ui.label(RichText::new(format!("🌐 {}", s.name)).weak());
                }
            });
        });
    });
}

pub fn logo(app: &App, ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, size * 0.22, app.accent());
    let s = size;
    let m = rect.min;
    let pts = [
        m + Vec2::new(s * 0.27, s * 0.28),
        m + Vec2::new(s * 0.73, s * 0.28),
        m + Vec2::new(s * 0.27, s * 0.72),
        m + Vec2::new(s * 0.73, s * 0.72),
    ];
    let st = Stroke::new(s * 0.1, Color32::WHITE);
    p.line_segment([pts[0], pts[1]], st);
    p.line_segment([pts[1], pts[2]], st);
    p.line_segment([pts[2], pts[3]], st);
}

fn cut_copy(app: &mut App, ctx: &egui::Context, cut: bool) {
    let Some(d) = app.doc_mut() else { return };
    let (a, b) = d.selection_bytes();
    if a == b {
        return;
    }
    let s = d.text[a..b].to_string();
    ctx.copy_text(s);
    if cut {
        d.replace_range(tr("Cut"), a, b, "", None);
    }
}

fn list_from_lines(app: &mut App, tag: &str) {
    let Some(d) = app.doc() else { return };
    let sel = d.selected_text();
    if sel.trim().is_empty() {
        app.insert_code(&format!("<{tag}>\n  <li>|</li>\n</{tag}>"), tr("List"));
        return;
    }
    let items: Vec<String> = sel.lines().filter(|l| !l.trim().is_empty()).map(|l| format!("  <li>{}</li>", l.trim())).collect();
    app.insert_code(&format!("<{tag}>\n{}\n</{tag}>|", items.join("\n")), tr("List"));
}

fn lines_to_table(app: &mut App) {
    let Some(d) = app.doc() else { return };
    let sel = d.selected_text();
    if sel.trim().is_empty() {
        app.toast(tr("Select some lines first (cells separated by tabs or commas)"));
        return;
    }
    let mut s = String::from("<table border=\"1\">\n");
    for l in sel.lines().filter(|l| !l.trim().is_empty()) {
        let cells: Vec<&str> = if l.contains('\t') { l.split('\t').collect() } else { l.split(',').collect() };
        s.push_str("  <tr>");
        for c in cells {
            s.push_str(&format!("<td>{}</td>", c.trim()));
        }
        s.push_str("</tr>\n");
    }
    s.push_str("</table>|");
    app.insert_code(&s, tr("Convert to Table"));
}

fn table_row(app: &mut App, delete: bool) {
    let Some(e) = app.current_element() else { return };
    let Some(d) = app.doc() else { return };
    let Some(tr) = d.dom.path(e).into_iter().rev().find(|&x| d.dom.nodes[x].tag == "tr") else {
        app.toast(tr("Put the cursor inside a table row"));
        return;
    };
    let n = d.dom.nodes[tr].clone();
    if delete {
        app.delete_element(tr);
    } else {
        let cells = n.children.iter().filter(|&&c| matches!(d.dom.nodes[c].tag.as_str(), "td" | "th")).count().max(1);
        let ls = d.text[..n.start].rfind('\n').map(|p| p + 1).unwrap_or(0);
        let indent: String = d.text[ls..n.start].chars().take_while(|c| c.is_whitespace()).collect();
        let row = format!("\n{indent}<tr>{}</tr>", "<td>&nbsp;</td>".repeat(cells));
        if let Some(dm) = app.doc_mut() {
            dm.replace_range("Insert Row", n.end, n.end, &row, None);
        }
    }
}

fn validate_current(app: &mut App) {
    let Some(d) = app.doc() else { return };
    let rows = tools::validate(&d.text, d.path.as_deref());
    let title = d.title();
    app.results = rows;
    app.results_title = crate::i18n::trf("Validation: {count} message(s) in {title}", &[("count", (app.results.len()).to_string()), ("title", (title).to_string())]);
    if app.results.is_empty() {
        app.toast(tr("No problems found"));
    }
    app.results_open = true;
}

fn clean_up(app: &mut App, word: bool) {
    let Some(d) = app.doc_mut() else { return };
    let (t, n) = if word { tools::clean_up_word(&d.text) } else { tools::clean_up_html(&d.text) };
    d.set_text(if word { tr("Clean Up Word HTML") } else { tr("Clean Up HTML") }, t);
    app.toast(crate::i18n::trf("Clean up: {n} change(s)", &[("n", (n).to_string())]));
}

fn externalize_js(app: &mut App) {
    let Some(d) = app.doc() else { return };
    let Some(dir) = d.dir() else {
        app.toast(tr("Save the page first so the script file has a folder"));
        return;
    };
    let scripts: Vec<usize> = d.dom.all_tags("script").into_iter().filter(|&s| d.dom.nodes[s].attr("src").is_none() && !d.dom.nodes[s].text.trim().is_empty()).collect();
    if scripts.is_empty() {
        app.toast(tr("No inline scripts to move"));
        return;
    }
    let stem = d.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().to_string()).unwrap_or("page".into());
    let mut js = String::new();
    let mut t = d.text.clone();
    for &s in scripts.iter().rev() {
        let n = &d.dom.nodes[s];
        js.insert_str(0, &format!("{}\n", n.text.trim()));
        t.replace_range(n.start..n.end, "");
    }
    let file = format!("{stem}.js");
    if std::fs::write(dir.join(&file), js).is_ok() {
        if let Some(p) = t.to_ascii_lowercase().rfind("</body>") {
            t.insert_str(p, &format!("<script src=\"{file}\"></script>\n"));
        }
        if let Some(dm) = app.doc_mut() {
            dm.set_text(tr("Externalize JavaScript"), t);
        }
        app.toast(crate::i18n::trf("Moved {count} script(s) to {file}", &[("count", (scripts.len()).to_string()), ("file", (file).to_string())]));
    }
}

fn attach_stylesheet(app: &mut App) {
    let mut dlg = rfd::FileDialog::new().add_filter(tr("Style sheets"), &["css"]);
    if let Some(r) = app.doc().and_then(|d| d.dir()).or_else(|| app.site_root()) {
        dlg = dlg.set_directory(r);
    }
    if let Some(p) = dlg.pick_file() {
        let dir = app.doc().and_then(|d| d.dir());
        let rel = tools::relative_url(dir.as_deref(), &p);
        add_to_head(app, &format!("<link href=\"{rel}\" rel=\"stylesheet\" type=\"text/css\">"));
    }
}

pub fn add_to_head(app: &mut App, code: &str) {
    let Some(d) = app.doc_mut() else { return };
    let lower = d.text.to_ascii_lowercase();
    if let Some(h) = lower.find("</head>") {
        d.replace_range(tr("Edit Head"), h, h, &format!("{code}\n"), None);
    } else {
        d.replace_range(tr("Edit Head"), 0, 0, &format!("{code}\n"), None);
    }
}

fn import_csv(app: &mut App) {
    if let Some(p) = rfd::FileDialog::new().add_filter(tr("CSV / text"), &["csv", "txt", "tsv"]).pick_file() {
        if let Ok(t) = std::fs::read_to_string(p) {
            let mut s = String::from("<table border=\"1\">\n");
            for (i, l) in t.lines().filter(|l| !l.trim().is_empty()).enumerate() {
                let cells: Vec<&str> = if l.contains('\t') { l.split('\t').collect() } else { l.split(',').collect() };
                let tag = if i == 0 { "th" } else { "td" };
                s.push_str("  <tr>");
                for c in cells {
                    s.push_str(&format!("<{tag}>{}</{tag}>", c.trim().trim_matches('"')));
                }
                s.push_str("</tr>\n");
            }
            s.push_str("</table>|");
            app.insert_code(&s, "Import Tabular Data");
        }
    }
}

fn export_table_csv(app: &mut App) {
    let Some(e) = app.current_element() else { app.toast("Put the cursor inside a table"); return };
    let Some(d) = app.doc() else { return };
    let Some(t) = d.dom.path(e).into_iter().rev().find(|&x| d.dom.nodes[x].tag == "table") else { app.toast("Put the cursor inside a table"); return };
    let mut csv = String::new();
    for (i, n) in d.dom.nodes.iter().enumerate() {
        if n.tag == "tr" && d.dom.path(i).contains(&t) {
            let cells: Vec<String> = n.children.iter().filter(|&&c| matches!(d.dom.nodes[c].tag.as_str(), "td" | "th")).map(|&c| format!("\"{}\"", d.dom.text_of(c).trim().replace('"', "\"\""))).collect();
            csv.push_str(&cells.join(","));
            csv.push('\n');
        }
    }
    if let Some(p) = rfd::FileDialog::new().set_file_name("table.csv").save_file() {
        let _ = std::fs::write(p, csv);
    }
}

fn status_bar(app: &mut App, ctx: &egui::Context) {
    egui::TopBottomPanel::bottom("status").exact_height(26.0).frame(egui::Frame::NONE.fill(ctx.style().visuals.extreme_bg_color).inner_margin(egui::Margin::symmetric(10, 3))).show(ctx, |ui| {
        ui.horizontal_centered(|ui| {
            // tag selector
            let mut clicked = None;
            if let Some(d) = app.doc() {
                if d.is_markup() {
                    let cur = app.current_element();
                    if let Some(c) = cur {
                        let path = d.dom.path(c);
                        for (k, &p) in path.iter().enumerate() {
                            if k > 0 {
                                ui.label(RichText::new("›").weak());
                            }
                            let sel = p == c;
                            let txt = RichText::new(d.dom.nodes[p].label()).monospace().size(11.5);
                            if ui.selectable_label(sel, txt).clicked() {
                                clicked = Some(p);
                            }
                        }
                    } else {
                        ui.label(RichText::new(tr("‹body›")).weak().monospace());
                    }
                }
            }
            if let Some(c) = clicked {
                app.select_node(c);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if crate::settings::is_portable() {
                    ui.label(RichText::new(tr("PORTABLE")).small().color(app.accent()));
                }
                if let Some(d) = app.doc() {
                    let (l, c) = d.cursor_line_col();
                    ui.label(RichText::new(tr("UTF-8")).weak());
                    ui.separator();
                    ui.label(RichText::new(tr("INS")).weak());
                    ui.separator();
                    ui.label(crate::i18n::trf("Ln {l}, Col {c}", &[("l", (l).to_string()), ("c", (c).to_string())]));
                    ui.separator();
                    ui.label(d.lang.name());
                    if d.is_markup() {
                        ui.separator();
                        let w = app.preview_width.map(|w| format!("{w:.0} px")).unwrap_or(tr("Full width").into());
                        ui.label(RichText::new(format!("🖵 {w}")).weak());
                        let errs = d.dom.errors.len();
                        ui.separator();
                        if errs == 0 {
                            ui.label(RichText::new(tr("✔ No errors")).color(Color32::from_rgb(0x4C, 0xAF, 0x50)));
                        } else if ui.link(RichText::new(crate::i18n::trf("⚠ {errs} problem(s)", &[("errs", (errs).to_string())])).color(Color32::from_rgb(0xF5, 0xA6, 0x44))).clicked() {
                            let (t, p) = (d.text.clone(), d.path.clone());
                            app.results = tools::validate(&t, p.as_deref());
                            app.results_title = tr("Validation").into();
                            app.results_open = true;
                        }
                    }
                }
            });
        });
    });
}

fn results_panel(app: &mut App, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(&app.results_title).strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.small_button("✖").on_hover_text(tr("Close")).clicked() {
                app.results_open = false;
            }
            if ui.small_button(tr("Clear")).clicked() {
                app.results.clear();
            }
        });
    });
    ui.separator();
    let mut open = None;
    egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        if app.results.is_empty() {
            ui.label(RichText::new(tr("Nothing to show.")).weak());
        }
        for (i, r) in app.results.iter().enumerate() {
            let icon = match r.kind.as_str() {
                "error" => RichText::new("⛔").color(Color32::from_rgb(0xE8, 0x68, 0x68)),
                "warning" => RichText::new("⚠").color(Color32::from_rgb(0xF5, 0xA6, 0x44)),
                "match" => RichText::new("🔍"),
                _ => RichText::new("ℹ").color(Color32::from_rgb(0x15, 0xB8, 0xCF)),
            };
            ui.horizontal(|ui| {
                ui.label(icon);
                let file = r.file.as_ref().and_then(|f| f.file_name()).map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
                let txt = format!("{file}:{}  {}", r.line, r.message);
                if ui.selectable_label(false, RichText::new(txt).monospace().size(12.0)).clicked() {
                    open = Some(i);
                }
            });
        }
    });
    if let Some(i) = open {
        let r = app.results[i].clone();
        app.open_result(&r);
    }
}

fn start_screen(app: &mut App, ui: &mut egui::Ui) {
    let rect = ui.max_rect();
    ui.painter().rect_filled(rect, 0.0, ui.visuals().panel_fill);
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(50.0);
        ui.vertical_centered(|ui| {
            ui.set_max_width(820.0);
            ui.horizontal(|ui| {
                logo(app, ui, 44.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new(tr("Zahualli Web Studio")).size(28.0).strong());
                    ui.label(RichText::new(tr("Design, code and preview websites — on Windows, macOS and Linux.")).weak());
                });
            });
            ui.add_space(26.0);
            ui.columns(2, |cols| {
                let ui = &mut cols[0];
                ui.label(RichText::new(tr("CREATE NEW")).small().weak());
                ui.add_space(4.0);
                for (label, ext) in [(tr("📄  HTML page"), "html"), (tr("🎨  CSS style sheet"), "css"), (tr("⚙  JavaScript"), "js"), (tr("🐘  PHP page"), "php")] {
                    if ui.add_sized([260.0, 30.0], egui::Button::new(label)).clicked() {
                        app.new_document(ext, None);
                    }
                }
                if ui.add_sized([260.0, 30.0], egui::Button::new(tr("➕  More..."))).clicked() {
                    app.dialogs.new_doc = true;
                }
                ui.add_space(14.0);
                ui.label(RichText::new(tr("START")).small().weak());
                ui.add_space(4.0);
                if ui.add_sized([260.0, 30.0], egui::Button::new(tr("📂  Open..."))).clicked() {
                    app.open_dialog();
                }
                if ui.add_sized([260.0, 30.0], egui::Button::new(tr("🌐  New Site..."))).clicked() {
                    app.dialogs.site = true;
                    app.dialogs.site_edit = None;
                    app.dialogs.site_name = tr("My Site").into();
                }
                let ui = &mut cols[1];
                ui.label(RichText::new(tr("STARTER TEMPLATES")).small().weak());
                ui.add_space(4.0);
                for (label, kind) in data::STARTERS.iter().skip(1) {
                    if ui.add_sized([280.0, 30.0], egui::Button::new(format!("✨  {}", tr(label)))).clicked() {
                        app.new_document("html", Some(data::starter(kind, tr("Untitled Document"))));
                    }
                }
                ui.add_space(14.0);
                ui.label(RichText::new(tr("RECENT")).small().weak());
                ui.add_space(4.0);
                if app.settings.recent.is_empty() {
                    ui.label(RichText::new(tr("Files you open will show here.")).weak());
                }
                for p in app.settings.recent.clone().into_iter().take(8) {
                    let name = p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
                    if ui.link(format!("🗋 {name}")).on_hover_text(p.to_string_lossy()).clicked() {
                        app.open_path(&p);
                    }
                }
            });
        });
    });
}

fn document_area(app: &mut App, ui: &mut egui::Ui) {
    // tabs
    egui::Frame::NONE.fill(ui.visuals().extreme_bg_color).inner_margin(egui::Margin { left: 6, right: 6, top: 4, bottom: 0 }).show(ui, |ui| {
        ui.horizontal(|ui| {
            let mut close = None;
            let mut activate = None;
            egui::ScrollArea::horizontal().id_salt("tabs").max_width(ui.available_width() - 250.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    for i in 0..app.docs.len() {
                        let d = &app.docs[i];
                        let active = app.active == Some(i);
                        let fill = if active { ui.visuals().panel_fill } else { Color32::TRANSPARENT };
                        let r = egui::Frame::NONE
                            .fill(fill)
                            .corner_radius(egui::CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 })
                            .inner_margin(egui::Margin { left: 10, right: 4, top: 5, bottom: 5 })
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                let mut t = RichText::new(d.title());
                                if active {
                                    t = t.strong();
                                }
                                let l = ui.add(egui::Label::new(t).sense(egui::Sense::click()));
                                if d.modified() {
                                    ui.label(RichText::new("●").color(app.accent()).small());
                                }
                                if ui.add(egui::Button::new(RichText::new("×").small()).frame(false)).on_hover_text(tr("Close")).clicked() {
                                    close = Some(i);
                                }
                                l
                            });
                        let l = r.inner;
                        if l.clicked() {
                            activate = Some(i);
                        }
                        if l.middle_clicked() {
                            close = Some(i);
                        }
                        if active {
                            let rr = r.response.rect;
                            ui.painter().hline(rr.left()..=rr.right(), rr.top() + 1.0, Stroke::new(2.0, app.accent()));
                        }
                        l.on_hover_text(d.path.as_ref().map(|p| p.to_string_lossy().to_string()).unwrap_or(tr("Not saved yet").into()));
                    }
                    if ui.add(egui::Button::new("➕").frame(false)).on_hover_text(tr("New document (Ctrl+N)")).clicked() {
                        app.dialogs.new_doc = true;
                    }
                });
            });
            if let Some(i) = activate {
                app.active = Some(i);
            }
            if let Some(i) = close {
                app.request_close(i);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let markup = app.doc().map(|d| d.is_markup()).unwrap_or(false);
                segmented(ui, app, markup);
            });
        });
    });
    if app.active.is_none() {
        return;
    }
    // related files bar
    let related = app.related_files();
    if !related.is_empty() {
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            ui.spacing_mut().item_spacing.x = 2.0;
            let _ = ui.selectable_label(true, RichText::new(tr("Source Code")).small());
            for p in related {
                let name = p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
                let exists = p.exists();
                let r = ui.selectable_label(false, RichText::new(&name).small().color(if exists { ui.visuals().text_color() } else { Color32::from_rgb(0xE8, 0x68, 0x68) }));
                if r.clicked() && exists {
                    app.open_path(&p);
                }
                r.on_hover_text(if exists { p.to_string_lossy().to_string() } else { tr("File not found").into() });
            }
        });
    }
    if app.find.open {
        find_bar(app, ui);
    }
    let markup = app.doc().map(|d| d.is_markup()).unwrap_or(false);
    let view = if markup { app.view } else { ViewMode::Code };
    match view {
        ViewMode::Code => code_view(app, ui),
        ViewMode::Live => live_view(app, ui),
        ViewMode::Split => {
            let avail = ui.available_size();
            // The live view goes in a resizable panel; the code fills the rest.
            // Its starting size comes from "SplitViewSize" (default "50%"); dragging the divider
            // stores the new share back as a percentage ("%f%").
            let first = app.settings.split_live_first;
            let size_setting = app.settings.split_size.clone();
            let (shown, total) = if app.settings.split_vertical {
                let total = avail.x;
                let panel = if first { egui::SidePanel::left("split_live_left") } else { egui::SidePanel::right("split_live_right") };
                let r = panel
                    .resizable(true)
                    .default_width(crate::settings::split_size_px(&size_setting, total))
                    .width_range(200.0..=(total - 200.0).max(201.0))
                    .frame(egui::Frame::NONE)
                    .show_inside(ui, |ui| live_view(app, ui));
                (r.response.rect.width(), total)
            } else {
                let total = avail.y;
                let panel = if first { egui::TopBottomPanel::top("split_live_top") } else { egui::TopBottomPanel::bottom("split_live_bottom") };
                let r = panel
                    .resizable(true)
                    .default_height(crate::settings::split_size_px(&size_setting, total))
                    .height_range(120.0..=(total - 100.0).max(121.0))
                    .frame(egui::Frame::NONE)
                    .show_inside(ui, |ui| live_view(app, ui));
                (r.response.rect.height(), total)
            };
            let expected = crate::settings::split_size_px(&size_setting, total);
            if (shown - expected).abs() > 2.0 && ui.input(|i| i.pointer.any_released()) {
                app.settings.split_size = crate::settings::split_size_percent(shown, total);
            }
            egui::CentralPanel::default().frame(egui::Frame::NONE).show_inside(ui, |ui| code_view(app, ui));
        }
    }
}

fn segmented(ui: &mut egui::Ui, app: &mut App, markup: bool) {
    let accent = app.accent();
    egui::Frame::NONE.fill(ui.visuals().widgets.inactive.weak_bg_fill).corner_radius(6).inner_margin(2).show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        // right-to-left layout: add in reverse
        for (mode, label) in [(ViewMode::Live, tr("Live")), (ViewMode::Split, tr("Split")), (ViewMode::Code, tr("Code"))] {
            let on = app.view == mode && (markup || mode == ViewMode::Code);
            let txt = RichText::new(label).color(if on { Color32::WHITE } else { ui.visuals().text_color() });
            let b = egui::Button::new(txt).fill(if on { accent } else { Color32::TRANSPARENT }).corner_radius(5);
            if ui.add_enabled(markup || mode == ViewMode::Code, b).clicked() {
                app.view = mode;
            }
        }
    });
    if markup {
        if ui.button("🌐").on_hover_text(tr("Preview in browser (F12)")).clicked() {
            app.preview_in_browser(ui.ctx());
        }
        if app.view == ViewMode::Split {
            ui.separator();
            let swap = if app.settings.split_vertical { "↔" } else { "↕" };
            if ui.button(swap).on_hover_text(tr("Swap code and live view")).clicked() {
                app.settings.split_live_first = !app.settings.split_live_first;
                app.settings.save();
            }
            let accent = app.accent();
            for (vertical, icon, tip) in [(false, "⬍", tr("Split Horizontally (top and bottom)")), (true, "⬌", tr("Split Vertically (side by side)"))] {
                let on = app.settings.split_vertical == vertical;
                let txt = RichText::new(icon).color(if on { Color32::WHITE } else { ui.visuals().text_color() });
                let b = egui::Button::new(txt).fill(if on { accent } else { Color32::TRANSPARENT });
                if ui.add(b).on_hover_text(tip).clicked() && !on {
                    app.settings.split_vertical = vertical;
                    app.settings.save();
                }
            }
        }
    }
}

fn find_bar(app: &mut App, ui: &mut egui::Ui) {
    egui::Frame::NONE.fill(ui.visuals().faint_bg_color).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label("🔍");
            let r = ui.add(egui::TextEdit::singleline(&mut app.find.query).hint_text(tr("Find")).desired_width(220.0));
            if app.find.focus {
                r.request_focus();
                app.find.focus = false;
            }
            if r.changed() {
                app.find.hits_for = 0;
                app.update_find_hits();
                if let Some(c) = app.find.current {
                    let (s, e) = app.find.hits[c];
                    if let Some(d) = app.doc_mut() {
                        d.pending_select = Some((s, e));
                        d.scroll_to_cursor = true;
                    }
                    app.focus_editor = false;
                }
            }
            if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                let back = ui.input(|i| i.modifiers.shift);
                app.find_next(back);
                r.request_focus();
            }
            let total = app.find.hits.len();
            let cur = app.find.current.map(|c| c + 1).unwrap_or(0);
            ui.label(RichText::new(if app.find.query.is_empty() { String::new() } else { crate::i18n::trf("{cur} of {total}", &[("cur", (cur).to_string()), ("total", (total).to_string())]) }).weak());
            if ui.small_button("▲").on_hover_text(tr("Previous (Shift+F3)")).clicked() {
                app.find_next(true);
            }
            if ui.small_button("▼").on_hover_text(tr("Next (F3)")).clicked() {
                app.find_next(false);
            }
            let mut changed = false;
            changed |= ui.toggle_value(&mut app.find.match_case, tr("Aa")).on_hover_text(tr("Match case")).changed();
            changed |= ui.toggle_value(&mut app.find.whole_word, tr("W")).on_hover_text(tr("Whole word")).changed();
            changed |= ui.toggle_value(&mut app.find.regex, ".*").on_hover_text(tr("Regular expression")).changed();
            if changed {
                app.find.hits_for = 0;
            }
            ui.toggle_value(&mut app.find.replace_open, "↔").on_hover_text(tr("Replace"));
            if app.find.replace_open {
                ui.add(egui::TextEdit::singleline(&mut app.find.replace).hint_text(tr("Replace")).desired_width(180.0));
                if ui.button(tr("Replace")).clicked() {
                    app.replace_current();
                }
                if ui.button(tr("All")).clicked() {
                    let n = app.replace_all_in_doc();
                    app.toast(crate::i18n::trf("{n} replacement(s)", &[("n", (n).to_string())]));
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.small_button("×").clicked() {
                    app.find.open = false;
                }
            });
        });
    });
}

/// A slim vertical toolbar beside the code.
fn code_toolbar(app: &mut App, ui: &mut egui::Ui) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        let b = |ui: &mut egui::Ui, icon: &str, tip: &str| ui.add(egui::Button::new(RichText::new(icon).size(14.0)).frame(false).min_size(Vec2::new(26.0, 24.0))).on_hover_text(tip).clicked();
        if b(ui, "🗁", tr("Open documents")) {
            app.open_dialog();
        }
        if b(ui, "</>", tr("Select parent tag (Ctrl+[)")) {
            app.select_parent_tag();
        }
        if b(ui, "/*", tr("Comment / uncomment (Ctrl+/)")) {
            app.toggle_comment();
        }
        if b(ui, "»", tr("Indent (Ctrl+Alt+])")) {
            app.indent_lines(false);
        }
        if b(ui, "«", tr("Outdent (Ctrl+Alt+[)")) {
            app.indent_lines(true);
        }
        if b(ui, "✨", tr("Apply source formatting")) {
            app.apply_source_formatting(false);
        }
        if b(ui, "{ }", tr("Balance braces (Ctrl+')")) {
            app.balance_braces();
        }
        if b(ui, "↩", tr("Word wrap")) {
            app.settings.word_wrap = !app.settings.word_wrap;
        }
        if b(ui, "#", tr("Line numbers")) {
            app.settings.line_numbers = !app.settings.line_numbers;
        }
        if b(ui, "📋", tr("Recent snippets")) {
            app.settings.show_panels = true;
            app.top_panel = TopPanel::Snippets;
        }
    });
}

fn code_view(app: &mut App, ui: &mut egui::Ui) {
    let pal = app.palette();
    let rect = ui.available_rect_before_wrap();
    ui.painter().rect_filled(rect, 0.0, pal.bg);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        egui::Frame::NONE.fill(ui.visuals().panel_fill).inner_margin(egui::Margin::symmetric(2, 6)).show(ui, |ui| {
            ui.set_min_height(ui.available_height());
            code_toolbar(app, ui);
        });
        code_editor(app, ui, &pal);
    });
}

fn code_editor(app: &mut App, ui: &mut egui::Ui, pal: &highlight::Palette) {
    let Some(ai) = app.active else { return };
    let doc_id = app.docs[ai].id;
    let editor_id = egui::Id::new(("code_editor", doc_id));
    let font = FontId::monospace(app.settings.code_font_size);
    let line_count = app.docs[ai].text.matches('\n').count() + 1;
    let digits = line_count.to_string().len().max(2) as f32;
    let char_w = ui.fonts(|f| f.glyph_width(&font, '0'));
    let gutter = if app.settings.line_numbers { char_w * digits + 18.0 } else { 8.0 };
    let has_focus = ui.memory(|m| m.has_focus(editor_id));
    app.editor_has_focus = has_focus;

    // keys the editor must not see: hint navigation, Tab indentation
    if has_focus {
        if app.hint.open {
            let (up, down, accept, esc) = ui.input_mut(|i| {
                (
                    i.consume_key(Modifiers::NONE, Key::ArrowUp),
                    i.consume_key(Modifiers::NONE, Key::ArrowDown),
                    i.consume_key(Modifiers::NONE, Key::Enter) || i.consume_key(Modifiers::NONE, Key::Tab),
                    i.consume_key(Modifiers::NONE, Key::Escape),
                )
            });
            let n = app.hint.items.len().max(1);
            if up {
                app.hint.selected = (app.hint.selected + n - 1) % n;
            }
            if down {
                app.hint.selected = (app.hint.selected + 1) % n;
            }
            if esc {
                app.hint.open = false;
            }
            if accept {
                let s = app.hint.selected;
                app.accept_hint(s);
            }
        } else {
            let (tab, shift_tab) = ui.input_mut(|i| (i.consume_key(Modifiers::NONE, Key::Tab), i.consume_key(Modifiers::SHIFT, Key::Tab)));
            if shift_tab {
                app.indent_lines(true);
            } else if tab {
                let unit = app.indent_unit();
                let expand = app.settings.expand_abbreviations && app.docs[ai].is_markup();
                let d = &mut app.docs[ai];
                let (a, b) = d.selection_bytes();
                let expanded = if expand && a == b { crate::emmet::expand(&d.text, a, &unit) } else { None };
                if let Some((start, code, cur)) = expanded {
                    d.replace_range("Expand Abbreviation", start, a, &code, Some(start + cur));
                    d.scroll_to_cursor = true;
                } else if a != b && d.text[a..b].contains('\n') {
                    app.indent_lines(false);
                } else {
                    d.replace_range("Typing", a, b, &unit, None);
                }
            }
        }
    }

    // matching tag highlight
    let mut matched = vec![];
    {
        let d = &app.docs[ai];
        if app.settings.highlight_matching_tags && d.is_markup() {
            let cb = char_to_byte(&d.text, d.cursor);
            if let Some(e) = d.dom.element_at(cb) {
                let n = &d.dom.nodes[e];
                let in_open = cb >= n.start && cb <= n.open_end;
                let in_close = cb >= n.close_start && cb <= n.end && n.close_start < n.end;
                if in_open || in_close {
                    matched.push((n.start, n.start + 1 + n.tag.len()));
                    if n.close_start < n.end {
                        matched.push((n.close_start, n.close_start + 2 + n.tag.len()));
                    }
                }
            }
        }
    }
    let hits = if app.find.open { app.find.hits.clone() } else { vec![] };
    let current_hit = app.find.current;
    let lang = if app.settings.syntax_coloring { app.docs[ai].lang } else { crate::highlight::Lang::Text };
    let wrap = app.settings.word_wrap;
    let cache = &app.hl_cache;
    let pal2 = pal.clone();
    let font2 = font.clone();
    let mut layouter = |ui: &egui::Ui, text: &str, wrap_width: f32| {
        let key = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            text.hash(&mut h);
            hits.hash(&mut h);
            current_hit.hash(&mut h);
            matched.hash(&mut h);
            (wrap_width as u32).hash(&mut h);
            wrap.hash(&mut h);
            pal2.bg.hash(&mut h);
            (font2.size as u32).hash(&mut h);
            h.finish()
        };
        let mut c = cache.borrow_mut();
        let job = match c.get(&doc_id) {
            Some((k, job)) if *k == key => job.clone(),
            _ => {
                let job = highlight::layout_job(text, lang, &pal2, font2.clone(), &hits, current_hit, &matched, if wrap { wrap_width } else { f32::INFINITY });
                c.insert(doc_id, (key, job.clone()));
                job
            }
        };
        ui.fonts(|f| f.layout_job(job))
    };

    let before = app.docs[ai].text.clone();
    let pending = app.docs[ai].pending_select.take();
    if let Some((a, b)) = pending {
        let d = &app.docs[ai];
        let ca = byte_to_char(&d.text, a);
        let cb = byte_to_char(&d.text, b);
        let mut st = egui::text_edit::TextEditState::load(ui.ctx(), editor_id).unwrap_or_default();
        st.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(ca), CCursor::new(cb))));
        st.store(ui.ctx(), editor_id);
        app.docs[ai].scroll_to_cursor = true;
        app.docs[ai].cursor = cb;
        app.docs[ai].sel_start = ca;
    }
    if app.focus_editor {
        ui.memory_mut(|m| m.request_focus(editor_id));
        app.focus_editor = false;
    }

    let scroll_to = app.docs[ai].scroll_to_cursor;
    let out = egui::ScrollArea::both()
        .id_salt(("code_scroll", doc_id))
        .auto_shrink([false; 2])
        .show(ui, |ui| {
            let d = &mut app.docs[ai];
            let te = egui::TextEdit::multiline(&mut d.text)
                .id(editor_id)
                .font(font.clone())
                .frame(false)
                .code_editor()
                .lock_focus(true)
                .desired_width(if wrap { ui.available_width() } else { f32::INFINITY })
                .desired_rows(40)
                .margin(egui::Margin { left: gutter as i8, right: 8, top: 6, bottom: 60 })
                .layouter(&mut layouter);
            let output = te.show(ui);
            // line numbers
            if app.settings.line_numbers {
                let painter = ui.painter();
                let clip = ui.clip_rect();
                let origin = output.galley_pos;
                let _left = output.response.rect.left();
                let mut line = 1;
                let mut new_line = true;
                let cur_line = d.cursor_line_col().0;
                for row in &output.galley.rows {
                    let y = origin.y + row.rect.top();
                    if new_line && y + row.rect.height() >= clip.top() && y <= clip.bottom() {
                        let col = if line == cur_line { pal.text } else { pal.line_no };
                        painter.text(egui::pos2(origin.x - 10.0, y), egui::Align2::RIGHT_TOP, line.to_string(), font.clone(), col);
                    }
                    if row.ends_with_newline {
                        line += 1;
                        new_line = true;
                    } else {
                        new_line = false;
                    }
                }
            }
            if let Some(cr) = output.cursor_range {
                d.cursor = cr.primary.ccursor.index;
                d.sel_start = cr.secondary.ccursor.index;
            }
            let cpos = output.galley.pos_from_ccursor(CCursor::new(d.cursor));
            let screen = cpos.translate(output.galley_pos.to_vec2());
            if scroll_to {
                ui.scroll_to_rect(screen.expand(40.0), Some(Align::Center));
            }
            (output.response.changed(), screen)
        });
    app.docs[ai].scroll_to_cursor = false;
    let (changed, cursor_rect) = out.inner;
    app.hint.pos = cursor_rect.left_bottom();

    if changed {
        let cur_text = app.docs[ai].text.clone();
        let cursor = app.docs[ai].cursor;
        {
            let d = &mut app.docs[ai];
            d.checkpoint("Typing", &before, byte_to_char(&before, char_to_byte(&cur_text, cursor)).min(before.chars().count()));
            d.selected_node = None;
        }
        // what was typed?
        let cb = char_to_byte(&cur_text, cursor);
        let typed_one = cur_text.len() == before.len() + 1 || (cur_text.len() > before.len() && cur_text.len() - before.len() <= 4);
        let last = cur_text[..cb].chars().last();
        let markup = app.docs[ai].is_markup();
        let single = cur_text.len() == before.len() + 1;
        // Closing Tag Completion (mode 1 = after "</" by default, 2 = after the open tag's ">")
        let mode = app.settings.closing_tag_mode;
        if typed_one && markup && mode != 0 {
            if last == Some('>') && mode == 2 {
                auto_close(app, ai, cb);
            } else if last == Some('/') && cur_text[..cb].ends_with("</") {
                close_innermost(app, ai, cb);
            }
        }
        // Auto Insert Quotes: `=` typed inside a tag gets a pair of quotes
        if single && markup && app.settings.auto_insert_quotes && last == Some('=') && inside_tag(&cur_text[..cb]) && !cur_text[cb..].starts_with('"') {
            insert_at(app, ai, cb, "\"\"", 1);
        }
        // Auto Insert Braces: (, [ and { get their closing partner
        if single && app.settings.auto_insert_braces {
            let closer = match last {
                Some('{') => Some("}"),
                Some('(') => Some(")"),
                Some('[') => Some("]"),
                _ => None,
            };
            let next = cur_text[cb..].chars().next();
            let in_code = !markup || in_style_or_script(&cur_text[..cb]) || inside_tag(&cur_text[..cb]) && last != Some('{');
            if let Some(c) = closer {
                if in_code && next.map(|n| n.is_whitespace() || ")]};,".contains(n)).unwrap_or(true) {
                    insert_at(app, ai, cb, c, 0);
                }
            }
        }
        if app.settings.code_hints && typed_one {
            if crate::settings::CODE_HINTS_DELAY_MS > 0 {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(crate::settings::CODE_HINTS_DELAY_MS));
            }
            match last {
                Some(c) if c.is_ascii_alphanumeric() || c == '<' || c == ' ' || c == '-' || c == ':' || c == '{' || c == ';' => app.open_hints(false),
                _ => app.hint.open = false,
            }
        } else if !typed_one {
            app.hint.open = false;
        }
    }
    if app.hint.open && has_focus {
        hint_popup(app, ui.ctx());
    }
}

/// Is the end of `before` inside an unfinished tag (`<a href=` ...)?
fn inside_tag(before: &str) -> bool {
    let lt = before.rfind('<');
    let gt = before.rfind('>');
    lt > gt && before[lt.unwrap_or(0)..].matches('"').count() % 2 == 0
}

/// Is the end of `before` inside a <style> or <script> block?
fn in_style_or_script(before: &str) -> bool {
    let l = before.to_ascii_lowercase();
    ["style", "script"].iter().any(|t| l.rfind(&format!("<{t}")).map(|s| l[s..].find(&format!("</{t}")).is_none()).unwrap_or(false))
}

/// Insert text at byte `at` and leave the cursor `cursor_off` bytes into it.
fn insert_at(app: &mut App, ai: usize, at: usize, text: &str, cursor_off: usize) {
    let d = &mut app.docs[ai];
    let mut t = d.text.clone();
    t.insert_str(at, text);
    d.text = t;
    d.refresh_dom();
    d.pending_select = Some((at + cursor_off, at + cursor_off));
}

fn auto_close(app: &mut App, ai: usize, cb: usize) {
    let d = &app.docs[ai];
    let text = &d.text[..cb];
    let Some(lt) = text.rfind('<') else { return };
    let tag_txt = &text[lt..];
    if tag_txt.starts_with("</") || tag_txt.starts_with("<!") || tag_txt.starts_with("<?") || tag_txt.ends_with("/>") || tag_txt.contains('\n') && tag_txt.matches('"').count() % 2 == 1 {
        return;
    }
    let name: String = tag_txt[1..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    if name.is_empty() || crate::html::is_void(&name.to_ascii_lowercase()) {
        return;
    }
    // quotes balanced?
    if tag_txt.matches('"').count() % 2 == 1 {
        return;
    }
    // already closed right after?
    if d.text[cb..].starts_with(&format!("</{name}")) {
        return;
    }
    let close = format!("</{name}>");
    let d = &mut app.docs[ai];
    let mut t = d.text.clone();
    t.insert_str(cb, &close);
    d.text = t;
    d.refresh_dom();
    d.pending_select = Some((cb, cb));
}

fn close_innermost(app: &mut App, ai: usize, cb: usize) {
    let d = &app.docs[ai];
    let prefix = &d.text[..cb - 2];
    let dom = crate::html::Dom::parse(prefix);
    // deepest element still open at the end of the prefix
    let open = dom
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| n.is_element() && n.end >= prefix.len() && n.close_start >= prefix.len() && !crate::html::is_void(&n.tag))
        .max_by_key(|(i, _)| dom.path(*i).len())
        .map(|(_, n)| n.tag.clone());
    if let Some(tag) = open {
        let ins = format!("{tag}>");
        let d = &mut app.docs[ai];
        let mut t = d.text.clone();
        t.insert_str(cb, &ins);
        d.text = t;
        d.refresh_dom();
        let p = cb + ins.len();
        d.pending_select = Some((p, p));
    }
}

fn hint_popup(app: &mut App, ctx: &egui::Context) {
    let pos = app.hint.pos + Vec2::new(0.0, 2.0);
    let mut accept = None;
    egui::Area::new(egui::Id::new("code_hints")).order(egui::Order::Foreground).fixed_pos(pos).show(ctx, |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.set_min_width(180.0);
            egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                for (i, it) in app.hint.items.iter().enumerate() {
                    let sel = i == app.hint.selected;
                    let label = match app.hint.kind {
                        0 => format!("<{it}>"),
                        4 => format!("</{it}>"),
                        _ => it.clone(),
                    };
                    let r = ui.selectable_label(sel, RichText::new(label).monospace());
                    if sel {
                        r.scroll_to_me(None);
                    }
                    if r.clicked() {
                        accept = Some(i);
                    }
                }
            });
            ui.label(RichText::new(tr("↑↓ choose · Enter insert · Esc close")).small().weak());
        });
    });
    if let Some(i) = accept {
        app.accept_hint(i);
    }
}

fn live_view(app: &mut App, ui: &mut egui::Ui) {
    let Some(ai) = app.active else { return };
    // toolbar
    egui::Frame::NONE.fill(ui.visuals().faint_bg_color).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("LIVE")).small().strong().color(app.accent()));
            ui.separator();
            for (label, w, tip) in [("🖥", None, tr("Full width")), ("💻", Some(1024.0), tr("Laptop 1024 px")), ("□", Some(768.0), tr("Tablet 768 px")), ("📱", Some(375.0), tr("Phone 375 px"))] {
                if ui.selectable_label(app.preview_width == w, label).on_hover_text(tip).clicked() {
                    app.preview_width = w;
                }
            }
            ui.separator();
            if ui.small_button("⟳").on_hover_text(tr("Refresh (F5)")).clicked() {
                app.images.clear();
                app.css_files.clear();
                app.style_cache = None;
            }
            ui.add(egui::Slider::new(&mut app.settings.preview_zoom, 0.5..=1.5).show_value(false)).on_hover_text(tr("Zoom"));
            ui.label(RichText::new(format!("{:.0}%", app.settings.preview_zoom * 100.0)).small().weak());
        });
    });
    let linked: Vec<String> = app.linked_css().into_iter().map(|(_, t)| t).collect();
    let avail_w = ui.available_width();
    let page_w = app.preview_width.map(|w| (w * app.settings.preview_zoom).min(avail_w - 16.0)).unwrap_or(avail_w);
    let css_width = app.preview_width.unwrap_or(avail_w / app.settings.preview_zoom.max(0.1));
    let d = &app.docs[ai];
    let key = crate::doc::hash_str(&d.text) ^ linked.iter().map(|s| crate::doc::hash_str(s)).fold(0, |a, b| a ^ b.rotate_left(7));
    let styles = match &app.style_cache {
        Some((k, w, s)) if *k == key && (*w - css_width).abs() < 0.5 => s.clone(),
        _ => {
            let s = std::rc::Rc::new(preview::compute_styles(&d.dom, &linked, css_width));
            app.style_cache = Some((key, css_width, s.clone()));
            s
        }
    };
    let bg = Color32::from_rgb(0x3A, 0x3E, 0x45);
    let rect = ui.available_rect_before_wrap();
    ui.painter().rect_filled(rect, 0.0, if app.preview_width.is_some() { bg } else { Color32::WHITE });
    let accent = app.accent();
    let zoom = app.settings.preview_zoom;
    let selected = app.docs[ai].selected_node;
    let base_dir = app.docs[ai].dir();
    let mut clicked = None;
    let mut hovered = None;
    egui::ScrollArea::vertical().id_salt(("live", app.docs[ai].id)).auto_shrink([false; 2]).show(ui, |ui| {
        let left = ((ui.available_width() - page_w) / 2.0).max(0.0);
        ui.horizontal_top(|ui| {
            ui.add_space(left);
            ui.vertical(|ui| {
                ui.set_width(page_w);
                if app.preview_width.is_some() {
                    // ruler
                    let (r, _) = ui.allocate_exact_size(Vec2::new(page_w, 16.0), egui::Sense::hover());
                    ui.painter().rect_filled(r, 0.0, Color32::from_rgb(0x2D, 0x31, 0x38));
                    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, format!("{:.0} px", app.preview_width.unwrap()), FontId::proportional(10.0), Color32::from_gray(200));
                }
                let d = &app.docs[ai];
                let mut pv = Preview { dom: &d.dom, styles: &styles, base_dir: base_dir.clone(), selected, clicked: None, hovered: None, images: &mut app.images, zoom, accent };
                egui::Frame::NONE.show(ui, |ui| {
                    ui.set_min_height(ui.available_height().max(300.0));
                    pv.show(ui);
                });
                clicked = pv.clicked;
                hovered = pv.hovered;
            });
        });
    });
    app.hovered_node = hovered;
    if let Some(c) = clicked {
        let d = &mut app.docs[ai];
        let c = if d.dom.nodes[c].is_element() { c } else { d.dom.nodes[c].parent.unwrap_or(c) };
        d.selected_node = Some(c);
        let n = &d.dom.nodes[c];
        d.pending_select = Some((n.start, n.open_end));
        d.scroll_to_cursor = true;
    }
}

fn toasts(app: &mut App, ctx: &egui::Context) {
    app.toasts.retain(|(_, t)| t.elapsed().as_secs_f32() < 3.5);
    if app.toasts.is_empty() {
        return;
    }
    ctx.request_repaint_after(std::time::Duration::from_millis(250));
    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("toasts")).order(egui::Order::Tooltip).fixed_pos(egui::pos2(screen.right() - 340.0, screen.bottom() - 40.0 - 36.0 * app.toasts.len() as f32)).show(ctx, |ui| {
        for (msg, _) in &app.toasts {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_width(300.0);
                ui.label(msg);
            });
            ui.add_space(4.0);
        }
    });
}
