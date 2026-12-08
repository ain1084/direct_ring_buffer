# Changelog

## [0.3.1] - 2026-12-09

### Fixed

- Prevented invalid slice callback counts from corrupting the ring buffer. `read_slices` and `write_slices` now panic if a callback returns more than the slice length, leaving the ring buffer unchanged. ([#4](https://github.com/ain1084/direct_ring_buffer/issues/4))
- Kept the read and write positions in sync with the buffered element count when a slice callback panics, including after a wraparound. A call that unwinds consumes or publishes no elements. ([#4](https://github.com/ain1084/direct_ring_buffer/issues/4))
- Dropped the overwritten element in `write_element` instead of leaking it when `T` implements `Drop`.

### Added

- Regression tests for oversized callback counts, panics after wraparound, zero-capacity operations, and dropping overwritten elements in `write_element`.
- A local Miri test script, `./scripts/test-miri.sh`, that installs nightly and the required components as needed.
- A `.markdownlint.yaml` configuration file for Markdown linting.

### Changed

- Documented how slice operations handle short and oversized callback counts, what happens on panic, and how a zero-capacity buffer behaves.

## [0.3.0] - 2026-12-04

### Fixed

- **Breaking change:** `Producer<T>` and `Consumer<T>` now implement `Send` only when `T: Send`. This prevents safe code from transferring values such as `Rc<T>` across threads through the buffer. These values remain usable when both halves stay on the same thread. ([#3](https://github.com/ain1084/direct_ring_buffer/issues/3))

### Added

- Regression tests for the `Send` bounds and for transferring `String` values between threads.
- A cross-thread `usize` transfer benchmark. The element read, write, and transfer benchmarks now report both elements and bytes per second.

### Changed

- Clarified the `Default`, `Copy`, and `Send` requirements in the README and showed the slice callbacks' offsets and contents when the buffer wraps around.
- Updated the CI checkout and cache actions. Cache keys now include `Cargo.toml` so dependency changes are reflected even when `Cargo.lock` is absent.
- Updated the `rand` and `criterion` development dependencies.

## [0.2.2] - 2025-10-17

### Added

- New unit test `test_empty_write`.
- Implemented `Drop` for safe memory deallocation.
- Expanded README examples:
  - Minimal slice-based example.
  - Wrap-around example.
  - Single-element example for intuitive understanding.

### Changed

- Internal buffer initialization now uses `Vec::resize_with`, ensuring proper element construction with `T::default()`.
- `Copy` trait bound relaxed — initialization safety now relies on `Default`.
- Improved Miri compatibility: the library now passes all Miri checks without undefined behavior (UB).
- Reorganized README structure (moved **Features** before **Overview**) for better readability.

### Fixed

- Corrected documentation indentation and formatting.
- Updated dependencies to the latest compatible versions.

### Improved

- Clarified trait requirements and `Drop` behavior in documentation.
- Refined Criterion benchmarks for `write_element` / `read_element`:
  - Fixed unrealistic timing caused by buffer reuse.
  - Benchmarks now reinitialize buffers per iteration for accurate throughput measurement.

## [0.2.1] - 2024-10-23

### Added

- Introduced .devcontainer for development in a containerized environment, enabling easier setup with VS Code and Docker.

### Improved

- Simplified the example in README.md to better demonstrate slice-based operations and wrap-around behavior.

## [0.2.0] - 2024-06-03

### Added

- Introduced `write_slices` method in `Producer` for writing elements using slices.
- Introduced `read_slices` method in `Consumer` for reading elements using slices.
- Deprecated the `write` method in `Producer` in favor of `write_slices`.
- Deprecated the `read` method in `Consumer` in favor of `read_slices`.

### Changed

- Updated documentation to reflect the new methods (`write_slices` and `read_slices`).
- Modified example code in the documentation to use `write_slices` and `read_slices` instead of the deprecated `write` and `read`.
- Example code now includes usage of `write_element` and `read_element`.

### Fixed

- Improved documentation and comments to provide clearer guidance and updated method names.
