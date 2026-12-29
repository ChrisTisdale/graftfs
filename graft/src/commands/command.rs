/*
 * graftfs
 * Copyright (C) 2026 Chris Tisdale
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <http://www.gnu.org/licenses/>.
 */

use crate::commands::color_support::ColorPrinter;
use crate::commands::command_error::InvalidPathSnafu;
use crate::commands::stow_data::StowFilter;
use crate::commands::{CommandError, CommandOperation, ListData, RestowData, StowData, UnstowData};
use crate::config::path_resolver::path_relative_from;
use crate::config::{ConflictStrategy, FolderConflictStrategy, LinkingStrategy};
use grep::matcher::Matcher;
use snafu::ResultExt;
use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::fmt::{Debug, Display, Formatter};
use std::path::{Path, PathBuf};
use tracing::{debug, error, info, instrument, trace, warn};

/// Represents a structure that encapsulates data and an associated operation related to command processing.
///
/// This generic structure provides a way to associate a dataset (`TData`) with a specific operation
/// (`TOperation`) that processes an iterator of results.
///
/// # Type Parameters
/// - `TData`: The type of the data associated with the command.
/// - `TOperation`: A type that implements the `CommandOperation` trait. This defines the
///   operation associated with processing the command's data.
#[derive(Debug)]
pub struct CommandData<TData, TOperation: CommandOperation> {
    pub(crate) data: TData,
    pub(crate) operation: TOperation,
}

/// Represents a set of commands for managing stowing operations with associated data.
///
/// The `Command` enum encapsulates three different operations: `Stow`, `Unstow`, and `Restow`.
/// Each operation is parameterized over custom iterator and command types, enabling flexibility
/// and extensibility for different use cases.
///
/// # Type Parameters
///
/// - `TCommand`: A type implementing the `CommandOperation` trait, representing the command behavior.
///
/// # Variants
///
/// * `Stow`:
///     - Contains `CommandData` specialized with `StowData`.
///     - Represents an operation to "stow" (move or organize) specific resources associated with paths.
///
/// * `Unstow`:
///     - Contains `CommandData` specialized with `UnstowData`.
///     - Represents an operation to "unstow" (revert or remove organization) specific resources tied to paths.
///
/// * `Restow`:
///     - Contains `CommandData` specialized with `RestowData`.
///     - Represents an operation to "restow" (reorganize or refresh organization) specific resources associated with paths.
///
/// # Example
/// ```
/// use std::error::Error;
/// use graft::commands::{Command, CommandBuilder, CommandOperationImpl, CommandError, StowData, StowOptions};
///
/// fn main() -> Result<(), Box<dyn Error>> {
///     let directory = std::env::current_dir()?;
///     let parent = directory.parent().map(|p| p.to_path_buf());
///     if let Some(parent) = parent {
///         let builder = CommandBuilder::<CommandOperationImpl>::new()
///             .with_packages(vec![directory])
///             .with_target(parent)
///             .stow();
///         let command = builder.build()?;
///         println!("Built command: {command}");
///     }
///
///     return Ok(());
/// }
/// ```
pub enum Command<TCommand: CommandOperation> {
    /// Links packages into the target directory.
    Stow(CommandData<StowData, TCommand>),
    /// Removes the links of packages from the target directory.
    Unstow(CommandData<UnstowData, TCommand>),
    /// Unstows packages and then stows them again.
    Restow(CommandData<RestowData, TCommand>),
    /// Lists the links of packages in the target directory.
    List(CommandData<ListData, TCommand>),
}

impl<TCommand: CommandOperation> Display for Command<TCommand> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Stow(_) => write!(f, "Stow"),
            Self::Unstow(_) => write!(f, "UnStow"),
            Self::Restow(_) => write!(f, "ReStow"),
            Self::List(_) => write!(f, "List"),
        }
    }
}

impl<TCommand: CommandOperation> Debug for Command<TCommand> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Stow(d) => f.debug_struct("Stow").field("data", &d.data).finish(),
            Self::Unstow(d) => f.debug_struct("Unstow").field("data", &d.data).finish(),
            Self::Restow(d) => f.debug_struct("Restow").field("data", &d.data).finish(),
            Self::List(d) => f.debug_struct("List").field("data", &d.data).finish(),
        }
    }
}

struct StowPackage<'a, TData> {
    directory: &'a Path,
    data: &'a TData,
}

impl<TCommand: CommandOperation> Command<TCommand> {
    /// Execute the command.
    ///
    /// # Arguments
    /// * `self`: The command to execute.
    ///
    /// returns: Result<(), `CommandError`>
    /// The result of the command execution.
    ///
    /// # Errors
    /// * `CommandError::InvalidStowDirectory` - Returned when the stowed directory does not exist or is not a directory
    /// * `CommandError::InvalidTargetDirectory` - Returned when the target directory does not exist or is not a directory
    /// * `CommandError::DirectoryEntryAlreadyExists` - Returned when a directory entry already exists and the command is configured to adopt it
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use std::error::Error;
    /// use graft::commands::{Command, CommandBuilder, CommandOperationImpl, CommandError, StowData, StowOptions};
    ///
    /// fn main() -> Result<(), Box<dyn Error>> {
    ///     let directory = std::env::current_dir()?;
    ///     let parent = directory.parent().map(|p| p.to_path_buf());
    ///     if let Some(parent) = parent {
    ///         let builder = CommandBuilder::<CommandOperationImpl>::new()
    ///             .with_packages(vec![directory])
    ///             .with_target(parent)
    ///             .stow();
    ///         let command = builder.build()?;
    ///         command.execute()?;
    ///     }
    ///
    ///     return Ok(());
    /// }
    /// ```
    #[instrument(level = "debug", skip_all)]
    pub fn execute(self) -> Result<(), CommandError> {
        match self {
            Self::Stow(mut a) => Self::process_stow(&a.data, &mut a.operation),
            Self::Unstow(mut a) => Self::process_unstow(&a.data, &mut a.operation),
            Self::Restow(mut a) => Self::process_restow(&a.data, &mut a.operation),
            Self::List(mut a) => Self::process_list(&a.data, &mut a.operation),
        }
    }

    #[instrument(level = "debug", skip_all)]
    fn process_stow(args: &StowData, operation: &mut TCommand) -> Result<(), CommandError> {
        if !operation.is_directory(&args.target) {
            error!(target_dir = ?args.target, "Target directory does not exist or is not a directory");
            return Err(CommandError::InvalidTargetDirectory {
                directory: args.target.display().to_string(),
            });
        }

        for package in &args.packages {
            let stow_package = StowPackage {
                directory: package,
                data: args,
            };

            Self::process_stow_package(&stow_package, operation)?;
        }

        Ok(())
    }

    fn process_stow_package(package: &StowPackage<StowData>, operation: &mut TCommand) -> Result<(), CommandError> {
        info!(package_dir = ?package.directory, target_dir = ?package.data.target, "Stowing files");

        if package.directory == package.data.target {
            error!(
                stow_dir = ?package.directory,
                target_dir = ?package.data.target,
                "Stow directory cannot be the same as the target directory"
            );

            return Err(CommandError::InvalidStowDirectory {
                directory: package.directory.display().to_string(),
            });
        }

        if !operation.is_directory(&package.data.target) {
            error!(target_dir = ?package.data.target, "Target directory does not exist or is not a directory");
            return Err(CommandError::InvalidTargetDirectory {
                directory: package.data.target.display().to_string(),
            });
        }

        if !operation.is_directory(package.directory) {
            error!(stow_dir = ?package.directory, "Stow directory does not exist or is not a directory");
            return Err(CommandError::StowDirectoryNotFound {
                directory: package.directory.display().to_string(),
            });
        }

        Self::process_directory_entry(package.directory, &package.data.target, package, operation)?;
        Ok(())
    }

