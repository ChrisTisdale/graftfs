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

use crate::config::matching_strategy_error::MatchingStrategyError;
use crate::config::visitor::StringOrI64Visitor;
use crate::config::{ConflictStrategyError, FolderConflictStrategyError, LinkingStrategyError, RegexStrategyError};
use clap::ValueEnum;
use serde::{Deserialize, Deserializer, Serialize};
use std::fmt::Display;
use std::str::FromStr;

/// How an item that already exists in the target directory is handled.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd, Default, ValueEnum)]
#[repr(i64)]
pub enum ConflictStrategy {
    /// Stops with an error.
    #[value(help = None)]
    #[default]
    Stop,
    /// Keeps the existing item and continues.
    #[value(help = None)]
    Skip,
    /// Moves the existing item into the package and links to it.
    #[value(help = None)]
    Adopt,
    /// Removes the existing item and links to the package.
    #[value(help = None)]
    Replace,
}

impl FromStr for ConflictStrategy {
    type Err = ConflictStrategyError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            s if s.eq_ignore_ascii_case("stop") => Ok(Self::Stop),
            s if s.eq_ignore_ascii_case("skip") => Ok(Self::Skip),
            s if s.eq_ignore_ascii_case("adopt") => Ok(Self::Adopt),
            s if s.eq_ignore_ascii_case("replace") => Ok(Self::Replace),
            _ => Err(ConflictStrategyError::InvalidConflictStrategyString {
                strategy: s.to_string(),
            }),
        }
    }
}

impl TryFrom<i64> for ConflictStrategy {
    type Error = ConflictStrategyError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Stop),
            1 => Ok(Self::Skip),
            2 => Ok(Self::Adopt),
            3 => Ok(Self::Replace),
            _ => Err(ConflictStrategyError::InvalidConflictStrategy { strategy: value }),
        }
    }
}

impl Serialize for ConflictStrategy {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(match self {
            Self::Stop => "stop",
            Self::Skip => "skip",
            Self::Adopt => "adopt",
            Self::Replace => "replace",
        })
    }
}

impl<'de> Deserialize<'de> for ConflictStrategy {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(StringOrI64Visitor::<Self>::new(
            "stop or skip or adopt or replace",
        ))
    }
}

impl Display for ConflictStrategy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Stop => write!(f, "stop"),
            Self::Skip => write!(f, "skip"),
            Self::Adopt => write!(f, "adopt"),
            Self::Replace => write!(f, "replace"),
        }
    }
}

/// How a package folder that already exists as a folder in the target directory is handled.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd, Default, ValueEnum)]
#[repr(i64)]
pub enum FolderConflictStrategy {
    /// Keeps the existing folder and stows the items inside it.
    #[value(help = None)]
    #[default]
    Merge,
    /// Replaces the existing folder with a link, unless it has items that are not in the package.
    #[value(help = None)]
    Replace,
    /// Moves the contents of the existing folder into the package and links to it, when the folder matches an override pattern.
    #[value(help = None)]
    Adopt,
}

impl FromStr for FolderConflictStrategy {
    type Err = FolderConflictStrategyError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            s if s.eq_ignore_ascii_case("merge") => Ok(Self::Merge),
            s if s.eq_ignore_ascii_case("replace") => Ok(Self::Replace),
            s if s.eq_ignore_ascii_case("adopt") => Ok(Self::Adopt),
            _ => Err(
                FolderConflictStrategyError::InvalidFolderConflictStrategyString {
                    strategy: s.to_string(),
                },
            ),
        }
    }
}

impl TryFrom<i64> for FolderConflictStrategy {
    type Error = FolderConflictStrategyError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Merge),
            1 => Ok(Self::Replace),
            2 => Ok(Self::Adopt),
            _ => Err(FolderConflictStrategyError::InvalidFolderConflictStrategy { strategy: value }),
        }
    }
}

