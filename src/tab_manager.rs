use gtk::prelude::*;
use gtk::{Notebook, Box as GtkBox, Orientation, Button, Label};
use glib::ControlFlow;
use crate::browser::Browser;
use std::error::Error;

pub struct TabManager {
    pub notebook: Notebook,
}

impl TabManager {
    pub fn new() -> Self {
        let notebook = Notebook::new();
        let manager = TabManager { notebook };
        
        // Add initial tab
        let _ = manager.add_tab("Google", "https://www.google.com");
        
        // Add "+" tab
        manager.add_plus_tab();
        manager
    }

    fn add_plus_tab(&self) {
        // Create dummy content for the "+" tab
        let dummy = GtkBox::new(Orientation::Vertical, 0);
        
        // Tab label as "+" - just a simple label, not a button
        let plus_label = Label::new(Some("+"));
        
        // Append dummy page
        self.notebook.append_page(&dummy, Some(&plus_label));
        self.notebook.show_all();
        
        // Connect the entire tab click to add new real tab
        let _notebook_clone = self.notebook.clone();
        let dummy_clone = dummy.clone();
        
        // Make the entire tab clickable by connecting to the tab switch event
        self.notebook.connect_switch_page(move |notebook, _page, page_num| {
            // Check if this is the plus tab (should be the last tab)
            if let Some(plus_page_num) = notebook.page_num(&dummy_clone) {
                if page_num == plus_page_num as u32 {
                    // Add new tab - this will be inserted before the plus tab
                    if let Ok(()) = TabManager::add_tab_static(&notebook, "New Tab", "https://www.google.com") {
                        let n_pages = notebook.n_pages();
                        
                        // Move the plus tab to the end again
                        notebook.reorder_child(&dummy_clone, Some(n_pages - 1));
                        
                        // Switch to the newly created tab (which is now second to last)
                        let new_tab_index = (n_pages - 2) as u32;
                        
                        // Clone notebook for the idle closure
                        let notebook_for_idle = notebook.clone();
                        
                        // Use idle_add to ensure the switch happens after the current event
                        glib::idle_add_local(move || {
                            notebook_for_idle.set_current_page(Some(new_tab_index));
                            ControlFlow::Break
                        });
                    }
                }
            }
        });
    }

    fn add_tab_static(notebook: &Notebook, title: &str, url: &str) -> Result<(), Box<dyn Error>> {
        let browser = Browser::new();
        
        // Handle URL loading - load_url returns ()
        browser.load_url(url);
        
        let content = browser.build_ui();
        
        // Create tab with better styling - GTK3 compatible
        let tab_box = GtkBox::new(Orientation::Horizontal, 4);
        // Note: set_css_classes is GTK4 - for GTK3 use style_context
        let style_context = tab_box.style_context();
        style_context.add_class("tab-header");
        
        let title_label = Label::new(Some(title));
        
        let close_btn = Button::new();
        
        // GTK3 way to set icon - create an image widget
        let close_icon = gtk::Image::from_icon_name(
            Some("window-close-symbolic"), 
            gtk::IconSize::Button
        );
        close_btn.set_image(Some(&close_icon));
        
        // GTK3 way to add CSS class
        let close_style = close_btn.style_context();
        close_style.add_class("flat");
        
        close_btn.set_tooltip_text(Some("Close tab"));
        
        // GTK3 uses pack_start/pack_end instead of append
        tab_box.pack_start(&title_label, true, true, 0);
        tab_box.pack_start(&close_btn, false, false, 0);
        
        // Make sure all tab header widgets are visible
        title_label.show();
        close_btn.show();
        close_icon.show();
        tab_box.show();
        
        let _page_num = notebook.append_page(&content, Some(&tab_box));
        notebook.show_all();
        
        // Set up close handler
        let notebook_weak = notebook.downgrade();
        let content_clone = content.clone();
        close_btn.connect_clicked(move |_| {
            if let Some(notebook) = notebook_weak.upgrade() {
                if let Some(page_num) = notebook.page_num(&content_clone) {
                    notebook.remove_page(Some(page_num));
                }
            }
        });
        
        Ok(())
    }

    pub fn add_tab(&self, title: &str, url: &str) -> Result<(), Box<dyn Error>> {
        Self::add_tab_static(&self.notebook, title, url)
    }

    pub fn widget(&self) -> &Notebook {
        &self.notebook
    }
}