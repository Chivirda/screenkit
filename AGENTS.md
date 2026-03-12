# Codex Agent Development Spec — ScreenKit

## Purpose
Build a cross-platform desktop application in Rust called **ScreenKit**.

The app should:
- take screenshots;
- edit screenshots with arrows and other annotations;
- record screen video with visible cursor;
- upload files to cloud storage via WebDAV.

Target platforms:
- Linux x64
- Windows x64

This document is the implementation guide for the coding agent.

---

## Product vision
ScreenKit is a lightweight desktop utility for:
- capturing the full screen, a window, or a selected region;
- opening the result in an editor immediately;
- annotating screenshots for bug reports, documentation, and communication;
- exporting or copying the result quickly;
- optionally uploading the result to a WebDAV server;
- later extending into screen recording.

Priority order:
1. screenshots;
2. annotation editor;
3. save/export/copy;
4. WebDAV upload;
5. video recording.

Do **not** try to build all advanced features at once.

---

## Scope by release

### MVP (first working version)
Implement:
- full-screen screenshot;
- region screenshot;
- optional window screenshot if practical;
- editor with:
  - arrow;
  - rectangle;
  - ellipse;
  - line;
  - text;
  - blur or pixelate;
  - step marker / numbered mark;
- save as PNG;
- save as JPEG;
- copy image to clipboard;
- upload file via WebDAV;
- simple settings persistence;
- undo/redo for editor actions.

### Later versions
Implement later:
- hotkeys;
- delayed capture;
- recent files;
- system tray;
- project format for reopening editable screenshots;
- video recording with visible cursor;
- click highlighting in video;
- audio capture if feasible.

---

## Technical direction

### Language and packaging
- Rust stable;
- cargo workspace;
- compile for Linux x64 and Windows x64.

### Recommended UI stack
Use:
- `egui` / `eframe` for desktop UI;
- `rfd` for native file dialogs.

Reason:
- good for Rust-first cross-platform desktop tools;
- easy iteration for internal tools;
- enough for canvas-based annotation editor.

### Recommended core crates
Preferred candidates:
- `image`
- `imageproc`
- `tiny-skia` if needed for higher-quality vector rasterization
- `serde`
- `serde_json`
- `toml`
- `uuid`
- `chrono`
- `thiserror`
- `anyhow`
- `tracing`
- `tracing-subscriber`
- `tokio`
- `reqwest`

### Capture backends
Prefer an abstraction layer.
Potential backend crates may be evaluated, but code must not depend on one capture crate everywhere in the app.

Important rule:
- isolate platform-specific capture and recording code behind traits.

### WebDAV
Implement WebDAV through an internal adapter.
Use `reqwest`-based HTTP methods if needed.
Support at minimum:
- auth;
- upload;
- create directory;
- basic connectivity test.

---

## Workspace structure
Use this layout:

```text
screenkit/
  Cargo.toml
  crates/
    app/              # GUI application
    core/             # domain models and business logic
    platform/         # OS-specific integrations
```

### Responsibilities

#### `crates/core`
Contains:
- domain models;
- editor logic;
- rendering logic;
- upload abstraction;
- storage abstraction;
- pure business logic;
- command system for undo/redo.

Must be as independent from GUI and OS APIs as possible.

#### `crates/platform`
Contains:
- screen capture implementation;
- window listing;
- video recording backend;
- clipboard integration;
- hotkey integration;
- OS-specific paths and utilities.

Split by platform internally:
- `platform::windows`
- `platform::linux`
- `platform::common`

#### `crates/app`
Contains:
- application entrypoint;
- `egui` UI;
- toolbars, panels, dialogs;
- application state wiring;
- async task coordination with services.

---

## Core architecture

## 1. Domain models
Create a `core::models` module.

### `CaptureTarget`
Represents what the user wants to capture.

```rust
pub enum CaptureTarget {
    FullScreen { display_id: String },
    Window { window_id: String },
    Region { x: u32, y: u32, width: u32, height: u32 },
}
```

### `ImageAsset`
Represents an image in memory.

Suggested fields:
- id
- width
- height
- RGBA pixel buffer
- created_at
- source metadata

### `VideoAsset`
Represents a recorded video file.

Suggested fields:
- id
- path
- duration_ms
- width
- height
- fps
- created_at

### `Annotation`
A single annotation item placed over an image.

Use enum variants such as:
- Arrow
- Rect
- Ellipse
- Line
- Text
- Blur
- StepMarker

Each annotation should have:
- unique id;
- geometry;
- style;
- z-order if needed.

### `Document`
Represents the editable screenshot project.

Fields:
- base image;
- annotation list;
- undo stack;
- redo stack.

---

## 2. Capture subsystem
Create `core::capture`.

### `ScreenCaptureBackend`
Trait used by higher-level services.

