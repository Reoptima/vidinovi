<h1 align="center">
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/cover.webp">
  <img src="media/cover-motion.webp" width="1080" alt="Vidinovi for War Thunder. Flight instruments, a battle replay, a missile card and the 3D aircraft viewer.">
</picture>
</h1>

<p align="center">
  <b>Vidinovi is a free Windows program for War Thunder players.</b><br>
  It has an overlay for the game, opens your finished battles as 3D replays and includes a vehicle reference.
</p>

<p align="center">
  <a href="https://github.com/Reoptima/vidinovi/releases/latest"><strong>Download for Windows</strong></a> &nbsp; · &nbsp; <b>English</b> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a>
</p>

<p align="center">
  <a href="#overlay-only-the-numbers-you-want">Overlay</a> &nbsp; · &nbsp; <a href="#replays-watch-your-battles-in-3d">Replays</a> &nbsp; · &nbsp; <a href="#reference-vehicles-missiles-and-bombs">Reference</a> &nbsp; · &nbsp; <a href="#installation">Installation</a> &nbsp; · &nbsp; <a href="#fair-play-and-privacy">Fair play and privacy</a>
</p>

<p align="center">
  <a href="https://ko-fi.com/reoptima"><img src="media/ko-fi.png" width="154" alt="Support development on Ko-fi"></a>
</p>