impl Serialize for FolderConflictStrategy {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(match self {
            Self::Merge => "merge",
            Self::Replace => "replace",
            Self::Adopt => "adopt",
        })
    }
}

impl<'de> Deserialize<'de> for FolderConflictStrategy {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(StringOrI64Visitor::<Self>::new("merge or replace or adopt"))
    }
}

impl Display for FolderConflictStrategy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Merge => write!(f, "merge"),
            Self::Replace => write!(f, "replace"),
            Self::Adopt => write!(f, "adopt"),
        }
    }
}

/// The regex engine used for ignored and override patterns.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd, Default, ValueEnum)]
#[repr(i64)]
pub enum RegexStrategy {
    /// The Rust regex engine.
    #[value(help = None)]
    #[default]
    Rust,
    /// The PCRE2 regex engine.
    #[value(help = None)]
    Pcre2,
}

impl FromStr for RegexStrategy {
    type Err = RegexStrategyError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            s if s.eq_ignore_ascii_case("rust") => Ok(Self::Rust),
            s if s.eq_ignore_ascii_case("pcre2") => Ok(Self::Pcre2),
            _ => Err(RegexStrategyError::InvalidRegexStrategyString {
                strategy: s.to_string(),
            }),
        }
    }
}

impl TryFrom<i64> for RegexStrategy {
    type Error = RegexStrategyError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Rust),
            1 => Ok(Self::Pcre2),
            _ => Err(RegexStrategyError::InvalidRegexStrategy { strategy: value }),
        }
    }
}

impl Serialize for RegexStrategy {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(match self {
            Self::Rust => "rust",
            Self::Pcre2 => "pcre2",
        })
    }
}

impl<'de> Deserialize<'de> for RegexStrategy {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(StringOrI64Visitor::<Self>::new("rust or pcre2"))
    }
}

impl Display for RegexStrategy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Rust => write!(f, "rust"),
            Self::Pcre2 => write!(f, "pcre2"),
        }
    }
}

/// How ignored and override patterns are evaluated.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd, Default, ValueEnum)]
#[repr(i64)]
pub enum MatchingStrategy {
    /// Each pattern is compiled and matched separately.
    #[value(help = None)]
    Individual,
    /// All patterns are combined into a single matcher.
    #[value(help = None)]
    #[default]
    Combined,
}

impl FromStr for MatchingStrategy {
    type Err = MatchingStrategyError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            s if s.eq_ignore_ascii_case("individual") => Ok(Self::Individual),
            s if s.eq_ignore_ascii_case("combined") => Ok(Self::Combined),
            _ => Err(MatchingStrategyError::InvalidMatchingStrategyString {
                strategy: s.to_string(),
            }),
        }
    }
}

impl TryFrom<i64> for MatchingStrategy {
    type Error = MatchingStrategyError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Individual),
            1 => Ok(Self::Combined),
            _ => Err(MatchingStrategyError::InvalidMatchingStrategy { strategy: value }),
        }
    }
}

impl Serialize for MatchingStrategy {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(match self {
            Self::Individual => "individual",
            Self::Combined => "combined",
        })
    }
}

impl<'de> Deserialize<'de> for MatchingStrategy {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(StringOrI64Visitor::<Self>::new("individual or combined"))
    }
}

impl Display for MatchingStrategy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Individual => write!(f, "individual"),
            Self::Combined => write!(f, "combined"),
        }
    }
}

/// The kind of path that links are created with.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd, Default, ValueEnum)]
#[repr(i64)]
pub enum LinkingStrategy {
    /// Links use a relative path when possible.
    #[value(help = None)]
    #[default]
    Short,
    /// Links use the full path of the package item.
    #[value(help = None)]
    Full,
}

impl FromStr for LinkingStrategy {
    type Err = LinkingStrategyError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            s if s.eq_ignore_ascii_case("short") => Ok(Self::Short),
            s if s.eq_ignore_ascii_case("full") => Ok(Self::Full),
            _ => Err(LinkingStrategyError::InvalidLinkingStrategyString {
                strategy: s.to_string(),
            }),
        }
    }
}

