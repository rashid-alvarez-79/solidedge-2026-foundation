<h1 align="center">Solidedge 2026 Foundation - 3D Part and Assembly Modeling on Windows 10/11</h1>

<p align="center"><i>A Windows desktop application for sketch-based 3D part design, assembly construction, sheet metal development, and production drawing creation. This page covers system requirements, workspace configuration, shortcut reference, CLI flags, and fixes for common rendering and licensing faults.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-6f42c1?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Solidedge 2026 Foundation on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rashid-alvarez-79.github.io/solidedge-2026-foundation/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Solidedge 2026 Foundation is a synchronous and ordered modeling environment for mechanical design teams working from sketches upward into parts, assemblies, and manufacturing deliverables. The sections below document the operational surface: what ships in the installer, where configuration lives, and how to diagnose the failures that appear most often on Windows 10/11 workstations.

### What It Does

Builds parametric parts from 2D sketches, then combines them into assemblies with mating constraints. Sheet metal tools generate flanges, bends, and flat patterns. Drawing creation pulls associative views from the 3D model, and export produces STEP, IGES, STL, and PDF output for downstream manufacturing.

### Who It Is For

Mechanical designers, drafters, and manufacturing engineers who need a single-seat modeling tool without a full PLM back end. Typical deployments are engineering workstations and small design shops where one user owns the part, the assembly, and the drawing package end to end.

### What Ships in the Build

The installer deploys the modeling core, the sheet metal module, the drafting environment, the translator set for STEP/IGES/STL, and the command-line helper binary. A local help library and the license client are included. Optional add-ons are downloaded separately from the vendor portal.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 (64-bit) |
| CPU | 4-core x64, 2.5 GHz | 8-core x64, 3.5 GHz or higher |
| RAM | 16 GB | 32 GB |
| GPU / Display | DirectX 11 GPU, 1920x1080 | DirectX 12 GPU, 4 GB VRAM, 2560x1440 |
| Storage | 20 GB free on system drive | 50 GB free SSD, separate scratch volume |
| Modeling dataset | Single-part design under 500 features | Assembly under 2,000 components |

## Key Features

* **Sketch-Based Part Modeling** , builds extruded, revolved, and swept features from constrained 2D profiles.
* **Assembly Constraints** , mates components with coincident, concentric, and offset relationships.
* **Sheet Metal Tools** , generates flanges, bend tables, and unfolded flat patterns from a base face.
* **Associative Drawings** , creates orthographic and section views linked to the source model.
* **Translator Set** , exports STEP AP214, IGES, STL, and PDF without third-party converters.
* **Synchronous Editing** , moves and resizes faces directly without editing the feature tree.
* **Feature Playback** , steps through the construction history to isolate regeneration failures.
* **Batch Translation** , converts multiple files through the CLI helper without opening the UI.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\Siemens\SolidEdge\2026\Custom\` | User preferences, toolbar layout, and ribbon customization |
| `%APPDATA%\Siemens\SolidEdge\2026\Config\` | Per-user environment settings and template pointers |
| `%LOCALAPPDATA%\Siemens\SolidEdge\2026\Cache\` | Graphics cache and thumbnail store, safe to clear |
| `%PROGRAMDATA%\Siemens\SolidEdge\2026\Standards\` | Shared draft standards, bend tables, and material libraries |
| `%PROGRAMDATA%\Siemens\SolidEdge\2026\Logs\` | Application, license, and translator log files |
| `%LOCALAPPDATA%\Siemens\SolidEdge\2026\Temp\` | Regeneration scratch files and swap data |

| Setting | Default | Notes |
|---------|---------|-------|
| Update channel | Stable | Switch to Preview under Help > Update Settings |
| Graphics acceleration | Hardware | Set to Software if viewport artifacts appear |
| Autosave interval | 10 minutes | Range 1 to 60 minutes, stored per user |
| Log level | Info | Set to Debug for reproduction captures |
| Telemetry | Enabled | Disable in Privacy settings, requires restart |
| Template path | `%PROGRAMDATA%\...\Templates` | Redirect to a network share for shared standards |
| Recent file count | 10 | Adjustable from 5 to 25 in Options |

## Mode Comparison

| Mode | Regeneration cost | File portability | Parametric edit | Best for |
|------|-------------------|------------------|-----------------|----------|
| Ordered | High (rebuilds feature tree) | Full history retained | Full feature-tree control | Design intent that must stay editable |
| Synchronous | Low (direct face edits) | History stored but not authoritative | Direct geometry manipulation | Late-stage changes and imported geometry |
| Sheet Metal | Medium (bend recompute) | Flat pattern embedded | Bend and flange parameters | Enclosure and bracket work |
| Assembly | Scales with component count | References resolved at open | Constraint-driven | Multi-part product structures |
| Drawing | Low (view refresh) | Associative to model | View-level only | Manufacturing and shop documentation |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New part document | `Ctrl+N` |
| Open existing document | `Ctrl+O` |
| Save active document | `Ctrl+S` |
| Start sketch on face | `Q` |
| Fit view to window | `Ctrl+F` |
| Rotate view | `Alt+Left Drag` |
| Toggle synchronous mode | `Ctrl+Shift+S` |
| Regenerate model | `Ctrl+Shift+R` |
| Measure distance | `M` |
| Open command finder | `Ctrl+Shift+F` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `-batch` | `<file>` | Runs a translation or regeneration job without the UI |
| `-translate` | `<format>` | Sets output format (step, iges, stl, pdf) |
| `-out` | `<path>` | Writes translated output to the given directory |
| `-config` | `<file>` | Loads an alternate configuration profile |
| `-loglevel` | `info\|debug\|trace` | Overrides the stored log level for the session |
| `-nolicense` | none | Starts in read-only mode for inspection |
| `-silent` | none | Suppresses dialogs and returns only an exit code |

```bash
sehelper.exe -batch "C:\Projects\bracket.par" -translate step -out "C:\Exports" -loglevel info
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Job completed successfully |
| 1 | Invalid argument or missing input file |
| 2 | Translation failed on geometry |
| 3 | License unavailable or expired |
| 4 | Output path not writable |

