use gtk::prelude::*;
use gtk::{ApplicationWindow, Overlay, Box as GtkBox, Entry, ListBox, Label, Orientation, ScrolledWindow};
use glib::{clone, Propagation};
use std::rc::{Rc, Weak};
use std::cell::RefCell;

use crate::tab_manager::TabManager;

pub struct Command {
    pub name: String,
    pub description: String,
    pub action: Box<dyn Fn() + 'static>,
}

pub struct CommandPalette {
    overlay: Overlay,
    palette_box: GtkBox,
    search_entry: Entry,
    command_list: ListBox,
    commands: Vec<Command>,
    is_visible: bool,
}

impl CommandPalette {
    pub fn new() -> Self {
        let overlay = Overlay::new();
        
        // Create the command palette container
        let palette_box = GtkBox::new(Orientation::Vertical, 0);
                // Initially hide the palette
        palette_box.set_no_show_all(true);
        palette_box.hide();

        palette_box.set_size_request(1000, 600);
        palette_box.set_halign(gtk::Align::Center);
        palette_box.set_valign(gtk::Align::Center);
        palette_box.set_margin_top(100);
        
        // Style the palette box
        let style_context = palette_box.style_context();
        style_context.add_class("command-palette");
        
        // Create search entry
        let search_entry = Entry::new();
        search_entry.set_placeholder_text(Some("Type a command..."));
        search_entry.set_margin_start(10);
        search_entry.set_margin_end(10);
        search_entry.set_margin_top(10);
        
        // Create scrolled window for commands
        let scrolled = ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
        scrolled.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        scrolled.set_size_request(-1, 300);
        scrolled.set_margin_start(10);
        scrolled.set_margin_end(10);
        scrolled.set_margin_bottom(10);
        
        // Create command list
        let command_list = ListBox::new();
        command_list.set_selection_mode(gtk::SelectionMode::Single);
        scrolled.add(&command_list);
        
        // Pack everything
        palette_box.pack_start(&search_entry, false, false, 0);
        palette_box.pack_start(&scrolled, true, true, 0);
        

        
        // Add to overlay
        overlay.add_overlay(&palette_box);
        
        let mut palette = CommandPalette {
            overlay,
            palette_box,
            search_entry,
            command_list,
            commands: Vec::new(),
            is_visible: false,
        };
        
        let tabs = Rc::new(RefCell::new(TabManager::new()));
        palette.setup_default_commands(tabs.clone());

        palette.setup_events();
        palette
    }
    
pub fn is_visible(&self) -> bool {
    self.widget().is_visible()
}
    
fn setup_default_commands(&mut self, tabs: Rc<RefCell<TabManager>>) {
    // Add "New Tab" command
    self.add_command(
        "New Tab",
        "Create a new browser tab",
        Box::new({
           ;
            let tabs = tabs.clone();
            move || {
                if let Ok(tab_manager) = tabs.try_borrow() {
                    let _ = tab_manager.add_tab("New Tab", "https://www.google.com");
                }
            }
        }),
    );

    // Add "Close Tab" command
    self.add_command(
        "Close Tab",
        "Close the currently active tab",
        Box::new({
           
            let tabs = tabs.clone();
            move || {
                if let Ok(tab_manager) = tabs.try_borrow() {
                    let notebook = tab_manager.widget();
                    if let Some(current_page) = notebook.current_page() {
                        // Avoid closing the "+" tab
                        if current_page != notebook.n_pages() - 1 {
                            notebook.remove_page(Some(current_page));
                        }
                    }
                }
            }
        }),
    );

    // Add "Reload Page" command (example placeholder)
    self.add_command("Reload Page", "Reload the current page", Box::new(|| {
        println!("Command: Reload Page executed");
    }));

    // Refresh the command list
    self.refresh_command_list("");
}

    
    fn setup_events(&self) {
        // Search functionality
        let command_list_clone = self.command_list.clone();
        let palette_weak = self.palette_box.downgrade();
        
        self.search_entry.connect_changed(clone!(@weak command_list_clone => move |entry| {
            let query = entry.text().to_string();
            if let Some(palette_box) = palette_weak.upgrade() {
                // We'll need to access commands here - this is a simplified version
                // In a real implementation, you'd store commands in a way accessible here
                CommandPalette::filter_commands(&command_list_clone, &query);
            }
        }));
        
        // Handle Enter key to execute selected command
        self.search_entry.connect_activate(clone!(@weak command_list_clone => move |_| {
            if let Some(row) = command_list_clone.selected_row() {
                // Execute the selected command
                println!("Executing selected command");
            }
        }));
        
        // Handle command selection
        self.command_list.connect_row_activated(move |_list, row| {
            let index = row.index();
            println!("Command {} activated", index);
            // Execute command at index
        });
        
        // Handle Escape key to close palette
        self.search_entry.connect_key_press_event(move |_, key| {
            if key.keyval() == gtk::gdk::keys::constants::Escape {
                println!("Escape pressed - closing palette");
                // Hide palette
                return Propagation::Stop;
            }
            Propagation::Proceed
        });
    }
    