    fn path_matches_filter<TMethod: Display + ?Sized, TMatcher: Matcher>(
        caller: &TMethod,
        entry_path: &Path,
        filters: &[TMatcher],
    ) -> bool {
        trace!(caller = %caller, entry_path = ?entry_path, "Checking if file matches entry");

        if let Some(name) = entry_path.as_os_str().to_str() {
            for matcher in filters {
                if let Some(size) = matcher.shortest_match(name.as_bytes()).unwrap_or(None)
                    && size == name.len()
                {
                    info!(caller = %caller, entry_path = ?entry_path, "Entry found");
                    return true;
                }
            }
        } else {
            warn!(entry_path = ?entry_path, "Failed to get file name for entry");
            return false;
        }

        debug!(caller = %caller, entry_path = ?entry_path, "No matching entry found");
        false
    }

    fn is_ignored(entry_path: &Path, filter: &StowFilter) -> bool {
        trace!(entry_path = ?entry_path, "Checking if item should be ignored");
        Self::path_matches_filter("Ignored", entry_path, &filter.ignored)
    }

    fn is_item_ignored(item: &Path, package: &StowPackage<StowData>) -> bool {
        let filter = &package.data.options.filter;
        Self::is_ignored(item, filter)
            || item
                .strip_prefix(package.directory)
                .is_ok_and(|p| Self::is_ignored(&Path::new("/").join(p), filter))
    }

    fn should_override(entry_path: &Path, filter: &StowFilter) -> bool {
        trace!(entry_path = ?entry_path, "Checking if item should be overridden");
        Self::path_matches_filter("Override", entry_path, &filter.overrides)
    }

    fn process_directory_entry(
        entry: &Path,
        target: &Path,
        package: &StowPackage<StowData>,
        operation: &mut TCommand,
    ) -> Result<(), CommandError> {
        trace!(entry_path = ?entry, "Processing directory entry");
        Self::process_directory(entry, target, package, operation, Self::stow_item)
    }

    fn process_directory<TData, F>(
        entry: &Path,
        target: &Path,
        args: &TData,
        operation: &mut TCommand,
        processor: F,
    ) -> Result<(), CommandError>
    where
        F: Fn(&Path, &Path, &TData, &mut TCommand) -> Result<(), CommandError>,
    {
        for entry in operation.read_directory(entry)? {
            match entry {
                Ok(e) => processor(&e, target, args, operation)?,
                Err(e) => warn!(error = %e, "Failed to read directory entry"),
            }
        }

        Ok(())
    }

    fn stow_item(
        item: &Path,
        target: &Path,
        package: &StowPackage<StowData>,
        operation: &mut TCommand,
    ) -> Result<(), CommandError> {
        trace!(entry_path = ?item, "Reviewing directory entry");
        if Self::is_item_ignored(item, package) {
            debug!(entry_path = ?item, "Ignoring item");
            return Ok(());
        }

        if operation.is_symlink(item) {
            error!(item_path = ?item, "Stow directory contains a symbolic link");

            return Err(CommandError::InvalidStowItem {
                item: item.display().to_string(),
            });
        }

        let no_folding = package.data.options.no_folding && operation.is_directory(item);
        let file_name = Self::get_item_name(item, package.data.options.dot_file_prefix.as_ref())?;
        let full_path = target.join(file_name);
        debug!(entry_path = ?item, no_folding = no_folding, "Trying to stow directory entry");

        if no_folding && !operation.exists(&full_path) {
            return Self::process_fold(package, item, &full_path, operation);
        }

        if operation.exists(&full_path) {
            return Self::handle_existing_item(item, target, package, &full_path, operation);
        }

        Self::link_files(item, target, &full_path, package, operation)?;

        Ok(())
    }

    fn link_files(
        item: &Path,
        target: &Path,
        full_path: &Path,
        package: &StowPackage<StowData>,
        operation: &mut TCommand,
    ) -> Result<(), CommandError> {
        match package.data.options.linking_strategy {
            LinkingStrategy::Short => {
                let item = item.canonicalize().unwrap_or_else(|_| item.to_path_buf());
                let target = target
                    .canonicalize()
                    .unwrap_or_else(|_| target.to_path_buf());
                let source = path_relative_from(&item, &target).unwrap_or(item);
                operation.link_item(&source, full_path)?;
            }
            LinkingStrategy::Full => operation.link_item(item, full_path)?,
        }

        Ok(())
    }

    fn get_item_name(item: &Path, prefix: Option<&String>) -> Result<OsString, CommandError> {
        let file_name = item.file_name().map_or_else(
            || {
                Err(CommandError::InvalidStowItem {
                    item: item.display().to_string(),
                })
            },
            Ok,
        )?;

        if let Some(prefix) = prefix
            && let Some(name) = file_name.to_str()
            && let Some(stripped) = name.strip_prefix(prefix)
        {
            let updated = format!(".{stripped}");
            trace!(name = %name, updated = %updated, "Updating file name");
            return Ok(OsString::from(&updated));
        }

        Ok(file_name.to_owned())
    }

    fn process_fold(
        package: &StowPackage<StowData>,
        entry_path: &Path,
        full_path: &Path,
        operation: &mut TCommand,
    ) -> Result<(), CommandError> {
        info!(path = ?full_path, "Creating directory");
        operation.create_directory(full_path)?;
        Self::process_directory_entry(entry_path, full_path, package, operation)
    }

    fn handle_existing_item(
        item: &Path,
        target: &Path,
        package: &StowPackage<StowData>,
        full_path: &Path,
        operation: &mut TCommand,
    ) -> Result<(), CommandError> {
        trace!(item_path = ?item, target_path = ?full_path, "Handling existing item");

        let item = item.canonicalize().with_context(|_| InvalidPathSnafu {
            path: item.display().to_string(),
        })?;

        if operation.is_symlink(full_path) && operation.read_link(full_path).is_ok_and(|p| p == item) {
            info!(path = ?full_path, "Skipping existing symlink");
            Ok(())
        } else if operation.is_directory(&item) && operation.is_directory(full_path) {
            if Self::handle_existing_folder(&item, full_path, package, operation)? {
                return Self::link_files(&item, target, full_path, package, operation);
            }

            info!(
                path = ?full_path,
                "Directory already exists traversing its children.  Stowing children"
            );

            Self::process_directory_entry(&item, full_path, package, operation)?;
            Ok(())
        } else if Self::should_override(full_path, &package.data.options.filter) && operation.is_symlink(full_path) {
            info!(path = ?full_path, "Overriding existing file");
            operation.remove_item(full_path)?;
            operation.link_item(&item, full_path)?;

            Ok(())
        } else {
            Self::handle_conflict(&item, target, package, full_path, operation)
        }
    }

