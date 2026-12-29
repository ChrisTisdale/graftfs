# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## v1.8.1 (2026-12-29)

### Chore

 - <csr-id-b3b49d39fed2f330d66644c0c810cd96c83596e4/> Adding workspace lints, dependencies, and CI checks
   * chore: Adding workspace lints, dependencies, and CI checks
   
   - Moving dependency versions to the workspace
   - Adding workspace clippy and rust lints and fixing all warnings
   - Adding cargo-deny and typos configuration with CI jobs
   - Fixing spelling mistakes in the code, help text, and README
   - Ignoring stdout write failures instead of panicking when printing operations
   
   * chore: Updating minimum tracing dependency versions
   
   * ci: Using the workspace lints for the clippy check
 - <csr-id-520aa9df99fa533abcae1a15d74f75ca1cfbaa40/> Bump the all-dependencies group with 7 updates
   * chore(deps): Bump the all-dependencies group with 7 updates
   
   Bumps the all-dependencies group with 7 updates:
   
   | Package | From | To |
   | --- | --- | --- |
   | [cc](https://github.com/rust-lang/cc-rs) | `1.15.0` | `1.16.0` |
   | [libc](https://github.com/rust-lang/libc) | `0.2.191` | `0.2.192` |
   | [proc-macro2](https://github.com/dtolnay/proc-macro2) | `1.0.107` | `1.0.109` |
   | [rustix](https://github.com/bytecodealliance/rustix) | `1.1.6` | `1.1.7` |
   | [smallvec](https://github.com/smallvec/smallvec) | `1.16.6` | `1.16.7` |
   | [thiserror](https://github.com/dtolnay/thiserror) | `2.0.21` | `2.0.24` |
   | [thiserror-impl](https://github.com/dtolnay/thiserror) | `2.0.21` | `2.0.27` |
   
   
   Updates `cc` from 1.15.0 to 1.16.0
   - [Release notes](https://github.com/rust-lang/cc-rs/releases)
   - [Changelog](https://github.com/rust-lang/cc-rs/blob/main/CHANGELOG.md)
   - [Commits](https://github.com/rust-lang/cc-rs/compare/cc-v1.15.0...cc-v1.16.0)
   
   Updates `libc` from 0.2.191 to 0.2.192
   - [Release notes](https://github.com/rust-lang/libc/releases)
   - [Changelog](https://github.com/rust-lang/libc/blob/0.2.192/CHANGELOG.md)
   - [Commits](https://github.com/rust-lang/libc/compare/0.2.191...0.2.192)
   
   Updates `proc-macro2` from 1.0.107 to 1.0.109
   - [Release notes](https://github.com/dtolnay/proc-macro2/releases)
   - [Commits](https://github.com/dtolnay/proc-macro2/compare/1.0.107...1.0.109)
   
   Updates `rustix` from 1.1.6 to 1.1.7
   - [Release notes](https://github.com/bytecodealliance/rustix/releases)
   - [Changelog](https://github.com/bytecodealliance/rustix/blob/main/CHANGES.md)
   - [Commits](https://github.com/bytecodealliance/rustix/compare/v1.1.6...v1.1.7)
   
   Updates `smallvec` from 1.16.6 to 1.16.7
   - [Release notes](https://github.com/smallvec/smallvec/releases)
   - [Commits](https://github.com/smallvec/smallvec/compare/v1.16.6...v1.16.7)
   
   Updates `thiserror` from 2.0.21 to 2.0.24
   - [Release notes](https://github.com/dtolnay/thiserror/releases)
   - [Commits](https://github.com/dtolnay/thiserror/compare/2.0.21...2.0.24)
   
   Updates `thiserror-impl` from 2.0.21 to 2.0.27
   - [Release notes](https://github.com/dtolnay/thiserror/releases)
   - [Commits](https://github.com/dtolnay/thiserror/compare/2.0.21...2.0.27)
   
   ---
   updated-dependencies:
   - dependency-name: cc
     dependency-version: 1.16.0
     dependency-type: indirect
     update-type: version-update:semver-minor
     dependency-group: all-dependencies
   - dependency-name: libc
     dependency-version: 0.2.192
     dependency-type: indirect
     update-type: version-update:semver-patch
     dependency-group: all-dependencies
   - dependency-name: proc-macro2
     dependency-version: 1.0.109
     dependency-type: indirect
     update-type: version-update:semver-patch
     dependency-group: all-dependencies
   - dependency-name: rustix
     dependency-version: 1.1.7
     dependency-type: indirect
     update-type: version-update:semver-patch
     dependency-group: all-dependencies
   - dependency-name: smallvec
     dependency-version: 1.16.7
     dependency-type: indirect
     update-type: version-update:semver-patch
     dependency-group: all-dependencies
   - dependency-name: thiserror
     dependency-version: 2.0.24
     dependency-type: indirect
     update-type: version-update:semver-patch
     dependency-group: all-dependencies
   - dependency-name: thiserror-impl
     dependency-version: 2.0.27
     dependency-type: indirect
     update-type: version-update:semver-patch
     dependency-group: all-dependencies
   ...

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 7 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 2 unique issues were worked on: [#52](https://github.com/ChrisTisdale/graftfs/issues/52), [#53](https://github.com/ChrisTisdale/graftfs/issues/53)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#52](https://github.com/ChrisTisdale/graftfs/issues/52)**
    - Bump the all-dependencies group with 7 updates ([`520aa9d`](https://github.com/ChrisTisdale/graftfs/commit/520aa9df99fa533abcae1a15d74f75ca1cfbaa40))
 * **[#53](https://github.com/ChrisTisdale/graftfs/issues/53)**
    - Adding workspace lints, dependencies, and CI checks ([`b3b49d3`](https://github.com/ChrisTisdale/graftfs/commit/b3b49d39fed2f330d66644c0c810cd96c83596e4))
</details>

## v1.8.0 (2026-12-22)

### Chore

 - <csr-id-7aa3ff955e2270de7888e24dc1a887a2fec6120f/> Updating dependencies
   Updating to the latest dependencies

### New Features

 - <csr-id-1297b0f1631f99eb9f8f2d9fb15628ee208c8c8d/> Adding adopt to the folder conflict strategy
   Using adopt replaces the package folder with the contents of the existing
   folder and then links to it.  It only applies to folders that match an
   override pattern so shared folders like ~/.config are never moved into a
   package by accident.
 - <csr-id-08ae0300f2f8e5ee0a2a00db5c699bae67b7cc49/> Adding folder conflict strategy
   Adding an opt-in folder_conflict_strategy setting, with a matching
   --folder-conflict-strategy command line override.  The default, merge,
   keeps the current behavior.  Using replace links the folder itself, but
   only when everything in the existing folder is also in the package.

### Bug Fixes

 - <csr-id-4e824cc2073d1b42fdb96029ec3137f5d1bfba81/> Addressing short links to folders being broken on Windows
   A short link to a folder was created as a file link on Windows since the
   relative path was checked from the working directory and not the folder
   containing the link.  Opening the link failed with Access is denied.
   Links to folders are now also removed correctly when the folder they
   point to no longer exists.
   
   A failed test no longer fails every other test that shares its lock.
 - <csr-id-bf1fa92043ddde87d5fdd8d5d57ace3d54b513ca/> Addressing adopt losing the package file when the move fails
   Adopt removed the package file before moving the existing file into its
   place, so a failed move lost the package file.  The move already
   replaces the file so it is no longer removed first.
 - <csr-id-1f6fbd357761db90cec16c0525ec2117399af119/> Addressing replacing a link to a folder with a file
   Removing a link to a folder failed on Linux and macOS since it was
   removed as a folder.  Only the link is removed and the folder it points
   to is not changed.
 - <csr-id-86dcd44b660296f8e5c92746cf7fc149a8b5b562/> Addressing dangling links ignoring the conflict strategy
   A dangling link in the target was treated as if nothing was there, so
   creating the new link failed with File exists for every strategy.  It is
   now handled as a conflict like any other existing link.
 - <csr-id-161e7dab53c5a0d5ed2d287455a2bcc8097c32cd/> Addressing broken short links inside linked folders
   Short links were relative to the path of the target, but links are
   resolved from their real location.  When a parent folder in the target
   was a link to a folder at a different depth the new link was broken.
   Stowing through linked folders is still supported.
 - <csr-id-afe303f814b34182b1f1662db1e14de69b96fef6/> Addressing issues with XDG Standards for log files
   This addresses an issue with following the XDG Standards and where most
   applications store log files.  The location was for shared state but
   should go into local state.

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 10 commits contributed to the release over the course of 23 calendar days.
 - 27 days passed between releases.
 - 9 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release graftfs v1.8.0 ([`26e1058`](https://github.com/ChrisTisdale/graftfs/commit/26e1058078c4f3f04392d074a0da4685b508c813))
    - Addressing short links to folders being broken on Windows ([`4e824cc`](https://github.com/ChrisTisdale/graftfs/commit/4e824cc2073d1b42fdb96029ec3137f5d1bfba81))
    - Addressing adopt losing the package file when the move fails ([`bf1fa92`](https://github.com/ChrisTisdale/graftfs/commit/bf1fa92043ddde87d5fdd8d5d57ace3d54b513ca))
    - Addressing replacing a link to a folder with a file ([`1f6fbd3`](https://github.com/ChrisTisdale/graftfs/commit/1f6fbd357761db90cec16c0525ec2117399af119))
    - Addressing dangling links ignoring the conflict strategy ([`86dcd44`](https://github.com/ChrisTisdale/graftfs/commit/86dcd44b660296f8e5c92746cf7fc149a8b5b562))
    - Addressing broken short links inside linked folders ([`161e7da`](https://github.com/ChrisTisdale/graftfs/commit/161e7dab53c5a0d5ed2d287455a2bcc8097c32cd))
    - Adding adopt to the folder conflict strategy ([`1297b0f`](https://github.com/ChrisTisdale/graftfs/commit/1297b0f1631f99eb9f8f2d9fb15628ee208c8c8d))
    - Adding folder conflict strategy ([`08ae030`](https://github.com/ChrisTisdale/graftfs/commit/08ae0300f2f8e5ee0a2a00db5c699bae67b7cc49))
    - Updating dependencies ([`7aa3ff9`](https://github.com/ChrisTisdale/graftfs/commit/7aa3ff955e2270de7888e24dc1a887a2fec6120f))
    - Addressing issues with XDG Standards for log files ([`afe303f`](https://github.com/ChrisTisdale/graftfs/commit/afe303f814b34182b1f1662db1e14de69b96fef6))
</details>

## v1.7.2 (2026-11-25)

### Chore

 - <csr-id-c7f6213ea93d5f1916bdd58a0289b7e8f4f9dbf8/> Updating dependices
   Updating dependices to the lastest

### Bug Fixes

 - <csr-id-4db4321aa81e7795132f1414295b84829b4f9514/> Fixing config file write issues
   Addressing issues where a config file export to the same file being
   loaded would cause unexecpted results

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release over the course of 1 calendar day.
 - 4 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release graftfs v1.7.2 ([`62dc877`](https://github.com/ChrisTisdale/graftfs/commit/62dc8772fea3ae25b48e60b322e1cfbc1b40abb5))
    - Fixing config file write issues ([`4db4321`](https://github.com/ChrisTisdale/graftfs/commit/4db4321aa81e7795132f1414295b84829b4f9514))
    - Updating dependices ([`c7f6213`](https://github.com/ChrisTisdale/graftfs/commit/c7f6213ea93d5f1916bdd58a0289b7e8f4f9dbf8))
</details>

## v1.7.1 (2026-11-21)

### Chore

 - <csr-id-bca27928ef2dc94ac57c0c387bb2ee1c26389612/> Don't Box Color Support
   Don't box the color support on the most common path.
 - <csr-id-8610746b14ffe55d16fa7bb9890c01ef32892f15/> Updating dependices
   Updating dependices to the lastest and minor cleanup for performance.

### New Features

 - <csr-id-78abd54ee782eab611ec792b19fdc4ca6b2b1bae/> Cleaning up configuration and tracing
   Cleaning up the configuration to avoid allocations where not needed.
   Added new configurations for adding tracing behavior.

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 4 commits contributed to the release over the course of 18 calendar days.
 - 33 days passed between releases.
 - 3 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#48](https://github.com/ChrisTisdale/graftfs/issues/48)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#48](https://github.com/ChrisTisdale/graftfs/issues/48)**
    - Cleaning up configuration and tracing ([`78abd54`](https://github.com/ChrisTisdale/graftfs/commit/78abd54ee782eab611ec792b19fdc4ca6b2b1bae))
 * **Uncategorized**
    - Release graftfs v1.7.1 ([`c8e37da`](https://github.com/ChrisTisdale/graftfs/commit/c8e37da2146f508b9ceab23f890d8176acaeac92))
    - Don't Box Color Support ([`bca2792`](https://github.com/ChrisTisdale/graftfs/commit/bca27928ef2dc94ac57c0c387bb2ee1c26389612))
    - Updating dependices ([`8610746`](https://github.com/ChrisTisdale/graftfs/commit/8610746b14ffe55d16fa7bb9890c01ef32892f15))
</details>

## v1.7.0 (2026-10-19)

### New Features

 - <csr-id-98ab7093ca4bfdb36fe0c863214c9c313995be0f/> Better support for no regex
   Adding better support when there is no regex and using combined regex
   settings.  Now it will performa any regex checks/calls.
   
   Fixing an issue where the wrong color was used for move operations.
 - <csr-id-3d92aeacba8c792a436441ebd8eab342731eb7ba/> Adding external library logging support
   Adding support for capturing logging messages from external libraries.
 - <csr-id-9036e143f1f1cb0321471cd4ad2016a4440c56dc/> Allow for missing arguments for printing command
   Allowing for the printing command to not require arguments.  The default
   value will be true when no additional argument is provided.
 - <csr-id-110c16c9e58a871ab27e4b110e5fb631b0401a0f/> Adding conflicted file handling
   Adding logic to handle conflicted files.  These can have the existing
   behavior to stop the app, skip the file, adopt the file, or replace it.
   This allows for configuration in the config file as well as via the
   command line.

### Bug Fixes

 - <csr-id-5f38d96eff57f0ccc6cb36d1aaaa320fc17b5615/> Fixing missing colors for missing directory
   Fixing an issue where the missing directory error wasn't using the style
   setting defined by the application.

### Refactor

 - <csr-id-f4bce2ebbc547f73e68919d3ba28b680dc7f0dc6/> convert logging to structured logging
   * refactor: convert command logging to structured logging
   
   * refactor: convert command logging to structured logging
   
   * refactor: convert command_operation logging to structured logging
   
   * refactor: convert regex_matcher logging to structured logging
   
   * chore: Cleanup of code and updating dependices

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 7 commits contributed to the release over the course of 8 calendar days.
 - 30 days passed between releases.
 - 6 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 5 unique issues were worked on: [#41](https://github.com/ChrisTisdale/graftfs/issues/41), [#42](https://github.com/ChrisTisdale/graftfs/issues/42), [#43](https://github.com/ChrisTisdale/graftfs/issues/43), [#45](https://github.com/ChrisTisdale/graftfs/issues/45), [#46](https://github.com/ChrisTisdale/graftfs/issues/46)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#41](https://github.com/ChrisTisdale/graftfs/issues/41)**
    - Adding conflicted file handling ([`110c16c`](https://github.com/ChrisTisdale/graftfs/commit/110c16c9e58a871ab27e4b110e5fb631b0401a0f))
 * **[#42](https://github.com/ChrisTisdale/graftfs/issues/42)**
    - Fixing missing colors for missing directory ([`5f38d96`](https://github.com/ChrisTisdale/graftfs/commit/5f38d96eff57f0ccc6cb36d1aaaa320fc17b5615))
 * **[#43](https://github.com/ChrisTisdale/graftfs/issues/43)**
    - Allow for missing arguments for printing command ([`9036e14`](https://github.com/ChrisTisdale/graftfs/commit/9036e143f1f1cb0321471cd4ad2016a4440c56dc))
 * **[#45](https://github.com/ChrisTisdale/graftfs/issues/45)**
    - Adding external library logging support ([`3d92aea`](https://github.com/ChrisTisdale/graftfs/commit/3d92aeacba8c792a436441ebd8eab342731eb7ba))
 * **[#46](https://github.com/ChrisTisdale/graftfs/issues/46)**
    - Convert logging to structured logging ([`f4bce2e`](https://github.com/ChrisTisdale/graftfs/commit/f4bce2ebbc547f73e68919d3ba28b680dc7f0dc6))
 * **Uncategorized**
    - Release graftfs v1.7.0 ([`a43bb40`](https://github.com/ChrisTisdale/graftfs/commit/a43bb40e001a0e60cda9005639880dd773dbfd15))
    - Better support for no regex ([`98ab709`](https://github.com/ChrisTisdale/graftfs/commit/98ab7093ca4bfdb36fe0c863214c9c313995be0f))
</details>

## v1.6.0 (2026-09-19)

### New Features

 - <csr-id-66cc76d5a723620d0cfb4337c4b6fce3942f3c17/> Adding simulation note
   * feat: Adding simulation note
   
   Adding a simulation note when running in simulation mode
   
   Moving several of the commands out of errors for easier understanding of
   how some of the commands work
 - <csr-id-54293a348f579af5fbed2eefa494473d7a8641b7/> Adding combined regex support
   Adding support for combing regex for ignores and overrides.  Adding more
   detail to show when in simulation mode.

### Bug Fixes

 - <csr-id-6c18da30e072d6fc10897ec5fcbbaae481ddd6e4/> Fixing xtask dist
   Fixing issues with xtask not working correctly with all the arguments.
 - <csr-id-c0a04b827f073465560875707d928f3f476e1e6e/> Addressing issues with override file

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 5 commits contributed to the release over the course of 14 calendar days.
 - 19 days passed between releases.
 - 4 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 3 unique issues were worked on: [#34](https://github.com/ChrisTisdale/graftfs/issues/34), [#35](https://github.com/ChrisTisdale/graftfs/issues/35), [#36](https://github.com/ChrisTisdale/graftfs/issues/36)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#34](https://github.com/ChrisTisdale/graftfs/issues/34)**
    - Addressing issues with override file ([`c0a04b8`](https://github.com/ChrisTisdale/graftfs/commit/c0a04b827f073465560875707d928f3f476e1e6e))
 * **[#35](https://github.com/ChrisTisdale/graftfs/issues/35)**
    - Adding combined regex support ([`54293a3`](https://github.com/ChrisTisdale/graftfs/commit/54293a348f579af5fbed2eefa494473d7a8641b7))
 * **[#36](https://github.com/ChrisTisdale/graftfs/issues/36)**
    - Adding simulation note ([`66cc76d`](https://github.com/ChrisTisdale/graftfs/commit/66cc76d5a723620d0cfb4337c4b6fce3942f3c17))
 * **Uncategorized**
    - Release graftfs v1.6.0 ([`069e376`](https://github.com/ChrisTisdale/graftfs/commit/069e376168d03ac6ebdb2adb51396324bd316e69))
    - Fixing xtask dist ([`6c18da3`](https://github.com/ChrisTisdale/graftfs/commit/6c18da30e072d6fc10897ec5fcbbaae481ddd6e4))
</details>

## v1.5.1 (2026-08-31)

### Bug Fixes

 - <csr-id-f0bb10d95c064d5798f4a45c10c3c3997ed0015b/> Fixing printing config name issue
   Fixing an issue with printing enbaled config settings name.

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release graftfs v1.5.1 ([`9ab124a`](https://github.com/ChrisTisdale/graftfs/commit/9ab124a5a6bf6e57de053309a63acc2dc3776cbd))
    - Fixing printing config name issue ([`f0bb10d`](https://github.com/ChrisTisdale/graftfs/commit/f0bb10d95c064d5798f4a45c10c3c3997ed0015b))
</details>

## v1.5.0 (2026-08-31)

### Bug Fixes

 - <csr-id-da8e877fa854a70ea6f9334ce085e3d85fe7a08f/> Fixing duplicate packages
   Addressing issues where duplicate packages could be provided.

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release over the course of 2 calendar days.
 - 3 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#33](https://github.com/ChrisTisdale/graftfs/issues/33)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#33](https://github.com/ChrisTisdale/graftfs/issues/33)**
    - Logging Stream Selection Support ([`cbbd567`](https://github.com/ChrisTisdale/graftfs/commit/cbbd567a4d546b96989dab7175caeb6ebfcbc7e6))
 * **Uncategorized**
    - Release graftfs v1.5.0 ([`cee421a`](https://github.com/ChrisTisdale/graftfs/commit/cee421a45cfcceb39415a947678ab4a0976bfc8c))
    - Fixing duplicate packages ([`da8e877`](https://github.com/ChrisTisdale/graftfs/commit/da8e877fa854a70ea6f9334ce085e3d85fe7a08f))
</details>

## v1.4.0 (2026-08-28)

### Chore

 - <csr-id-d0cf58ecec5cca14d80663e288c78e4dfea27906/> Updating dependencies
   Updating to the latest dependencies
 - <csr-id-ef14cc46758536fe18654bf25e4a65ef26843ac3/> Updating dependencies
   Updating to the latest dependencies

### New Features

 - <csr-id-29bf89f1fb473cba8b917b74bf9ef13589756623/> Adding regex options
   Adding support for providing regex options. Moving the default from pcre2 to a rust based regex parser. The regex options are configurable either via the command line or the configuration file. The regex parser is used for when stowing files to either filtering out ignored files or override the existing filter for files.

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 4 commits contributed to the release over the course of 15 calendar days.
 - 19 days passed between releases.
 - 3 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#30](https://github.com/ChrisTisdale/graftfs/issues/30)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#30](https://github.com/ChrisTisdale/graftfs/issues/30)**
    - Adding regex options ([`29bf89f`](https://github.com/ChrisTisdale/graftfs/commit/29bf89f1fb473cba8b917b74bf9ef13589756623))
 * **Uncategorized**
    - Release graftfs v1.4.0 ([`7eb5034`](https://github.com/ChrisTisdale/graftfs/commit/7eb503487649debb0f82c2f73843d35cf7d6a44f))
    - Updating dependencies ([`d0cf58e`](https://github.com/ChrisTisdale/graftfs/commit/d0cf58ecec5cca14d80663e288c78e4dfea27906))
    - Updating dependencies ([`ef14cc4`](https://github.com/ChrisTisdale/graftfs/commit/ef14cc46758536fe18654bf25e4a65ef26843ac3))
</details>

## v1.3.0 (2026-08-09)

### Chore

 - <csr-id-936c36394b4e23ba2d818fd74d09959638928ff6/> Updating dependencies
   Updating to the latest dependencies.

### New Features

 - <csr-id-8dfd887ab96befe4b562acc0bec45ade0f004622/> Updating the global configuration file name
   Updating the global configuration file to match standards for most cli
   apps.  The legacy file name can stil be used and will be loaded if it
   exists.
 - <csr-id-b50225a692de6e9ce23ca22250476cddabe34b27/> Logging Cleanup
   Cleaning up logging and information to reduce noise and help with
   troubleshooting and diagnostics.

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 4 commits contributed to the release over the course of 2 calendar days.
 - 5 days passed between releases.
 - 3 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#28](https://github.com/ChrisTisdale/graftfs/issues/28)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#28](https://github.com/ChrisTisdale/graftfs/issues/28)**
    - Logging Cleanup ([`b50225a`](https://github.com/ChrisTisdale/graftfs/commit/b50225a692de6e9ce23ca22250476cddabe34b27))
 * **Uncategorized**
    - Release graftfs v1.3.0 ([`28a3aff`](https://github.com/ChrisTisdale/graftfs/commit/28a3aff0fd3a3787616eac9ab5589d1eb3c0691e))
    - Updating the global configuration file name ([`8dfd887`](https://github.com/ChrisTisdale/graftfs/commit/8dfd887ab96befe4b562acc0bec45ade0f004622))
    - Updating dependencies ([`936c363`](https://github.com/ChrisTisdale/graftfs/commit/936c36394b4e23ba2d818fd74d09959638928ff6))
</details>

## v1.2.3 (2026-08-04)

### Chore

 - <csr-id-99ae3ab8e72454fc332e21b3294a2e15f219133e/> Updating dependencies
   Updating to the latest dependencies and cleaning up logging a bit
 - <csr-id-2c125dfb448151c90fe56d78512cbffad3fcf62c/> Updating dependencies
   Updating to the latest dependencies.

### Bug Fixes

 - <csr-id-a840c3797ca42cf162a836cd6c6abb86de12536a/> Addressing performance issues
   Addressing performance issues with restow simulation mode.

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 4 commits contributed to the release over the course of 11 calendar days.
 - 13 days passed between releases.
 - 3 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#25](https://github.com/ChrisTisdale/graftfs/issues/25)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#25](https://github.com/ChrisTisdale/graftfs/issues/25)**
    - Addressing performance issues ([`a840c37`](https://github.com/ChrisTisdale/graftfs/commit/a840c3797ca42cf162a836cd6c6abb86de12536a))
 * **Uncategorized**
    - Release graftfs v1.2.3 ([`12c0ed6`](https://github.com/ChrisTisdale/graftfs/commit/12c0ed6c39b613cc2d8ae062cf873d4d9f979601))
    - Updating dependencies ([`99ae3ab`](https://github.com/ChrisTisdale/graftfs/commit/99ae3ab8e72454fc332e21b3294a2e15f219133e))
    - Updating dependencies ([`2c125df`](https://github.com/ChrisTisdale/graftfs/commit/2c125dfb448151c90fe56d78512cbffad3fcf62c))
</details>

## v1.2.2 (2026-07-22)

### Chore

 - <csr-id-e36d6ef1da4e7fc841b911e7d95b6152b50f23b4/> Updating to the latest dependices
   Updating the dependices to the latest

### New Features

 - <csr-id-a8cbf3664958dba6155c8e807b9e12d01610aebb/> Updating for support for upcoming clap breaking changes
   Updating the code for upcoming breaking changes with clap v5.
   
   Fixed an issue where packages didn't handle the home directory
   correctly.
 - <csr-id-ce74d5a3a9812ca1c2268ad833d9d076ff0a09ab/> Updating dependencies and removing strip from xtask
   Updating dependencies to the latest versions.
   
   Removing strip from xtask it is now done on build

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 4 commits contributed to the release over the course of 2 calendar days.
 - 3 days passed between releases.
 - 3 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#23](https://github.com/ChrisTisdale/graftfs/issues/23)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#23](https://github.com/ChrisTisdale/graftfs/issues/23)**
    - Updating to the latest dependices ([`e36d6ef`](https://github.com/ChrisTisdale/graftfs/commit/e36d6ef1da4e7fc841b911e7d95b6152b50f23b4))
 * **Uncategorized**
    - Release graftfs v1.2.2 ([`775288c`](https://github.com/ChrisTisdale/graftfs/commit/775288c06871d4346f808514c51205da956d2337))
    - Updating for support for upcoming clap breaking changes ([`a8cbf36`](https://github.com/ChrisTisdale/graftfs/commit/a8cbf3664958dba6155c8e807b9e12d01610aebb))
    - Updating dependencies and removing strip from xtask ([`ce74d5a`](https://github.com/ChrisTisdale/graftfs/commit/ce74d5a3a9812ca1c2268ad833d9d076ff0a09ab))
</details>

## v1.2.1 (2026-07-19)

### New Features

 - <csr-id-761b1a8347a5b1a2bd768d118b4433326126e788/> Updating dependencies
   Updating to the latest dependencies
 - <csr-id-d3e1575f8dad28f139b96f110bb4e65fde30a273/> Updating dependencies
   Updating to the latest dependencies
 - <csr-id-005806d5cd58903a86bdfcf390eee4acc0b9c864/> Support exporting the current configuration file
   This adds support to export the current configuration file or a user
   provided configuration file to either standard out or a file provided by
   the user.
 - <csr-id-c2932f50a92f27ef88beab43e70bce892169b848/> Updating dependencies
   Updating to the latest dependencies

### Bug Fixes

 - <csr-id-bc1b9f0055ad02c298b4946b8668f307fb9f36cb/> Addressing issues with help values
   Addressing issues with help values either being missing or incorrect.
   This will not correctly list the supported values for enum types.

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 6 commits contributed to the release over the course of 3 calendar days.
 - 6 days passed between releases.
 - 5 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#22](https://github.com/ChrisTisdale/graftfs/issues/22)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#22](https://github.com/ChrisTisdale/graftfs/issues/22)**
    - Support exporting the current configuration file ([`005806d`](https://github.com/ChrisTisdale/graftfs/commit/005806d5cd58903a86bdfcf390eee4acc0b9c864))
 * **Uncategorized**
    - Release graftfs v1.2.1 ([`e54dc9b`](https://github.com/ChrisTisdale/graftfs/commit/e54dc9b313a6cef92fd166d49fcd5fed85903eb5))
    - Addressing issues with help values ([`bc1b9f0`](https://github.com/ChrisTisdale/graftfs/commit/bc1b9f0055ad02c298b4946b8668f307fb9f36cb))
    - Updating dependencies ([`761b1a8`](https://github.com/ChrisTisdale/graftfs/commit/761b1a8347a5b1a2bd768d118b4433326126e788))
    - Updating dependencies ([`d3e1575`](https://github.com/ChrisTisdale/graftfs/commit/d3e1575f8dad28f139b96f110bb4e65fde30a273))
    - Updating dependencies ([`c2932f5`](https://github.com/ChrisTisdale/graftfs/commit/c2932f50a92f27ef88beab43e70bce892169b848))
</details>

## v1.2.0 (2026-07-13)

### New Features

 - <csr-id-117432c9fd26021dc0defb27bf590938fa1a39aa/> Adding short symlinking support
   Adding support for shorted symlinking.  The default will be short
   symlinks but it can be changed either via the configuration file or via
   the commandline.

### Bug Fixes

 - <csr-id-4497b7855d64374194eb3eab178a1a2d4230ef24/> Fixing publish
   Addressing an issue with tests that where failing publishing
 - <csr-id-078e1d98d65bb02b034d2ac1a8c02e22f83d7059/> Fixing simulation not handling restow
   Addressed an issue with restow not printing that it was linking items.
   
   Addressing issues with simulation mode when stowing without folding
   directories
 - <csr-id-3c3489d4aa16234f280aef770077e7a7b9747ef9/> Addressing warnings
   Putting back disable warnings for enum names.  They match the shell names

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 5 commits contributed to the release over the course of 5 calendar days.
 - 6 days passed between releases.
 - 4 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 2 unique issues were worked on: [#18](https://github.com/ChrisTisdale/graftfs/issues/18), [#20](https://github.com/ChrisTisdale/graftfs/issues/20)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#18](https://github.com/ChrisTisdale/graftfs/issues/18)**
    - Adding short symlinking support ([`117432c`](https://github.com/ChrisTisdale/graftfs/commit/117432c9fd26021dc0defb27bf590938fa1a39aa))
 * **[#20](https://github.com/ChrisTisdale/graftfs/issues/20)**
    - Fixing simulation not handling restow ([`078e1d9`](https://github.com/ChrisTisdale/graftfs/commit/078e1d98d65bb02b034d2ac1a8c02e22f83d7059))
 * **Uncategorized**
    - Release graftfs v1.2.0 ([`85203b2`](https://github.com/ChrisTisdale/graftfs/commit/85203b2f48b9635b4cfd43767327ed965dc4905a))
    - Fixing publish ([`4497b78`](https://github.com/ChrisTisdale/graftfs/commit/4497b7855d64374194eb3eab178a1a2d4230ef24))
    - Addressing warnings ([`3c3489d`](https://github.com/ChrisTisdale/graftfs/commit/3c3489d4aa16234f280aef770077e7a7b9747ef9))
</details>

## v1.1.0 (2026-07-07)

### Documentation

 - <csr-id-bec2096129a8e9b7764ee7b8e98a9640a93627e1/> Moving changelog to the package scope
   Moving all the previous releases into the package scope for changelogs

### New Features

 - <csr-id-097ef89587f5d25584f02a51c6d0a34e93450793/> Adding nushell completion support
   Adding support for nushell completions.  The completion generation can
   be use and enabled via a feature flag (nushell).
 - <csr-id-2961d15f76f0d4d030b5aabe36a78dadfb5ce722/> Adding exporting completions to a file
   Adding support for exporting completions to a file as an optional
   argument.
 - <csr-id-172539360413136742f93f03b132cd0c7493fdc4/> Adding better error display
   Moving error to snafu which will provide more detailed errors.  This
   will include additional details such as which file or parameter caused
   the issue.

### Bug Fixes

 - <csr-id-e05c5ba8a2b46ae8bd386367bb4aba6c58fa1927/> Fixing subcommand man manpages
   Fixing an issue where subcommands where not being rendered for man pages

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 6 commits contributed to the release over the course of 10 calendar days.
 - 10 days passed between releases.
 - 5 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 3 unique issues were worked on: [#12](https://github.com/ChrisTisdale/graftfs/issues/12), [#15](https://github.com/ChrisTisdale/graftfs/issues/15), [#16](https://github.com/ChrisTisdale/graftfs/issues/16)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#12](https://github.com/ChrisTisdale/graftfs/issues/12)**
    - Adding better error display ([`1725393`](https://github.com/ChrisTisdale/graftfs/commit/172539360413136742f93f03b132cd0c7493fdc4))
 * **[#15](https://github.com/ChrisTisdale/graftfs/issues/15)**
    - Adding exporting completions to a file ([`2961d15`](https://github.com/ChrisTisdale/graftfs/commit/2961d15f76f0d4d030b5aabe36a78dadfb5ce722))
 * **[#16](https://github.com/ChrisTisdale/graftfs/issues/16)**
    - Adding nushell completion support ([`097ef89`](https://github.com/ChrisTisdale/graftfs/commit/097ef89587f5d25584f02a51c6d0a34e93450793))
 * **Uncategorized**
    - Release graftfs v1.1.0 ([`83d5e38`](https://github.com/ChrisTisdale/graftfs/commit/83d5e384f42729483dc89203dc541f95f61ccba4))
    - Fixing subcommand man manpages ([`e05c5ba`](https://github.com/ChrisTisdale/graftfs/commit/e05c5ba8a2b46ae8bd386367bb4aba6c58fa1927))
    - Moving changelog to the package scope ([`bec2096`](https://github.com/ChrisTisdale/graftfs/commit/bec2096129a8e9b7764ee7b8e98a9640a93627e1))
</details>

## v1.0.0 (2026-06-27)

### New Features

 - <csr-id-f1615a578608031af1587b167975f53723faba67/> Adding configurable config directory
   Adding the ability for configuring the applications config path.
 - <csr-id-0030f6c2562f676309cd32946aa3ec185c4690d4/> Allow for optional completions arguments
   Allow for the shell to be an optional argument.  When the shell isn't
   provided this will attempt to grab the active shell and use that.
 - <csr-id-d167cf68555941b9162920daebcffdfdcdb62604/> Adding man pages support
   Adding a new xtask for generating man pages.  This task can be run by
   anything that installs graft.

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 4 commits contributed to the release over the course of 5 calendar days.
 - 3 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 3 unique issues were worked on: [#10](https://github.com/ChrisTisdale/graftfs/issues/10), [#6](https://github.com/ChrisTisdale/graftfs/issues/6), [#8](https://github.com/ChrisTisdale/graftfs/issues/8)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#10](https://github.com/ChrisTisdale/graftfs/issues/10)**
    - Adding configurable config directory ([`f1615a5`](https://github.com/ChrisTisdale/graftfs/commit/f1615a578608031af1587b167975f53723faba67))
 * **[#6](https://github.com/ChrisTisdale/graftfs/issues/6)**
    - Adding man pages support ([`d167cf6`](https://github.com/ChrisTisdale/graftfs/commit/d167cf68555941b9162920daebcffdfdcdb62604))
 * **[#8](https://github.com/ChrisTisdale/graftfs/issues/8)**
    - Allow for optional completions arguments ([`0030f6c`](https://github.com/ChrisTisdale/graftfs/commit/0030f6c2562f676309cd32946aa3ec185c4690d4))
 * **Uncategorized**
    - Release graftfs v1.0.0 ([`406e02a`](https://github.com/ChrisTisdale/graftfs/commit/406e02a373e8130849874aec5d6cce4581a29aea))
</details>

## v0.4.2 (2026-06-20)

### New Features

 - <csr-id-6e35b0cba3f37672fa633e7bce8e572f869eaacc/> Adding more OS support
   Adding macos to the builds for actions.
   
   Moving support for configs for mac and linux into just unix for support
   for other unix linux operating systems
 - <csr-id-38377925bcb4191949d08334df7fb3f334cb13d7/> Support multiple packages
   Allow for multiple packages to be stowed, listed, or unstowed in one
   operation.

### Bug Fixes

 - <csr-id-d1183b716d237e642e4f0246ab98115ce08b555f/> More package cleanup
   Fixing typo in exclude file list
 - <csr-id-e6742878b01ab2fdf70b13009ddfb7d95c50a206/> Package cleanup
   Removing files that are note needed when publishing

## v0.4.1 (2026-06-17)

### Bug Fixes

 - <csr-id-3266c11acc60d9c82d7313bad5c27dc6c88c1508/> Fixing no color support
   Fixing an issue where no color commnad line argument was getting ignored
   for writting to the console in simulator mode or list mode

## v0.4.0 (2026-06-17)

### New Features

 - <csr-id-d874e5c2a777ac745b2fd8fd625a7d0ced6ee663/> Cleaning up command line args
   Moving source to a required argument via clap
 - <csr-id-18810c50bac728163efebe28e0c93e3f9b557fe2/> Enabling fulling completions support

### Bug Fixes

 - <csr-id-96f53854d332df4bfcae1ee58ee4b7b8eb41a471/> Fixing help docs
   Correcting issues with the help stating incorrect defaults

### New Features (BREAKING)

 - <csr-id-982275f8fb4d960f753881d888795252437f22a1/> Reworking commands to limit required arguments

## v0.3.1 (2026-06-14)

### Bug Fixes

 - <csr-id-4c3fde2c8f650397012318ad509dc2afa12e8eea/> Fixing matching issues
   Addressing issues where matches would return on a partial match instead
   of a full match.  This causes issues for things like gitconfig files

## v0.3.0 (2026-06-14)

### New Features

 - <csr-id-16d0969d5eee43ce3cef8464253ea7d318f01e45/> Moving completions to feature
   Moving the completions to a feature toggle as they are not fully
   supported and still experimental.
 - <csr-id-05cf65240884246638f574e656cb8caa4c60fb93/> Cleaning up completions
   Doing some code cleanup for command line completions
 - <csr-id-4c4f742ba8e8e3b2717f215b64c75a13064e16aa/> Shell completion support
   Adding support for generating command line completions for different shells

## v0.2.2 (2026-06-13)

<csr-id-dc71afbcdfc0f9266f7a517154b5408a94714e91/>
<csr-id-30ee6f559d6240abb10f8d858bab4f07ebc1c565/>

### Chore

 - <csr-id-dc71afbcdfc0f9266f7a517154b5408a94714e91/> Updating dependencies
   Updating the dependencies.
 - <csr-id-30ee6f559d6240abb10f8d858bab4f07ebc1c565/> Updating dependencies
   Updating the dependencies.

## v0.2.1 (2026-06-12)

### Documentation

 - <csr-id-dfd63235e9392f093f0fb7ca1b51dfd9eb5d65d9/> Adding installation from crates IO
   This add additional instrunctions for installing and working with the
   package from crates IO

### Performance

 - <csr-id-68a8961313f0dd765a771cd8301cd649f5d0cabd/> Clone and Rc fixes
   This address places where clone is used or Rc was being used that added
   additional overhead and memory allocations that could be avoided
 - <csr-id-947a57a8f9b0a95992bd65c27c461da02a8ab6b0/> Updating to limiting cloning when not folding
   This updates to limit clone and additional allocations when a directory
   is not folded.
   
   Moving to include symbols in release for better debugging if a crash
   occurs.  This will increase the binary size but provides better
   diagnostics for release builds.

## v0.2.0 (2026-06-06)

### New Features

 - <csr-id-43af1330146879aa9709a2fc645fcc4d5ff4e3e9/> Moving windows to canonicalize paths.  Adding color support
   This moves the windows to canonicalize paths.  This will allow for long path support on windows.
   
   This adds color support and the ability to turn it off either via the
   command line or a configuration file.

## v0.1.0 (2026-06-05)

