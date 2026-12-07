use std::rc::Rc;

use gtk4 as gtk;
use gtk4::prelude::*;

use crate::app::ViewerController;
use crate::session::{toggle_bookmark_page, toggle_favorite_document};
use crate::viewer_state::SplitViewMode;

pub(crate) enum UiCommand {
    FocusSearch,
    ToggleFavoriteDocument,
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
    CloseActiveDocument,
    JumpToPage,
}

pub(crate) fn dispatch_ui_command(controller: Rc<ViewerController>, command: UiCommand) {
    match command {
        UiCommand::FocusSearch => {
            controller.show_search();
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
        UiCommand::CloseActiveDocument => {
            close_active_document(&controller);
        }
        UiCommand::JumpToPage => {
            show_jump_to_page_dialog(Rc::clone(&controller));
        }
    }
    // B33: commands that call navigation helpers directly (ZoomPreset,
    // FitWidth, FitPage) used to skip the state notification, so the
    // sidebar and the menu sensitivity lagged behind the view. Most
    // commands already notify inside their own method; a second
    // notification is harmless (the listeners are gated).
    controller.notify_state_changed();
}

fn close_active_document(controller: &ViewerController) {
    if controller.state.borrow().path.is_none() {
        return;
    }
    // B12: same clearing as closing the tab — no second implementation
    // to drift away from it.
    controller.clear_document_state();
    controller.status.set_text("Documento fechado.");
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
