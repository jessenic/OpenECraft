//! Structure management window (IEC 81346): aspects of the pages, templates, the
//! letter codes of the device tags, the defined and used identifiers as a tree with
//! project-wide renaming, the codes of the page aspects (document kinds) in their
//! order, the page tree and the work areas.

use openecraft_ui::icons::{self, Icon};
use openecraft_i18n::{tr, tr_fmt};
use super::App;
use crate::io::Purpose;
use openecraft_core::letter_codes::{self, LetterScheme};
use openecraft_core::page_tree::{self, Level};
use openecraft_core::structure::{self, Aspect, Dt, PageAspectKind, PageNumbers, WorkArea, PAGE_ASPECTS, TEMPLATES};
use egui::RichText;
use std::collections::BTreeSet;

pub struct StructureUi {
    pub open: bool,
    template: usize,
    filter: String,
    new_aspect: Aspect,
    new_id: String,
    new_description: String,
    /// Identifier being renamed and the new name.
    renaming: Option<(Aspect, String, String)>,
    /// Identifiers whose levels below are hidden.
    collapsed: BTreeSet<(Aspect, String)>,
    /// Code of a page aspect being renamed and the new name.
    renaming_code: Option<(&'static PageAspectKind, String, String)>,
    new_code: String,
    new_code_description: String,
}

impl Default for StructureUi {
    fn default() -> Self {
        StructureUi {
            open: false,
            template: 0,
            filter: String::new(),
            new_aspect: Aspect::Function,
            new_id: String::new(),
            new_description: String::new(),
            renaming: None,
            collapsed: BTreeSet::new(),
            renaming_code: None,
            new_code: String::new(),
            new_code_description: String::new(),
        }
    }
}

enum Action {
    Template,
    LoadTemplate,
    SaveTemplate,
    DefineUsed,
    RemoveUnused,
    Rename(Aspect, String, String),
    /// Chooses the letter codes (none: the letters of the symbols); `true` renames the devices.
    Letters(Option<LetterScheme>, bool),
    RenameCode(&'static PageAspectKind, String, String),
    SortPages,
}

impl App {
    #[allow(clippy::too_many_lines)]
    pub(super) fn structure_pane(&mut self, ui: &mut egui::Ui) {
        let ctx = &ui.ctx().clone();
        let mut action = None;
        let rows = structure::overview(&self.session.prj);
        let schemes: Vec<LetterScheme> = self.plugins.letter_schemes().cloned().collect();
        // From the analysis, which the check keeps up to date (not recomputed every frame).
        let not_fitting = self.session.analysis.issues.iter().filter(|i| i.check == "letter_codes").count();
        let codes = structure::code_overview(&self.session.prj);
        let st = &mut self.structure_ui;
        let structures = &mut self.session.prj.structures;
        ui.scope(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("Template"));
                egui::ComboBox::from_id_salt("structure_template").selected_text(tr(TEMPLATES[st.template].name)).show_ui(ui, |ui| {
                    for (i, t) in TEMPLATES.iter().enumerate() {
                        ui.selectable_value(&mut st.template, i, tr(t.name));
                    }
                });
                if ui.button(tr("Apply template")).on_hover_text(tr("Sets the aspects of the pages and adds the template's identifiers")).clicked() {
                    action = Some(Action::Template);
                }
                ui.separator();
                if ui.button(tr("Load template…")).clicked() {
                    action = Some(Action::LoadTemplate);
                }
                if ui.button(tr("Save as template…")).on_hover_text(tr("Aspects, identifiers and work areas as a file for other projects")).clicked() {
                    action = Some(Action::SaveTemplate);
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("Aspects of the pages"));
                let mut aspects = structures.page_aspects();
                let mut changed = false;
                for a in Aspect::ALL {
                    let mut on = aspects.contains(&a);
                    if ui.checkbox(&mut on, format!("{} {}", a.title(), a.prefix())).changed() {
                        changed = true;
                        if on {
                            aspects.push(a);
                        } else {
                            aspects.retain(|x| *x != a);
                        }
                    }
                }
                if changed {
                    aspects.sort();
                    structures.aspects = aspects;
                }
                for kind in PAGE_ASPECTS {
                    let mut on = structures.page_aspect(kind.key).is_some();
                    if ui.checkbox(&mut on, format!("{} {}", kind.title(), kind.prefix)).on_hover_text(tr("Part of the page designation only (=A1+CAB1&EFS/3): devices do not inherit it. Switching it off removes its codes")).changed() {
                        if on {
                            structures.page_aspect_mut(kind.key);
                        } else {
                            structures.page_aspects.retain(|p| p.key != kind.key);
                        }
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("Letter codes"));
                let current = structures.letters.as_ref().map(letter_codes::resolve);
                let shown = current.as_ref().map_or_else(|| tr("Letters of the symbols (not checked)").to_string(), letter_codes::title);
                egui::ComboBox::from_id_salt("letter_scheme").selected_text(shown).width(260.0).show_ui(ui, |ui| {
                    if ui.selectable_label(current.is_none(), tr("Letters of the symbols (not checked)")).clicked() && current.is_some() {
                        action = Some(Action::Letters(None, false));
                    }
                    for s in &schemes {
                        let on = current.as_ref().is_some_and(|c| c.name == s.name);
                        if ui.selectable_label(on, letter_codes::title(s)).on_hover_text(letter_codes::description(s)).clicked() && !on {
                            action = Some(Action::Letters(Some(s.clone()), false));
                        }
                    }
                })
                .response
                .on_hover_text(tr("New devices get the letters of the scheme; the check compares the tags with it"));
                if let Some(c) = &current {
                    if not_fitting > 0 {
                        ui.colored_label(crate::style::lock(), tr_fmt!("{} devices do not fit", not_fitting));
                        if icons::text_button(ui, Icon::Renumber, tr("Rename devices")).on_hover_text(tr("Gives the devices whose letters do not fit the code of their class (all their functions); a tag that is taken gets the next number")).clicked() {
                            action = Some(Action::Letters(Some(c.clone()), true));
                        }
                    } else {
                        ui.weak(tr("All devices fit"));
                    }
                }
            });
            ui.separator();

            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("Identifiers")).strong());
                ui.add(egui::TextEdit::singleline(&mut st.filter).hint_text(tr("Filter…")).desired_width(120.0));
                if ui.button(tr("Define all used")).on_hover_text(tr("Adds the identifiers used on pages and in device tags")).clicked() {
                    action = Some(Action::DefineUsed);
                }
                if ui.button(tr("Remove unused")).on_hover_text(tr("Removes the definitions no page or device uses")).clicked() {
                    action = Some(Action::RemoveUnused);
                }
            });
            let f = st.filter.to_lowercase();
            egui::ScrollArea::vertical().id_salt("structure_ids").max_height(260.0).auto_shrink([false, true]).show(ui, |ui| {
                egui::Grid::new("structure_grid").num_columns(5).striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
                    ui.strong(tr("Identifier"));
                    ui.strong(tr("Description"));
                    ui.strong(tr("Pages"));
                    ui.strong(tr("Devices"));
                    ui.label("");
                    ui.end_row();
                    // The identifiers as a tree of their levels (A1 › .P2); a filter lists the matches flat.
                    let tree = structure::tree_rows(&rows);
                    let mut hidden: Option<(Aspect, usize)> = None;
                    for (i, (depth, aspect, id, own)) in tree.iter().enumerate() {
                        let (aspect, depth) = (*aspect, *depth);
                        let r = own.map(|k| &rows[k]);
                        let ident = aspect.format(id);
                        if !f.is_empty() {
                            let desc = r.map_or("", |r| r.description.as_str());
                            if !ident.to_lowercase().contains(&f) && !desc.to_lowercase().contains(&f) {
                                continue;
                            }
                        } else {
                            if let Some((a, d)) = hidden {
                                if a == aspect && depth > d {
                                    continue;
                                }
                                hidden = None;
                            }
                            if st.collapsed.contains(&(aspect, id.clone())) {
                                hidden = Some((aspect, depth));
                            }
                        }
                        let children = f.is_empty() && tree.get(i + 1).is_some_and(|n| n.1 == aspect && n.0 > depth);
                        let depth = if f.is_empty() { depth } else { 0 };
                        match &mut st.renaming {
                            Some((a, old, new)) if *a == aspect && old == id => {
                                ui.horizontal(|ui| {
                                    ui.label(aspect.prefix());
                                    ui.add(egui::TextEdit::singleline(new).desired_width(90.0));
                                });
                            }
                            _ => {
                                ui.horizontal(|ui| {
                                    ui.add_space(depth as f32 * 14.0);
                                    let key = (aspect, id.clone());
                                    let closed = st.collapsed.contains(&key);
                                    if children {
                                        let (icon, tip) = if closed { (Icon::ChevronRight, tr("Show the levels below")) } else { (Icon::ChevronDown, tr("Hide the levels below")) };
                                        if icons::button(ui, icon, tip).clicked() {
                                            if closed {
                                                st.collapsed.remove(&key);
                                            } else {
                                                st.collapsed.insert(key);
                                            }
                                        }
                                    } else if f.is_empty() {
                                        // In line with the identifiers that have a chevron.
                                        ui.add_space(ui.spacing().interact_size.y + ui.spacing().item_spacing.x);
                                    }
                                    let levels = structure::levels(aspect, id);
                                    let text = match levels.iter().rev().nth(1).filter(|_| depth > 0) {
                                        Some(above) => id[above.len()..].to_string(),
                                        None => ident.clone(),
                                    };
                                    ui.label(RichText::new(text).monospace().strong()).on_hover_text(format!("{ident}  {}", aspect.title()));
                                });
                            }
                        }
                        match structures.entries.iter_mut().find(|e| e.aspect == aspect && e.id == *id) {
                            Some(e) => {
                                ui.add(egui::TextEdit::singleline(&mut e.description).min_size(egui::vec2(220.0, 0.0)));
                            }
                            None => {
                                ui.colored_label(crate::style::lock(), tr("not defined"));
                            }
                        }
                        ui.label(r.map(|r| r.pages.to_string()).unwrap_or_default());
                        ui.label(r.map(|r| r.devices.to_string()).unwrap_or_default());
                        ui.horizontal(|ui| {
                            let renaming = st.renaming.as_ref().is_some_and(|(a, old, _)| *a == aspect && old == id);
                            if renaming {
                                if ui.button(tr("Rename")).on_hover_text(tr("Renames the identifier and the levels below it on all pages and in all device tags")).clicked() {
                                    if let Some((a, old, new)) = st.renaming.take() {
                                        action = Some(Action::Rename(a, old, new));
                                    }
                                }
                                if icons::button(ui, Icon::Close, tr("Cancel")).clicked() {
                                    st.renaming = None;
                                }
                            } else {
                                if icons::button(ui, Icon::Markup, tr("Rename in the whole project")).clicked() {
                                    st.renaming = Some((aspect, id.clone(), id.clone()));
                                }
                                if structures.entry(aspect, id).is_none() {
                                    if icons::button(ui, Icon::Plus, tr("Define")).clicked() {
                                        structures.define(aspect, id, "");
                                    }
                                } else if icons::button(ui, Icon::Delete, tr("Remove the definition (pages and devices keep the identifier)")).clicked() {
                                    structures.remove(aspect, id);
                                }
                            }
                        });
                        ui.end_row();
                    }
                });
            });
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("structure_new_aspect").selected_text(st.new_aspect.title()).show_ui(ui, |ui| {
                    for a in Aspect::ALL {
                        ui.selectable_value(&mut st.new_aspect, a, format!("{} {}", a.prefix(), a.title()));
                    }
                });
                ui.add(egui::TextEdit::singleline(&mut st.new_id).hint_text(tr("Identifier")).desired_width(90.0));
                ui.add(egui::TextEdit::singleline(&mut st.new_description).hint_text(tr("Description")).desired_width(200.0));
                let checked = structure::check_identifier(st.new_aspect, &st.new_id);
                let id = checked.clone().unwrap_or_default();
                let free = !id.is_empty() && structures.entry(st.new_aspect, &id).is_none();
                if let Err(e) = &checked {
                    ui.colored_label(crate::style::error(), e);
                }
                if ui.add_enabled_ui(free, |ui| icons::text_button(ui, Icon::Plus, tr("Add"))).inner.clicked() {
                    structures.define(st.new_aspect, &id, &st.new_description);
                    st.new_id.clear();
                    st.new_description.clear();
                }
            });
            if !structures.entries.is_empty() {
                ui.weak(tr("Identifiers in use that are not defined are reported by the check."));
            }
            ui.separator();
            let kinds: Vec<&'static PageAspectKind> = PAGE_ASPECTS.iter().filter(|k| structures.page_aspect(k.key).is_some() || codes.iter().any(|u| u.kind == *k)).collect();
            for kind in kinds {
                code_list(ui, st, structures, kind, &codes, &mut action);
                ui.separator();
            }
            page_tree_settings(ui, structures, &mut action);
            ui.separator();

            ui.label(RichText::new(tr("Work areas")).strong());
            ui.weak(tr("A work area limits the pages and devices in the navigator to a part of the project. Filters: empty = any, * = any characters; A1 also covers A1.2."));
            let mut delete = None;
            egui::Grid::new("work_areas").num_columns(Aspect::ALL.len() + 2).striped(true).show(ui, |ui| {
                ui.strong(tr("Name"));
                for a in Aspect::ALL {
                    ui.strong(format!("{} {}", a.title(), a.prefix()));
                }
                ui.label("");
                ui.end_row();
                for (i, w) in structures.work_areas.iter_mut().enumerate() {
                    ui.add(egui::TextEdit::singleline(&mut w.name).desired_width(120.0));
                    for a in Aspect::ALL {
                        ui.add(egui::TextEdit::singleline(w.filter.get_mut(a)).desired_width(80.0));
                    }
                    if icons::button(ui, Icon::Delete, tr("Delete")).clicked() {
                        delete = Some(i);
                    }
                    ui.end_row();
                }
            });
            if let Some(i) = delete {
                structures.work_areas.remove(i);
            }
            if icons::text_button(ui, Icon::Plus, tr("Work area")).clicked() {
                let n = (1..).map(|n| tr_fmt!("Work area {}", n)).find(|n| structures.work_area(n).is_none()).unwrap_or_default();
                structures.work_areas.push(WorkArea { name: n, filter: Dt::default() });
            }
        });
        match action {
            Some(Action::Template) => {
                let n = structure::apply_template(&mut self.session.prj.structures, &TEMPLATES[self.structure_ui.template]);
                self.notify(ctx, tr_fmt!("{} structure identifiers added", n));
            }
            Some(Action::LoadTemplate) => self.io.open(ctx, Purpose::StructureTemplate),
            Some(Action::SaveTemplate) => {
                let json = self.session.prj.structures.to_json();
                self.export(ctx, "structure.json".into(), (tr("OpenECraft structure template"), "json"), json);
            }
            Some(Action::DefineUsed) => {
                let n = structure::define_used(&mut self.session.prj);
                self.notify(ctx, tr_fmt!("{} structure identifiers added", n));
            }
            Some(Action::RemoveUnused) => {
                let n = structure::remove_unused(&mut self.session.prj);
                self.notify(ctx, tr_fmt!("{} unused structure identifiers removed", n));
            }
            Some(Action::Rename(a, old, new)) => match structure::rename(&mut self.session.prj, a, &old, &new) {
                Ok(n) => self.notify(ctx, tr_fmt!("{} renamed: {} pages and devices", a.format(&old), n)),
                Err(e) => self.notify_error(ctx, e),
            },
            Some(Action::Letters(None, _)) => self.session.prj.structures.letters = None,
            Some(Action::Letters(Some(s), false)) => self.session.prj.structures.letters = Some(letter_codes::stored(&s)),
            Some(Action::Letters(Some(s), true)) => match letter_codes::convert(&mut self.session.prj, &s) {
                Ok(renamed) => self.notify(ctx, tr_fmt!("{} devices renamed", renamed.len())),
                Err(e) => self.notify_error(ctx, e),
            },
            Some(Action::RenameCode(kind, old, new)) => match structure::check_code(kind, &new).and_then(|new| structure::rename_code(&mut self.session.prj, kind, &old, &new)) {
                Ok(n) => self.notify(ctx, tr_fmt!("{} renamed: {} pages and devices", kind.format(&old), n)),
                Err(e) => self.notify_error(ctx, e),
            },
            Some(Action::SortPages) => self.run(ctx, crate::commands::Cmd::SortPages),
            None => {}
        }
    }
}