impl TryFrom<i64> for LinkingStrategy {
    type Error = LinkingStrategyError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Short),
            1 => Ok(Self::Full),
            _ => Err(LinkingStrategyError::InvalidLinkingStrategy { strategy: value }),
        }
    }
}

impl Serialize for LinkingStrategy {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(match self {
            Self::Short => "short",
            Self::Full => "full",
        })
    }
}

impl<'de> Deserialize<'de> for LinkingStrategy {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(StringOrI64Visitor::<Self>::new("short or full"))
    }
}

impl Display for LinkingStrategy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Short => write!(f, "short"),
            Self::Full => write!(f, "full"),
        }
    }
}

/// The stow settings of a configuration file.
#[derive(Debug, Default, Serialize, Deserialize, Eq, PartialEq, Hash)]
pub struct StowConfig {
    /// The kind of path that links are created with.
    #[serde(default)]
    pub linking_strategy: LinkingStrategy,
    /// The regex engine used for ignored and override patterns.
    #[serde(default)]
    pub regex_strategy: RegexStrategy,
    /// How ignored and override patterns are evaluated.
    #[serde(default)]
    pub matching_strategy: MatchingStrategy,
    /// How existing items are handled.
    #[serde(default)]
    pub conflict_strategy: ConflictStrategy,
    /// How existing folders are handled.
    #[serde(default)]
    pub folder_conflict_strategy: FolderConflictStrategy,
    /// Whether operations are printed as they are performed.
    #[serde(default)]
    pub printing_enabled: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("short", LinkingStrategy::Short)]
    #[case("full", LinkingStrategy::Full)]
    fn linking_strategy_from_str(#[case] linking: &str, #[case] expected_linking: LinkingStrategy) {
        let strategy = <LinkingStrategy as FromStr>::from_str(linking);
        assert!(strategy.is_ok());
        let strategy = strategy.unwrap();
        assert_eq!(strategy, expected_linking);
    }

    #[rstest]
    fn linking_strategy_from_str_invalid() {
        let invalid = <LinkingStrategy as FromStr>::from_str("invalid");
        assert!(invalid.is_err());
    }

    #[rstest]
    #[case(0, LinkingStrategy::Short)]
    #[case(1, LinkingStrategy::Full)]
    fn linking_strategy_from_i64(#[case] linking: i64, #[case] expected_linking: LinkingStrategy) {
        let strategy = LinkingStrategy::try_from(linking);
        assert!(strategy.is_ok());
        let strategy = strategy.unwrap();
        assert_eq!(strategy, expected_linking);
    }

    #[rstest]
    fn linking_strategy_from_i64_invalid() {
        let invalid = LinkingStrategy::try_from(-1);
        assert!(invalid.is_err());
    }

    #[rstest]
    #[case("rust", RegexStrategy::Rust)]
    #[case("pcre2", RegexStrategy::Pcre2)]
    fn regex_strategy_from_str_rust(#[case] regex: &str, #[case] expected_regex: RegexStrategy) {
        let strategy = <RegexStrategy as FromStr>::from_str(regex);
        assert!(strategy.is_ok());
        let strategy = strategy.unwrap();
        assert_eq!(strategy, expected_regex);
    }

    #[rstest]
    fn regex_strategy_from_str_invalid() {
        let invalid = <RegexStrategy as FromStr>::from_str("invalid");
        assert!(invalid.is_err());
    }

    #[rstest]
    #[case(0, RegexStrategy::Rust)]
    #[case(1, RegexStrategy::Pcre2)]
    fn regex_strategy_from_i64_rust(#[case] regex: i64, #[case] expected_regex: RegexStrategy) {
        let strategy = RegexStrategy::try_from(regex);
        assert!(strategy.is_ok());
        let strategy = strategy.unwrap();
        assert_eq!(strategy, expected_regex);
    }

    #[rstest]
    fn regex_strategy_from_i64_invalid() {
        let invalid = RegexStrategy::try_from(-1);
        assert!(invalid.is_err());
    }

    #[rstest]
    #[case("individual", MatchingStrategy::Individual)]
    #[case("combined", MatchingStrategy::Combined)]
    fn matching_strategy_from_str(#[case] matching: &str, #[case] expected_matching: MatchingStrategy) {
        let strategy = <MatchingStrategy as FromStr>::from_str(matching);
        assert!(strategy.is_ok());
        let strategy = strategy.unwrap();
        assert_eq!(strategy, expected_matching);
    }

    #[rstest]
    fn matching_strategy_from_str_invalid() {
        let invalid = <MatchingStrategy as FromStr>::from_str("invalid");
        assert!(invalid.is_err());
    }

    #[rstest]
    #[case(0, MatchingStrategy::Individual)]
    #[case(1, MatchingStrategy::Combined)]
    fn matching_strategy_from_i64(#[case] matching: i64, #[case] expected_matching: MatchingStrategy) {
        let strategy = MatchingStrategy::try_from(matching);
        assert!(strategy.is_ok());
        let strategy = strategy.unwrap();
        assert_eq!(strategy, expected_matching);
    }

    #[rstest]
    fn matching_strategy_from_i64_invalid() {
        let invalid = MatchingStrategy::try_from(-1);
        assert!(invalid.is_err());
    }

    #[rstest]
    #[case("stop", ConflictStrategy::Stop)]
    #[case("skip", ConflictStrategy::Skip)]
    #[case("adopt", ConflictStrategy::Adopt)]
    #[case("replace", ConflictStrategy::Replace)]
    fn conflicting_strategy_from_str(#[case] conflict: &str, #[case] expected_conflict: ConflictStrategy) {
        let strategy = <ConflictStrategy as FromStr>::from_str(conflict);
        assert!(strategy.is_ok());
        let strategy = strategy.unwrap();
        assert_eq!(strategy, expected_conflict);
    }

    #[rstest]
    fn conflicting_strategy_from_str_invalid() {
        let invalid = <ConflictStrategy as FromStr>::from_str("invalid");
        assert!(invalid.is_err());
    }

    #[rstest]
    #[case(0, ConflictStrategy::Stop)]
    #[case(1, ConflictStrategy::Skip)]
    #[case(2, ConflictStrategy::Adopt)]
    #[case(3, ConflictStrategy::Replace)]
    fn conflicting_strategy_from_i64(#[case] conflict: i64, #[case] expected_conflict: ConflictStrategy) {
        let strategy = ConflictStrategy::try_from(conflict);
        assert!(strategy.is_ok());
        let strategy = strategy.unwrap();
        assert_eq!(strategy, expected_conflict);
    }

    #[rstest]
    #[case("merge", 0, FolderConflictStrategy::Merge)]
    #[case("Replace", 1, FolderConflictStrategy::Replace)]
    #[case("adopt", 2, FolderConflictStrategy::Adopt)]
    fn folder_conflict_strategy_from_values(
        #[case] text: &str,
        #[case] number: i64,
        #[case] expected: FolderConflictStrategy,
    ) {
        assert_eq!(
            <FolderConflictStrategy as FromStr>::from_str(text).unwrap(),
            expected
        );
        assert_eq!(FolderConflictStrategy::try_from(number).unwrap(), expected);
    }

    #[rstest]
    fn folder_conflict_strategy_invalid_values() {
        assert!(<FolderConflictStrategy as FromStr>::from_str("invalid").is_err());
        assert!(FolderConflictStrategy::try_from(-1).is_err());
    }

    #[rstest]
    fn conflicting_strategy_from_i64_invalid() {
        let invalid = ConflictStrategy::try_from(-1);
        assert!(invalid.is_err());
    }
}
