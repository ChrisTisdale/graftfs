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

use std::path::PathBuf;

/// The settings of an unstow command.
#[derive(Debug)]
pub struct UnstowData {
    pub(crate) target: PathBuf,
    pub(crate) packages: Vec<PathBuf>,
    pub(crate) dot_file_prefix: Option<String>,
}

impl UnstowData {
    /// Creates the settings of an unstow command.
    #[must_use]
    pub const fn new(target: PathBuf, packages: Vec<PathBuf>, dot_file_prefix: Option<String>) -> Self {
        Self {
            target,
            packages,
            dot_file_prefix,
        }
    }
}