```rust
pub trait ScreenCaptureBackend {
    fn list_displays(&self) -> anyhow::Result<Vec<DisplayInfo>>;
    fn list_windows(&self) -> anyhow::Result<Vec<WindowInfo>>;
    fn capture(&self, target: &CaptureTarget) -> anyhow::Result<ImageAsset>;
}
```

### `CaptureService`
Wraps backend and orchestrates capture scenarios.

Responsibilities:
- list displays;
- list windows;
- capture full screen;
- capture region;
- capture with optional delay later.

Do not put OS-specific code into `core::capture`.

---

## 3. Editor subsystem
Create `core::editor`.

### `Tool`
```rust
pub enum Tool {
    Select,
    Arrow,
    Rect,
    Ellipse,
    Line,
    Text,
    Blur,
    StepMarker,
    Crop,
}
```

### `EditorState`
Holds transient state:
- active tool;
- selected annotation id;
- zoom;
- pan offset;
- current stroke color;
- thickness;
- text size;
- fill/stroke options.

### `EditorCommand`
Use command-based undo/redo.

Examples:
- add annotation;
- remove annotation;
- move annotation;
- resize annotation;
- edit text;
- reorder layer.

### `EditorService`
Responsibilities:
- apply command;
- undo;
- redo;
- build/export rendered image;
- selection and transform helpers.

Important rule:
keep editing logic testable without GUI.

---

## 4. Rendering subsystem
Create `core::render`.

### `Renderer`
Responsible for rasterizing a `Document` into an image buffer.

Responsibilities:
- draw annotations over base image;
- render arrowheads;
- draw rectangles/ellipses/lines;
- render text;
- apply blur/pixelate masks;
- export final bitmap.

Keep renderer independent from `egui` where practical.

UI preview rendering and final export rendering may differ internally, but exported output must be deterministic.

---

## 5. Storage subsystem
Create `core::storage`.

### `FileStorageService`
Responsibilities:
- save PNG;
- save JPEG;
- create temp files;
- manage output directories;
- maintain recent files metadata.

### `ProjectStorageService` (later)
Optional future feature:
- store project JSON with annotations;
- reopen editable projects.

---

## 6. Upload subsystem
Create `core::upload`.

### `DavClient`
A trait for cloud upload implementation.

```rust
pub trait DavClient {
    async fn ensure_dir(&self, path: &str) -> anyhow::Result<()>;
    async fn upload_file(&self, local: &std::path::Path, remote: &str) -> anyhow::Result<UploadedFile>;
    async fn delete_file(&self, remote: &str) -> anyhow::Result<()>;
    async fn list(&self, remote: &str) -> anyhow::Result<Vec<RemoteEntry>>;
}
```

### `WebDavConfig`
Suggested fields:
- base_url
- username
- password or secret wrapper
- remote_dir
- timeout
- optional TLS validation toggle if explicitly needed

### `UploadService`
Responsibilities:
- validate config;
- test server connectivity;
- ensure remote dir exists;
- upload screenshots or videos;
- surface useful errors to UI.

Important rules:
- do not log passwords;
- keep network errors user-readable;
- allow retries for transient failures.

---

## 7. Recording subsystem
Create `core::recording`.

This is not MVP. Build after screenshots and editor are stable.

### `ScreenRecorderBackend`
```rust
pub trait ScreenRecorderBackend {
    fn start(&mut self, options: RecordingOptions) -> anyhow::Result<()>;
    fn pause(&mut self) -> anyhow::Result<()>;
    fn resume(&mut self) -> anyhow::Result<()>;
    fn stop(&mut self) -> anyhow::Result<VideoAsset>;
}
```

### `RecordingOptions`
Suggested fields:
- target
- fps
- show_cursor
- output_path
- optional codec/container options

### `RecordingSession`
Represents active recording state.

Important platform note:
- Linux recording support should be treated as best-effort;
- Wayland may require portal/PipeWire integration and interactive permission flow;
- Windows recording is typically more predictable.

Do not block MVP on perfect video capture parity between Windows and Linux.

---

## Platform layer design
Create implementations in `crates/platform`.

### `platform::windows`
Implement:
- screen capture backend;
- window enumeration;
- clipboard support;
- later video recording support;
- hotkeys later.

### `platform::linux`
Implement:
- screen capture backend;
- window enumeration where feasible;
- clipboard support;
- later recording support;
- prepare for X11/Wayland differences.

### `platform::common`
Implement:
- shared helpers;
- config paths;
- conversions;
- common error wrapping.

Rule:
all OS-specific branching must stay in `platform` or in a very thin composition layer.

---

## UI design
Create `app::ui` modules.

### `MainWindow`
Contains:
- main menu or top bar;
- capture controls;
- editor canvas;
- properties panel;
- status area;
- upload controls.

