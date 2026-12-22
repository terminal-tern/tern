<p align="center">
  <img src="https://stencil.so/og/tern.jpg" alt="Tern: a neoterminal for the Electron-weary. A Tern window shows omp drawing a Mermaid diagram, a diff, typeset math and a web page.">
</p>

<p align="center">
  <strong>A Rust native workspace that will go anywhere you do.</strong>
</p>

<p align="center">
  Built by Stencil Labs, the team behind omp
</p>

A neoterminal for the Electron-weary. Tern is a multiplexing terminal on Stencil's own native UI stack — a retained DOM, a CSS engine, text shaping and a GPU renderer, all in Rust — with no web view or bundled Chromium behind the interface. Sessions outlive the window, follow you to every screen, and keep the apps you ⌘-Tab to beside your shell.

**7** platforms · **13** built-in blocks · **73** command lenses · **5** GPU backends · **4** SDKs · **43** languages.

## Install

[View all releases](../../releases)

| Platform | Download | Run |
|----------|----------|-----|
| **Windows x64** | [tern-Windows-x64.7z](../../releases) | Run installer → launch Tern |
| **macOS Apple Silicon** | [tern-macOS-arm64.dmg](../../releases) | Open DMG → drag to Applications |
| **Linux x64** | [tern-Linux-x64.run](../../releases) | `chmod +x` → run installer |

## Your shell, with the _workspace wired in_.

### 01 · Quit it. Reboot it. _You never lose work._

Panes run in a per-user session daemon, not in the window. Close the window, quit Tern or reboot, and every pane comes back in its directory over its saved screen and scrollback, with omp picking up mid-conversation. On macOS and Linux the daemon upgrades in place without ending a shell. `tern remote serve` does the same for a server, over QUIC.

### 02 · Desktop, phone, browser tab. _One session, exactly the same._

macOS, Windows and Linux windows, the iPhone, iPad and Android apps and a browser tab attach to the same session: type on one, the others follow. `tern remote setup user@host` installs Tern on a server over your own ssh, never with `sudo`. Connections run over QUIC, through Stencil's relay until a direct path answers, and hosts prove themselves with post-quantum keys.

### 03 · Diagrams, math, web pages. _Faster than a TUI draws text._

Mermaid, TeX math, diffs and live pages, without the web stack's baggage: programs describe their UI over the Tern Surface Protocol, locally or over ssh, and Tern lays it out, themes it and draws it natively. Outside Tern the same program prints plain text. With shell integration, 73 command lenses turn the output of `git`, `cargo`, `docker`, `kubectl`, `terraform plan` and the rest into tables, trees and badges, with the raw output one click away. Underneath is a kitty-compatible core: `TERM=xterm-kitty`, the kitty keyboard and graphics protocols, and tmux control mode.

### 04 · Open anything. _Never leave the terminal._

Markdown edits like a document, with Mermaid, math, callouts and wikilinks. Code opens in an editor with language servers, Vim mode and git changes in the gutter. Images, PDFs, 3D models, media and archives preview beside the shell, and the Files pane follows the focused block on local and remote hosts alike.

### 05 · Every app you ⌘-Tab to, _a block beside your shell._

A git client, a browser, Jupyter notebooks, a SQLite and data-file browser, a kanban board over your `TODO.md`, an infinite canvas, a task manager and screen sharing. Agent chats too: omp drawn natively, and Claude Code, Codex, Copilot, Antigravity or any ACP agent in Tern's own chat. Each block is native, a ⌘K away, and splits, tabs, floats and parks like any pane.

### 06 · If you can click it, _you can script it._

`tern split`, `tern run` and `tern capture` drive the daemon, and every window follows live. Luau plugins add blocks, lenses, commands, key binds, styles and themes in a sandboxed VM, and the SDK lets any program in a pane draw native UI from Rust, Python, Go or TypeScript.

### 07 · Terminal and UI benchmarks

In the terminal engine benchmark, with no window open, Tern had higher throughput than Ghostty on six of eight input streams and used less peak memory on all eight. Ghostty used less total CPU time on six.

![Terminal engine benchmark: Tern and Ghostty throughput, total CPU time, and peak memory across eight input streams](https://cdn.stencil.so/tern/benchmarks/terminal-engine-2026-12-20.png)

In the UI benchmark, StencilKit used the least CPU time per frame in all five workloads on both Linux and macOS, with vsync off.

![CPU time per frame for StencilKit, Electron, GPUI, and Rune across five workloads on Linux and macOS](https://cdn.stencil.so/tern/benchmarks/cpu-per-frame-2026-12-19.png)

### 08 · Five layouts, every omp theme. _Your prompt, drawn natively._

Rail, Float, Tiles, Studio or Dock: pick the layout that fits how you work. Tern wears your omp theme, imports Ghostty, Alacritty and terminalcolors.com schemes, and draws your powerlevel10k prompt as a native bar that never wraps on resize. The interface speaks 43 languages, switched without a restart.

Every feature, with a pointer to its code, is in FEATURES.md; release notes are in the changelog.

## License

Tern is released under the MIT License. The software, fonts, icons, grammars and ported code of others that Tern includes keep their own licenses, noted beside them. THIRD-PARTY-NOTICES.txt gathers all their notices and license texts, with the Rust crates Tern builds from and what the Windows and Android packages carry; every package ships it beside LICENSE. Maintain it when dependencies or notices change.
