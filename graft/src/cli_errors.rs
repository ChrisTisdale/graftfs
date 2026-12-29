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

//! Errors reported by the command line application.

use snafu::Snafu;

/// An error that stops the application.
#[derive(Debug, Snafu)]
#[non_exhaustive]
#[snafu(visibility(pub))]
pub enum CliError {
    /// Logging could not be set up.
    #[snafu(display("Failed to set up logging"))]
    LoggingError {
        /// The underlying error.
        source: crate::config::LoggingError,
    },
    /// A path could not be accessed or resolved.
    #[snafu(display("Invalid path: {path}"))]
    InvalidPath {
        /// The path that failed.
        path: String,
        /// The underlying error.
        source: std::io::Error,
    },
    /// The command line arguments could not be parsed.
    #[snafu(display("Failed to parse command line arguments"))]
    CommandLineParsingError {
        /// The underlying error.
        source: clap::Error,
    },
    /// The parsed arguments could not be matched to the expected values.
    #[snafu(display("Failed to parse command line arguments"))]
    MatchingError {
        /// The underlying error.
        source: clap::parser::MatchesError,
    },
    /// The configuration file could not be loaded.
    #[snafu(display("Invalid configuration file: {file}"))]
    InvalidConfigFile {
        /// The configuration file that failed to load.
        file: String,
        /// The underlying error.
        source: crate::config::ConfigError,
    },
    /// The requested command failed while running.
    #[snafu(display("Failed to handle the requested command"))]
    CommandError {
        /// The underlying error.
        source: crate::commands::CommandError,
    },
    /// The target directory is missing or is not a directory.
    #[snafu(display("Invalid target directory.  The target directory must exist and be a directory."))]
    InvalidTargetDirectory,
    /// The configuration file is missing or is not a file.
    #[snafu(display("Invalid configuration file: {file}"))]
    InvalidConfigurationFile {
        /// The requested configuration file.
        file: String,
    },
    /// The requested command could not be built.
    #[snafu(display("Failed to build the requested command {command}"))]
    CommandBuildError {
        /// The name of the command.
        command: String,
        /// The underlying error.
        source: crate::commands::CommandBuildError,
    },
    /// A file path could not be resolved.
    #[snafu(display("Failed to resolve the file {file}"))]
    ResolveError {
        /// The path that could not be resolved.
        file: String,
        /// The underlying error.
        source: crate::config::ResolveError,
    },
    /// The shell is unknown or could not be detected.
    #[snafu(display("Invalid or unknown shell.  Please specify a valid shell."))]
    InvalidShell,
    /// The completions output file could not be created.
    #[snafu(display("Failed to create output file {path}"))]
    OutputFileCreationError {
        /// The path of the output file.
        path: String,
        /// The underlying error.
        source: std::io::Error,
    },
    /// The shell completions could not be written.
    #[snafu(display("Failed to generate completions"))]
    GenerateCompletionsError {
        /// The underlying error.
        source: std::io::Error,
    },
    /// The exported configuration file could not be created.
    #[snafu(display("Failed to create file {file}"))]
    FileCreationError {
        /// The path of the file.
        file: String,
        /// The underlying error.
        source: std::io::Error,
    },
    /// The configuration could not be exported.
    #[snafu(display("Failed to write configuration"))]
    ConfigWriteError {
        /// The underlying error.
        source: crate::config::ConfigError,
    },
    /// The folder for the exported configuration could not be created.
    #[snafu(display("Failed to create directory {folder}"))]
    FolderCreationError {
        /// The path of the folder.
        folder: String,
        /// The underlying error.
        source: std::io::Error,
    },
    /// The configuration could not be upgraded.
    #[snafu(display("Failed to upgrade configuration"))]
    UpgradingConfigError {
        /// The underlying error.
        source: crate::config::ConfigError,
    },
    /// The exported configuration could not be written to its file.
    #[snafu(display("Failed to write configuration to {file}"))]
    ConfigFileWriteError {
        /// The path of the file.
        file: String,
        /// The underlying error.
        source: std::io::Error,
    },
}