    fn handle_existing_folder(
        item: &Path,
        full_path: &Path,
        package: &StowPackage<StowData>,
        operation: &mut TCommand,
    ) -> Result<bool, CommandError> {
        let options = &package.data.options;
        if options.folder_conflict_strategy == FolderConflictStrategy::Merge
            || options.no_folding
            || operation.is_symlink(full_path)
            || operation.read_link(full_path)? == item
        {
            return Ok(false);
        }

        match options.folder_conflict_strategy {
            FolderConflictStrategy::Merge => Ok(false),
            FolderConflictStrategy::Replace => {
                if let Some(extra) = Self::find_unmanaged_item(item, full_path, package, operation)? {
                    warn!(path = ?full_path, unmanaged = ?extra, "Folder has items that are not in the package.  Merging instead of replacing");
                    return Ok(false);
                }

                info!(existing = ?full_path, item = ?item, "Replacing existing folder");
                Self::remove_folder(full_path, operation)?;
                Ok(true)
            }
            FolderConflictStrategy::Adopt => {
                if !Self::should_override(full_path, &options.filter) {
                    warn!(path = ?full_path, "Folder does not match an override.  Merging instead of adopting");
                    return Ok(false);
                }

                if let Some(invalid) = Self::find_unadoptable_item(item, full_path, operation)? {
                    warn!(path = ?full_path, item = ?invalid, "Folder has an item that cannot be adopted.  Merging instead of adopting");
                    return Ok(false);
                }

                info!(existing = ?full_path, item = ?item, "Adopting existing folder");
                Self::adopt_folder(item, full_path, package, operation)?;
                Ok(true)
            }
        }
    }

    fn find_unadoptable_item(
        item: &Path,
        existing: &Path,
        operation: &TCommand,
    ) -> Result<Option<PathBuf>, CommandError> {
        for entry in operation.read_directory(existing)? {
            let entry = entry?;
            let Some(source) = entry.file_name().map(|name| item.join(name)) else {
                return Ok(Some(entry));
            };

            if operation.is_symlink(&entry) {
                if operation.read_link(&entry).is_ok_and(|p| p == source) {
                    continue;
                }

                return Ok(Some(entry));
            }

            let is_directory = operation.is_directory(&entry);
            if (!is_directory && !operation.is_file(&entry))
                || operation.is_symlink(&source)
                || (operation.exists(&source) && is_directory != operation.is_directory(&source))
            {
                return Ok(Some(entry));
            }

            if is_directory && let Some(invalid) = Self::find_unadoptable_item(&source, &entry, operation)? {
                return Ok(Some(invalid));
            }
        }

        Ok(None)
    }

    fn adopt_folder(
        item: &Path,
        existing: &Path,
        package: &StowPackage<StowData>,
        operation: &mut TCommand,
    ) -> Result<(), CommandError> {
        let mut adopted = HashSet::new();
        for entry in operation.read_directory(existing)? {
            let entry = entry?;
            let Some(name) = entry.file_name() else {
                continue;
            };

            let source = item.join(name);
            adopted.insert(source.clone());
            if operation.is_symlink(&entry) {
                operation.remove_link(&entry)?;
            } else if operation.is_directory(&entry) && operation.is_directory(&source) {
                Self::adopt_folder(&source, &entry, package, operation)?;
            } else {
                operation.move_item(&entry, &source)?;
            }
        }

        for entry in operation.read_directory(item)? {
            let entry = entry?;
            if adopted.contains(&entry) || Self::is_item_ignored(&entry, package) {
                continue;
            }

            info!(path = ?entry, "Removing package item that is not in the adopted folder");
            Self::remove_entry(&entry, operation)?;
        }

        operation.remove_item(existing)
    }

    fn find_unmanaged_item(
        item: &Path,
        existing: &Path,
        package: &StowPackage<StowData>,
        operation: &TCommand,
    ) -> Result<Option<PathBuf>, CommandError> {
        for entry in operation.read_directory(existing)? {
            let entry = entry?;
            let Some(source) = entry.file_name().map(|name| item.join(name)) else {
                return Ok(Some(entry));
            };

            if !operation.exists(&source) || Self::is_item_ignored(&source, package) {
                return Ok(Some(entry));
            }

            if operation.is_symlink(&entry) {
                continue;
            }

            if operation.is_directory(&entry) != operation.is_directory(&source) {
                return Ok(Some(entry));
            }

            if operation.is_directory(&entry)
                && let Some(extra) = Self::find_unmanaged_item(&source, &entry, package, operation)?
            {
                return Ok(Some(extra));
            }
        }

        Ok(None)
    }

    fn remove_folder(folder: &Path, operation: &mut TCommand) -> Result<(), CommandError> {
        for entry in operation.read_directory(folder)? {
            let entry = entry?;
            Self::remove_entry(&entry, operation)?;
        }

        operation.remove_item(folder)
    }

    fn remove_entry(entry: &Path, operation: &mut TCommand) -> Result<(), CommandError> {
        if operation.is_symlink(entry) {
            operation.remove_link(entry)
        } else if operation.is_directory(entry) {
            Self::remove_folder(entry, operation)
        } else {
            operation.remove_item(entry)
        }
    }

    fn handle_conflict(
        item: &Path,
        target: &Path,
        package: &StowPackage<StowData>,
        full_path: &Path,
        operation: &mut TCommand,
    ) -> Result<(), CommandError> {
        trace!(item_path = ?item, target_path = ?full_path, "Handling conflict");

        match package.data.options.conflict_strategy {
            ConflictStrategy::Stop => {
                error!(path = ?full_path, "File already exists");
                Err(CommandError::DirectoryEntryAlreadyExists {
                    directory: item
                        .file_name()
                        .unwrap_or_else(|| OsStr::new("Unknown Name"))
                        .display()
                        .to_string(),
                })
            }
            ConflictStrategy::Skip => {
                warn!(path = ?full_path, "File already exists.  Skipping handling this file");
                Ok(())
            }
            ConflictStrategy::Adopt => Self::handle_adopt(item, target, full_path, package, operation),
            ConflictStrategy::Replace => Self::handle_replace(item, target, full_path, package, operation),
        }
    }

    fn handle_replace(
        item: &Path,
        target: &Path,
        full_path: &Path,
        package: &StowPackage<StowData>,
        operation: &mut TCommand,
    ) -> Result<(), CommandError> {
        info!(existing = ?full_path, item = ?item, "Replacing existing file");
        operation.remove_item(full_path)?;
        Self::link_files(item, target, full_path, package, operation)?;
        Ok(())
    }

    fn handle_adopt(
        item: &Path,
        target: &Path,
        full_path: &Path,
        package: &StowPackage<StowData>,
        operation: &mut TCommand,
    ) -> Result<(), CommandError> {
        if operation.is_symlink(full_path) {
            warn!(path = ?full_path, "Cannot adopt symlink");
            return Err(CommandError::UnableToMoveItem {
                item: item.display().to_string(),
            });
        }

        info!(existing = ?full_path, item = ?item, "Adopting existing file");
        if operation.is_directory(item) || operation.is_directory(full_path) {
            operation.remove_item(item)?;
        }

        operation.move_item(full_path, item)?;
        Self::link_files(item, target, full_path, package, operation)?;
        Ok(())
    }

    #[instrument(level = "debug", skip_all)]
    fn process_unstow(args: &UnstowData, operation: &mut TCommand) -> Result<(), CommandError> {
        for package in &args.packages {
            info!(package_dir = ?package, target_dir = ?args.target, "Unstowing files");

            Self::unstow_directory_entry(package, &args.target, args, operation)?;
        }

        Ok(())
    }

    #[instrument(level = "debug", skip_all)]
    fn process_list(args: &ListData, operation: &mut TCommand) -> Result<(), CommandError> {
        for package in &args.packages {
            info!(package_dir = ?package, target_dir = ?args.target, "Listing files that are stowed");
            Self::list_directory_entry(package, &args.target, args, operation)?;
        }

        Ok(())
    }

