//! Safe wrapper for classic SA-MP menus.
//!
//! Provides menu creation, columns, rows, captions, and player visibility controls.

pub mod events;
pub mod functions;

use crate::{players::Player, types::vector::Vector2};
pub use functions::load_functions;

use std::ffi::c_void;

pub struct Menu {
    handle: *const c_void,
}

impl Menu {
    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Self { handle }
    }

    /// Creates a classic SA-MP native menu.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let menu = Menu::create("Shop", 1, Vector2::new(200.0, 100.0), 150.0, 0.0);
    /// ```
    #[must_use]
    pub fn create(
        title: &str,
        columns: u32,
        position: Vector2,
        column1_width: f32,
        column2_width: f32,
    ) -> Option<Menu> {
        let mut _id = 0;
        functions::Menu_Create(
            title,
            columns,
            position.x,
            position.y,
            column1_width,
            column2_width,
            &mut _id,
        )
    }

    /// Destroys the menu.
    #[must_use]
    pub fn destroy(&self) -> bool {
        functions::Menu_Destroy(self)
    }

    /// Adds an item row to the specified column.
    #[must_use]
    pub fn add_item(&self, column: u8, text: &str) -> i32 {
        functions::Menu_AddItem(self, column, text)
    }

    /// Sets the header caption for a column.
    #[must_use]
    pub fn set_column_header(&self, column: u8, header_title: &str) -> bool {
        functions::Menu_SetColumnHeader(self, column, header_title)
    }

    /// Shows the menu to `player`.
    #[must_use]
    pub fn show_for_player(&self, player: &Player) -> bool {
        functions::Menu_ShowForPlayer(self, player)
    }

    /// Hides the menu from `player`.
    #[must_use]
    pub fn hide_for_player(&self, player: &Player) -> bool {
        functions::Menu_HideForPlayer(self, player)
    }

    /// Disables the entire menu.
    #[must_use]
    pub fn disable(&self) -> bool {
        functions::Menu_Disable(self)
    }

    /// Disables a specific row so it cannot be selected.
    #[must_use]
    pub fn disable_row(&self, row: u8) -> bool {
        functions::Menu_DisableRow(self, row)
    }

    /// Returns `true` if the menu is disabled.
    #[must_use]
    pub fn is_disabled(&self) -> bool {
        functions::Menu_IsDisabled(self)
    }

    /// Returns `true` if the specified row is disabled.
    #[must_use]
    pub fn is_row_disabled(&self, row: i32) -> bool {
        functions::Menu_IsRowDisabled(self, row)
    }

    /// Returns the number of columns in this menu.
    #[must_use]
    pub fn get_columns(&self) -> i32 {
        functions::Menu_GetColumns(self)
    }

    /// Returns the number of rows in the specified column.
    #[must_use]
    pub fn get_items(&self, column: i32) -> i32 {
        functions::Menu_GetItems(self, column)
    }

    /// Returns the screen position of this menu.
    #[must_use]
    pub fn get_pos(&self) -> Vector2 {
        let mut pos = Vector2::default();
        functions::Menu_GetPos(self, &mut pos.x, &mut pos.y);
        pos
    }

    /// Returns the column widths configured for this menu.
    #[must_use]
    pub fn get_column_width(&self) -> (f32, f32) {
        let (mut column1_width, mut column2_width) = (0.0, 0.0);
        functions::Menu_GetColumnWidth(self, &mut column1_width, &mut column2_width);
        (column1_width, column2_width)
    }

    /// Returns the header caption for the specified column.
    #[must_use]
    pub fn get_column_header(&self, column: i32) -> String {
        let mut header = String::new();
        functions::Menu_GetColumnHeader(self, column, &mut header, 32);
        header
    }

    /// Returns the text label of the specified cell.
    #[must_use]
    pub fn get_item(&self, column: i32, row: i32) -> String {
        let mut title = String::new();
        functions::Menu_GetItem(self, column, row, &mut title, 32);
        title
    }

    /// Returns the menu's numeric ID.
    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::Menu_GetID(self)
    }

    /// Looks up a `Menu` handle by numeric ID.
    #[must_use]
    pub fn from_id(id: i32) -> Option<Menu> {
        functions::Menu_FromID(id)
    }
}