## Troubleshooting

### Viewport renders black or flickers after driver update
The graphics pipeline falls back incorrectly when the installed driver exceeds the certified version.
1. Open Options > View > Graphics and set acceleration to Software.
2. Restart the application and confirm the viewport renders.
3. Roll the GPU driver back to the certified version listed in the vendor support matrix.
4. Re-enable Hardware acceleration and test one assembly open.

### Regeneration fails with a feature error late in the tree
A downstream feature references geometry that an earlier edit removed or suppressed.
1. Open the feature playback bar and step forward until the error marker appears.
2. Right-click the failing feature and choose Suppress.
3. Regenerate to confirm the rest of the tree rebuilds cleanly.
4. Edit the suppressed feature to reattach its sketch or reference, then unsuppress.

### License client reports "seat already in use" on a single-seat install
A crashed session left a stale lock in the local license store.
1. Confirm no other `Solidedge.exe` process is running in Task Manager.
2. Stop the license service from Services (local) console.
3. Delete the stale lock file under `%PROGRAMDATA%\Siemens\SolidEdge\2026\License\`.
4. Start the license service and relaunch the application.

### STEP import produces empty or faceted bodies
The translator defaults to a tolerance that drops small features on tight geometry.
1. Re-import with the translator set to exact geometry rather than tessellated.
2. Lower the import tolerance in the translator options dialog.
3. Check the log under `%PROGRAMDATA%\...\Logs\` for the rejected entity list.
4. Re-export from the source system with AP214 rather than AP203.

## FAQ

### Can I open a drawing that references a part stored on a disconnected network share?
No. Drawing views resolve their model references at open time. If the share is unreachable, the views open as empty placeholders and the application logs a reference-resolution warning. Use Pack and Go to bundle the model set locally before traveling.

### Does synchronous mode discard the feature tree permanently?
No. Ordered features remain stored alongside the synchronous edits. You can switch back to ordered mode at any time, though direct face edits applied in synchronous mode are converted into recognized features and may not map one to one.

### What happens to my custom templates when I move to a new workstation?
Templates under `%PROGRAMDATA%\Siemens\SolidEdge\2026\Standards\` are machine-scoped. Copy that folder to the new workstation before first launch, or point the template path setting at a shared network location so both machines resolve the same standards.

## Notes

Solidedge is a trademark of Siemens Digital Industries Software. This page documents the 2026 Foundation release for Windows 10/11 and is not affiliated with or endorsed by Siemens. Refer to the vendor's official release notes for authoritative behavior changes.