    fn unstow_directory_entry(
        entry: &Path,
        target: &Path,
        args: &UnstowData,
        operation: &mut TCommand,
    ) -> Result<(), CommandError> {
        Self::process_directory(entry, target, args, operation, Self::unstow_item)
    }

    fn unstow_item(
        item: &Path,
        target: &Path,
        args: &UnstowData,
        operation: &mut TCommand,
    ) -> Result<(), CommandError> {
        let item = item.canonicalize().with_context(|_| InvalidPathSnafu {
            path: item.display().to_string(),
        })?;

        let item_name = Self::get_item_name(&item, args.dot_file_prefix.as_ref())?;
        let full_path = target.join(item_name);

        if operation.is_symlink(&full_path) && operation.read_link(&full_path).is_ok_and(|p| p == item) {
            info!(path = ?full_path, "Removing symlink");
            operation.remove_link(&full_path)?;
            Self::cleanup_empty_parent(&full_path, target, operation)?;
        } else if operation.is_directory(&full_path) && operation.is_directory(&item) {
            Self::unstow_directory_entry(&item, &full_path, args, operation)?;
            if operation.is_directory(&full_path)
                && operation
                    .read_directory(&full_path)
                    .is_ok_and(|mut entries| entries.next().is_none())
            {
                info!(path = ?full_path, "Removing empty directory");
                operation.remove_item(&full_path)?;
                Self::cleanup_empty_parent(&full_path, target, operation)?;
            }
        }

        Ok(())
    }

    fn list_directory_entry(
        entry: &Path,
        target: &Path,
        args: &ListData,
        operation: &mut TCommand,
    ) -> Result<(), CommandError> {
        Self::process_directory(entry, target, args, operation, Self::list_item)
    }

    fn list_item(item: &Path, target: &Path, args: &ListData, operation: &mut TCommand) -> Result<(), CommandError> {
        let item = item.canonicalize().with_context(|_| InvalidPathSnafu {
            path: item.display().to_string(),
        })?;

        let item_name = Self::get_item_name(&item, args.dot_file_prefix.as_ref())?;
        let full_path = target.join(item_name);

        if operation.is_symlink(&full_path) && operation.read_link(&full_path).is_ok_and(|p| p == item) {
            debug!(item_path = ?item, "Found symlink");
            args.color_support.print_list_text(&item, &full_path);
        } else if operation.is_directory(&full_path) && operation.is_directory(&item) {
            debug!(directory_path = ?full_path, "Found directory");
            Self::list_directory_entry(&item, &full_path, args, operation)?;
        }

        Ok(())
    }

    fn cleanup_empty_parent(path: &Path, target_root: &Path, operation: &mut TCommand) -> Result<(), CommandError> {
        let mut current = path.parent();
        while let Some(parent) = current {
            if parent == target_root {
                break;
            }

            if operation.is_directory(parent)
                && operation
                    .read_directory(parent)
                    .is_ok_and(|mut entries| entries.next().is_none())
            {
                info!(path = ?parent, "Removing empty directory");
                operation.remove_item(parent)?;
                current = parent.parent();
            } else {
                break;
            }
        }
        Ok(())
    }

