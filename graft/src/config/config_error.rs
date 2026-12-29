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

/// An error raised while reading or writing a configuration file.
#[derive(Debug, Snafu)]
#[non_exhaustive]
#[snafu(visibility(pub))]
pub enum ConfigError {
    /// A file could not be read.
    #[snafu(display("Failed to read file {file}"))]
    FileReadError {
        /// The path of the file.
        file: String,
        /// The underlying error.
        source: std::io::Error,
    },
    /// A file is not valid TOML.
    #[snafu(display("Failed to parse TOML file {file}"))]
    TomlError {
        /// The path of the file.
        file: String,
        /// The underlying error.
        #[snafu(source(from(toml::de::Error, Box::new)))]
        source: Box<toml::de::Error>,
    },
    /// The home directory could not be found.
    #[snafu(display("Unable to find home directory"))]
    UnableToFindHomeDirectory,
    /// A file path could not be resolved.
    #[snafu(display("Failed to resolve the file {file}"))]
    ResolveError {
        /// The path that could not be resolved.
        file: String,
        /// The underlying error.
        source: crate::config::ResolveError,
    },
    /// The configuration could not be converted to TOML.
    #[snafu(display("Failed to write TOML file"))]
    TomlWriteError {
        /// The underlying error.
        source: toml::ser::Error,
    },
    /// The configuration could not be written.
    #[snafu(display("Failed to write TOML file"))]
    WriteError {
        /// The underlying error.
        source: std::io::Error,
    },
    /// No configuration file was found.
    #[snafu(display("Missing config file"))]
    MissingConfigFile,
}
