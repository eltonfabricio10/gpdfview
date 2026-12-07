use std::rc::Rc;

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
    controller: Rc<ViewerController>,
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
            crate::navigation::toggle_fullscreen(&controller);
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
            controller.set_split_view(SplitViewMode::Horizontal);
        }
        UiCommand::ToggleSplitViewVertical => {
            controller.set_split_view(SplitViewMode::Vertical);
        }
        UiCommand::CloseSplitView => {
            controller.close_split_view();
        }
        UiCommand::ToggleSplitSync => {
            let sync = !controller.state.borrow().split_sync;
            controller.set_split_sync(sync);
            let mode_message = if sync {
                "sincronizado"
            } else {
                "desacoplado"
            };
            controller
                .status
                .set_text(&format!("Divisão de visualização {mode_message}."));
        }
        UiCommand::ShowDocumentProperties => {
            controller.show_document_properties();
        }
        UiCommand::ZoomPreset(scale) => {
            crate::navigation::set_zoom(&controller, scale);
        }
        UiCommand::FitWidth => {
            crate::navigation::fit_width(&controller);
        }
        UiCommand::FitPage => {
            crate::navigation::fit_page(&controller);
        }
        UiCommand::CycleLayoutMode => {
            cycle_layout_mode(&controller);
        }
        UiCommand::CloseActiveDocument => {
            close_active_document(&controller);
        }
        UiCommand::RestoreClosedTab => {
            restore_closed_tab(&controller);
        }
        UiCommand::JumpToPage => {
            show_jump_to_page_dialog(Rc::clone(&controller));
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
    controller.set_layout_mode(next_mode);
}

fn close_active_document(controller: &ViewerController) {
    if controller.state.borrow().path.is_none() {
        return;
    }
    let mut state = controller.state.borrow_mut();
    state.page_index = 0;
    state.page_count = 0;
    state.path = None;
    state.scale = DEFAULT_ZOOM;
    state.rotation = 0;
    state.page_width_points = 0.0;
    state.page_height_points = 0.0;
    state.page_sizes.clear();
    state.cache_fingerprint = None;
    state.search_query.clear();
    state.search_results.clear();
    state.search_highlights.clear();
    state.layout_mode = crate::viewer_state::LayoutMode::default();
    state.split_mode = crate::viewer_state::SplitViewMode::Off;
    drop(state);
    *controller.surface.borrow_mut() = None;
    // The render cache belongs to the closed document (B16).
    controller.cache.borrow_mut().clear();
    controller.page_metadata.borrow_mut().clear();
    controller.sync_layout_toggle_label();
    crate::rendering::update_canvas_size(controller);
    controller.area.queue_draw();
    controller.print_button.set_sensitive(false);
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

fn show_jump_to_page_dialog(controller: Rc<ViewerController>) {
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

    // B5: jumping must render the requested page, not just update the state
    // and queue a draw. `navigate_to` requests the render (and persists the
    // view on a cache hit) and notifies the state listeners. The search
    // generation is bumped first so a search running in the background
    // cannot pull the view back to its first match afterwards.
    dialog.connect_response(move |d, response| {
        if response == gtk::ResponseType::Ok {
            let page = spin.value() as i32 - 1;
            controller
                .search_generation
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            controller.navigate_to(page);
        }
        d.close();
    });
    dialog.show();
}
