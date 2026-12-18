# Turtle

<img src="web/icons/pwa-192.png" width="88" height="88" alt="Turtle" align="right" />

[![License](https://img.shields.io/badge/license-MIT-5eead4?style=flat-square)](LICENSE)[![Tauri](https://img.shields.io/badge/Tauri-2-24c8db?style=flat-square&logo=tauri&logoColor=white)](https://tauri.app)[![Vue](https://img.shields.io/badge/Vue-3-42b883?style=flat-square&logo=vuedotjs&logoColor=white)](https://vuejs.org)[![Rust](https://img.shields.io/badge/Rust-2024-dea584?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org)

[中文](README.md) | **English**

Site: [turtle.guohv.com](https://turtle.guohv.com/) — a single placeholder page for now; the real site waits until the desktop build takes shape.

Capture, annotate, read text, and file it away — all inside one local program.

Hit a hotkey, frame an area, and whatever you draw on it stays an object, not pixels: arrows and boxes can be moved, recolored, or deleted later. Text inside the frame is recognized and translated in place. Everything you shoot has a place to live and can be reached from the command line or your editor. Screenshots and their text never leave the machine — the network exists only so the author knows how many people are using it, and so people who choose to sign in can pick up where they left off on another machine.

## What it does

- **Capture**: full screen, window, region, scrolling page; global hotkeys and mouse gestures; live magnifier and pixel coordinates while you drag.
- **Annotate**: rectangle, ellipse, arrow, line, counter, highlight, mosaic, text, step markers. Every element is separately selectable — recolor, re-width, reorder, move, undo and redo; save the project and reopen it later.
- **Recognize and translate**: local OCR through the system engine or a bundled small model, with the image staying on the machine. Better output is available by pointing the app at your own model endpoint with your own key — direct, no middleman. Source and translation sit side by side, and a glossary pins down fixed terminology.
- **Archive**: a local library grouped by project, with tags, search, and batch export; files land in a folder you choose.
- **Interfaces outward**: command line, browser extension, plugins, and an MCP endpoint, so screenshots fit into scripts and editors.

## What it doesn't do

- No image creation: background removal, redrawing, outpainting, and object erasing are out of scope.
- No upload or sharing: no image host, no short links, no custom uploaders, no team collaboration.
- No silent reporting: no behavioral tracking; the counter is visible, can be switched off, and can be deleted. Screenshots and text are never uploaded.

## Stack

Tauri 2 as the shell, Vue 3 with TypeScript for the interface, Rust for system work: capture and overlay, global hotkeys, local inference, update signature checks.

**Can all 181 features actually be built?** None of them is out of reach for this stack, but four are accepted with a fallback: editing text burned into an image, hooking into system search, formula-to-LaTeX, and exact HDR color. Two are limited by the platform: Wayland asks for confirmation on every screen recording, and the store build has large models downloaded on demand by the user. Three paid items are recognised up front — Apple Developer at 99 USD/year, Windows code signing for direct distribution, and the Microsoft Store at 19 USD once. Signing, notarization, and the store account are **not** being purchased yet: the build, signature check, and packaging paths are wired so a certificate and an account are the only things left to fill in when we go live. Details are in section 12 of `docs/技术选型.md`.

## Development setup

Three things, all required: Rust with the MSVC toolchain, Node 22 plus pnpm, and the Visual Studio Build Tools workload "Desktop development with C++" (including the Windows 10/11 SDK).

The Build Tools step is the one people skip, and skipping it never says "Visual Studio missing" — it says compiler not found. `tauri-build` runs a C++ compiler to stamp the icon and version info into the exe and looks for `cl.exe`; Rust itself looks for `link.exe` when linking. Both, plus the include and library paths the compiler needs, normally come from `vcvars64.bat` for a single shell, so a plain `pnpm desktop` will not find them.

The fix is to put the toolset directory, `INCLUDE` and `LIB` into the user environment. There is a script for it:

    pnpm check:msvc     # compare only, exits 1 when it drifts
    pnpm fix:msvc       # write the user environment back

The script reads the newest toolset and SDK from the registry and disk, so no version numbers are hardcoded. After a Build Tools update the toolset folder changes (for example `14.44.35207` to `14.5x`) and those values point at nothing again — same `failed to find tool "cl.exe"` symptom. Run `fix:msvc` and reopen the terminal. Already open windows keep the old environment.

Two more worth doing first.

**Move the build output.** It lands in `apps/desktop/src-tauri/target`, about 3–6 GB for this project. Set a user variable `CARGO_TARGET_DIR` to `F:\CodingMan\turtle\.cargo-target` and the system drive stays clean; the path is already in `.gitignore`.

**Do not build from Git Bash.** Git ships its own `link.exe` (the coreutils `link`), which takes precedence over the MSVC one and fails with `link: extra operand`. Use PowerShell or cmd; the integrated PowerShell terminal in VS Code is fine.

## Interface

There is no main window. At rest only a tray icon exists; a 40-pixel floating bar appears on the hotkey and disappears once you are done. Library, settings, and model center open as narrow panels growing out of the bar or the tray.

The bar has three postures: dot (idle, a light on the screen edge), horizontal (default, floats beside the selection), and side (rotates 90° when the selection touches an edge). Nothing was cut — the full feature set lives in the bar's right-click menu and the `Ctrl+K` command palette.

Static mockups for fourteen scenarios are in `design/界面参考.html`: one file, no external dependencies, open it in a browser.

## Feature reference

181 features, grouped. Each row carries three things: what it is, how you would use it, and which release it lands in. IDs match `docs/功能清单.md`; change a verdict there. `P1`–`P6` map to v0.1 through v1.0, and `1.x` means after 1.0.

### Capture

| ID | Feature | What it means | Version |
| --- | --- | --- | --- |
| F-001 | Full screen | Hit the hotkey and grab the whole display, taskbar included | P1 |
| F-002 | Active window | Grab the frontmost window, shadow trimmed, edges kept | P1 |
| F-003 | Single monitor | Pick one display in a multi-monitor setup, no stitching | P1 |
| F-004 | Rectangular region | Drag a box, everything outside dims — the everyday one | P1 |
| F-005 | Freehand region | Hold the mouse and draw a closed shape | P1 |
| F-006 | Polygon / polyline region | Click a few points for irregular controls | P3 |
| F-007 | Ellipse / circle region | Round selections for avatars and round buttons | P3 |
| F-008 | Fixed-size region | Set width and height first, every shot the same size | P3 |
| F-009 | Multi-window / multi-region | Click several windows or areas, merge into one image | P3 |
| F-010 | Window and element detection | Hover to highlight a window or a single control, Tab to change level | P1 |
| F-011 | Menus and submenus | Capture an open menu together with its submenus | P3 |
| F-012 | Delayed capture | Wait N seconds, for interfaces that only appear on hover | P1 |
| F-013 | Timed interval shots | Shoot the same area at a fixed interval for a process record | P3 |
| F-014 | Repeat last region | Jump back to the previous frame, same size and position | P1 |
| F-015 | History recall | Reopen the last shot with its annotations still editable | P1 |
| F-016 | Full web page | Grab an entire page without installing an extension | P5 |
| F-017 | Scrolling capture | Auto-scroll and stitch, vertically and horizontally | P3 |
| F-018 | Cursor in frame | A switch for whether the pointer is drawn | P1 |
| F-019 | Freeze then capture | Freeze the screen, frame at leisure — works on video | P1 |
| F-020 | Mixed DPI / HDR | Screens with different scaling and gamut join without seams or shifts | P1 |
| F-021 | GPU-accelerated capture | Frame grabbing through the GPU, 4K holds its frame rate | P1 |
| F-022 | Clipboard in | Turn whatever is on the clipboard into a shot, text, or a color | P1 |
| F-023 | Hide desktop icons | Clear the desktop for the shot, put it back after | P3 |
| F-024 | Scanner input | Not supported | — |
| F-025 | Camera input | Not supported | — |
| F-026 | Protected windows | Banking and DRM windows can't be captured; documented instead of faked | — |

### Selection aids

| ID | Feature | What it means | Version |
| --- | --- | --- | --- |
| F-027 | Magnifier, coordinates, color | A loupe follows the cursor with live XY and color values | P1 |
| F-028 | Pixel nudging | Arrow keys move 1px, Shift shrinks, Ctrl expands | P1 |
| F-029 | Width and height input | Type exact numbers, lock 16:9 or 4:3 | P2 |
| F-030 | Guides, rule of thirds, grid | Alignment aids you can toggle | P3 |
| F-031 | Crosshair | Full-screen crosshair for pixel-accurate positioning | P2 |
| F-032 | Rounded corners, border, shadow | Turn a shot into a card with radius and drop shadow | P3 |
| F-033 | Transparent window corners | Cut along the real outline so corners don't turn white | P3 |
| F-034 | Backdrop and ratio presets | Add a solid or gradient background, one click to 16:9 or 1080×1350 | P5 |
| F-035 | On-screen ruler | Measure any two points in px, cm, or inches | P3 |
| F-036 | Protractor | Measure angles when drawing diagrams | P3 |
| F-037 | Whiteboard / screen pen | Draw straight on the desktop for teaching and demos | P3 |
| F-038 | Color picker | Eyedropper with RGB, HEX, HSL, and HTML output | P3 |
| F-039 | Palettes and color history | Save recurring colors, export ASE, JSON, or CSS | P3 |
| F-040 | Alignment hints | Snap hints when you approach another window's edge | P6 |

### Annotation and editing

| ID | Feature | What it means | Version |
| --- | --- | --- | --- |
| F-041 | Rectangle | Outline, filled, rounded, or square | P1 |
| F-042 | Ellipse and lines | Ellipse, line, polyline, L-shape, brackets | P1 |
| F-043 | Arrow | Several styles, draggable tip, snaps to elements | P1 |
| F-044 | Pen, marker, highlighter | Freehand strokes and translucent highlighting | P1 |
| F-045 | Text | Font, size, color, background, outline, shadow | P1 |
| F-046 | Text on a curve | Lay text along a path | P6 |
| F-047 | Auto-incrementing counter | 1, 2, 3 by itself, with a custom start and style | P1 |
| F-048 | Speech bubble | A bubble wrapping text and pointing at something | P3 |
| F-049 | Stickers and emoji | Drop small icons straight onto the image | P3 |
| F-050 | Watermark | Text or image tiled across the shot at low opacity | P3 |
| F-051 | Mosaic and pixelation | The everyday way to redact | P1 |
| F-052 | Gaussian blur | Softer than mosaic, good for text | P1 |
| F-053 | Spotlight | Light the selection, dim the rest, useful for emphasis | P2 |
| F-054 | Zoom object | Magnify a detail and embed it into the image | P3 |
| F-055 | Smart erase | Wipe a small object and let the background fill in | P6 |
| F-056 | Smart mosaic | Find similar content and cover it in one pass | P6 |
| F-057 | Auto redaction | Detect emails, card numbers, IPs, keys, and cover them at once | P5 |
| F-058 | Edit text in the image | Change the words while keeping the original size and color | P6 |
| F-059 | Crop, pad, rotate, flip | Basic transforms, reversible without loss | P1 |
| F-060 | Brightness, contrast, saturation, sharpen | Simple adjustments, no professional curves | P3 |
| F-061 | Torn edges, fades, textures | Decorative borders | P6 |
| F-062 | Caption bar | A strip of explanatory text under the image | P5 |
| F-063 | Combine, split, collage, compare | Merge images, cut by height, grid collage, side-by-side | P5 |
| F-064 | Multi-tab editing | Several images open at once with tab switching | P6 |
| F-065 | Align, layer, lock, group | Layout operations across multiple objects | P3 |
| F-066 | Editable objects and project file | Everything is an object; save as `.sntl` and keep editing later | P4 |
| F-067 | Undo and redo | Unlimited steps, still there when the project reopens | P1 |
| F-068 | Style presets and brand themes | One palette and stroke set applied across the image | P5 |

### Pinned images

| ID | Feature | What it means | Version |
| --- | --- | --- | --- |
| F-069 | Many pins, tidy them | Pin a lot of images to the screen, collapse into thumbnails | P1 |
| F-070 | Scale, rotate, opacity | Drag corners to scale, drag to rotate, fade as needed | P1 |
| F-071 | Click-through | Clicks pass through the pin to the window underneath | P1 |
| F-072 | Annotate on the pin | Keep drawing on a pinned image | P1 |
| F-073 | Select text on a pin | Select and copy text straight from the pin | P3 |
| F-074 | More pin sources | Pin text, HTML, color values, files, or GIFs | P3 |
| F-075 | Window pin | The pin refreshes with the window it came from | P6 |
| F-076 | Restore after closing | A closed pin can be brought back from history | P3 |
| F-077 | Snap, lock, stack | Snap to edges, lock position, reorder stacking | P3 |
| F-078 | Export a pin | Save to a file or copy its path | P3 |

### Recognition and text

| ID | Feature | What it means | Version |
| --- | --- | --- | --- |
| F-079 | Text grab | Frame an area without entering the editor and get the text | P2 |
| F-080 | OCR on a shot | Multi-language recognition running locally | P2 |
| F-081 | Paragraph preservation | Keep line breaks and paragraphs instead of merging lines | P2 |
| F-082 | OCR cleanup | Rejoin broken lines, strip headers, footers, and line numbers | P2 |
| F-083 | OCR full-text index | Search text inside past screenshots from the library | P4 |
| F-084 | Batch OCR and rename | Recognize a whole folder and rename by content | P3 |
| F-085 | QR codes and barcodes | Decode content, open links in one click | P3 |
| F-086 | Highlight on the original | Mark the source region a recognized line came from | P6 |
| F-087 | Table to CSV | Read table structure and export an editable table | 1.x |
| F-088 | Formula to LaTeX | Turn a formula shot into code, as an assist | 1.x |
| F-089 | Document to Word / PDF | Whole-page layout as close as it gets | 1.x |
| F-090 | Switchable OCR engine | System OCR, PaddleOCR, or a cloud engine | P2 |

### Translation

| ID | Feature | What it means | Version |
| --- | --- | --- | --- |
| F-091 | Translate a shot | Frame and translate, local model by default | P2 |
| F-092 | Hotkey translate | No editor, one press and the translation is there | P2 |
| F-093 | Side-by-side view | One source line against one translated line, never drifting | P2 |
| F-094 | Glossary | Pin fixed translations so proper nouns stay put | P4 |
| F-095 | Engine choice | Local small model, or a cloud model with your own key | P2 |
| F-096 | Translate a selected word | Select a word on a pin and translate it | P4 |
| F-097 | Whole page or document | Translate a long text, not just the visible area | 1.x |
| F-098 | Bilingual export | Side-by-side Markdown or PDF | P5 |
| F-099 | Glossary import and export | TMX and CSV, reusable across projects | P4 |

### AI

| ID | Feature | What it means | Version |
| --- | --- | --- | --- |
| F-100 | Explain a shot, then ask more | Frame something and ask what it is, follow up as needed | P4 |
| F-101 | Chart reading | Read curves and tables in the image, describe the trend | P4 |
| F-102 | Code explanation | Read a code shot and explain the logic | P4 |
| F-103 | Image to Markdown | Turn the layout in an image into Markdown text | P5 |
| F-104 | Local semantic search | Find a shot by meaning instead of file name | P4 |
| F-105 | Conversation history | Q&A stored locally and reviewable | P4 |
| F-106 | Multi-model voting | Several models answer, the best one wins | P6 |
| F-107 | Auto naming and tagging | Name and tag by content | P6 |
| F-108 | Shot to note | Turn what's in the image into todos or notes | P6 |
| F-109 | Step guide | Record where you clicked and generate a step-by-step figure | P6 |
| F-110 | In-image text replacement | Not doing it — it means redrawing the whole image | — |
| F-111 | Cutout, redraw, outpaint, erase | Not doing it — that's photo editing | — |

### Screen recording

| ID | Feature | What it means | Version |
| --- | --- | --- | --- |
| F-112 | Region, full screen, window | Save MP4, no watermark | P4 |
| F-113 | GIF and WebP | An animated file straight out of the recording | P4 |
| F-114 | System audio and microphone | Two tracks, each switchable | P4 |
| F-115 | Countdown, pause, resume | Three-second countdown, pause whenever | P4 |
| F-116 | Trim after recording | Cut the head and tail, drop the wrong few seconds | P4 |
| F-117 | Convert and compress | Shrink a large video or turn it into a GIF | P4 |
| F-118 | Click highlight and keystrokes | Not doing it | — |
| F-119 | Camera picture-in-picture | Not doing it | — |
| F-120 | Hide desktop icons while recording | Not doing it | — |
| F-121 | Captions, stickers, speed | Not doing it | — |
| F-122 | Multi-track timeline and transitions | Not doing it — that's a video editor | — |
| F-123 | Live blur while recording | Not doing it | — |
| F-124 | Live streaming | Not doing it | — |

### Organization

| ID | Feature | What it means | Version |
| --- | --- | --- | --- |
| F-125 | Auto filing and timeline | Shots file themselves, grouped by day | P1 |
| F-126 | Tags, favorites, filters | Tag, star, and filter the library | P3 |
| F-127 | Keyword search | File name and OCR text searched together | P2 |
| F-128 | Batch rename, export, convert, compress | Select a batch, run it once | P3 |
| F-129 | Naming templates | Date, process name, and counter in any order | P2 |
| F-130 | Saving policy | Auto-save switch, retention days, one-click clear | P3 |
| F-131 | Recycle bin | Deleted shots can still be recovered | P3 |
| F-132 | Open containing folder | Jump straight to Explorer | P1 |
| F-133 | Hook into system search | Let Windows indexing or Spotlight find the shots | P6 |
| F-134 | Multi-page PDF and album export | A batch of images into one PDF | P5 |
| F-135 | Metadata and hashes | Check dimensions and size, verify file integrity | P6 |
| F-136 | Library backup and migration | Pack it up, move it, lose nothing | P5 |
| F-137 | Metadata stripping | Drop EXIF and GPS so a shared image gives no location away | P1 |

### Output

| ID | Feature | What it means | Version |
| --- | --- | --- | --- |
| F-138 | Copy image, file, or path | Three ways to copy, paste anywhere | P1 |
| F-139 | Many formats | PNG, JPG, WebP, BMP, TIFF, ICO, PDF | P1 |
| F-140 | Quality, DPI, size | Set parameters before saving | P2 |
| F-141 | Print | Can skip the print dialog | P3 |
| F-142 | Print layout | Several images on one A4 page | P6 |
| F-143 | Send to mail, Word, PPT, OneNote | Drop straight into Office | P6 |
| F-144 | Drag to another app | Drag the image into a chat window or an editor | P2 |
| F-145 | Corner quick bar | A small strip after capture: copy, save, annotate | P2 |
| F-146 | Markdown or HTML links | Generate a link pointing at the local file | P3 |
| F-147 | Upload to image hosts | Not doing it | — |
| F-148 | Custom uploaders | Not doing it | — |
| F-149 | Short links and QR sharing | Not doing it | — |
| F-150 | Share to Slack, Teams, Drive | Not doing it | — |

### Automation and integration

| ID | Feature | What it means | Version |
| --- | --- | --- | --- |
| F-151 | Action chains | Save, annotate, copy, file — chained and run automatically | P5 |
| F-152 | Workflow presets | Bind a parameter set to each hotkey, switch by context | P5 |
| F-153 | Run a script after capture | Call your own command, feed CI or an internal system | P5 |
| F-154 | Watched folder | Drop a file into a folder and it gets processed | P6 |
| F-155 | Explorer context menu | Right-click an image and open it in Turtle | P3 |
| F-156 | Taskbar jump list | Right-click the taskbar icon to see recent shots | P3 |
| F-157 | Command line and URI | Call from scripts, or wake it from a web link | P5 |
| F-158 | Browser extension | Page region, full page, right-click translate | P6 |
| F-159 | Plugins and an index | Third-party extension points, one site page listing them | P6 |
| F-160 | MCP and local API | Let AI clients call capture and OCR | P6 |
| F-161 | Paste into editors | Paste in VS Code and the file is saved and inserted | P6 |

### System and experience

| ID | Feature | What it means | Version |
| --- | --- | --- | --- |
| F-162 | Tray, autostart, single instance | Lives in the tray, starts with the system, never opens twice | P1 |
| F-163 | Portable build | Unzip and run, no registry writes | P1 |
| F-164 | Fully remappable hotkeys | Single F1–F12 included, bind anything | P1 |
| F-165 | Hotkey conflict check | A taken combination is marked red on the spot | P1 |
| F-166 | Theme | Dark, light, follow the system | P1 |
| F-167 | Chinese and English | Equivalent copy in both, not machine translation | P1 |
| F-168 | High DPI and multiple screens | No blur or drift at 4K and 200% scaling | P1 |
| F-169 | Touch screens | Frame and annotate with a finger | P6 |
| F-170 | Config import and export | Move settings from one machine to another | P2 |
| F-171 | Update channels | Stable and beta, silent download, optional prompt | P2 |
| F-172 | Crash logs and diagnostics | One click packs the evidence and sends it | P2 |
| F-173 | Permission walkthrough | Step-by-step for macOS screen recording and accessibility | P5 |
| F-174 | Low-footprint mode | Lower frame rate while recording, unload AI when idle | P4 |
| F-175 | Command palette | `Ctrl+K` searches every command — the safety net for a minimal UI | P4 |
| F-176 | Heartbeat and optional account | Anonymous count of users; signing in only adds sync | P2 |
| F-177 | Enterprise policy control | Group policy can turn off AI and reporting, lock the save path | P6 |
| F-178 | Clipboard history | Recent images and text kept locally, switchable, clearable | P5 |
| F-179 | Always-on magnifier | A small standalone tool for checking pixels | P3 |
| F-180 | Local QR generation | Text or URL to code, no server involved | P3 |
| F-181 | Long image splitting | Cut one tall image by height or by platform | P3 |

## Repository layout

```
turtle/
├── apps/
│   ├── desktop/          # Tauri 2 desktop app
│   │   ├── src/          # Vue 3 + TypeScript interface
│   │   └── src-tauri/    # Rust capability layer
│   ├── web/              # marketing site (static)
│   └── extension/        # browser extension (MV3)
├── packages/
│   ├── ui/               # shared components and design tokens
│   ├── i18n/             # zh-CN / en-US language packs
│   └── shared/           # types, constants, helpers
├── crates/
│   ├── turtle-capture/   # screen capture
│   ├── turtle-overlay/   # overlay and pin windows
│   ├── turtle-hotkey/    # global hotkeys and mouse gestures
│   ├── turtle-ai/        # OCR / translation / inference
│   ├── turtle-encode/    # encoding and recording wrapper
│   └── turtle-update/    # updates and signature checks
├── design/               # static mockups (界面参考.html)
│   ├── assets/           # images used by the mockups, incl. support QR art
│   └── tools/            # generator scripts, e.g. the QR center swap
├── docs/                 # design documents
├── web/                  # current placeholder site
└── scripts/
```

## Design documents

Written before any code — direction first, implementation second.

| File | Contents |
| --- | --- |
| `docs/产品定位.md` | One-liner, audience, boundaries, form factor, distribution |
| `docs/竞品拆解.md` | Reverse-engineering Xiaowang's stack, its three AI paths, its gaps |
| `docs/技术选型.md` | Layered architecture, window model, local AI, updates and store channel, minimal edge, dependency list, feasibility review |
| `docs/界面规范.md` | Three postures of one bar, tokens, fourteen scenarios, bilingual type, icons |
| `docs/功能清单.md` | The 181-feature master list (ID, verdict, phase), group notes, exclusions and reasons |
| `docs/开发路线.md` | P0–P6 phases, the Rust learning track, risk list |
| `docs/官网规划.md` | Engineering-parameter tone, nine sections, deployment, budget |
| `docs/账号统计.md` | Anonymous heartbeat, optional sign-in, sync boundaries, privacy, cost |
| `docs/决策记录.md` | 38 settled decisions plus 5 items to be measured |
| `design/界面参考.html` | Static mockups for fourteen scenarios, switchable language and theme |

**Settled, in brief**: Tauri 2 (D-02); Chinese name 鳄龟截图, English Turtle, lowercase `turtle` for the command and domain, site at turtle.guohv.com (D-15, D-32); no main window, only the bar (D-16); Microsoft Store as the main channel, with the built-in updater disabled in the store build (D-17); recording ships but sits at P4 (D-18); an enterprise offline package exists (D-19); Rust notes are written as we go and become a volume in library (D-20); the only backend is a minimal edge layer, anonymous heartbeat on by default and switchable (D-01, D-22); accounts are optional and only add cross-device sync (D-23); upload and sharing are cut entirely (D-25); all three tiers get built and the scope is frozen (D-33); feasibility is accepted with fallback paths (D-34); there is exactly one source for features (D-35); signing, notarization, and the store account are postponed while the code supports them from day one (D-36).

## Project conventions

**Toolchain**

- Package manager: pnpm (workspace); do not mix in npm or yarn
- Frontend build: Vite; Rust: Cargo workspace
- Language: TypeScript `strict`, no bare `any`; Rust passes `clippy -D warnings`
- Formatting: Prettier for the front end, rustfmt for Rust, both run by lint-staged before commit
- Commit messages: Conventional Commits (`feat` / `fix` / `docs` / `refactor` / `chore` / `perf`)
- Branches: `main` protected, work on `feat/*`, releases tagged `v*`
- Versioning: semantic; the desktop app and the site count separately, no compatibility promise during 0.x

**Paths**

- Build output goes to each package's `dist/`
- User config: `%APPDATA%\Turtle\config.json` (macOS: `~/Library/Application Support/Turtle`)
- Models: `%LOCALAPPDATA%\Turtle\models`, separate from the program; the portable build points at its own folder
- Screenshot library: `%USERPROFILE%\Pictures\Turtle`, changeable in settings
- Frontend aliases: `@/` is the current package's `src`, `@ui/` is `packages/ui`

**Ports**

- Desktop dev: 5173
- Site dev: 5174

**Copy**

- Every visible string in the app, the site, and error messages goes through an i18n key; no hardcoded Chinese or English in components
- A new key ships with both `zh-CN` and `en-US`; a missing one, or stray Chinese in the source, fails `pnpm check:i18n`
- One set of language files only, and both the front end and Rust read the same JSON: `apps/desktop/src/locales/`

**Performance budget** (checked in CI, reported, then enforced)

- Installer: target ≤ 20 MB, hard cap 25 MB (excluding models downloaded on demand)
- Cold start to capture-ready: ≤ 500 ms
- Idle memory: ≤ 80 MB
- Capture to overlay: ≤ 120 ms

## Site placeholder

`web/index.html` is a standalone page, sharing no code with the desktop app; Cloudflare Worker assets serve it directly on `turtle.guohv.com`.

```powershell
npm install
npm run dev      # serves on 8787
npm run deploy   # publish
```

Everything is configured in `wrangler.jsonc`: Worker name `turtle`, assets directory `./web`, and a `routes` entry for `turtle.guohv.com` with `custom_domain` enabled. Changing the domain touches this one file; republish afterwards and the Worker creates the DNS record itself. A domain that lives in a different Cloudflare account will fail.

## Deployment

Pushing to `main` deploys. `.github/workflows/deploy.yml` has a single step, `npx --yes wrangler@4 deploy`, with no build step (the site page is hand-written; the build step arrives when the site becomes a build artifact). For a manual release run `npm run deploy`; the dashboard's Workers & Pages shows version history and rollback.

**Cloudflare side**

Create the token under the avatar → API credentials → API tokens → create custom token, with three permission groups:

| Permission | Scope | What breaks without it |
| --- | --- | --- |
| Workers Scripts → Edit | Account | Upload fails with 403 on the first step |
| Workers Routes → Edit | Zone `guohv.com` | `turtle.guohv.com` can't be bound |
| Account Settings → Read | Account | Runs without an account ID stall |

The value is shown once — copy it before leaving the page.

**GitHub side**

Repository → Settings → Secrets and variables → Actions → New repository secret, two entries:

- `CLOUDFLARE_API_TOKEN`: the token from the previous step
- `CLOUDFLARE_ACCOUNT_ID`: the account ID, visible in the dashboard sidebar or via `npx wrangler whoami`

Secrets are per repository, never shared across them. Installers will ship through Releases; the `v*` tag convention already exists, so tag before publishing and upload the installer together with `latest.json`.

That token can modify an existing Worker but cannot create one — the first run dies on `workers/scripts/turtle/assets-upload-session` with `No access to the specified resource`. So the first deploy of a new Worker happens locally: `npx wrangler login`, then `npm run deploy`. Once the script exists, Actions can take over.

**Store side (main Windows channel)**

1. Register a Microsoft Partner Center account as an individual, roughly 19 USD once
2. Create the app under Apps and games and claim the name `Turtle` early; renaming later means another review
3. Build with `tauri build --bundles msi`, convert to msix with the MSIX Packaging Tool and upload; the Store signs it, so no certificate of our own
4. The store build **disables the built-in updater**: check the package identity at startup, and if it's MSIX hide the update entry entirely, so nobody is told to update and then can't
5. Measure where the model cache lands — MSIX redirects `%LOCALAPPDATA%` into the package; always resolve through the API, never by string concatenation

## License

- Code under MIT; models and fonts follow their upstream licenses