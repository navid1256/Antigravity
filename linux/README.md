# AI Unlocker — Linux

Unlock Antigravity 2.0, IDE, and CLI on Linux. The tool does two things:

1. **Patches client binaries and JavaScript** to remove the eligibility check.
2. **Sets up a proxy route** to bypass error 400, “User location is not supported.” It starts a local proxy and routes requests to Google servers through an available exit in an allowed region. You do not need your own VPN or proxy.

Everything runs as a normal user, without root privileges.

## Getting started

1. Extract the package and run **`bash install.sh`** as your regular user.
2. Open **AI Unlocker** from the applications menu. The installed copy can be updated with **Update AI Unlocker**.
3. Click **Enable all**.
4. **Close Antigravity completely and reopen it** so the language server picks up the proxy. This should resolve error 400.

Without a graphical session (for example, on a server over SSH), the unlocker opens directly in the terminal. Alternatively, run this command without downloading an archive:

```sh
curl -fsSL https://raw.githubusercontent.com/confeden/Antigravity/main/tui.sh | sh
```

## Turning it off

Turn off the same switches. **Unlock account sign-in** restores the files; **Bypass error 400** removes the local proxy and `AG_LS_PROXY`. To do this manually, delete `~/.config/environment.d/ag-unlocker.conf` and run:

```sh
systemctl --user disable --now ag-unlocker-proxy
```

## If the installation was not found automatically

Use the pencil **✏** on the installation row to set its path manually. Common locations include `/opt/antigravity`, `~/.local/share/antigravity`, and `~/.local/bin` (CLI). Snap versions cannot be patched because they are read-only; use a non-Snap installation.

## Linux limitations

The DNS layer (NRPT rules and the local relay on port `:53`) is Windows-specific. On Linux, the client patch and proxy route work; the DNS switches in the window do not install anything.

## Files

| File | Description |
|---|---|
| `ag_unlocker` | Patcher, proxy, graphical window, and terminal mode (ELF x86-64, glibc 2.17+) |
| `launch.sh` | Checks execution permissions; starts terminal mode without a graphical session |
| `install.sh` | Installs the program and adds it to the applications menu |
