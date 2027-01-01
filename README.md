# LBF Hub

**Find, launch and set up LBF tools** — part of [LBF Tools](https://github.com/LBF-Tools). Optional: no tool needs it.

[فارسی](README.fa.md)

- Finds installed LBF tools: next to the Hub, in sibling folders (portable zips extracted side by side), in winget's install locations and on `PATH`. Shows each version; of several folders side by side, the newest one counts.
- **Open** a tool (or double-click), **Start with Windows** for background tools (Clip, Controls, Clock, …), **Get it…** opens the tool's page.
- **Shared preferences** for all tools: language (System / English / فارسی) and theme (System / Light / Dark). Theme changes apply **live** to every running LBF tool.
- ~2 MB of memory; never stays running.

## Install

Portable: download the zip from [Releases](https://github.com/LBF-Tools/lbf-hub/releases), extract it anywhere and run
`lbfhub.exe`. The program is not signed yet, so Windows SmartScreen may warn on first start; `SHA256SUMS` on the release
page lets you check the download.

## Uninstall

1. Tools that you let start with Windows keep doing so. If you don't want that, untick **Start with Windows** for them first.
2. Close the program and delete the folder you extracted it to.
3. To delete your settings and data too, delete `%APPDATA%\LBF\hub` and `%LOCALAPPDATA%\LBF\hub`, as far as they exist.

With a file named `portable` next to the program, its data is in the `data` folder there instead. Preferences shared by all LBF
tools are in `%APPDATA%\LBF\common.toml`.

[Code signing policy](https://github.com/LBF-Tools/.github/blob/main/CODE_SIGNING.md) · [Privacy](https://github.com/LBF-Tools/.github/blob/main/PRIVACY.md)

MIT License.
