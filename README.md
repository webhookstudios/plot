<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/io.github.webhookstudios.Plot.png" width="128" height="128" alt="Plot icon: a teal tile with an isometric sheet and three rising columns">
</p>

<h1 align="center">Plot</h1>

<p align="center">
  <b>Budgets, gradebooks, sales reports and anything in rows and columns. A fast spreadsheet built in Rust by Webhook Studios.</b>
</p>

<p align="center">
  <img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-1D665D?style=flat-square&logo=rust&logoColor=white">
  <img alt="Runs on macOS, Windows, Linux, BSD and the web" src="https://img.shields.io/badge/runs%20on-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux%20%C2%B7%20BSD%20%C2%B7%20Web-247268?style=flat-square">
  <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-1D665D?style=flat-square">
  <img alt="Agent-drivable over MCP" src="https://img.shields.io/badge/agents-MCP%20%C2%B7%20CLI-247268?style=flat-square">
</p>

<p align="center">
  <img src="docs/images/plot-sales.png" alt="Plot showing a quarterly sales dashboard: a styled table with banded rows and sparklines next to a column chart and a pie chart, with the format bar on top and the icon rail on the left" width="100%">
</p>

## The Sedge interface

Plot is part of the Sedge family of apps from Webhook Studios, with Quill (documents), Dais
(slides) and Weave (PDFs). It shares their look:

- **Format bar.** One row for the selection's font, size, style, colors, borders, alignment and
  number format.
- **Icon rail and side panels.** Format, Insert, Draw, Page, Formulas, Data, Review, View and
  Automate each open a panel of tiles, rows and switches; Table, Chart and Header & Footer join
  the rail while one is selected. The sheet keeps the whole window until you open one.
- **Twelve themes**, each light and dark, with a live preview as you hover them.
- **Assistant.** Ask about the open workbook, find mistakes, explain formulas or have changes
  made, with your own Claude, ChatGPT, Gemini or Kimi key, or a model on your own computer.
  Every change is shown first and is one undo step.
- **Setup and Help.** A short welcome on first run, and searchable guides on the rail.

<table>
<tr>
<td width="50%" valign="top"><img src="docs/images/plot-formulas.png" alt="The Formulas panel open beside the sheet, with function categories, names, formula checking and calculation options" width="100%"></td>
<td width="50%" valign="top"><img src="docs/images/plot-dark.png" alt="Plot in a dark theme with the Data panel open" width="100%"></td>
</tr>
</table>

## What Plot adds

Plot started from GridCraft's spreadsheet engine (its formulas, file formats and commands) and is its own app on top. What you see and touch is new:

- **A new interface.** The Sedge header, format bar and side panels replace the ribbon; every old ribbon tab lives on as a panel.
- **Assistant.** Ask about the open workbook, find mistakes, explain formulas or have changes made, with your own key or a model on your own computer. Every change is shown first and undoes in one step.
- **Readable reports.** Comments, workbook statistics, accessibility checks, error checking and formula evaluation laid out as rows, each with a button to go to the cell it names.
- **Start screen.** Recent workbooks, samples and quick actions, in the same look as the other Webhook Studios apps.
- **Setup and Help.** A short welcome on first run, and searchable guides on the rail.
- **Shared themes.** Twelve themes, light and dark; pick one in Plot and every Webhook Studios app that follows it changes too.
- **Its own icons, app icon and installers** for Windows, Mac and Linux.

## What it does

| Area | Highlights |
|---|---|
| **Files** | Opens and saves `.xlsx`; opens `.xls`, `.xlsb`, `.ods`; reads and writes CSV and TSV; exports PDF and web pages |
| **Formulas** | Hundreds of worksheet functions, dynamic arrays, `LET` and `LAMBDA`, structured table references, names, error checking and tracing, step-by-step evaluation |
| **Formatting** | Fonts, colors, borders, number formats, cell styles, conditional formatting (rules, data bars, color scales, icon sets), merged cells, wrap and rotation |
| **Tables and data** | Tables with banded rows and totals, sort and filter, slicers, PivotTables, remove duplicates, text to columns, Flash Fill, data validation, outline groups, what-if tools and a solver |
| **Charts and objects** | Column, bar, line, area, pie, scatter, statistical and hierarchy charts, sparklines, pictures, shapes, icons, text boxes, equations and form controls |
| **Pages** | Page layout view, margins, paper size, print areas and titles, page breaks, headers and footers |
| **Review** | Comments and notes, spelling, accessibility checks, sheet and workbook protection |
| **Automate** | Record and run macros, a command palette and an action journal |

## Quick start

```bash
cargo run --release -p plot                       # the desktop app
cargo run --release -p plot -- --sample sales     # open a sample workbook
cargo run --release -p plot-cli -- eval '=SUM(1,2,3)'
```

Plot keeps its settings in `~/.config/plot` on Linux, `~/Library/Application Support/Plot` on
macOS and `%APPDATA%\Plot` on Windows.

## For agents (CLI and MCP)

Every action is a command with a stable id, and the same command list drives the panels, the
keyboard, the command palette, `plot-cli`, a JSON control channel and an MCP server:

```bash
plot-cli mcp --automation-read-root ~/data --automation-write-root ~/out
cargo run --release -p plot -- --control 7979      # then: plot-cli send 7979 <method> '<json>'
```

See `docs/cli.md`, `docs/mcp.md` and `docs/control-protocol.md`.

## Architecture

One Rust workspace, in layers: values, number formats and the sandbox at the bottom; formulas and
functions; the workbook model, calculation and file formats; charts; the command engine; and on
top the egui interface (`crates/ui-egui`, with the Sedge shell in `src/sedge/`) and the apps. See
`docs/architecture.md`.

## License and credits

Plot is dual-licensed under the MIT License or the Apache License 2.0, at your option.

Plot is based on [GridCraft](https://github.com/storytold/gridcraft) by the ArtCraft Team and
the GridCraft contributors, also under MIT OR Apache-2.0; its engine, file formats and much more
come from that project. Plot is an independent app from Webhook Studios and is not made or
endorsed by the ArtCraft Team. See `NOTICE` and `ATTRIBUTION.md` for the full credits and the
bundled fonts.
