# AI Unlocker — English Edition

AI Unlocker is a local network-routing, DNS/proxy, and environment-compatibility utility for Windows, Linux, and macOS. It supports Antigravity 2.0, Antigravity IDE, Antigravity CLI, and the Antigravity extension for VS Code. Setup is local to each computer, and the local configuration is automatically restored after client updates.

This source sync follows upstream **v2.37.0.5**. It does not announce or include a new Windows binary or release. Check the upstream [Releases](https://github.com/confeden/Antigravity/releases) page for existing downloads.

Video guide: https://youtu.be/aybWT_7wtqA

## Setup

1. Install Antigravity from the [official website](https://antigravity.google/download). For an existing AI Unlocker installer, check the upstream [Releases](https://github.com/confeden/Antigravity/releases) page.
2. Run AI Unlocker **as administrator** on Windows. Administrator rights are required for the local network service and DNS rules; without them, only the local client configuration can be applied.
3. Click **Enable all**. Antigravity may close briefly while its files are patched.
4. Reopen Antigravity, sign in, and send a chat message. The status card turns green when a model responds.

Turn off any switch to undo that part of the setup.

AI Unlocker checks GitHub Releases when the window opens and then every eight hours. **Update AI Unlocker** downloads and verifies an installer for the current system, then restarts the application with the same permissions. Settings are retained, and the IDE can remain open. On Windows, **Start AI Unlocker with Windows** opens the window when you sign in.

In **Advanced settings**, you can enter your own IPv4 DNS server. It joins the provider pool, and each response is checked against the reference resolver, so a server that does not substitute the target addresses does not interfere.

## With or without a VPN

No special setup is needed with a VPN or custom DNS. Traffic for configured hosts passes through a local service on your computer without interception by a system VPN. The route is selected based on where the server actually responds, not on latency; a route that returns an error is temporarily deferred.

## Terminal interface (TUI)

For SSH servers or when the window does not open, use the terminal interface. The command fetches the latest available version:

```bash
curl -fsSL https://raw.githubusercontent.com/confeden/Antigravity/main/tui.sh | sh
```

In an elevated PowerShell window:

```powershell
irm https://raw.githubusercontent.com/confeden/Antigravity/main/tui.ps1 | iex
```

Use the arrow keys to select an option, Space to toggle it, and `q` to exit.

## Linux

Extract the x86-64 `AG_<version>_linux.tar.gz` package and run `bash install.sh`. Open **AI Unlocker** from the applications menu. If Antigravity is installed under a system directory such as `/opt`, `pkexec` is used only when writing the patch.

## macOS

An Apple Silicon Mac running macOS 13 or later is required. Extract the `AG_<version>_macos.tar.gz` package and open `Install.command`. The installer adds **AI Unlocker** to `~/Applications`. If macOS blocks the installer on first launch, approve it in **System Settings → Privacy & Security**.

## If something does not work

Check the status card at the top of the window. It explains what is blocking setup (for example, antivirus software, a firewall, or another program) and what to do next. If that does not help, share a report with the support group.

## What changes on your system

Changes are targeted and can be reverted using the switches in the window.

1. **Local client configuration** (`language_server.exe`, `agy.exe`): applies targeted, reversible changes, including isolating the local proxy behind `AG_LS_PROXY` without changing the system `HTTPS_PROXY`. File sizes remain unchanged, and disabling the changes restores the originals.
2. **Local proxy and service** (`%ProgramData%\AGUnlocker`, `127.0.0.1:53129`): only `AG_LS_PROXY` points to it. The system `HTTPS_PROXY` is untouched, so Git and browsers continue to work as before. TLS is not decrypted, and no certificates are installed.
3. **DNS rules (NRPT)** apply only to `cloudcode-pa.googleapis.com`, `daily-cloudcode-pa.googleapis.com`, and `aicode.googleapis.com` (voice requests). Other DNS traffic, including sign-in, follows its usual route.
4. **IPv4 preference** is enabled only when you do not have global IPv6, and is removed when changes are reverted.

Gemini CLI is not supported because of authentication restrictions enforced by the service.

The public source does not include the built-in exit list or the server-side components for the **Group proxy** route, to avoid overloading other people's servers. The application builds and works with its other routes without them.

## VirusTotal

Antivirus software may flag unsigned programs or programs with complex contents. The source is open; if you do not trust a binary, run it in a virtual machine.

## License and disclaimer

AI Unlocker is an independent third-party utility. It is not affiliated with or endorsed by Google LLC or other rights holders; all trademarks belong to their respective owners. The project does not contain or distribute third-party proprietary code, files, or keys. Changes are made locally on the user's device, at the user's request, and are fully reversible. Users are responsible for complying with applicable laws and third-party terms of service (ToS/EULA). See [LICENSE](LICENSE) for the full terms.

---

# Made with love

🙋 **Telegram group:** [@nova_txt](https://t.me/nova_txt) — questions, news, and support.

❤ **[Thanks](https://nova.gratis/donate/)** — an optional way to say thanks if AI Unlocker has been useful.
