<img src="public/logos/kartel-ai-primary.svg" alt="Kartel AI" width="590">

# Kartel AI (Multi Agent Cartel)

Cross-platform (macOS / Windows / Android / iOS) multi-account manager for AI assistants, built with Tauri 2. Unofficial fork of [ldjx7/multi-agent-account-manager](https://github.com/ldjx7/multi-agent-account-manager) (Apache 2.0), rebranded as Kartel AI with English and Indonesian interface languages.

Kartel AI is a cross-platform (macOS / Windows / Android / iOS) tool for isolating multiple AI assistant accounts and switching between them quickly, built with Tauri 2. Once installed, the app is named **Kartel AI**.

## Community / Support

Questions, feedback, and feature requests: please open an issue at [nalakara/kartel-ai Issues](https://github.com/nalakara/kartel-ai/issues). This fork does not use the upstream author's QQ or WeChat groups.

## Interface languages

Kartel AI ships with **English** and **Indonesian (Bahasa Indonesia)** interface languages. Pick one in Settings; it applies immediately. The upstream Chinese interface is not included in this fork.

## Supported services & core features

| Service | Status | Notes |
| --- | --- | --- |
| **Muse · Meta** | Enabled | Isolated sessions, native Noise/Protobuf protocol channel (with rich-media replies), email detection, detailed quota and extra-quota sync, Space preview |
| **Hark** | Enabled | Isolated sessions, native protocol send/receive with system-browser PKCE login (no pasting), email detection, daily/monthly dual-limit quota sync |
| **Cue (`cue.im`)** | Enabled | Native RPC + Socket.IO streaming protocol, Google OAuth login (no pasting), multi-role (official Agent sync + custom roles with isolated sessions and group-chat binding), daily/extra points sync |
| **Xiaodou (Doubao native channel)** | Enabled | Pure native-protocol streaming 1:1 and group chat, with phone-code, phone scan, and Cookie login — no need to load the Doubao web page |
| **ChatGPT · Dot** | Enabled | Official OpenAI OAuth PKCE (`localhost:1455` auto-callback), native `aeon` protocol for direct 1:1/group chat, 5-hour/weekly limits and Credits balance synced in real time |
| **External API / CLI / custom sites** | Available in 1:1/group chat | OpenAI-compatible APIs and local CLIs support group collaboration; add ChatGPT / Claude / Gemini and other custom isolated web sites |

- **Desktop three-column layout (WeChat-style) with compact quota display**:
  - The top bar supports independent collapsing of **"Navigation"** and **"List"**, and the left sidebar auto-collapses when dragged narrow.
  - The account list shows a compact quota progress bar and a short reset countdown on the left; hovering shows a non-blocking popup card with **full quota / extra quota / Credits details**.
  - The top toolbar has **"Smart switch"** (one click to switch to the same-platform account with the most remaining quota), **"Sort by quota"**, **"Refresh quota"**, **"Overview"**, and **"+ Custom site"**.
- **Native-grade multi-account isolation**: macOS and iOS (iOS 17+) use a separate UUID `WKWebsiteDataStore`, Windows uses a separate WebView2 `UserDataFolder`, and Android uses a separate WebView `MULTI_PROFILE`.
- **Native lightweight 1:1 chat & direct protocol channels (all platforms)**:
  - **Muse**: direct chat and multimedia replies over a GraphQL gateway with `Noise_XX_25519_AESGCM_SHA256` encrypted WebSocket + Protobuf protocol; automatically falls back to WebView when restricted or on error.
  - **Hark**: native send/receive and attachment fetching over `/api/conversations/main`, `/api/sync/poll`, and `/api/messages/send`; opens the system default browser to finish PKCE + Loopback OAuth and writes the `.hark.com` cookie automatically.
  - **Cue (`cue.im`)**: native 1:1 chat, group chat, and points sync over `UserService` / `SessionService` RPC and Socket.IO streaming; the top **role bar** lets you **"Sync Agents"** to pull the account's official cloud Agents, or click **"+ Role"** to create a local custom role with its own isolated history (no cross-talk between roles).
  - **Xiaodou / ChatGPT Dot**: full native protocol channels (Dot supports the `localhost:1455` official OAuth callback and `/backend-api/wham/usage` real-time quota sync); send, receive, and join group chats without keeping the corresponding web page open.
  - **Lightweight 1:1 cards (one-click switch for Hark / Muse)**: enable native lightweight 1:1 chat from the ⚡ icon on an account row or in "Account settings" (direct chat, auto-approval, interactive permission cards, Markdown links that open externally, chat export, and full-text search). This frees up the right-side/background WebView memory; switch back to the web view with one click for complex web operations.
- **Font & interface scaling, and language switching**:
  - Pick the **"Interface language"** in Settings (English / Bahasa Indonesia, applies immediately).
  - **"Font & interface scaling"** (`70%–150%`, common steps `80% / 90% / 100% / 110% / 125%`), with live preview and automatic rollback on cancel; the main interface and the built-in web page scale together with no gap. On desktop, `Cmd/Ctrl + +/-/0` zooms as well, and `Ctrl + scroll wheel` fine-tunes the web page.
- **Message alerts & notification sounds**:
  - Protocol direct/group AI replies can trigger a **system notification**, **play a sound**, set the **sound volume (10%–100%)**, and notify **only when the window is in the background or the chat is not the active one**.
  - Four built-in royalty-free original sounds (**Crisp Glass / Light Bubbles / Warm Xylophone / Soft Piano**), plus custom audio upload (`MP3 / WAV / M4A / OGG`, up to `2MB`) with one-click preview.
- **Mobile WeChat / QQ-style layout (iOS / Android)**:
  - Bottom navigation with **"Messages"**, **"Contacts"**, and **"Me"**, plus a `+` shortcut menu at the top right. "Contacts" uses collapsible QQ-style groups (My group chats / Muse / Hark / Cue / Xiaodou / Dot / API·CLI members / custom sites) with instant search. 1:1 and group chats use a full-screen immersive layout with symmetric left/right avatars and centered time separators every 5 minutes / across days. Global sync, settings, themes, proxy-pool management, and update checks all live on the **"Me"** page.
- **Multi-account group collaboration (all platforms)**:
  - Desktop supports mixing web and protocol members; mobile (iOS / Android) joins group chats through native protocol channels and the OpenAI API. Supports **Cue role binding** and `@member(channel)` to disambiguate same-name accounts across channels, plus direct display and download of multimedia attachments from protocol channels.
  - Three collaboration modes — **parallel discussion**, **review flow**, and **A2A relay** — with `@member`, `@channel`, and `@everyone` mention routing. Automatic account selection by channel picks based on remaining quota, with automatic cooldown switching on failure.
  - Advanced orchestration: **shared context & Skills**, **member role settings**, **save this round's conclusions**, **start a new topic**, and **site-selector adapter overrides**; Windows WebView2 supports file drag-and-drop and download handling.
- **End-to-end encrypted multi-device sync (four platforms)**:
  - **Per-account sync/export selection** with a separate **"Include account proxy settings"** toggle (off by default; recommended off across devices).
  - **LAN direct transfer via QR code**: automatically filters out TUN / virtual network adapters and detects the real physical LAN IP; uses `AES-256-GCM` end-to-end encryption and closes automatically after 3 minutes or 3 pulls. iOS / Android can scan with the native camera to pull and merge in one step.
  - **Optional Cloudflare zero-knowledge relay (off by default)**: when direct LAN connection is inconvenient (different networks or a proxy in the way), enable it manually (default relay `https://sync.ldjx7.qzz.io`, or self-host [`relay-worker/`](relay-worker)). A one-time 256-bit key is generated locally and only ever appears in the QR code / sync string; the server only temporarily stores ciphertext and deletes it after 3 minutes or after it is pulled.
  - **Multi-backend encrypted cloud sync**: **WebDAV** (Nutstore/Nextcloud/AList/NAS), **GitHub private Gist** (left blank to auto-create), **self-hosted Cloudflare Worker persistent slot** (`relay-worker/` `/v1/cloud/:slot`), and **custom HTTP endpoints** (S3/R2 presigned or self-hosted `GET/PUT`). Supports **auto-push 3 seconds after login**, **auto-pull on returning to the foreground / when an account goes stale** (merges by per-account login timestamp so old data never overwrites new), and **config QR codes (`maam-cloud-cfg://`)** to bind other devices in one scan.
  - **`.maam` encrypted backup files**: export and import account settings, proxies, time zones, group chats, and isolated-container Cookie login state. Saved with append-only incremental merging, keeping existing local data.
- **Same-proxy rate-limit protection & keep-alive frequency control (desktop)**:
  - "Only keep the current account alive on a shared proxy" plus a custom "background silent keep-alive / quota check interval" (`0–120` minutes; `0` means manual refresh only).
- **Automatic tool-permission approval & login-state recovery (all platforms)**:
  - Automatically approves safe read/write permission requests in protocol chats and keep-alive pages, and blocks high-risk actions (delete / log out / sign out / payment / password change). Automatically detects logged-out or restricted pages and offers one-click **clean and re-login**.
- **Advanced proxy pools & global front-line two-hop relay**:
  - Per-account HTTP / SOCKS5 proxies, plus a **cross-channel router proxy pool** (airport subscription parsing for Clash/Base64 and `vmess / vless / ss / trojan / hysteria2 / tuic` nodes, region filtering, real latency tests against each platform's entry point, **bypass system TUN to reach nodes directly**, per-account pinned nodes, Resin `{account}` templates, and automatic failover).
  - Desktop **global front-line proxy (two-hop relay)**: enable `front-line → landing IP` two-layer chained proxying in the proxy pool or per account, so the machine reaches the landing proxy through a transit node without turning on a system proxy (Clash / Shadowrocket).
- **Quick account switching, tray & updates**:
  - `⌘1~9` / `Ctrl+1~9` and `⌘↑`/`⌘↓`/`⌘[`/`⌘]` shortcuts to switch accounts, a global show/hide hotkey, minimize-to-tray on close, Cookie expiry display with one-click copy, and in-app GitHub Releases updates verified with `SHA-256`.

---

## Core feature guide

### 1. App settings overview (desktop / mobile)

On desktop, click **"Settings"** at the bottom left (on mobile, go to **"Me → App settings"**) to configure the interface, protocols, notifications, and keep-alive policy in one place:

| Setting | Default / options | Notes |
| --- | --- | --- |
| **Interface language** | `English` / `Bahasa Indonesia` | Applies immediately after switching. |
| **Font & interface scaling** | `70%–150%` (common `80/90/100/110/125%`) | Live preview of main-interface and built-in web-page font sizes (linked, no gap); desktop supports `Cmd/Ctrl + +/-/0`, the web page supports `Ctrl + scroll wheel` for fine-tuning; clicking "Cancel" rolls back automatically. |
| **Minimize to tray when closing the main window** (desktop) | On | Closing the window does not quit the process; the tray icon and background protocol messaging stay alive. Quit fully from the tray menu. |
| **Auto-approve permission requests** | On | Automatically allows safe read/write permissions in protocol 1:1/group chats and keep-alive pages; blocks delete, log out, sign out, payment, and password-change actions. |
| **Only keep the current account alive on a shared proxy** (desktop) | On | Accounts without their own proxy, or sharing one proxy on the same platform, only keep the currently active window alive; switching accounts releases the old window to avoid IP rate limits. Turn off once every account has its own outbound proxy to restore full background warm-up. |
| **Enable direct protocol acceleration** | On | Covers Hark / Muse / Cue / Xiaodou (Dot always uses the native protocol); falls back to the right-side WebView on error or restriction. |
| **Message alerts & sounds** | Notifications + `Crisp Glass` (volume `85%`) | Covers protocol 1:1 and group AI replies; supports "only notify when the window is in the background or the chat is not active", 4 built-in sounds (Crisp Glass / Light Bubbles / Warm Xylophone / Soft Piano), volume control, custom audio upload (up to `2MB`), and "Test notification / Preview". |
| **Background silent keep-alive / quota check interval** (desktop) | `15 minutes` (`0–120`) | Quick steps: `5 minutes / 15 minutes / 30 minutes / Manual only (0)`; limits how often the window is re-activated and polled on a timer. |
| **Global show / hide hotkey** (desktop) | `CommandOrControl+Shift+M` | Quickly show/hide the main window from any app; presets include `Alt+Space`, `Cmd/Ctrl+Alt+A`, or disabled. |
| **Multi-account proxy pool** | Quick entry | Jumps straight to router proxy-pool and global front-line relay management. |
| **Protocol packet capture diagnostics** (desktop) | Off | For debugging permission popups and file-upload endpoints; "Export capture" automatically redacts Cookies and keys. |

<p align="center">
  <img src="docs/screenshots/desktop-v05-settings-general.png" alt="Desktop settings: language, font and interface scaling, keep-alive and direct protocol" width="49%" />
  <img src="docs/screenshots/desktop-v05-settings-notify.png" alt="Desktop settings: message alerts, built-in/custom sounds, keep-alive interval and hotkeys" width="49%" />
</p>

### 2. ChatGPT Dot & Xiaodou native protocol access

1. **ChatGPT · Dot**: click `+ Add` next to `ChatGPT · Dot`, choose **official OAuth login** — the system browser opens to finish OpenAI authorization, then auto-callbacks to `localhost:1455` and joins the `aeon` native channel. The account row automatically syncs the **5-hour limit, weekly limit, and Credits balance** (hover an account row for full details). You can chat 1:1 directly or join a multi-AI group chat.
2. **Xiaodou (Doubao native channel)**: click `+ Add` and connect via **phone verification code (opens the official security window)**, **Douyin / Doubao / Xiaodou app scan**, or **paste a Cookie**. Pure protocol connection — no need to load the Doubao web page.

### 3. Cue multi-role (Agent sync + custom roles) & group-chat binding

1. **Official Agents vs custom roles**: open any Cue session — the **role bar** at the top shows:
   - **"Sync Agents"**: pulls the official Agents configured under that account from the Cue cloud (each official Agent uses its own independent cloud conversation).
   - **"+ Role"**: creates a local custom role (name + system prompt/persona). Each custom role has **fully isolated local message history and Topics**, so switching roles never mixes chats with the main session or other roles.
2. **Group-chat role binding**: when creating or editing a multi-AI group chat, a signed-in Cue member can bind a specific official Agent or custom role in the member-role settings, so the same Cue account joins parallel / review / A2A collaboration in a specific professional role.

<p align="center">
  <img src="docs/screenshots/desktop-v05-cue-roles.png" alt="Cue multi-role bar: official Agent sync and custom roles with isolated sessions (private info redacted)" width="84%" />
</p>

### 4. Multi-account group collaboration

1. On desktop, click **"Multi-AI group chat +"** in the left sidebar (on mobile, **"Contacts → My group chats +"** or the top `+` menu), tick web or protocol members (Cue / Xiaodou / Dot / Hark / Muse) or add an **"API/CLI"** external model.
2. In the top toolbar you can set **shared context & Skills**, edit member roles and Cue role bindings, **save this round's conclusions**, **start a new topic**, or configure **site-selector adapters**.
3. Below the input box, pick **Parallel / Review flow / A2A relay** mode, type a message, and use `@member`, `@channel`, or `@everyone` to start a collaborative question.

### 5. Proxy pools, subscription speed tests & global two-hop relay (desktop / mobile)

#### Option 1: Built-in "router proxy pool" (recommended — subscription parsing, speed tests, many-to-many binding)

1. Switch to **"Proxy pool"** in the left sidebar, or open it from **Settings → Manage proxy pool**, then click **"+ New pool"**. Two node sources are supported:
   - **Subscription nodes (desktop)**: paste an airport subscription link (Clash YAML / Base64) or a `vmess://` / `vless://` / `ss://` / `trojan://` / `hysteria2://` / `tuic://` node link and click **"Fetch & parse"**. Supports keyword/region filtering (e.g. `USA|Japan|Singapore`), ticking nodes to enable, and isolated forwarding on built-in random local ports without changing the system proxy.
   - **Manual nodes**: one HTTP / SOCKS5 node per line, port-range expansion, and Resin `{account}` sticky-session templates:

     ```text
     http://{account}:TOKEN@127.0.0.1:2260
     http://127.0.0.1:17891-17895
     socks5://user:pass@1.2.3.4:1080
     ```

2. Click **"Speed test"** to measure real latency against the currently selected service entry point; sort by latency or "keep usable only". Tick **"Bypass system TUN, connect to nodes directly"** to avoid a double-proxy loop with a local Clash/Shadowrocket TUN. Tick accounts on the right to bind them in bulk, optionally **"Link default time zone"**.
3. An account can also pin a specific pool node in **"Account settings → Pinned pool node"**, or enable automatic failover inside the pool. Combined with [Resin](https://github.com/Resinat/Resin)'s `http://{account}:TOKEN@host:port` template, sticky IPs work with zero port maintenance.

#### Option 2: Global front-line proxy (two-hop chain: front-line → landing IP)

1. When a home-broadband / static-residential landing IP needs to be reached through a fast transit line, and you don't want to turn on a system-wide proxy, tick **"Global front-line proxy (two-hop relay, no need to enable a system proxy)"** at the top of the **"Router proxy pool"**.
2. Pick a transit proxy pool (or a specific node in a pool) or type a front-line node address directly (e.g. `http://127.0.0.1:7890` / `socks5://...`), tick **"Bypass system TUN, connect to nodes directly"** if needed, then click **"Save front-line"**.
3. Open the account's **"Account settings"** and tick **"Route via global front-line relay (two-hop chain: front-line → landing IP)"**. Kartel AI builds the chained tunnel locally to complete the `front-line → landing IP` two-layer access.

<p align="center">
  <img src="docs/screenshots/desktop-v05-proxy-pool.png" alt="Router proxy pool and global front-line two-hop relay settings (subscription and node details redacted)" width="84%" />
</p>

#### Option 3: Per-account Clash Verge multi-port binding (Windows / macOS)

1. **Add a global extension script**: open **Clash Verge**, go to the **"Subscriptions"** page, find **"Global extension script"**, right-click and choose **"Edit file"**, then paste this script:

   <p align="center">
     <img src="docs/screenshots/clash-verge-script.jpg" alt="Clash Verge global extension script, right-click to edit" width="76%" />
   </p>

   ```js
   function main(config) {
     const count = 5;          // change the number of proxies as needed
     const startPort = 17891;  // change the starting port as needed
     const allNames = (config.proxies || []).map(p => p.name);

     const accGroups = [];
     const accListeners = [];
     for (let i = 1; i <= count; i++) {
       const name = `Account ${i} exit`;
       accGroups.push({ name, type: "select", proxies: [...allNames] });
       accListeners.push({
         name: `acc${i}`,
         type: "http",
         port: startPort + i - 1,
         listen: "127.0.0.1",
         proxy: name,
       });
     }

     config["proxy-groups"] = [...accGroups, ...(config["proxy-groups"] || [])];
     config.listeners = [...(config.listeners || []), ...accListeners];
     return config;
   }
   ```

2. **Pick a node for each exit group**: after saving and enabling the script, the Clash Verge **"Proxies"** page shows policy groups like `Account 1 exit`, `Account 2 exit`, etc. Pick a different proxy node for each group.

   <p align="center">
     <img src="docs/screenshots/clash-verge-groups.jpg" alt="Clash Verge: pick a node for each per-account exit group" width="76%" />
   </p>
3. **Bind ports in Kartel AI and test**: open the account's **"Account settings"** and enter the matching local proxy address in **"Dedicated proxy (HTTP / SOCKS5)"** (e.g. `http://127.0.0.1:17891` through `http://127.0.0.1:17895`), then click **"Test and check IP"** to verify the exit IP. You can also set a **"Custom time zone"** below it.

> **Platform notes**: Android cannot configure a separate underlying proxy per account due to system limitations. On macOS / iOS, Shadowrocket cannot split traffic by port — use the built-in subscription-node proxy pool, or a Clash-style client that supports multiple `listeners`.

<p align="center">
  <img src="docs/screenshots/proxy-muse1.jpg" alt="Muse account 1: dedicated proxy settings" width="240" />
  <img src="docs/screenshots/proxy-muse2.jpg" alt="Muse account 2: dedicated proxy settings" width="240" />
  <img src="docs/screenshots/proxy-muse3.jpg" alt="Muse account 3: dedicated proxy settings" width="240" />
</p>

### 6. Cookie import login (works around Google OAuth not being embeddable)

1. **Two ways to import Cookies (Muse · Meta)**:
   - **Import only `muse.ai` cookies** (e.g. copy the `Cookie:` request header, or export only the `muse.ai` domain): Muse chat, Space, and quota sync work normally. But because the `muse.ai` page itself does not return an email and the `.meta.com` credentials are missing, the **email cannot be auto-detected** (clicking "Meta account" in Muse settings will show as signed out). The account shows as "Signed-in account"; you can set a display name when adding it, or use **"Rename manually"** under the card.
   - **Import `muse.ai` + `meta.com` cookies together (recommended)**: everything above works, and the app **automatically detects and updates the real email from Meta Account Center (`accountscenter.meta.com`)**; "Meta account" stays signed in.
2. **How to export cookies for multiple domains**: use the Chrome extension **Get cookies.txt LOCALLY**, click **Export All Cookies** (or click **Copy** on the `muse.ai` and `accountscenter.meta.com` pages and paste the two parts together) to get a Netscape `cookies.txt` or JSON array, then paste it in. The app automatically filters to only the domains each service allows (`.muse.ai`, `.meta.com`, etc.), so other sites' cookies mixed in are harmless.
3. **Where to import**: click **"+ Add"** at the top right of the service column, paste into **"Import Cookie (optional)"**, then click **"Create and open"** to go straight in signed in. You can also paste into an existing account's **"Account settings (edit icon)"** and click **"Import Cookie"** to overwrite it.

### 7. Encrypted multi-device sync (desktop ↔ iOS / Android)

1. **Sync scope control**: expand **"Select accounts"** at the top of the sync panel to choose which accounts sync, and optionally tick **"Include account proxy settings in sync / export"** (off by default across devices).
2. **LAN direct transfer via QR code (default)**:
   - On the sending device, click **"Start sharing"** in **"Sync"** on desktop (or **"Me → Multi-device encrypted sync"** on mobile). It filters out TUN/virtual adapters, finds the real physical LAN IP, and generates a QR code that closes after 3 minutes or 3 pulls.
   - On iOS / Android on the same LAN, tap **"Scan to sync directly"** to pull, decrypt, and incrementally merge. Desktop can also paste a `maam-sync://...` sync string to pull directly.
3. **Cloudflare encrypted relay (off by default, enable when needed)**:
   - When a direct LAN connection is not possible (different networks, or a proxy blocking it), tick **"Enable official / Cloudflare encrypted relay"** on the sender (built-in default relay `https://sync.ldjx7.qzz.io`; you can also self-host `relay-worker/`).
   - Every sync generates a fresh one-time 256-bit key locally for `AES-256-GCM` end-to-end encryption. The key only ever appears in the QR code / sync string `#` fragment and is never uploaded; after 3 minutes or the pull limit it is destroyed completely.
4. **Multi-backend automatic cloud sync (WebDAV / GitHub private Gist / self-hosted Cloudflare / custom HTTP)**:
   - Switch to the **"Automatic cloud sync"** tab and pick any private storage backend (`WebDAV`, `GitHub Gist` with the PAT left blank to auto-create a private Gist, a self-hosted `Cloudflare Worker` persistent slot, or a custom HTTP/S3/R2 endpoint supporting `GET/PUT`). Enter an end-to-end encryption passphrase of at least 4 characters to upload or pull.
   - Under **"Seamless auto-sync"** you can enable **auto-pull on launch**, **instant auto-push after login / Cookie import**, **auto-pull on returning to the foreground / when an account goes stale**, and **background scheduled pushes** (merged by per-account login timestamp, so old data never overwrites new). You can also generate a `maam-cloud-cfg://` config QR code for other devices to scan and bind in one step.
5. **`.maam` encrypted backup files**:
   - Switch to the **"Encrypted backup file"** tab, set a passphrase, and export/import a `.maam` encrypted package. It merges append-only, keeping the receiving device's existing data.

---

## Interface preview

> Screenshots below show the upstream v0.5 interface (in Chinese). The Kartel AI interface itself is in English and Indonesian.

### Desktop (v0.5, sensitive info redacted)

<p align="center">
  <img src="docs/screenshots/desktop-v05-overview.png" alt="v0.5 desktop main interface: three-column layout, all-platform list and compact quota rows" width="90%" />
</p>

<p align="center">
  <img src="docs/screenshots/desktop-v05-settings-general.png" alt="Desktop settings: language, font and interface scaling, tray, auto-approval and direct protocol" width="49%" />
  <img src="docs/screenshots/desktop-v05-settings-notify.png" alt="Desktop settings: message alerts and sounds, keep-alive interval and hotkeys" width="49%" />
</p>

<p align="center">
  <img src="docs/screenshots/desktop-v05-proxy-pool.png" alt="Router proxy pool: subscription node parsing and global front-line two-hop relay" width="49%" />
  <img src="docs/screenshots/desktop-v05-cue-roles.png" alt="Cue multi-role bar: official Agent sync and custom roles with isolated sessions" width="49%" />
</p>

### Group chat & cookie import (desktop)

<p align="center">
  <img src="docs/screenshots/desktop-group-chat.png" alt="Multi-account group collaboration (A2A relay and external agents)" width="49%" />
  <img src="docs/screenshots/desktop-cookie-import.png" alt="Add an account by importing a Cookie directly" width="49%" />
</p>

### macOS

<p align="center">
  <img src="docs/screenshots/macos-muse.png" alt="macOS: Muse multi-account management and quota sync" width="49%" />
  <img src="docs/screenshots/macos-hark.png" alt="macOS: Hark accounts and dual-limit quota" width="49%" />
</p>

### Windows

<p align="center">
  <img src="docs/screenshots/windows-muse.png" alt="Windows: Muse multi-account management and quota sync" width="49%" />
  <img src="docs/screenshots/windows-hark.png" alt="Windows: Hark accounts and dual-limit quota" width="49%" />
</p>

### Android

<p align="center">
  <img src="docs/screenshots/android-muse-accounts.png" alt="Android: Muse multi-account and quota" width="210" />
  <img src="docs/screenshots/android-hark-accounts.png" alt="Android: Hark accounts and dual-limit quota" width="210" />
  <img src="docs/screenshots/android-muse-chat.png" alt="Android: isolated session interface" width="210" />
  <img src="docs/screenshots/android-update-modal.png" alt="Android: in-app update check" width="210" />
</p>

---

## Download & install

Go to [GitHub Releases](https://github.com/nalakara/kartel-ai/releases) to download the installer for your platform:

| Platform | Download file | Architecture / requirements |
| --- | --- | --- |
| macOS | `account-manager-macos-universal.dmg` | Apple Silicon & Intel (macOS 14.0+) |
| Windows | `account-manager-windows-x64-setup.exe` | x64 (Windows 10 / 11) |
| Android | `account-manager-android-universal-release.apk` | Universal ABI (Android 7.0+) |
| iOS | `account-manager-ios-unsigned.ipa` | arm64 unsigned package (iOS 17.0+, needs self-signing) |

> `account-manager-macos-universal.app.tar.gz` is only for macOS in-app auto-updates. For a first install, download the `.dmg`.

### macOS install notes

1. **Drag into the Applications folder**: after opening `account-manager-macos-universal.dmg`, drag `Kartel AI.app` into `/Applications` before launching. Do not run it directly from the mounted DMG, or it cannot write/replace itself and in-app auto-update will instead open the extracted folder and ask you to replace it manually.
2. **"Kartel AI is damaged and can't be opened" / "can't verify the developer"**:
   - Because no paid Apple Developer certificate was purchased for signing and notarization, macOS Gatekeeper attaches the quarantine attribute `com.apple.quarantine` to browser downloads, which triggers the "damaged" warning.
   - **Fix 1 (recommended — remove the quarantine attribute in Terminal)**:

     ```bash
     xattr -rd com.apple.quarantine /Applications/Kartel\ AI.app
     ```

     If you get a permission error, use:

     ```bash
     sudo xattr -rd com.apple.quarantine /Applications/Kartel\ AI.app
     ```

   - **Fix 2 (allow it in System Settings)**: click "Cancel", then open "System Settings → Privacy & Security", find the blocked-app notice at the bottom of the page, and click "Open Anyway".
   - If opening the `.dmg` itself shows an error, run `xattr -d com.apple.quarantine ~/Downloads/account-manager-macos-universal.dmg` in Terminal first.
3. **Data is kept**: account settings are saved in `~/Library/Application Support/com.nalakara.kartel-ai/`, and web login state lives in the system `WKWebsiteDataStore`. Reinstalling over the old copy or updating in-app will not lose signed-in accounts.

### Windows install notes

1. **SmartScreen ("Windows protected your PC")**:
   - The installer is not signed with a paid EV/OV code-signing certificate, so Microsoft Defender SmartScreen may block the first run of `account-manager-windows-x64-setup.exe`.
   - Click **"More info"** in the window, then **"Run anyway"** to install normally.
2. **Antivirus false positives & verification**:
   - If antivirus software blocks it by mistake, check the `platforms.windows.sha256` hash in `latest.json` on the Releases page and compare it with your local installer before allowing it:

     ```powershell
     Get-FileHash .\account-manager-windows-x64-setup.exe -Algorithm SHA256
     ```

3. **WebView2 runtime dependency**:
   - Requires the Microsoft Edge WebView2 Runtime built into the system. Windows 11 includes it by default; on some slimmed-down or older Windows 10 installs, if the first launch shows a blank page or fails to start, install the "Evergreen Standalone Installer (x64)" from the [official Microsoft Edge WebView2 download page](https://developer.microsoft.com/microsoft-edge/webview2/).
4. **Install permissions & data is kept**:
   - Installing to a system-protected directory requires UAC approval. Account settings and each account's separate WebView2 data folder are saved under `%APPDATA%\com.nalakara.kartel-ai\`; reinstalling over the old copy or updating in-app will not clear existing login state.

### Android install notes

1. **Allow installing apps from unknown sources**: the first `.apk` install, and in-app updates, require the "Allow installing apps from unknown sources" permission. Grant it and go back — the system installer will launch the overlay update.
2. **WebView version required**: multi-account isolation depends on Android System WebView's `MULTI_PROFILE` capability. If it reports unsupported, update Android System WebView (or Chrome) from the app store or system update.
3. **Signature consistency**: all Release APKs are signed with the same fixed release key, so they can be installed directly over the old version with multi-account login state fully kept.

### iOS install notes

1. **Self-sign to install**: `account-manager-ios-unsigned.ipa` is an unsigned build. Use **Sideloadly / SideStore / AltStore** with a personal Apple ID to self-sign and install it on an iPhone (iOS 17.0+).
2. **Trust the developer on first launch**: if the first launch says "Untrusted Developer", go to **"Settings → General → VPN & Device Management"** and trust the developer certificate (on iOS 16+, if it asks to enable Developer Mode, go to **"Settings → Privacy & Security → Developer Mode"**, turn it on, and restart).
3. **7-day re-signing & data is kept**: a free personal Apple ID signature lasts 7 days. Before it expires, re-sign/renew in place with the same tool and account to keep local accounts and login state (SideStore can also renew wirelessly).
4. **Permissions**: when using the QR-code direct sync feature, grant "Camera" and "Local Network" permissions when the system prompts appear.

---

## In-app updates & releasing

- **Check for updates in the app**: on desktop, click the "Update" button at the bottom of the left sidebar; on mobile, go to **"Me → Check for updates"**. You can download, verify, and install with one click (iOS jumps to the release page to download the latest IPA). The app also silently checks once at startup and shows a red-dot reminder.
- **Maintainers releasing a new version**:
  1. Update the app version in `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, and `src-tauri/tauri.conf.json`.
  2. Commit and push a `v*` tag (GitHub Actions will automatically build the four-platform installers (macOS / Windows / Android / iOS), generate `latest.json`, and create the Release):

     ```bash
     git tag v0.5.0
     git push origin v0.5.0
     ```

---

## Local development

Requirements: Node.js 22+, Rust 1.85+. Android builds need the Android SDK and NDK 26+ configured; iOS builds need Xcode on macOS.

```bash
npm ci
npm run tauri -- dev
npm run tauri -- build
bash scripts/build-ios-ipa.sh
cd relay-worker && npx wrangler deploy
```

---

## References & thanks

- [qybaihe/botark](https://github.com/qybaihe/botark): the native-protocol direct-chat workbench approach was referenced to build out Muse (Noise + Protobuf), Hark native session send/receive, and rich-media protocol replies.
- [Resinat/Resin](https://github.com/Resinat/Resin): the proxy-pool gateway's sticky routing and `{account}` session splitting were referenced to build the built-in router proxy pool and automatic failover.
- This project is open source under [Apache-2.0](LICENSE).