### `CaptureToolbar`
Actions:
- capture full screen;
- capture region;
- capture window if implemented;
- delayed capture later;
- start recording later.

### `EditorCanvas`
Responsibilities:
- render current image preview;
- receive mouse interaction;
- place new annotations;
- select/move/resize annotations;
- zoom and pan.

### `PropertiesPanel`
Allows changing:
- color;
- thickness;
- fill;
- font size;
- blur strength or pixel size;
- numbering style.

### `UploadPanel`
Fields:
- WebDAV URL;
- username;
- password;
- remote directory;
- test connection;
- upload action.

### `StatusBar`
Show:
- current file name;
- image dimensions;
- upload state;
- last error;
- save path.

---

## Functional requirements

### Screenshot capture
Must support:
- full screen;
- selected region;
- preferably active window or chosen window later.

### Annotation tools
Must support at least:
- arrow;
- rectangle;
- ellipse;
- line;
- text;
- blur or pixelate;
- step marker.

### Export
Must support:
- PNG export;
- JPEG export;
- copy image to clipboard.

### Upload
Must support:
- upload to WebDAV;
- directory creation if missing;
- basic auth flow;
- understandable error messages.

### Persistence
Must support:
- saving app settings between launches.

### Undo/redo
Must support:
- undo last editing command;
- redo undone command.

---

## Non-functional requirements
- modular architecture;
- minimal coupling between UI and core;
- testable business logic;
- no secrets in logs;
- reasonable startup time;
- recover gracefully from network and file errors;
- keep platform-specific logic isolated.

---

## Suggested implementation phases

## Phase 0 — foundation
Deliver:
- cargo workspace;
- crates `app`, `core`, `platform`;
- app window opens;
- logging configured;
- config loading/saving works;
- shared error types in place.

Definition of done:
- application launches on Linux and Windows;
- settings file persists simple values.

## Phase 1 — full-screen capture
Deliver:
- list displays if needed;
- capture current display or first display;
- show screenshot preview in UI;
- save PNG.

Definition of done:
- user can click one button and save a screenshot.

## Phase 2 — region capture
Deliver:
- region selection UX;
- selected-region screenshot;
- load screenshot into editor.

Definition of done:
- user can capture only part of screen reliably.

## Phase 3 — editor core
Deliver:
- annotation data model;
- canvas interaction;
- add/select/move annotations;
- arrow, rectangle, ellipse, line, text;
- export rendered result.

Definition of done:
- screenshot can be annotated and exported.

## Phase 4 — privacy tools and polish
Deliver:
- blur or pixelate tool;
- step markers;
- undo/redo;
- JPEG export;
- clipboard copy.

Definition of done:
- practical screenshot workflow for documentation/reporting.

## Phase 5 — WebDAV upload
Deliver:
- settings form;
- test connection;
- upload screenshot;
- show resulting remote path or response info.

Definition of done:
- user can export and upload from app.

## Phase 6 — UX improvements
Deliver later:
- delayed capture;
- recent files;
- better tool presets;
- hotkeys;
- tray integration.

## Phase 7 — video recording
Deliver later:
- start/stop recording;
- visible cursor in output;
- selectable FPS;
- export video file;
- optional upload through same pipeline.

Definition of done:
- basic screen recording works on supported environments.

---

## Coding rules for the agent
- Prefer small modules with clear responsibility.
- Prefer traits for platform integrations.
- Avoid putting OS-specific code into `core`.
- Avoid putting business logic into UI event handlers.
- Keep first implementation simple; do not over-engineer.
- Add comments only where they clarify intent or platform constraints.
- Use `Result`-based error handling, not panics for expected runtime failures.
- Use `tracing` for diagnostics.
- Preserve cross-platform buildability.
- For Linux support, account for differences between X11 and Wayland where relevant.

---

## What not to do in the first iteration
Do not spend early time on:
- perfect video recording pipeline;
- audio capture;
- advanced multi-layer editing;
- plugin systems;
- cloud provider abstractions beyond WebDAV;
- heavy custom rendering engine unless necessary.

The first goal is a reliable screenshot + annotation + upload tool.

---

## Stretch ideas for future versions
Possible future additions:
- OCR on screenshot;
- shareable public link generation after upload;
- auto-copy uploaded URL to clipboard;
- animated GIF capture;
- workspace/project format;
- command palette;
- configurable output naming templates;
- automatic redaction presets;
- click highlight effect for recordings;
- basic image crop/resize tools.

---

## Final priority statement
The implementation priority is:
1. get a working desktop app skeleton;
2. make screenshot capture reliable;
3. make annotation editor useful;
4. make export and clipboard reliable;
5. add WebDAV upload;
6. only then implement video recording.

The codebase should stay clean enough that video recording can be added later without rewriting the screenshot/editor architecture.
