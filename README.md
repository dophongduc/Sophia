# Sophia

[![Build](https://github.com/dophongduc/Sophia/actions/workflows/release.yml/badge.svg)](https://github.com/dophongduc/Sophia/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**Version 1.2.0**

Sophia is a private AI chat app for desktop. Your chats, documents, and settings stay on your computer. Your API key goes only to the AI provider you choose.

## Features

- **Chat**: streaming replies, Markdown and code blocks, edit and regenerate, rename, pin, delete, and search chats by title.
- **Model picker** in the message bar, listing the models for your chosen provider.
- **Providers**: OpenRouter, Google AI Studio, OpenAI, Anthropic, NVIDIA, or a custom endpoint.
- **Attachments**: PDF, Word, PowerPoint, CSV, JSON, and images.
- **Voice input**: the mic button beside Send records your voice and types what you said into the message bar. Click it again to stop, or press Escape to cancel. Recordings can be up to 2 minutes. Transcription uses your OpenAI, Google AI Studio, or OpenRouter key: Sophia tries the provider you chat with first, then any other saved key. The audio goes only to that provider. Windows must allow desktop apps to use the microphone.
- **Web search** (Swisscows): one button in the message bar. Results open in your browser.
- **Canvas**: a side panel for documents, code, and JSON. Code of 15 lines or more opens there automatically. You can edit with the pen button, copy, and turn the Canvas off.
- **Inline widgets**: counters, checklists, tables, and small forms inside replies.
- **Ceramic**: matrix maths, root finding, integration, and data tools for CSV and JSON.
- **Novaeangliae**: a local memory vault. Finished chats are saved on your computer, and relevant past answers come back when you ask something new.
- **Import** conversations from ChatGPT, Claude, and Gemini exports.
- **Export** a chat as Markdown or JSON.

## Settings

Open Settings with the gear icon at the bottom left. It has five tabs.

### App
- **App name**: the name shown in the app.
- **Accent colour**: pick one of four colours for buttons and highlights.
- **Glass intensity**: how strong the glass effect looks. A live preview shows the change.

### Profile
- **Display name**: shown in your messages.
- **Avatar**: upload a picture, which is resized to 128 pixels. Or choose an avatar colour instead.

### API
- **Provider**: OpenRouter, Google AI Studio, OpenAI, Anthropic, NVIDIA, or Custom.
- **API key**: stored in your operating system's keychain, not in a file. Use the eye icon to show or hide it.
- **Model**: the models for the chosen provider. You can also choose the model from the message bar.
- **Custom endpoint**: for the Custom provider, enter the address of your own API.

### Behaviour
- **Maximum output tokens**: how long a reply can be, from 64 to 8192. Use the − and + buttons, or the quick presets (512, 1024, 2048, 4096).
- **Response style**: a slider from precise (0.0) to creative (1.0). Lower values give exact, checked answers. Higher values give more varied writing.
- **System prompt profile**: a preset that sets how Sophia answers.
- **Low-power mode**: reduces transparency and animation on slower laptops. This setting is saved as soon as you change it.

### Data
- **Back up all chats (JSON)**: saves every chat to one file.
- **Clear Cache**: removes temporary files. Your chats are not deleted.

### Saving
- Changes apply as you make them, so you can see the effect.
- Click **Save** to keep them.
- Closing Settings without saving (with the X, the Escape key, or a click outside) restores the last saved values.
- Low-power mode is the exception. It is saved straight away.

## Requirements

Sophia runs on these systems:

- **Windows**: Windows 10 (version 1809 or later) or Windows 11, 64-bit (x64).
- **Linux**: see the Linux section below.
- **macOS**: see the macOS section below.
- **Memory**: 1 GB RAM minimum, 2 GB recommended.
- **Disk space**: about 10 MB for the app, plus space for your chats.
- **Windows only**: Microsoft Edge WebView2 Runtime. Most Windows 10 and 11 PCs already have it, and the installer adds it if it's missing.
- **Internet connection**: needed only to talk to your AI provider.

## Installation

### Downloads

| File | Size | For |
|------|------|-----|
| `Sophia_x.y.z_x64-setup.exe` | about 2 MB | Windows |
| `.deb` or `.rpm` | about 5 MB | Ubuntu, Debian, Fedora |
| `.AppImage` | about 80 MB | Any Linux (bundles its own libraries) |
| `.dmg` | see the release page | macOS |

### Windows

1. Download the latest `Sophia_x.y.z_x64-setup.exe` from the [Releases](../../releases) page.
2. Run the installer. It uses NSIS, so it's a standard Windows setup: choose a folder, then click **Install**.
3. Start Sophia from the Start menu.

Windows SmartScreen may warn about an app it doesn't recognise. Choose **More info**, then **Run anyway**, if you trust the file you downloaded.

### Linux (beta)

> **Caution:** Linux support is in beta and still has some bugs. Only Fedora 45 and Ubuntu 22.04 have been tested, and only through WSL and GitHub Actions. Other distributions may not work. Please report any problems on the [Issues](../../issues) page.

Download from the [Releases](../../releases) page:
- **Fedora**: the `.rpm` file. Install with `sudo dnf install ./Sophia-*.rpm`.
- **Debian and Ubuntu**: the `.deb` file. Install with `sudo apt install ./Sophia_*.deb`.
- **Any distribution**: the `.AppImage` file. Make it executable with `chmod +x Sophia_*.AppImage`, then run it.

To run Sophia smoothly, start it with:

```
WEBKIT_DISABLE_COMPOSITING_MODE=1 sophia
```

Known issues:
- The status badge may show "Offline" even when the internet works.
- Without the command above, the glass effect can lag.

### macOS (beta)

> **Caution:** macOS support is in beta. The app builds on macOS, but it hasn't been tested on a real Mac yet. Please report any problems on the [Issues](../../issues) page.

Download the `.dmg` from the [Releases](../../releases) page. Sophia is not signed by Apple yet, so macOS may say it "can't be opened" or that it "is damaged". This is a warning about the download, not a virus.

To open it:

1. Open the `.dmg` and drag **Sophia** into **Applications**.
2. Open **Terminal** and run:

   ```
   xattr -cr /Applications/Sophia.app
   ```

3. Start Sophia from Applications.

Or right-click **Sophia** in Applications, choose **Open**, then click **Open** in the warning dialog.

Only download Sophia from this repository's [Releases](../../releases) page.

## Setting up your API key

1. Open Sophia and click the **Settings** icon at the bottom left.
2. Go to **API**.
3. Choose a **Provider**, then paste your API key into the **API key** box.
4. Choose a model, then click **Save**.

Get a key from your provider's website, for example openrouter.ai, aistudio.google.com, platform.openai.com, console.anthropic.com, or build.nvidia.com.

On Windows, keys are stored in the Windows Credential Manager. On Linux and macOS, keys are stored in the system keyring.

## Building from source

You need [Node.js](https://nodejs.org) (LTS), [Rust](https://rustup.rs), and the Tauri prerequisites for your system (see [tauri.app/start/prerequisites](https://tauri.app/start/prerequisites/)).

```
npm install
npm run tauri dev
```

To build the installer for your system:

```
npm run tauri build
```

The installer is created under `src-tauri/target/release/bundle/`.

## Privacy

- API keys are stored in your system's keychain, not in a file.
- Chats, documents, and memories are stored only on your computer.
- Messages are sent only to the provider you selected.

## Contact and support

Thanks for using Sophia. Here's where to go for help:

- **Bugs and feature requests:** open an [issue](../../issues). Include your operating system, Sophia's version, and the steps to reproduce the problem.
- **Questions and ideas:** start a discussion on the [Issues](../../issues) page, so others can find the answer too.
- **Security problems:** please don't post them publicly. Email **sophiadeveloper@tutanota.com** with the subject "Security: Sophia" and a description of the issue. I'll reply as soon as I can.
- **Other private matters:** email **sophiadeveloper@tutanota.com**.

Sophia is a personal project, so replies may take a few days.

## Licence

This project is licensed under the [MIT Licence](LICENSE).

## Credits

**Architect and maintainer:** [dophongduc](https://github.com/dophongduc)

Sophia was designed and directed by dophongduc. The app's product decisions, visual design, testing, and release work were done by dophongduc, who also maintains the repository.

**Implementation:** written with Claude, an AI assistant made by Anthropic. Claude helped write most of the code in `index.html` and the Rust files, and helped draft this README. Every change was reviewed and tested by dophongduc before it was released.

App icon: [Free Whale Emoji Icon | Flat Icon](https://iconscout.com/icon/whale-3d-emoji-4459920) by [Fluent Emoji <> Microsoft](https://iconscout.com/contributors/fluent-emoji), used under the MIT licence.