/// The codes of a page aspect: defined ones in their order (the order of the pages),
/// then the undefined ones in use.
fn code_list(ui: &mut egui::Ui, st: &mut StructureUi, structures: &mut structure::Structures, kind: &'static PageAspectKind, codes: &[structure::CodeUsage], action: &mut Option<Action>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{} {}", kind.title(), kind.prefix)).strong());
        ui.label(tr("Classification"));
        let scheme = &mut structures.page_aspect_mut(kind.key).scheme;
        ui.add(egui::TextEdit::singleline(scheme).hint_text(tr("e.g. IEC 61355-1 (DCC)")).desired_width(160.0));
    });
    let rows: Vec<&structure::CodeUsage> = codes.iter().filter(|u| u.kind == kind).collect();
    let defined: Vec<String> = rows.iter().filter(|u| u.defined).map(|u| u.id.clone()).collect();
    let mut moved = None;
    egui::Grid::new(("structure_codes", kind.key)).num_columns(4).striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
        ui.strong(tr("Code"));
        ui.strong(tr("Description"));
        ui.strong(tr("Pages"));
        ui.label("");
        ui.end_row();
        for r in rows {
            match &mut st.renaming_code {
                Some((k, old, new)) if *k == kind && *old == r.id => {
                    ui.horizontal(|ui| {
                        ui.label(kind.prefix);
                        ui.add(egui::TextEdit::singleline(new).desired_width(70.0));
                    });
                }
                _ => {
                    ui.label(RichText::new(kind.format(&r.id)).monospace().strong());
                }
            }
            match structures.page_aspect_mut(kind.key).entries.iter_mut().find(|c| c.id == r.id) {
                Some(c) => {
                    ui.add(egui::TextEdit::singleline(&mut c.description).min_size(egui::vec2(220.0, 0.0)));
                }
                None => {
                    ui.colored_label(crate::style::lock(), tr("not defined"));
                }
            }
            ui.label(r.pages.to_string());
            ui.horizontal(|ui| {
                if st.renaming_code.as_ref().is_some_and(|(k, old, _)| *k == kind && *old == r.id) {
                    if ui.button(tr("Rename")).on_hover_text(tr("Renames the code on all pages")).clicked() {
                        if let Some((k, old, new)) = st.renaming_code.take() {
                            *action = Some(Action::RenameCode(k, old, new));
                        }
                    }
                    if icons::button(ui, Icon::Close, tr("Cancel")).clicked() {
                        st.renaming_code = None;
                    }
                    return;
                }
                if icons::button(ui, Icon::Markup, tr("Rename in the whole project")).clicked() {
                    st.renaming_code = Some((kind, r.id.clone(), r.id.clone()));
                }
                if !r.defined {
                    if icons::button(ui, Icon::Plus, tr("Define")).clicked() {
                        structures.define_code(kind.key, &r.id, "", None);
                    }
                    return;
                }
                let at = defined.iter().position(|d| *d == r.id).unwrap_or(0);
                if ui.add_enabled_ui(at > 0, |ui| icons::button(ui, Icon::ChevronUp, tr("Earlier in the order of the pages"))).inner.clicked() {
                    moved = Some((r.id.clone(), Some(defined[at - 1].clone())));
                }
                if ui.add_enabled_ui(at + 1 < defined.len(), |ui| icons::button(ui, Icon::ChevronDown, tr("Later in the order of the pages"))).inner.clicked() {
                    moved = Some((r.id.clone(), defined.get(at + 2).cloned()));
                }
                if icons::button(ui, Icon::Delete, tr("Remove the definition (pages and devices keep the identifier)")).clicked() {
                    structures.remove_code(kind.key, &r.id);
                }
            });
            ui.end_row();
        }
    });
    if let Some((id, before)) = moved {
        structures.move_code(kind.key, &id, before.as_deref());
    }
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut st.new_code).hint_text(tr("Code")).desired_width(70.0));
        ui.add(egui::TextEdit::singleline(&mut st.new_code_description).hint_text(tr("Description")).desired_width(200.0));
        let checked = structure::check_code(kind, &st.new_code);
        let id = checked.clone().unwrap_or_default();
        let free = !id.is_empty() && structures.code(kind.key, &id).is_none();
        if let Err(e) = &checked {
            ui.colored_label(crate::style::error(), e);
        }
        if ui.add_enabled_ui(free, |ui| icons::text_button(ui, Icon::Plus, tr("Add"))).inner.clicked() {
            structures.define_code(kind.key, &id, &st.new_code_description, None);
            st.new_code.clear();
            st.new_code_description.clear();
        }
    });
}

