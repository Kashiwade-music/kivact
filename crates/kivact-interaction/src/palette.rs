//! Role: Expose the command palette behavior.
mod handle;
pub use handle::{
    Command, CommandGroup, CommandListApi, CommandPaletteApi, filter_commands, use_command_list,
    use_command_palette,
};
