use std::rc::Rc;
use std::sync::Arc;

use gtk4 as gtk;
use gtk4::prelude::*;

use crate::app::ViewerController;
use crate::session::{toggle_bookmark_page, toggle_favorite_document};
use crate::viewer_state::{DEFAULT_ZOOM, SplitViewMode};

pub(crate) enum UiCommand {
    FocusSearch,
    ToggleSidebar,
    ToggleFavoriteDocument,
    ShowAbout,
    OpenSettingsDialog,
    ToggleFullscreen,
    TogglePresentation,
    ToggleCurrentPageBookmark,
    ToggleSplitViewHorizontal,
    ToggleSplitViewVertical,
    CloseSplitView,
    ToggleSplitSync,
    ShowDocumentProperties,
    ZoomPreset(f64),
    FitWidth,
    FitPage,
    CycleLayoutMode,
    CloseActiveDocument,
    RestoreClosedTab,
    JumpToPage,
}

pub(crate) fn dispatch_ui_command(
    controller: &ViewerController,
    command: UiCommand,
    sidebar: Option<&gtk4::Box>,
) {
    match command {
        UiCommand::FocusSearch => {
            controller.show_search();
        }
        UiCommand::ToggleSidebar => {
            if let Some(sidebar) = sidebar {
                sidebar.set_visible(!sidebar.is_visible());
            } else {
                controller
                    .status
                    .set_text("Painel lateral indisponível nesta visualização.");
            }
        }
        UiCommand::ToggleFavoriteDocument => {
            let path = controller.state.borrow().path.clone();
            if let Some(path) = path {
                let enabled = toggle_favorite_document(&path);
                if enabled {
                    controller
                        .status
                        .set_text("Documento adicionado aos favoritos.");
                } else {
                    controller
                        .status
                        .set_text("Documento removido dos favoritos.");
                }
            } else {
                controller
                    .status
                    .set_text("Abra um documento para favoritar.");
            }
        }
        UiCommand::ShowAbout => {
            controller
                .status
                .set_text("gpdfview: visualizador PDF em Rust + GTK4 inspirado no qpdfview.");
        }
        UiCommand::OpenSettingsDialog => {
            controller.show_settings_dialog();
        }
        UiCommand::ToggleFullscreen => {
            crate::navigation::toggle_fullscreen(controller);
        }
        UiCommand::TogglePresentation => {
            controller.toggle_presentation_mode();
        }
        UiCommand::ToggleCurrentPageBookmark => {
            let Some(path) = controller.state.borrow().path.clone() else {
                controller
                    .status
                    .set_text("Abra um documento antes de criar um marcador.");
                return;
            };
            let page_index = controller.state.borrow().page_index;
            let label = format!("Página {}", page_index + 1);
            let added = toggle_bookmark_page(&path, page_index, Some(&label));
            if added {
                controller
                    .status
                    .set_text("Marcador da página atual adicionado.");
            } else {
                controller
                    .status
                    .set_text("Marcador da página atual removido.");
            }
        }
        UiCommand::ToggleSplitViewHorizontal => {
            let mut state = controller.state.borrow_mut();
            state.split_mode = SplitViewMode::Horizontal;
            let max_index = state.page_count.max(1) - 1;
            state.split_secondary_page_index = if state.page_count > 0 {
                (state.page_index + 1).clamp(0, max_index)
            } else {
                0
            };
            drop(state);
            crate::rendering::update_canvas_size(controller);
            controller.area.queue_draw();
        }
        UiCommand::ToggleSplitViewVertical => {
            let mut state = controller.state.borrow_mut();
            state.split_mode = SplitViewMode::Vertical;
            let max_index = state.page_count.max(1) - 1;
            state.split_secondary_page_index = if state.page_count > 0 {
                (state.page_index + 1).clamp(0, max_index)
            } else {
                0
            };
            drop(state);
            crate::rendering::update_canvas_size(controller);
            controller.area.queue_draw();
        }
        UiCommand::CloseSplitView => {
            let mut state = controller.state.borrow_mut();
            state.split_mode = SplitViewMode::Off;
            state.split_secondary_page_index = state.page_index;
            drop(state);
            crate::rendering::update_canvas_size(controller);
            controller.area.queue_draw();
        }
        UiCommand::ToggleSplitSync => {
            let mut state = controller.state.borrow_mut();
            state.split_sync = !state.split_sync;
            if state.split_sync {
                state.sync_split_view_to_primary();
            }
            let mode_message = if state.split_sync {
                "sincronizado"
            } else {
                "desacoplado"
            };
            controller
                .status
                .set_text(&format!("Divisão de visualização {mode_message}."));
            drop(state);
            controller.area.queue_draw();
        }
        UiCommand::ShowDocumentProperties => {
            controller.show_document_properties();
        }
        UiCommand::ZoomPreset(scale) => {
            crate::navigation::set_zoom(controller, scale);
        }
        UiCommand::FitWidth => {
            crate::navigation::fit_width(controller);
        }
        UiCommand::FitPage => {
            crate::navigation::fit_page(controller);
        }
        UiCommand::CycleLayoutMode => {
            cycle_layout_mode(controller);
        }
        UiCommand::CloseActiveDocument => {
            close_active_document(controller);
        }
        UiCommand::RestoreClosedTab => {
            restore_closed_tab(controller);
        }
        UiCommand::JumpToPage => {
            show_jump_to_page_dialog(controller);
        }
    }
}