    #[instrument(level = "debug", skip_all)]
    fn process_restow(args: &RestowData, operation: &mut TCommand) -> Result<(), CommandError> {
        info!("Restowing files");
        Self::process_unstow(args.as_ref(), operation)?;
        Self::process_stow(args.as_ref(), operation)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{CommandBuildError, CommandBuilder, CommandOperationImpl};
    use rstest::rstest;
    use std::error::Error;
    use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
    use std::{env, fs, vec};

    static TEST_SYNC: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));

    struct StowSetup {
        setup_path: PathBuf,
        directory: PathBuf,
        _guard: MutexGuard<'static, ()>,
    }

    impl StowSetup {
        fn new(test_name: &str) -> Result<Self, Box<dyn Error>> {
            Self::new_with_data(test_name, test_name)
        }

        fn new_with_data(scratch_name: &str, test_data_name: &str) -> Result<Self, Box<dyn Error>> {
            let project_root = env::var("CARGO_MANIFEST_DIR")?;

            let setup_path = PathBuf::from(&project_root)
                .join("test_data")
                .join("scratch")
                .join("stow")
                .join(scratch_name);

            let directory = PathBuf::from(project_root)
                .join("test_data")
                .join("stow_tests")
                .join(test_data_name);

            if !setup_path.exists() {
                fs::create_dir_all(&setup_path)?;
            }

            let guard = TEST_SYNC.lock().unwrap_or_else(PoisonError::into_inner);

            Ok(Self {
                setup_path: setup_path.canonicalize()?,
                directory,
                _guard: guard,
            })
        }

        fn default_builder(&self) -> CommandBuilder<CommandOperationImpl> {
            CommandBuilder::<CommandOperationImpl>::new()
                .with_target(self.setup_path.clone())
                .with_packages(vec![self.directory.clone()])
        }
    }

    impl Drop for StowSetup {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.setup_path);
        }
    }

    fn validate_stow_result(path: &PathBuf, expected_files: &[PathBuf]) {
        let entries = fs::read_dir(path);
        assert!(entries.is_ok());
        for file in entries.unwrap() {
            assert!(file.is_ok());
            let file = file.unwrap();
            let path = file.path();
            if !path.is_symlink() && path.is_dir() {
                validate_stow_result(&file.path(), expected_files);
            } else {
                assert!(file.path().is_symlink());
                assert!(expected_files.contains(&file.path()));
            }
        }
    }

    #[rstest]
    fn existing_directory_test() {
        let setup = StowSetup::new("existing_directory_test").unwrap();
        let expected_files = [
            setup
                .setup_path
                .join("existing-directory")
                .join("new-file.txt"),
            setup.setup_path.join("linked-file.txt"),
            setup.setup_path.join("linked-directory"),
        ];

        let result = fs::create_dir_all(setup.setup_path.join("existing-directory"));
        assert!(result.is_ok());

        let command = setup
            .default_builder()
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .build();
        assert!(command.is_ok());
        let result = command.unwrap().execute();
        assert!(result.is_ok());
        validate_stow_result(&setup.setup_path, &expected_files);
        drop(setup);
    }

    #[rstest]
    fn basic_stow_test() {
        let setup = StowSetup::new("basic_stow_test").unwrap();
        let expected_files = [
            setup.setup_path.join("linked-file.txt"),
            setup.setup_path.join("linked-directory"),
        ];

        let command = setup
            .default_builder()
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .build();
        assert!(command.is_ok());
        let result = command.unwrap().execute();
        assert!(result.is_ok());
        validate_stow_result(&setup.setup_path, &expected_files);
        drop(setup);
    }

    #[rstest]
    fn dotfiles_stow_test() {
        let setup = StowSetup::new("dotfiles_test").unwrap();
        let expected_files = [
            setup.setup_path.join(".bashrc"),
            setup.setup_path.join("regular-file.txt"),
        ];

        let command = setup
            .default_builder()
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .with_dot_file_prefix(Some("dot-".to_string()))
            .build();
        assert!(command.is_ok());

        let result = command.unwrap().execute();
        assert!(result.is_ok());
        validate_stow_result(&setup.setup_path, &expected_files);

        // Verify .bashrc is a symlink to dot-bashrc
        let bashrc_link = fs::read_link(setup.setup_path.join(".bashrc")).unwrap_or_default();
        assert!(bashrc_link.ends_with("dot-bashrc"));
        drop(setup);
    }

    #[rstest]
    fn ignored_items_stow_test() {
        let setup = StowSetup::new("ignored_test").unwrap();
        let expected_files = [setup.setup_path.join("keep-file.txt")];

        let mut ignored = HashSet::new();
        ignored.insert("ignored-file.txt".to_string());

        let command = setup
            .default_builder()
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .with_ignored(ignored)
            .build();
        assert!(command.is_ok());

        let result = command.unwrap().execute();
        assert!(result.is_ok());
        validate_stow_result(&setup.setup_path, &expected_files);
        assert!(!setup.setup_path.join("ignored-file.txt").exists());
        drop(setup);
    }

    #[rstest]
    fn conflict_error_test() {
        let setup = StowSetup::new("conflict_test").unwrap();
        // Create a file in the target that conflicts with something in the stow directory
        let result = fs::write(setup.setup_path.join("conflict-file.txt"), "existing");
        assert!(result.is_ok());

        let command = setup
            .default_builder()
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .build();
        assert!(command.is_ok());

        let result = command.unwrap().execute();
        assert!(result.is_err());
        match result.unwrap_err() {
            CommandError::DirectoryEntryAlreadyExists { directory } => {
                assert!(directory.contains("conflict-file.txt"));
            }
            e => panic!("Expected DirectoryEntryAlreadyExists error, got {e:?}"),
        }

        drop(setup);
    }

    #[rstest]
    fn folding_stow_test() {
        let setup = StowSetup::new("folding_test").unwrap();
        // In folding mode (default), dir1 should be linked directly

        let command = setup
            .default_builder()
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .build();
        assert!(command.is_ok());

        let result = command.unwrap().execute();
        assert!(result.is_ok());

        let dir1_path = setup.setup_path.join("dir1");
        assert!(dir1_path.is_symlink());
        drop(setup);
    }

    #[rstest]
    fn no_folding_stow_test() {
        let setup = StowSetup::new("no_folding_test").unwrap();
        // In no-folding mode, dir1 should be created and file1.txt linked inside it

        let command = setup
            .default_builder()
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .with_no_folding(true)
            .build();
        assert!(command.is_ok());

        let result = command.unwrap().execute();
        assert!(result.is_ok());

        let dir1_path = setup.setup_path.join("dir1");
        assert!(dir1_path.exists());
        assert!(dir1_path.is_dir());
        assert!(!dir1_path.is_symlink());

        let file1_path = dir1_path.join("file1.txt");
        assert!(file1_path.is_symlink());
        drop(setup);
    }

    #[rstest]
    fn override_existing_file_test() {
        let setup = StowSetup::new("override_file_test").unwrap();

        let linked_file = setup.setup_path.join("linked_file.txt");
        let result = fs::write(&linked_file, "linked content");
        assert!(result.is_ok());

        let target_file = setup.setup_path.join("file.txt");
        let mut op = CommandOperationImpl::Default(None);
        let result = op.link_item(&linked_file, &target_file);
        assert!(result.is_ok());

        let result = fs::write(&target_file, "existing content");
        assert!(result.is_ok());

        let mut overrides = HashSet::new();
        overrides.insert(".*file.txt".to_string());

        let command = setup
            .default_builder()
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .with_overrides(overrides)
            .build();
        assert!(command.is_ok());

        let result = command.unwrap().execute();
        assert!(result.is_ok());

        assert!(target_file.exists());
        assert!(target_file.is_symlink());
        let link_target = fs::read_link(&target_file);
        assert!(link_target.is_ok());
        let link_target = link_target.unwrap();
        assert!(link_target.ends_with("file.txt"));
        let content = fs::read_to_string(&target_file);
        assert!(content.is_ok());
        assert_eq!(content.unwrap(), "original content\n");
        drop(setup);
    }

    #[rstest]
    fn conflict_replace_existing_file_test() {
        let setup = StowSetup::new("conflict_replace_file_test").unwrap();

        let target_file = setup.setup_path.join("file.txt");
        let result = fs::write(&target_file, "existing content");
        assert!(result.is_ok());

        let command = setup
            .default_builder()
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .with_conflict_strategy(ConflictStrategy::Replace)
            .build();
        assert!(command.is_ok());

        let result = command.unwrap().execute();
        assert!(result.is_ok());

        assert!(target_file.exists());
        assert!(target_file.is_symlink());
        let link_target = fs::read_link(&target_file);
        assert!(link_target.is_ok());
        let link_target = link_target.unwrap();
        assert!(link_target.ends_with("file.txt"));
        let content = fs::read_to_string(&target_file);
        assert!(content.is_ok());
        assert_eq!(content.unwrap(), "original content\n");
        drop(setup);
    }

    fn stow_folder(setup: &StowSetup, no_folding: bool, strategy: FolderConflictStrategy) {
        setup
            .default_builder()
            .stow()
            .with_no_folding(no_folding)
            .with_conflict_strategy(ConflictStrategy::Replace)
            .with_folder_conflict_strategy(strategy)
            .build()
            .unwrap()
            .execute()
            .unwrap();
    }

    #[rstest]
    fn folder_conflict_merge_keeps_folder_test() {
        let setup = StowSetup::new_with_data("folder_merge_test", "folding_test").unwrap();
        let folder = setup.setup_path.join("dir1");
        fs::create_dir_all(&folder).unwrap();

        stow_folder(&setup, false, FolderConflictStrategy::default());

        assert!(!folder.is_symlink());
        assert!(folder.join("file1.txt").is_symlink());
        drop(setup);
    }

    #[rstest]
    #[case::empty("folder_replace_empty_test", false)]
    #[case::managed_file("folder_replace_managed_test", true)]
    fn folder_conflict_replace_links_folder_test(#[case] name: &str, #[case] with_file: bool) {
        let setup = StowSetup::new_with_data(name, "folding_test").unwrap();
        let folder = setup.setup_path.join("dir1");
        fs::create_dir_all(&folder).unwrap();
        if with_file {
            fs::write(folder.join("file1.txt"), "existing").unwrap();
        }

        stow_folder(&setup, false, FolderConflictStrategy::Replace);

        assert!(folder.is_symlink());
        assert_eq!(
            folder.canonicalize().unwrap(),
            setup.directory.join("dir1").canonicalize().unwrap()
        );
        assert!(setup.directory.join("dir1/file1.txt").is_file());
        drop(setup);
    }

    #[rstest]
    fn folder_conflict_replace_relinks_merged_folder_test() {
        let setup = StowSetup::new_with_data("folder_replace_merged_test", "folding_test").unwrap();
        let folder = setup.setup_path.join("dir1");
        fs::create_dir_all(&folder).unwrap();

        stow_folder(&setup, false, FolderConflictStrategy::Merge);
        assert!(!folder.is_symlink());
        stow_folder(&setup, false, FolderConflictStrategy::Replace);

        assert!(folder.is_symlink());
        assert!(setup.directory.join("dir1/file1.txt").is_file());
        drop(setup);
    }

    #[rstest]
    fn folder_conflict_replace_keeps_unmanaged_items_test() {
        let setup = StowSetup::new_with_data("folder_replace_unmanaged_test", "folding_test").unwrap();
        let folder = setup.setup_path.join("dir1");
        fs::create_dir_all(folder.join("other-app")).unwrap();
        fs::write(folder.join("other-app/settings"), "keep me").unwrap();

        stow_folder(&setup, false, FolderConflictStrategy::Replace);

        assert!(!folder.is_symlink());
        assert!(folder.join("file1.txt").is_symlink());
        assert_eq!(
            fs::read_to_string(folder.join("other-app/settings")).unwrap(),
            "keep me"
        );
        drop(setup);
    }

    #[rstest]
    fn folder_conflict_replace_respects_no_folding_test() {
        let setup = StowSetup::new_with_data("folder_replace_no_folding_test", "folding_test").unwrap();
        let folder = setup.setup_path.join("dir1");
        fs::create_dir_all(&folder).unwrap();

        stow_folder(&setup, true, FolderConflictStrategy::Replace);

        assert!(!folder.is_symlink());
        assert!(folder.join("file1.txt").is_symlink());
        drop(setup);
    }

    #[rstest]
    #[case::remove_link("dangling_folder_remove_link_test", false)]
    #[case::remove_item("dangling_folder_remove_item_test", true)]
    fn relative_folder_link_test(#[case] name: &str, #[case] as_item: bool) {
        let setup = StowSetup::new_with_data(name, "folding_test").unwrap();
        let source = setup.setup_path.join("source");
        let link = setup.setup_path.join("link");
        fs::create_dir_all(&source).unwrap();

        let mut op = CommandOperationImpl::Default(None);
        op.link_item(Path::new("source"), &link).unwrap();
        assert_eq!(link.canonicalize().unwrap(), source);

        fs::remove_dir(&source).unwrap();
        if as_item {
            op.remove_item(&link).unwrap();
        } else {
            op.remove_link(&link).unwrap();
        }

        assert!(!link.is_symlink());
        drop(setup);
    }

    struct AdoptSetup {
        root: StowSetup,
        package: PathBuf,
        target: PathBuf,
    }

    impl AdoptSetup {
        fn new(name: &str) -> Self {
            let root = StowSetup::new_with_data(name, "folding_test").unwrap();
            let package = root.setup_path.join("package");
            let target = root.setup_path.join("target");
            fs::create_dir_all(package.join("app/sub")).unwrap();
            fs::create_dir_all(target.join("app/sub")).unwrap();
            fs::write(package.join("app/shared"), "package").unwrap();
            fs::write(package.join("app/linked"), "linked").unwrap();
            fs::write(package.join("app/package-only"), "package").unwrap();
            fs::write(package.join("app/ignored"), "ignored").unwrap();
            fs::write(target.join("app/shared"), "live").unwrap();
            fs::write(target.join("app/sub/live-only"), "live").unwrap();
            Self {
                root,
                package,
                target,
            }
        }

        fn stow(&self, pattern: Option<&str>, simulate: bool) {
            let mut builder = CommandBuilder::<CommandOperationImpl>::new()
                .with_target(self.target.clone())
                .with_packages(vec![self.package.clone()]);
            if simulate {
                builder = builder.simulate(crate::commands::ColorSupport::None);
            }

            let mut builder = builder
                .stow()
                .with_ignored_item("^/app/ignored".to_string())
                .with_conflict_strategy(ConflictStrategy::Skip)
                .with_folder_conflict_strategy(FolderConflictStrategy::Adopt);
            if let Some(pattern) = pattern {
                builder = builder.with_override_item(pattern.to_string());
            }

            builder.build().unwrap().execute().unwrap();
        }
    }

    #[cfg(unix)]
    #[rstest]
    fn folder_conflict_adopt_replaces_package_folder_test() {
        let setup = AdoptSetup::new("folder_adopt_test");
        std::os::unix::fs::symlink(
            setup.package.join("app/linked"),
            setup.target.join("app/linked"),
        )
        .unwrap();

        setup.stow(Some(".*/target/app"), false);

        let app = setup.package.join("app");
        assert!(setup.target.join("app").is_symlink());
        assert_eq!(setup.target.join("app").canonicalize().unwrap(), app);
        assert_eq!(fs::read_to_string(app.join("shared")).unwrap(), "live");
        assert_eq!(
            fs::read_to_string(app.join("sub/live-only")).unwrap(),
            "live"
        );
        assert!(!app.join("linked").is_symlink());
        assert_eq!(fs::read_to_string(app.join("linked")).unwrap(), "linked");
        assert!(!app.join("package-only").exists());
        assert!(app.join("ignored").exists());
        drop(setup.root);
    }

    #[rstest]
    #[case::not_overridden("folder_adopt_not_overridden_test", None, false)]
    #[case::simulated("folder_adopt_simulated_test", Some(".*/target/app"), true)]
    fn folder_conflict_adopt_keeps_folder_test(
        #[case] name: &str,
        #[case] pattern: Option<&str>,
        #[case] simulate: bool,
    ) {
        let setup = AdoptSetup::new(name);

        setup.stow(pattern, simulate);

        let app = setup.package.join("app");
        assert!(!setup.target.join("app").is_symlink());
        assert_eq!(
            fs::read_to_string(setup.target.join("app/shared")).unwrap(),
            "live"
        );
        assert_eq!(fs::read_to_string(app.join("shared")).unwrap(), "package");
        assert!(app.join("package-only").exists());
        assert!(!app.join("sub/live-only").exists());
        drop(setup.root);
    }

    #[cfg(unix)]
    #[rstest]
    fn folder_conflict_adopt_rejects_foreign_links_test() {
        let setup = AdoptSetup::new("folder_adopt_foreign_link_test");
        let link = setup.target.join("app/sub/foreign");
        std::os::unix::fs::symlink("somewhere-else", &link).unwrap();

        setup.stow(Some(".*/target/app"), false);

        assert!(!setup.target.join("app").is_symlink());
        assert!(link.is_symlink());
        assert_eq!(
            fs::read_to_string(setup.package.join("app/shared")).unwrap(),
            "package"
        );
        drop(setup.root);
    }

    #[cfg(unix)]
    #[rstest]
    fn short_link_through_linked_folder_test() {
        let setup = StowSetup::new_with_data("short_linked_folder_test", "folding_test").unwrap();
        let real = setup.setup_path.join("drive/deeper/real");
        let target = setup.setup_path.join("target");
        fs::create_dir_all(&real).unwrap();
        fs::create_dir_all(&target).unwrap();
        std::os::unix::fs::symlink(&real, target.join("dir1")).unwrap();

        let result = setup
            .default_builder()
            .with_target(target.clone())
            .stow()
            .with_linking_strategy(LinkingStrategy::Short)
            .build()
            .unwrap()
            .execute();

        assert!(result.is_ok());
        assert!(target.join("dir1").is_symlink());
        assert!(real.join("file1.txt").is_symlink());
        assert_eq!(
            real.join("file1.txt").canonicalize().unwrap(),
            setup
                .directory
                .join("dir1/file1.txt")
                .canonicalize()
                .unwrap()
        );
        drop(setup);
    }

    #[cfg(unix)]
    #[rstest]
    #[case::stop("dangling_stop_test", ConflictStrategy::Stop)]
    #[case::skip("dangling_skip_test", ConflictStrategy::Skip)]
    #[case::replace("dangling_replace_test", ConflictStrategy::Replace)]
    fn dangling_link_uses_conflict_strategy_test(#[case] name: &str, #[case] strategy: ConflictStrategy) {
        let setup = StowSetup::new_with_data(name, "conflict_test").unwrap();
        let link = setup.setup_path.join("conflict-file.txt");
        std::os::unix::fs::symlink("missing", &link).unwrap();

        let result = setup
            .default_builder()
            .stow()
            .with_conflict_strategy(strategy)
            .build()
            .unwrap()
            .execute();

        match strategy {
            ConflictStrategy::Stop => assert!(matches!(
                result,
                Err(CommandError::DirectoryEntryAlreadyExists { .. })
            )),
            _ => assert!(result.is_ok(), "{result:?}"),
        }

        assert_eq!(link.exists(), strategy == ConflictStrategy::Replace);
        assert!(link.is_symlink());
        drop(setup);
    }

    #[cfg(unix)]
    #[rstest]
    fn replace_link_to_folder_with_file_test() {
        let setup = StowSetup::new_with_data("replace_folder_link_test", "conflict_test").unwrap();
        let target = setup.setup_path.join("target");
        let other = setup.setup_path.join("other");
        let link = target.join("conflict-file.txt");
        fs::create_dir_all(&target).unwrap();
        fs::create_dir_all(&other).unwrap();
        fs::write(other.join("keep"), "keep me").unwrap();
        std::os::unix::fs::symlink(&other, &link).unwrap();

        let result = setup
            .default_builder()
            .with_target(target)
            .stow()
            .with_conflict_strategy(ConflictStrategy::Replace)
            .build()
            .unwrap()
            .execute();

        assert!(result.is_ok(), "{result:?}");
        assert!(link.is_file());
        assert!(other.join("keep").exists());
        drop(setup);
    }

    #[cfg(unix)]
    #[rstest]
    fn adopt_keeps_package_file_when_move_fails_test() {
        use std::os::unix::fs::PermissionsExt;

        let setup = StowSetup::new_with_data("adopt_move_fails_test", "conflict_test").unwrap();
        let package = setup.setup_path.join("package");
        let target = setup.setup_path.join("target");
        fs::create_dir_all(&package).unwrap();
        fs::create_dir_all(&target).unwrap();
        fs::write(package.join("file.txt"), "package").unwrap();
        fs::write(target.join("file.txt"), "live").unwrap();
        fs::set_permissions(&target, fs::Permissions::from_mode(0o555)).unwrap();

        let result = CommandBuilder::<CommandOperationImpl>::new()
            .with_target(target.clone())
            .with_packages(vec![package.clone()])
            .stow()
            .with_conflict_strategy(ConflictStrategy::Adopt)
            .build()
            .unwrap()
            .execute();

        fs::set_permissions(&target, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(result.is_err());
        assert_eq!(
            fs::read_to_string(package.join("file.txt")).unwrap_or_default(),
            "package"
        );
        assert_eq!(fs::read_to_string(target.join("file.txt")).unwrap(), "live");
        drop(setup);
    }

    #[rstest]
    fn adopt_replaces_package_file_test() {
        let setup = StowSetup::new_with_data("adopt_file_test", "conflict_test").unwrap();
        let package = setup.setup_path.join("package");
        let target = setup.setup_path.join("target");
        fs::create_dir_all(&package).unwrap();
        fs::create_dir_all(&target).unwrap();
        fs::write(package.join("file.txt"), "package").unwrap();
        fs::write(target.join("file.txt"), "live").unwrap();

        CommandBuilder::<CommandOperationImpl>::new()
            .with_target(target.clone())
            .with_packages(vec![package.clone()])
            .stow()
            .with_conflict_strategy(ConflictStrategy::Adopt)
            .build()
            .unwrap()
            .execute()
            .unwrap();

        assert!(target.join("file.txt").is_symlink());
        assert_eq!(
            fs::read_to_string(package.join("file.txt")).unwrap(),
            "live"
        );
        drop(setup);
    }

    #[rstest]
    fn directory_vs_file_conflict_test() {
        let setup = StowSetup::new("dir_conflict_test").unwrap();

        // Target has a file named "dir1"
        let target_dir1 = setup.setup_path.join("dir1");
        let result = fs::write(&target_dir1, "i am a file");
        assert!(result.is_ok());

        // Source has a directory named "dir1" (setup by StowSetup::new from our manual mkdir)

        let command = setup
            .default_builder()
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .build();
        assert!(command.is_ok());

        let result = command.unwrap().execute();
        assert!(result.is_err());
        match result.unwrap_err() {
            CommandError::DirectoryEntryAlreadyExists { directory } => {
                assert_eq!(directory, "dir1");
            }
            e => panic!("Expected DirectoryEntryAlreadyExists error, got {e:?}"),
        }

        // It should NOT have stowed (since it's not overridden and is_directory(item) && is_directory(full_path) is false)
        assert!(target_dir1.exists());
        assert!(!target_dir1.is_symlink());
        assert!(target_dir1.is_file());
        let content = fs::read_to_string(&target_dir1);
        assert!(content.is_ok());
        assert_eq!(content.unwrap(), "i am a file");
        drop(setup);
    }

    #[rstest]
    fn ignored_is_not_overridden_test() {
        let setup = StowSetup::new("ignore_override_test").unwrap();

        let target_file = setup.setup_path.join("ignored-and-overridden.txt");

        let mut ignored = HashSet::new();
        ignored.insert(".*ignored.*".to_string());

        let mut overrides = HashSet::new();
        overrides.insert(".*overridden.*".to_string());

        let command = setup
            .default_builder()
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .with_ignored(ignored)
            .with_overrides(overrides)
            .build();
        assert!(command.is_ok());

        let result = command.unwrap().execute();
        assert!(result.is_ok());

        // With the change, is_ignored returns true if matched, and doesn't check overrides.
        // So the file should NOT be stowed.
        assert!(!target_file.exists());
        drop(setup);
    }

    #[rstest]
    fn target_missing_error_test() {
        let setup = StowSetup::new("target_missing_test").unwrap();
        let target_path = setup.setup_path.join("non-existent-target");
        // Ensure target path does not exist
        if target_path.exists() {
            let result = fs::remove_dir_all(&target_path);
            assert!(result.is_ok());
        }

        let command = CommandBuilder::<CommandOperationImpl>::new()
            .with_target(target_path)
            .with_packages(vec![setup.directory.clone()])
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .build();
        assert!(command.is_ok());

        let result = command.unwrap().execute();
        assert!(result.is_err());
        match result.unwrap_err() {
            CommandError::InvalidTargetDirectory { directory } => {
                assert!(directory.contains("non-existent-target"));
            }
            e => panic!("Expected InvalidTargetDirectory error, got {e:?}"),
        }

        drop(setup);
    }

    #[rstest]
    fn stow_dir_missing_error_test() {
        let setup = StowSetup::new("stow_dir_missing_test").unwrap();
        let stow_dir = setup.directory.join("non-existent-stow-dir");

        let command = CommandBuilder::<CommandOperationImpl>::new()
            .with_target(setup.setup_path.clone())
            .with_packages(vec![stow_dir])
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .build();
        assert!(command.is_ok());

        let result = command.unwrap().execute();
        assert!(result.is_err());
        match result.unwrap_err() {
            CommandError::StowDirectoryNotFound { directory } => {
                assert!(directory.contains("non-existent-stow-dir"));
            }
            e => panic!("Expected StowDirectoryNotFound error, got {e:?}"),
        }

        drop(setup);
    }

    #[rstest]
    fn target_is_file_error_test() {
        let setup = StowSetup::new("target_is_file_test").unwrap();
        let target_path = setup.setup_path.join("target-file");
        let result = fs::write(&target_path, "I am a file");
        assert!(result.is_ok());

        let command = setup
            .default_builder()
            .with_target(target_path)
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .build();
        assert!(command.is_ok());

        let result = command.unwrap().execute();
        assert!(result.is_err());
        match result.unwrap_err() {
            CommandError::InvalidTargetDirectory { directory } => {
                assert!(directory.contains("target-file"));
            }
            e => panic!("Expected InvalidTargetDirectory error, got {e:?}"),
        }

        drop(setup);
    }

    #[rstest]
    fn missing_target_build_error_test() {
        let result = CommandBuilder::<CommandOperationImpl>::new()
            .with_packages(vec![PathBuf::from("/some/dir")])
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .build();

        assert!(result.is_err());
        let err = result.unwrap_err();
        match err {
            CommandBuildError::MissingTargetDirectory => {}
            e => panic!("Expected MissingTargetDirectory error, got {e:?}"),
        }
    }

    #[rstest]
    fn missing_stow_dir_build_error_test() {
        let result = CommandBuilder::<CommandOperationImpl>::new()
            .with_target(PathBuf::from("/some/target"))
            .stow()
            .build();

        assert!(result.is_err());
        let err = result.unwrap_err();
        match err {
            CommandBuildError::MissingStowDirectory => {}
            e => panic!("Expected MissingStowDirectory error, got {e:?}"),
        }
    }

    #[rstest]
    fn idempotent_stow_test() {
        let setup = StowSetup::new("idempotent_test").unwrap();
        let expected_files = [setup.setup_path.join("file1.txt")];

        // First execution
        let command = setup
            .default_builder()
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .build();
        assert!(command.is_ok());
        let result = command.unwrap().execute();
        assert!(result.is_ok());
        validate_stow_result(&setup.setup_path, &expected_files);

        // Second execution - should be idempotent and skip existing correct links
        let command2 = setup
            .default_builder()
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .build();
        assert!(command2.is_ok());
        let result = command2.unwrap().execute();
        assert!(result.is_ok());
        validate_stow_result(&setup.setup_path, &expected_files);
        drop(setup);
    }

    #[rstest]
    fn restow_test() {
        let setup = StowSetup::new("restow_test").unwrap();

        let target_file = setup.setup_path.join("file.txt");
        let command_provider = || -> Command<CommandOperationImpl> {
            let command = setup
                .default_builder()
                .restow()
                .with_linking_strategy(LinkingStrategy::Full)
                .build();
            assert!(command.is_ok());
            command.unwrap()
        };

        // Initial stow via restow
        let command = command_provider();
        let result = command.execute();
        assert!(result.is_ok());

        assert!(target_file.exists());
        assert!(target_file.is_symlink());

        // Restow again
        let command = command_provider();
        let result = command.execute();
        assert!(result.is_ok());
        assert!(target_file.exists());
        assert!(target_file.is_symlink());
        drop(setup);
    }

    #[rstest]
    fn basic_unstow_test() {
        let setup = StowSetup::new_with_data("basic_unstow_test", "basic_stow_test").unwrap();

        // Stow first
        let command = setup
            .default_builder()
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .build();
        assert!(command.is_ok());
        let result = command.unwrap().execute();
        assert!(result.is_ok());

        // Verify stowed
        assert!(setup.setup_path.join("linked-file.txt").exists());
        assert!(setup.setup_path.join("linked-directory").exists());

        // Unstow
        let command = setup.default_builder().unstow().build();
        assert!(command.is_ok());
        let result = command.unwrap().execute();
        assert!(result.is_ok());

        // Verify unstowed
        assert!(!setup.setup_path.join("linked-file.txt").exists());
        assert!(!setup.setup_path.join("linked-directory").exists());
        drop(setup);
    }

    #[rstest]
    fn unstow_with_folding_disabled_test() {
        let setup = StowSetup::new_with_data("unstow_with_folding_disabled_test", "no_folding_test").unwrap();

        // Stow first with folding disabled
        let command = setup
            .default_builder()
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .with_no_folding(true)
            .build();
        assert!(command.is_ok());
        let result = command.unwrap().execute();
        assert!(result.is_ok());

        // Verify stowed
        let target_dir = setup.setup_path.join("dir1");
        let target_file = target_dir.join("file1.txt");
        assert!(target_dir.exists());
        assert!(target_dir.is_dir());
        assert!(target_file.exists());
        assert!(target_file.is_symlink());

        // Unstow
        let command = setup.default_builder().unstow().build();
        assert!(command.is_ok());
        let result = command.unwrap().execute();
        assert!(result.is_ok());

        // Verify unstowed and directory cleaned up
        assert!(!target_file.exists());
        assert!(!target_dir.exists());
        drop(setup);
    }

    #[rstest]
    fn unstow_dotfiles_test() {
        let setup = StowSetup::new_with_data("unstow_dotfiles_test", "dotfiles_test").unwrap();

        // Stow first with dot-file prefix
        let command = setup
            .default_builder()
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .with_dot_file_prefix(Some("dot-".to_string()))
            .build();
        assert!(command.is_ok());
        let result = command.unwrap().execute();
        assert!(result.is_ok());

        // Verify stowed
        let dot_bashrc = setup.setup_path.join(".bashrc");
        let regular_file = setup.setup_path.join("regular-file.txt");
        assert!(dot_bashrc.exists());
        assert!(dot_bashrc.is_symlink());
        assert!(regular_file.exists());
        assert!(regular_file.is_symlink());

        // Unstow
        let command = setup
            .default_builder()
            .unstow()
            .with_dot_file_prefix(Some("dot-".to_string()))
            .build();
        assert!(command.is_ok());
        let result = command.unwrap().execute();
        assert!(result.is_ok());

        // Verify unstowed
        assert!(!dot_bashrc.exists());
        assert!(!regular_file.exists());
        drop(setup);
    }

    #[rstest]
    fn unstow_nested_directories_test() {
        let setup = StowSetup::new_with_data("unstow_nested_directories_test", "basic_stow_test").unwrap();

        // Stow first with folding disabled
        let command = setup
            .default_builder()
            .stow()
            .with_linking_strategy(LinkingStrategy::Full)
            .with_no_folding(true)
            .build();
        assert!(command.is_ok());
        let result = command.unwrap().execute();
        assert!(result.is_ok());

        // Verify stowed
        let target_dir = setup.setup_path.join("linked-directory");
        let target_file = target_dir.join("sub-file.txt");
        let target_file2 = setup.setup_path.join("linked-file.txt");
        assert!(target_dir.exists());
        assert!(target_dir.is_dir());
        assert!(target_file.exists());
        assert!(target_file.is_symlink());
        assert!(target_file2.exists());
        assert!(target_file2.is_symlink());

        // Unstow
        let command = setup.default_builder().unstow().build();
        assert!(command.is_ok());
        let result = command.unwrap().execute();
        assert!(result.is_ok());

        // Verify unstowed and directory cleaned up
        assert!(!target_file.exists());
        assert!(!target_dir.exists());
        assert!(!target_file2.exists());
        drop(setup);
    }

    #[rstest]
    fn short_basic_stow_test() {
        let setup = StowSetup::new("short_basic_stow_test").unwrap();
        let expected_files = [
            setup.setup_path.join("linked-file.txt"),
            setup.setup_path.join("linked-directory"),
        ];

        let command = setup
            .default_builder()
            .stow()
            .with_linking_strategy(LinkingStrategy::Short)
            .build();
        assert!(command.is_ok());
        let result = command.unwrap().execute();
        assert!(result.is_ok());
        validate_stow_result(&setup.setup_path, &expected_files);
        drop(setup);
    }
}
