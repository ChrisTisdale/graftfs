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

/// An error raised while resolving a path.
#[derive(Debug, Snafu)]
#[non_exhaustive]
#[snafu(visibility(pub))]
pub enum ResolveError {
    /// A path could not be canonicalized.
    #[snafu(display("Unable to canonicalize path {path}"))]
    CanonicalizeError {
        /// The path that failed.
        path: String,
        /// The underlying error.
        source: std::io::Error,
    },
    /// The home directory needed by a path could not be found.
    #[snafu(display("Unable to resolve directory: {directory}"))]
    UnableToResolveDirectory {
        /// The path that needs the home directory.
        directory: String,
    },
    /// A prefix could not be removed from a path.
    #[snafu(display("Unable to strip prefix {prefix} from {file}"))]
    StripPrefixError {
        /// The prefix to remove.
        prefix: String,
        /// The path that failed.
        file: String,
        /// The underlying error.
        source: std::path::StripPrefixError,
    },
}
