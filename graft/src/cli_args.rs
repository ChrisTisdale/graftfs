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

//! The processed command line arguments.

use crate::commands::CommandOperation;
use crate::executor::Executor;
use std::fmt::{Display, Formatter};
use tracing_appender::non_blocking::WorkerGuard;

/// The executor selected by the command line arguments, along with the logging guard.
#[derive(Debug)]
pub struct CliArgs<T: CommandOperation> {
    /// The action to run.
    pub executor: Executor<T>,
    _guard: Option<WorkerGuard>,
}

impl<T: CommandOperation> Display for CliArgs<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "CliArgs {{ executor: {} }}", self.executor)
    }
}

impl<T: CommandOperation> CliArgs<T> {
    /// Creates the arguments from an executor and the guard that keeps file logging alive.
    pub const fn new(executor: Executor<T>, guard: Option<WorkerGuard>) -> Self {
        Self {
            executor,
            _guard: guard,
        }
    }
}