/// The levels of the page tree, what page numbers count in and the sorting.
fn page_tree_settings(ui: &mut egui::Ui, structures: &mut structure::Structures, action: &mut Option<Action>) {
    ui.label(RichText::new(tr("Page tree")).strong());
    ui.weak(tr("The levels of the pages grouped by structure: navigator, PDF bookmarks, table of contents and sorting. Without levels the pages are grouped by their whole designation."));
    let mut levels = page_tree::levels(structures);
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        let n = levels.len();
        let mut swap = None;
        let mut remove = None;
        for (i, l) in levels.iter().enumerate() {
            ui.group(|ui| {
                ui.label(format!("{} {}", l.prefix(), l.title()));
                if ui.add_enabled_ui(i > 0, |ui| icons::button(ui, Icon::Previous, tr("One level up"))).inner.clicked() {
                    swap = Some(i - 1);
                }
                if ui.add_enabled_ui(i + 1 < n, |ui| icons::button(ui, Icon::Next, tr("One level down"))).inner.clicked() {
                    swap = Some(i);
                }
                if icons::button(ui, Icon::Close, tr("Remove the level")).clicked() {
                    remove = Some(i);
                }
            });
        }
        if let Some(i) = swap {
            levels.swap(i, i + 1);
            changed = true;
        }
        if let Some(i) = remove {
            levels.remove(i);
            changed = true;
        }
        let free: Vec<Level> = Level::all().into_iter().filter(|l| !levels.contains(l)).collect();
        ui.add_enabled_ui(!free.is_empty(), |ui| {
            let r = icons::text_button(ui, Icon::Plus, tr("Add a level"));
            egui::Popup::menu(&r).show(|ui| {
                for l in free {
                    if ui.button(format!("{} {}", l.prefix(), l.title())).clicked() {
                        levels.push(l);
                        changed = true;
                        ui.close();
                    }
                }
            });
        });
    });
    if changed {
        structures.page_tree = levels.into_iter().map(|l| l.key().to_string()).collect();
    }
    ui.horizontal(|ui| {
        ui.label(tr("Page numbers count"));
        ui.radio_value(&mut structures.page_numbers, PageNumbers::PerSection, tr("per section"));
        ui.radio_value(&mut structures.page_numbers, PageNumbers::PerDesignation, tr("per designation (&EFS/1 and &EMA/1)"));
        if icons::text_button(ui, Icon::Structure, tr("Sort pages by designation")).clicked() {
            *action = Some(Action::SortPages);
        }
    });
}
