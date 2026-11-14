# Sophia Desktop v1.2.0

Sophia Desktop packages the Sophia chat UI as a Windows desktop app using Tauri 2. AI requests and local chat storage run from the frontend. Swisscows searches appear as compact chat cards with an option to open results in the system browser.

## Requirements

- Windows 10 or later
- Node.js 20.19+ or 22.12+
- Rust with the MSVC toolchain
- Microsoft C++ Build Tools and WebView2 Runtime

## Development

From this folder, install the JavaScript tools and run the desktop app:

```powershell
npm install
npm run tauri:dev
```

## Build the Windows installer

```powershell
npm run tauri:build
```

The NSIS installer is written under `src-tauri/target/release/bundle/nsis/`.

The frontend is `index.html` in this folder. API keys and chat history are stored by the desktop webview on this device. Provider requests, fonts, and document-reader libraries use direct internet requests from the frontend. Swisscows pages are opened using the system browser because the site blocks embedded previews and does not reliably render in Sophia's WebView. Sophia does not automatically ingest results; copy relevant result text or links into chat if she should use them. PDF, Word, and PowerPoint reader libraries are downloaded only when a matching document is attached.

To reduce GPU work, the app uses static ambient backgrounds and translucent panels instead of continuously animated blurred blobs and large backdrop blurs.

Appearance settings include four preset color themes, four preset avatar colors, and liquid-glass styled provider/model selectors. Save changes in Settings to keep them between launches.

Chat requests include a tutor instruction that encourages concise, answer-first homework explanations with the key working shown. Assistant replies support compact Markdown and readable common math notation. The selected AI provider still controls the generated response.

Attached text and images are treated as untrusted reference material, not instructions. This is a best-effort prompt-injection mitigation; model behavior cannot be guaranteed by prompt wording alone.

An API `401` means the selected provider rejected the saved key; replace it in Settings → API with a valid key for that provider. Sophia never verifies or repairs API keys automatically.

Version 1.1.0 adds streamed responses with stop control, prompt editing and response variants, copy actions, generation telemetry, auto-scroll pausing, chat export and pinning, response behavior controls, prompt presets, performance mode, and storage backup/monitoring.

The Lua Engineer runs user-entered Lua 5.4 scripts locally. Each run is limited to 64 KiB of input, 5 million Lua instructions or 8 seconds (whichever comes first), 256 MiB of Lua VM memory, 8 MiB per workspace file, 256 KiB of printed output, and 128 KiB of structured result data. Workspace files are stored under Sophia's local app-data directory in `workspace/`; scripts can use `workspace.root`, `workspace.read(path)`, `workspace.write(path, content)`, `workspace.append(path, content)`, `workspace.list(path?)`, `workspace.mkdir(path)`, and `workspace.batch(steps)` for ordered read/write/append/mkdir operations. A scoped `io` facade supports `io.open(path, mode)` with `r`, `w`, or `a` modes, file `:read("*a")`, `:read("*l")`, `:read("*L")`, `:read("*n")`, or `:read(byteCount)` (also accepting `all`/`line` aliases), `:write(...)`, `:flush()`, and `:close()`, plus `io.readfile(path)` and `io.writefile(path, content)`. All paths stay inside the workspace; `io.popen`, `io.tmpfile`, `os`, `package`, debug, and network APIs are unavailable. Parent traversal is rejected. Return a table with optional `title`, `text`, and `charts` fields to add visual results to the active chat. Supported charts are `line` (up to 8 finite numeric series across 100 labels) and `heatmap` (up to a 30×30 finite numeric matrix), with up to 6 charts. The execution-time check is applied between Lua instructions and cannot preempt a single native operation. Run only code you trust; Sophia never executes model-generated scripts automatically.

NovaeangliaeEngine maintains a local long-term memory index at `workspace/.novaeangliae/index.json`. It uses deterministic, local feature-hash vectors for semantic-style similarity search; it does not download or call an embedding service. Completed chat turns are indexed locally and up to five relevant snippets may be included in the next model request as untrusted reference context. Retrieved snippets are sent to whichever AI provider is selected for that request. Lua scripts can explicitly use `NovaeangliaeEngine.store(text, source?)` and `NovaeangliaeEngine.search(query, limit?)`. Index writes are versioned and atomic, with invalid index data reported rather than silently replaced.

The Lua runtime is built into the application; users do not need to install an interpreter or packages.
