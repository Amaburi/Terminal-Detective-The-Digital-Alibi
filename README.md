# 🕵️‍♂️ Terminal Detective: The Digital Alibi

> *A procedural, high-stakes terminal hacking and investigation game built in Rust.*

**Terminal Detective** is an immersive, TUI-based CLI game where you step into the shoes of either a Cyber Detective or a Rogue Hijacker. Navigate a virtual file system, analyze massive logs with syntax highlighting, race against the clock, and rely on your AI Assistant, S.A.R.A.

![Terminal Detective Preview](https://img.shields.io/badge/Language-Rust-orange)
![TUI](https://img.shields.io/badge/UI-Ratatui-blue)

## ✨ Core Features
* **Asymmetric Gameplay Modes:** Choose your protocol. Play as the **Detective** trying to find the culprit, or play as the **Hijacker** trying to survive the trace.
* **Procedural Evidence Generation:** No two playthroughs are the same. Suspects, IP addresses, RFID tags, and the location of the critical evidence are completely randomized every game.
* **Virtual File System:** True-to-life navigation via terminal tools you already know (`ls`, `cd`, `scan`, `filter`).
* **Big Data Simulation:** Sift through hundreds of lines of decoy logs to find the single critical breach line.
* **Tension Mechanics (Async Loading):** Data retrieval uses progress bars that eat up your precious time while locking you out of typing new commands. Pure hacking panic!
* **Beautiful TUI:** Built safely and blazingly fast using `ratatui`. Features auto-scrolling, syntax-highlighted data (IPs in green, RFIDs in yellow), screen glitch/flicker effects, and an expressive ASCII AI face.

---

## 🚀 How to Run

Ensure you have [Rust](https://www.rust-lang.org/tools/install) installed. Clone this repository and run the cargo command inside the directory:

```bash
cargo run --bin detektif
```

---

## 🎮 How to Play

### Role 1: Detective Protocol
A massive data breach has just hit NeonCorp. The hacker is hiding their tracks. You have 20 minutes to find the culprit before the connection is severed.

**Your Investigation Workflow:**
1. Navigate to `/suspects/` directory and use `scan` to gather the IP Addresses and RFID Tags of the suspects.
2. Go to the `/logs/` directory. You will find massive data dumps (`security.log`, `network.log`, `financial.log`).
3. Since the logs contain hundreds of lines, using `scan` will be overwhelming. Use the **`filter`** command intelligently to search for suspect IPs or RFIDs.
   ```bash
   filter 192.168.1.10 network.log
   ```
4. If you find an **Unauthorized Transaction** or a **Physical Breach** line, match the leaked IP/RFID to your suspect notes.
5. Once you are 100% sure, issue an arrest warrant:
   ```bash
   accuse "Dr. Aris Thorne"
   ```
   *(Be careful: False accusations will invite hacker counter-attacks and drastically reduce your time!)*

### Role 2: Hijacker Protocol
*Coming soon/Survival Mode: Hide your IP, forge logs, and survive the countdown timer before the AI Detective finds your footprints.*

---

## 💻 Available Commands

| Command | Usage Example | Description |
| :--- | :--- | :--- |
| `ls` | `ls` | List files and folders in the current directory. |
| `cd` | `cd logs` or `cd ..` | Change the current working directory. |
| `scan` | `scan network.log` | Retrieve all content inside a file. |
| `filter` | `filter RF-A19F security.log` | Grep/Search a specific keyword inside a massive log file. |
| `accuse` | `accuse Marcus Vance` | Accuse a suspect to win the game. |
| `help` | `help` | Display the manual in-game. |
| `quit` | `quit` | Terminate the application immediately. |

---
*Developed with pure logic, terminal anxiety, and Rust 🦀*
