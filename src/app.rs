use gtk::prelude::*;
use gtk::{Application, CssProvider, StyleContext};
use webkit2gtk::WebViewExt;
use std::rc::Rc;
use std::cell::RefCell;
use crate::ui;
use crate::tab_manager::TabManager;
use crate::command_palette::{CommandPalette, COMMAND_PALETTE_CSS};

pub struct App {
    app: Application,
}

impl App {
    pub fn new() -> Self {
        let app = Application::builder()
            .application_id("application.le_browser")
            .build();
        App { app }
    }

    fn scroll_webview_down(widget: &gtk::Widget) {
        // Recursively search for WebView widget and execute scroll JavaScript
        if let Ok(webview) = widget.clone().downcast::<webkit2gtk::WebView>() {
            webview.run_javascript("window.scrollBy({top: 100, behavior: 'smooth'});", None::<&gtk::gio::Cancellable>, |_| {});
        } else {
            // If this widget is a container, check its children
            if let Ok(container) = widget.clone().downcast::<gtk::Container>() {
                container.foreach(|child| {
                    Self::scroll_webview_down(child);
                });
            }
        }
    }

    fn scroll_webview_up(widget: &gtk::Widget) {
        // Recursively search for WebView widget and execute scroll JavaScript
        if let Ok(webview) = widget.clone().downcast::<webkit2gtk::WebView>() {
            webview.run_javascript("window.scrollBy({top: -100, behavior: 'smooth'});", None::<&gtk::gio::Cancellable>, |_| {});
        } else {
            // If this widget is a container, check its children
            if let Ok(container) = widget.clone().downcast::<gtk::Container>() {
                container.foreach(|child| {
                    Self::scroll_webview_up(child);
                });
            }
        }
    }

    fn switch_to_tab(tabs: &Rc<RefCell<TabManager>>, tab_index: u32) {
        if let Ok(tab_manager) = tabs.try_borrow() {
            let notebook = tab_manager.widget();
            let n_pages = notebook.n_pages();
            
            // Don't switch to the "+" tab (which is always the last one)
            if tab_index < n_pages - 1 {
                notebook.set_current_page(Some(tab_index));
                println!("Switched to tab {}", tab_index + 1);
            }
        }
    }

    pub fn run(&self) {
        self.app.connect_activate(|app| {
            // Load command palette CSS
            let provider = CssProvider::new();
            provider.load_from_data(COMMAND_PALETTE_CSS.as_bytes())
                .expect("Failed to load CSS");
            StyleContext::add_provider_for_screen(
                &gtk::gdk::Screen::default().expect("Error initializing CSS provider"),
                &provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );

            // Create tab manager wrapped in Rc<RefCell<>> for sharing
            let tabs = Rc::new(RefCell::new(TabManager::new()));

            // Create command palette wrapped in Rc<RefCell> for shared access
            let command_palette = Rc::new(RefCell::new(CommandPalette::new()));

            // Add the tab manager widget to the command palette overlay
            if let Ok(tab_manager) = tabs.try_borrow() {
                command_palette.borrow().widget().add(tab_manager.widget());
            }

            // Create window with the overlay (tabs + command palette)
            let win = ui::window::build_window(
                app,
                "le browser",
                command_palette.borrow().widget().clone(),
            );

            // Set up global hotkeys
            {
                let palette_clone = command_palette.clone();
                let tabs_clone = tabs.clone();
                win.connect_key_press_event(move |_, key| {
                    let modifiers = key.state();
                    let keyval = key.keyval();

                    // Ctrl + Shift + P for command palette
                    if modifiers.contains(gtk::gdk::ModifierType::CONTROL_MASK)
                        && modifiers.contains(gtk::gdk::ModifierType::SHIFT_MASK)
                        && keyval == gtk::gdk::keys::constants::P
                    {
                        println!("Pressed Ctrl+Shift+P");
                        palette_clone.borrow_mut().toggle();
                        return glib::Propagation::Stop;
                    }

                    // Ctrl + Alt + 1-9 for tab switching (i3-style)
                    if modifiers.contains(gtk::gdk::ModifierType::CONTROL_MASK)
                        && modifiers.contains(gtk::gdk::ModifierType::MOD1_MASK) {
                        let tab_index = match keyval {
                            gtk::gdk::keys::constants::_1 => Some(0),
                            gtk::gdk::keys::constants::_2 => Some(1),
                            gtk::gdk::keys::constants::_3 => Some(2),
                            gtk::gdk::keys::constants::_4 => Some(3),
                            gtk::gdk::keys::constants::_5 => Some(4),
                            gtk::gdk::keys::constants::_6 => Some(5),
                            gtk::gdk::keys::constants::_7 => Some(6),
                            gtk::gdk::keys::constants::_8 => Some(7),
                            gtk::gdk::keys::constants::_9 => Some(8),
                            _ => None,
                        };

                        if let Some(index) = tab_index {
                            Self::switch_to_tab(&tabs_clone, index);
                            return glib::Propagation::Stop;
                        }
                    }

                    // J key for scrolling down
                    if keyval == gtk::gdk::keys::constants::j {
                        if let Ok(tab_manager) = tabs_clone.try_borrow() {
                            let notebook = tab_manager.widget();
                            if let Some(current_page) = notebook.current_page() {
                                if let Some(page_widget) = notebook.nth_page(Some(current_page)) {
                                    Self::scroll_webview_down(&page_widget);
                                }
                            }
                        }
                        return glib::Propagation::Stop;
                    }

                    // K key for scrolling up
                    if keyval == gtk::gdk::keys::constants::k {
                        if let Ok(tab_manager) = tabs_clone.try_borrow() {
                            let notebook = tab_manager.widget();
                            if let Some(current_page) = notebook.current_page() {
                                if let Some(page_widget) = notebook.nth_page(Some(current_page)) {
                                    Self::scroll_webview_up(&page_widget);
                                }
                            }
                        }
                        return glib::Propagation::Stop;
                    }

                    glib::Propagation::Proceed
                });
            }

            // Show everything except the command palette
            win.show_all();
            command_palette.borrow_mut().hide(); // hide palette initially
        });
        self.app.run();
    }
}