There are two programs: **Vidinovi** has everything below, **Vidinovi Live** is the overlay alone. **Neither ever** reads or changes the game’s memory, puts code into the game or sends it any input. Neither has an account or asks you to sign in. [Gaijin’s rules, and what goes over the network](#fair-play-and-privacy)

## Overlay: only the numbers you want

The overlay displays flight instruments, aircraft warnings and session statistics during a battle. You can choose which items appear in flight, on the scoreboard and on the vehicle selection screen.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/layout.webp">
  <img src="media/layout-motion.webp" width="900" alt="The Layout editor shows the same flight instruments in a column and in a row over a sample flight.">
</picture>

- **Aircraft instruments.** Choose the readings you want to see, including airspeed, altitude, pilot G-load and estimated flight time remaining at the current fuel burn rate.
- **Layout.** Move the instruments individually or arrange them in a row or column. You can adjust their size and opacity and preview the result with sample readings.
- **Presets.** The overlay can switch layouts automatically when you enter an Air RB or Ground RB battle.
- **Streamer mode.** Hides players’ nicknames, squadron tags and battle numbers in the overlay, in replays and in battle lists. You can turn it on in Settings.

### Rearrange it in battle with a right-click

Right-click a part to turn it off, make it larger or smaller, or restore its position and size. Right-click an empty spot for a list of all the parts and switch any of them there. The menu works in the layout editor and right over the game, in “Edit over the game”.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/menu.webp">
  <img src="media/menu-motion.webp" width="720" alt="The session counter is dragged to a new place, then a right-click opens its menu: turn off, larger, smaller, restore position and size.">
</picture>

### Keep count of your session

The counter tracks battles, wins, kills and deaths during a session. You can display it on the scoreboard while holding **Tab** or keep it visible in flight.

<p align="center"><img src="media/session.webp" width="540" alt="Session statistics on the scoreboard, including kills, deaths, battles and win rate."></p>

### Player statistics

Player statistics are off, and neither program collects them. If you want wins, K/D and other public numbers of your battle’s players in the overlay, there is a [separate browser extension](https://github.com/Reoptima/vidinovi-statistics) that you install yourself, and a switch in the settings. The extension asks Gaijin’s servers from your account, and Gaijin has not approved it, so read its page first. Everything else in the overlay works without it.

## Replays: watch your battles in 3D

Vidinovi finds your battles in the game’s `Replays` folder and downloads the full server replay when you open a battle. You can follow the whole battle on the map or switch to a 3D view behind a player’s aircraft.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/replay.webp">
  <img src="media/replay-motion.webp" width="900" alt="Battle overview with player labels, followed by the camera behind an aircraft in the same replay.">
</picture>

The timeline lets you pause, change playback speed and return to any point in the battle. Select an aircraft to see its speed, altitude and damage at that point. The overview above plays at 4× speed.

### Follow a missile launch

The 3D replay shows the flight paths of the aircraft and the missile together. You can pause the replay to see when the missile veered away from the aircraft.

<a href="media/launch.webp">
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/launch.webp">
  <img src="media/launch-motion.webp" width="900" alt="Replay with the aircraft and missile flight paths visible. Open the full-size frame.">
</picture>
</a>

## Reference: vehicles, missiles and bombs

The reference lists aircraft, helicopters and ground vehicles from your installation of War Thunder. Vehicle cards show performance data and battle ratings by game mode. You can open a textured 3D model directly from the card.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/cabin.webp">
  <img src="media/cabin-motion.webp" width="900" alt="A textured aircraft model in the 3D viewer and a view from the cockpit with the helmet-mounted display.">
</picture>

For supported aircraft, the cockpit view includes working displays and helmet-mounted symbology.

### Look up a missile or a bomb

You can search and filter the list on the left. The selected card opens on the right with an image, in-game stats and charts. You can save it to your favourites.

<a href="media/card.webp">
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/card.webp">
  <img src="media/card-motion.webp" width="900" alt="The Missiles and bombs catalogue with a missile card open and the favourites button in use. Open the full-size frame.">
</picture>
</a>

## Installation

Both programs run on 64-bit Windows 10 and 11. Choose an installer in the [latest release](https://github.com/Reoptima/vidinovi/releases/latest).

- **Vidinovi** (`vidinovi-setup.exe`) includes replays, the reference and the overlay.
- **Vidinovi Live** (`vidinovi-live-…-setup.exe`) runs the overlay on its own.

You only need one installer. Both programs are available in English, Russian, Spanish, German and Simplified Chinese. Each asks before installing an update. You can turn off automatic update checks in Settings.

<details>
<summary>Installation and updates</summary>

The installer uses Microsoft WebView2 and downloads it if needed. Installation is per user and does not require administrator rights.

Update downloads are checked against the release checksums. You can check for updates manually in Settings. “Offer beta versions too” is there as well, off by default; on a beta, the same settings take you back to the stable version.

The installers are not signed with a paid code-signing certificate, so Windows SmartScreen may show “Windows protected your PC”. To go on, choose **More info**, then **Run anyway**. Each release includes `SHA256SUMS.txt`; you can compare a downloaded installer with it, for example with `Get-FileHash` in PowerShell.

</details>

## Fair play and privacy

**Gaijin’s rules.** Gaijin does not check or approve third-party programs. Its community manager [wrote on 9 June 2026](https://forum.warthunder.com/t/custom-localhost-map-for-air-sim/331827/8) that using the data the game itself gives out on your computer is “generally permissible in forms that cannot be considered an ESP-like overlay”. The overlay does not show where enemy players are and labels nothing on the game’s map. Any feature may be removed at Gaijin’s request.

**Not for bug reports.** The numbers and calculations in Vidinovi are its own, not the developer’s data, and they can be wrong. Please do not use them as evidence in bug reports to Gaijin.

Excerpts of the code that reads the game’s data, finds its window and reads key states are in [`source`](source/).

**What goes over the network:**

| Where | When | What goes out |
| --- | --- | --- |
| The game’s replay server | You open a battle in Vidinovi. In both programs also when you left a battle early, so that the session counter knows whether it was won | The number of that battle |
| GitHub | At most once a day, to look for a new version. You can turn this off in Settings. The new version is downloaded only when you press **Update** | A request for the latest releases |
| Microsoft WebView2 | This Windows component draws the programs’ windows | Its own requests to Microsoft |

**Player statistics (optional).** Until you turn them on in the settings, the program opens no port and asks nobody for statistics. Once turned on, it listens on 127.0.0.1:18112 on this computer and answers only the separate [browser extension](https://github.com/Reoptima/vidinovi-statistics). It receives finished public numbers of your battle’s players and never your sign-in.

<details>
<summary>What the programs read on your computer</summary>

Vidinovi reads local replay files to find your battles and uses models from the installed game. The overlay reads flight data and the battle’s event feed from War Thunder’s local web interface. It also reads the game’s log and settings on your computer to know the battle’s mode, the players in it, which game screen is open, your results, your keys and whether the game itself hides nicknames. These files are only read. The overlay does not capture the game window and does not track the mouse in the game. When you open the reference, Vidinovi saves the numbers of the current game version on it, up to 3 MB. The numbers of past versions, from 2.61 on, come with the program. Your settings stay on your computer.

</details>

<p align="center">
  <a href="https://github.com/Reoptima/vidinovi/issues/new/choose">Report an issue</a>
</p>

<p align="center">
  <a href="https://ko-fi.com/reoptima"><img src="media/ko-fi.png" width="218" alt="Support development on Ko-fi"></a>
</p>

<details>
<summary>Rights</summary>

Copyright © 2026 Reoptima. All rights reserved.

Vidinovi and Vidinovi Live are proprietary software; their code is closed. Use is governed by the Vidinovi licence agreement shipped with each program; the third-party software and data they include are listed with their licences in the third-party notices shipped with them, and both texts open from “About” in each program.

War Thunder and related trademarks, game assets and intellectual property belong to Gaijin Entertainment or their respective owners. Vidinovi is an independent project and is not affiliated with, endorsed by, sponsored by, or approved by Gaijin Entertainment.

</details>