    pub fn add_command(&mut self, name: &str, description: &str, action: Box<dyn Fn() + 'static>) {
        self.commands.push(Command {
            name: name.to_string(),
            description: description.to_string(),
            action,
        });
    }
    
    fn refresh_command_list(&self, filter: &str) {
        // Clear existing items
        for child in self.command_list.children() {
            self.command_list.remove(&child);
        }
        
        // Add filtered commands
        for (index, command) in self.commands.iter().enumerate() {
            if filter.is_empty() || 
               command.name.to_lowercase().contains(&filter.to_lowercase()) ||
               command.description.to_lowercase().contains(&filter.to_lowercase()) {
                
                let row_box = GtkBox::new(Orientation::Vertical, 4);
                row_box.set_margin_start(10);
                row_box.set_margin_end(10);
                row_box.set_margin_top(8);
                row_box.set_margin_bottom(8);
                
                let name_label = Label::new(Some(&command.name));
                name_label.set_halign(gtk::Align::Start);
                let name_style = name_label.style_context();
                name_style.add_class("command-name");
                
                let desc_label = Label::new(Some(&command.description));
                desc_label.set_halign(gtk::Align::Start);
                let desc_style = desc_label.style_context();
                desc_style.add_class("command-description");
                
                row_box.pack_start(&name_label, false, false, 0);
                row_box.pack_start(&desc_label, false, false, 0);
                
                let list_row = gtk::ListBoxRow::new();
                list_row.add(&row_box);
                
                // Store command index as data - using unsafe block
                unsafe {
                    list_row.set_data("command_index", index);
                }
                
                self.command_list.add(&list_row);
            }
        }
        
        self.command_list.show_all();
        
        // Select first item if available
        if let Some(first_row) = self.command_list.row_at_index(0) {
            self.command_list.select_row(Some(&first_row));
        }
    }
    
    fn filter_commands(command_list: &ListBox, _query: &str) {
        // This is a simplified version - in reality you'd re-populate the list
        // based on the query filtering the stored commands
        for child in command_list.children() {
            if let Some(_row) = child.downcast_ref::<gtk::ListBoxRow>() {
                // Simple show/hide based on text content
                // In a real implementation, you'd check against stored command data
                child.set_visible(true);
            }
        }
    }
    
pub fn show(&mut self) {
    if !self.is_visible {
        // Rebuild the command list first
        self.refresh_command_list("");

        // Show the palette container itself
        self.palette_box.show();

        // Explicitly show all children (search entry, scrolled window, listbox, etc.)
        for child in self.palette_box.children() {
            child.show();
        }

        // Focus the search entry
        self.search_entry.grab_focus();
        self.search_entry.set_text("");

        self.is_visible = true;
    }
}

    pub fn hide(&mut self) {
        if self.is_visible {
            self.palette_box.set_visible(false);
            self.is_visible = false;
        }
    }
    
    pub fn toggle(&mut self) {
        if self.is_visible {
            self.hide();
        } else {
            self.show();
        }
    }
    
    pub fn widget(&self) -> &Overlay {
        &self.overlay
    }
}

// CSS styles for the command palette
pub const COMMAND_PALETTE_CSS: &str = r#"
.command-palette {
    background-color: rgba(45, 45, 45, 0.95);
    border-radius: 8px;
    border: 1px solid #666;
    box-shadow: 0 4px 20px rgba(0, 0, 0, 0.3);
}

.command-name {
    font-weight: bold;
    color: #ffffff;
    font-size: 14px;
}

.command-description {
    color: #cccccc;
    font-size: 12px;
}

.command-palette entry {
    background-color: #333;
    color: #fff;
    border: 1px solid #555;
    border-radius: 4px;
    padding: 8px;
}

.command-palette listbox {
    background-color: transparent;
}

.command-palette listbox row {
    border-bottom: 1px solid #444;
}

.command-palette listbox row:selected {
    background-color: #0078d4;
}

.command-palette listbox row:hover {
    background-color: #444;
}
"#;