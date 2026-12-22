<h1 align="center">
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/cover.webp">
  <img src="media/cover-motion.webp" width="1080" alt="Vidinovi for War Thunder. Flight instruments, a battle replay, a missile card and the 3D aircraft viewer.">
</picture>
</h1>

<p align="center">
  <b>Vidinovi is a free Windows program for War Thunder players.</b><br>
  It opens your finished battles as 3D replays. It also has a vehicle reference and an in-game overlay.
</p>

<p align="center">
  <a href="#installation"><strong>Download for Windows</strong></a> &nbsp; · &nbsp; <b>English</b> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a>
</p>

<p align="center">
  <a href="#overlay">Overlay</a> &nbsp; · &nbsp; <a href="#replays">Replays</a> &nbsp; · &nbsp; <a href="#reference">Reference</a> &nbsp; · &nbsp; <a href="https://ko-fi.com/reoptima"><img src="media/ko-fi.png" width="154" alt="Support development on Ko-fi"></a>
</p>

**Vidinovi Live** is a smaller, separate program with the same overlay and nothing else.

**Neither program ever** reads or changes the game’s memory, puts code into the game or sends it any input. Neither has an account or asks you to sign in.

Excerpts of the code that reads the game’s data, finds its window and reads key states are in [`source`](source/).

**Gaijin’s rules.** Gaijin does not check or approve third-party programs. Its community manager [wrote on 9 June 2026](https://forum.warthunder.com/t/custom-localhost-map-for-air-sim/331827/8) that using the data the game itself gives out on your computer is “generally permissible in forms that cannot be considered an ESP-like overlay”. The overlay does not show where enemy players are and labels nothing on the game’s map. Any feature may be removed at Gaijin’s request.

## Overlay

The overlay displays flight instruments, aircraft warnings and session statistics during a battle. You can choose which items appear in flight, on the scoreboard and on the vehicle selection screen.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/layout.webp">
  <img src="media/layout-motion.webp" width="900" alt="The Layout editor shows the same flight instruments in a column and in a row over a sample flight.">
</picture>

- **Aircraft instruments.** Choose the readings you want to see, including airspeed, altitude, pilot G-load and estimated flight time remaining at the current fuel burn rate.
- **Layout.** Move the instruments individually or arrange them in a row or column. You can adjust their size and opacity and preview the result with sample readings.
- **Presets.** The overlay can switch layouts automatically when you enter an Air RB or Ground RB battle.
- **Streamer mode.** Hides players’ nicknames, squadron tags and battle numbers in the overlay, in replays and in battle lists. You can turn it on in Settings.

### Session counter

The counter tracks battles, wins, kills and deaths during a session. You can display it on the scoreboard while holding **Tab** or keep it visible in flight.

<p align="center"><img src="media/session.webp" width="540" alt="Session statistics on the scoreboard, including kills, deaths, battles and win rate."></p>

### Player statistics

Player statistics are off, and neither program collects them. If you want wins, K/D and other public numbers of your battle’s players in the overlay, there is a [separate browser extension](https://github.com/Reoptima/vidinovi-statistics) that you install yourself, and a switch in the settings. The extension asks Gaijin’s servers from your account, and Gaijin has not approved it, so read its page first. Everything else in the overlay works without it.

## Replays

Vidinovi finds your battles in the game’s `Replays` folder and downloads the full server replay when you open a battle. You can follow the whole battle on the map or switch to a 3D view behind a player’s aircraft.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/replay.webp">
  <img src="media/replay-motion.webp" width="900" alt="Battle overview with player labels, followed by the camera behind an aircraft in the same replay.">
</picture>

The timeline lets you pause, change playback speed and return to any point in the battle. Select an aircraft to see its speed, altitude and damage at that point. The overview above plays at 4× speed.

### Missile launches

The 3D replay shows the flight paths of the aircraft and the missile together. You can pause the replay to see when the missile veered away from the aircraft.

<a href="media/launch.webp">
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/launch.webp">
  <img src="media/launch-motion.webp" width="900" alt="Replay with the aircraft and missile flight paths visible. Open the full-size frame.">
</picture>
</a>

## Reference

The reference lists aircraft, helicopters and ground vehicles from your installation of War Thunder. Vehicle cards show performance data and battle ratings by game mode. You can open a textured 3D model directly from the card.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/cabin.webp">
  <img src="media/cabin-motion.webp" width="900" alt="A textured aircraft model in the 3D viewer and a view from the cockpit with the helmet-mounted display.">
</picture>

For supported aircraft, the cockpit view includes working displays and helmet-mounted symbology.

### Missiles and bombs

You can search and filter the list on the left. The selected card opens on the right with an image, in-game stats and charts. You can save it to your favourites.

<a href="media/card.webp">
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/card.webp">
  <img src="media/card-motion.webp" width="900" alt="The Missiles and bombs catalogue with a missile card open and the favourites button in use. Open the full-size frame.">
</picture>
</a>

## Installation

Both programs run on 64-bit Windows 10 and 11. Choose an installer from [Releases](https://github.com/Reoptima/vidinovi/releases).

- **Vidinovi** (`vidinovi-setup.exe`) includes replays, the reference and the overlay.
- **Vidinovi Live** (`vidinovi-live-…-setup.exe`) runs the overlay on its own.

You only need one installer. Both programs are available in English, Russian, Spanish, German and Simplified Chinese. Each asks before installing an update. You can turn off automatic update checks in Settings.

<details>
<summary>Installation and updates</summary>

The installer uses Microsoft WebView2 and downloads it if needed. Installation is per user and does not require administrator rights.

Update downloads are checked against the release checksums. You can check for updates manually in Settings.

The installers are not signed with a paid code-signing certificate, so Windows SmartScreen may show “Windows protected your PC”. To go on, choose **More info**, then **Run anyway**. Each release includes `SHA256SUMS.txt`; you can compare a downloaded installer with it, for example with `Get-FileHash` in PowerShell.

</details>

<details>
<summary>Game data and privacy</summary>

Vidinovi reads local replay files to find your battles and uses models from the installed game. The overlay reads flight data from War Thunder’s local web interface. It also reads the game’s log and settings on your computer to know the battle’s mode, which game screen is open, your results, your keys and whether the game itself hides nicknames. These files are only read. The overlay does not capture the game window and does not track the mouse in the game. Your settings stay on your computer.

The programs use the network in two ways. Vidinovi downloads a battle’s replay from the game’s replay server when you open that battle. If you leave a battle early, both programs also read the end of its replay there, so that the session counter knows whether it was won. Both programs check GitHub for a new version, at most once a day; you can turn this off in Settings. The program windows are drawn by Microsoft WebView2, a Windows component that makes its own requests to Microsoft.

**Player statistics (optional).** Until you turn them on in the settings, the program opens no port and asks nobody for statistics. Once turned on, it listens on 127.0.0.1:18112 on this computer and answers only the separate [browser extension](https://github.com/Reoptima/vidinovi-statistics). It receives finished public numbers of your battle’s players and never your sign-in.

</details>

<p align="center">
  <a href="https://github.com/Reoptima/vidinovi/issues">Report an issue</a>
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
