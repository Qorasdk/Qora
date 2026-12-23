# Qora for Visual Studio Code

Experimental 0.1.0. This extension provides `.qora` highlighting, completion,
compiler diagnostics (including unsaved buffers), formatting, go to definition,
hover documentation and explicit local build/test commands.

From the repository root:

```sh
pnpm install --frozen-lockfile
pnpm editor:build
mkdir -p release
pnpm --filter qora-vscode package
code --install-extension release/qora-vscode-0.1.0.vsix
```

No Marketplace publication is implied. Install the native Qora CLI and configure
the machine-scoped `qora.compilerPath` setting if it is not on PATH. For WSL builds,
open the checkout in VS Code WSL and install the extension there.

Completion/navigation index the current document. Cross-file symbol navigation
and a full LSP are planned; native diagnostics do resolve imports from saved files.
Built-in hover text explains account capabilities and contract semantics. Local
compiler processes and build/test commands require Workspace Trust. No shell is
used to interpolate source or file names into compiler commands.

The commands **Qora: Check Document**, **Qora: Build SBF Program**, and **Qora: Run
Host Tests** operate on the current saved file. Build requires Solana tools;
host tests are not VM/network tests. The extension never deploys automatically.

Run actual editor integration tests with a built compiler:

```sh
QORA_BINARY=/absolute/path/to/qora xvfb-run -a pnpm --filter qora-vscode test
```

Native Windows does not need Xvfb. Tests launch a real VS Code Extension Host and
exercise diagnostics, unsaved edits, completion, hover, definition and formatting.