fn cycle_layout_mode(controller: &ViewerController) {
    let path = controller.state.borrow().path.clone();
    if path.is_none() {
        controller
            .status
            .set_text("Abra um documento para mudar o layout.");
        return;
    }
    let next_mode = controller.state.borrow().layout_mode.next();
    {
        let mut state = controller.state.borrow_mut();
        state.layout_mode = next_mode;
        if state.split_mode != crate::viewer_state::SplitViewMode::Off {
            state.split_mode = crate::viewer_state::SplitViewMode::Off;
            state.split_secondary_page_index = state.page_index;
        }
    }
    update_layout_label(controller);
    crate::rendering::update_canvas_size(controller);
    controller.area.queue_draw();
}

fn update_layout_label(controller: &ViewerController) {
    let label = controller.state.borrow().layout_mode.as_str();
    let text = match label {
        "single" => "Página única",
        "continuous" => "Contínuo",
        "two-page" => "Duas páginas",
        _ => "Página única",
    };
    controller.layout_toggle.set_label(text);
}

fn close_active_document(controller: &ViewerController) {
    let Some(path) = controller.state.borrow().path.clone() else {
        return;
    };
    let mut state = controller.state.borrow_mut();
    state.page_index = 0;
    state.page_count = 0;
    state.path = None;
    state.scale = DEFAULT_ZOOM;
    state.rotation = 0;
    state.page_width_points = 0.0;
    state.page_height_points = 0.0;
    state.search_query.clear();
    state.search_results.clear();
    state.search_highlights.clear();
    state.layout_mode = crate::viewer_state::LayoutMode::default();
    state.split_mode = crate::viewer_state::SplitViewMode::Off;
    drop(state);
    *controller.surface.borrow_mut() = None;
    update_layout_label(controller);
    crate::rendering::update_canvas_size(controller);
    controller.area.queue_draw();
    controller.status.set_text("Documento fechado.");
}

fn restore_closed_tab(controller: &ViewerController) {
    let Some(tab_manager) = controller.tab_manager.upgrade() else {
        controller
            .status
            .set_text("Gerenciador de abas indisponível.");
        return;
    };
    let Some(path) = tab_manager.borrow().restore_last_closed_path() else {
        controller
            .status
            .set_text("Não há aba fechada para restaurar.");
        return;
    };
    controller.open_document(path);
}

fn show_jump_to_page_dialog(controller: &ViewerController) {
    let page_count = controller.state.borrow().page_count;
    if page_count <= 0 {
        controller
            .status
            .set_text("Abra um documento para navegar para uma página.");
        return;
    }
    let current = controller.state.borrow().page_index + 1;
    let dialog = gtk::Dialog::builder()
        .transient_for(&controller.window)
        .modal(true)
        .title("Pular para página")
        .default_width(320)
        .build();
    dialog.add_button("Cancelar", gtk::ResponseType::Cancel);
    dialog.add_button("Ir", gtk::ResponseType::Ok);

    let content = dialog.content_area();
    let box_ = gtk::Box::new(gtk::Orientation::Vertical, 12);
    box_.set_margin_top(16);
    box_.set_margin_bottom(16);
    box_.set_margin_start(16);
    box_.set_margin_end(16);
    let label = gtk::Label::new(Some(&format!(
        "Informe o número da página (1 a {page_count}):"
    )));
    label.set_xalign(0.0);
    box_.append(&label);
    let spin = gtk::SpinButton::with_range(1.0, page_count as f64, 1.0);
    spin.set_value(current as f64);
    box_.append(&spin);
    content.append(&box_);

    let search_gen = controller.search_generation.clone();
    let state = Rc::clone(&controller.state);
    let area = controller.area.clone();
    let scrolled = controller.scrolled.clone();
    dialog.connect_response(move |d, response| {
        if response == gtk::ResponseType::Ok {
            let page = spin.value() as i32 - 1;
            let path_opt = { state.borrow().path.clone() };
            if let Some(path) = path_opt {
                crate::navigation::navigate_to_with_gen(
                    search_gen.clone(),
                    Rc::clone(&state),
                    area.clone(),
                    scrolled.clone(),
                    path,
                    page,
                    true,
                );
            }
        }
        d.close();
    });
    dialog.show();
}
