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

use snafu::Snafu;

/// An error raised while running a command.
#[derive(Debug, Snafu)]
#[non_exhaustive]
#[snafu(visibility(pub))]
pub enum CommandError {
    /// A path could not be accessed or resolved.
    #[snafu(display("Invalid path {path}"))]
    InvalidPath {
        /// The path that failed.
        path: String,
        /// The underlying error.
        source: std::io::Error,
    },
    /// A symbolic link could not be created.
    #[snafu(display("Failed to create symlink from {target} to {destination}"))]
    SymLinkError {
        /// The path that the link points to.
        target: String,
        /// The path of the link.
        destination: String,
        /// The underlying error.
        source: std::io::Error,
    },
    /// The next entry of a directory could not be read.
    #[snafu(display("Failed to read next item in the directory"))]
    DirectoryReadError {
        /// The underlying error.
        source: std::io::Error,
    },
    /// A file could not be removed.
    #[snafu(display("Failed to remove file {file}"))]
    FileRemoveError {
        /// The path of the file.
        file: String,
        /// The underlying error.
        source: std::io::Error,
    },
    /// A directory could not be removed.
    #[snafu(display("Failed to remove directory {directory}"))]
    DirectoryRemoveError {
        /// The path of the directory.
        directory: String,
        /// The underlying error.
        source: std::io::Error,
    },
    /// A directory could not be created.
    #[snafu(display("Failed to create directory {directory}"))]
    CreateDirectoryError {
        /// The path of the directory.
        directory: String,
        /// The underlying error.
        source: std::io::Error,
    },
    /// The destination of a symbolic link could not be read.
    #[snafu(display("Failed to read link {path}"))]
    ReadLinkError {
        /// The path of the link.
        path: String,
        /// The underlying error.
        source: std::io::Error,
    },
    /// The target directory is missing or is not a directory.
    #[snafu(display("Invalid target directory: {directory}.  The target directory must exist and be a directory."))]
    InvalidTargetDirectory {
        /// The path of the target directory.
        directory: String,
    },
    /// The stow directory is missing or is not a directory.
    #[snafu(display("Invalid stow directory: {directory}.  The stow directory must exist and be a directory."))]
    StowDirectoryNotFound {
        /// The path of the stow directory.
        directory: String,
    },
    /// The stow directory is the same as the target directory.
    #[snafu(display("Invalid stow directory: {directory}.  It must not be the same as the target directory."))]
    InvalidStowDirectory {
        /// The path of the stow directory.
        directory: String,
    },
    /// An item already exists in the target directory.
    #[snafu(display("Directory Entry Already Exists: {directory}"))]
    DirectoryEntryAlreadyExists {
        /// The name of the existing item.
        directory: String,
    },
    /// A package contains an item that is not a regular file or directory.
    #[snafu(display(
        "The stow directory contains an invalid item: {item}.  It must be a file or directory and not a symbolic link."
    ))]
    InvalidStowItem {
        /// The path of the item.
        item: String,
    },
    /// The current working directory could not be read.
    #[snafu(display("Failed to get current working directory"))]
    WorkingDirectoryError {
        /// The underlying error.
        source: std::io::Error,
    },
    /// A path could not be made absolute.
    #[snafu(display("Failed to get the absolute path of {path}"))]
    AbsolutePathError {
        /// The path that failed.
        path: String,
        /// The underlying error.
        source: std::io::Error,
    },
    /// An item could not be renamed.
    #[snafu(display("Failed to rename {from} to {to}"))]
    RenameItemError {
        /// The original path.
        from: String,
        /// The new path.
        to: String,
        /// The underlying error.
        source: std::io::Error,
    },
    /// An item could not be moved because it is not a file or directory.
    #[snafu(display("Unable to move item: {item}"))]
    UnableToMoveItem {
        /// The path of the item.
        item: String,
    },
}
