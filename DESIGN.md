---
name: Certael Agent
description: An illustrated desktop game library and a game-branded launch window.
colors:
  canvas: "#F9F9FC"
  surface: "#FFFFFF"
  rail: "#18182E"
  raised: "#E2E4FF"
  border: "#D4D5E2"
  primary-ink: "#18182E"
  secondary-ink: "#3E4058"
  muted-ink: "#62647C"
  assurance: "#127056"
  focus: "#5142CD"
  recovery: "#B03036"
  action: "#4B43CB"
  selection: "#B1B2FF"
  installation: "#C9F5E6"
  privacy: "#FFE9A9"
typography:
  headline:
    fontFamily: "Manrope"
    fontSize: "34px"
    fontWeight: 800
  body:
    fontFamily: "Manrope"
    fontSize: "16px"
    fontWeight: 500
  label:
    fontFamily: "Manrope"
    fontSize: "15px"
    fontWeight: 800
rounded:
  control: "11px"
  artwork: "20px"
  identity: "12px"
spacing:
  compact: "14px"
  standard: "20px"
  section: "36px"
---

# Certael Agent

Players use this native desktop app to launch registered games, check the
installation and understand what the Agent can report. A separate window
shows the game and the actual launch state.

## Library

At 760 × 420 logical pixels and above, an ink sidebar holds
the seal, Games, Recovery, Privacy, Exit and the installed program version.
It starts at 228 px and widens for translated labels. The active destination has a lilac background. The workspace scrolls
independently. Below that size the navigation wraps above the content.

- **Games** uses a lavender illustration of a controller. Show a short
  installation hint when the library is empty. Keep a failed lookup distinct
  from an empty result. For each game keep the registration ID visible
  alongside any verified icon and name. Label historical status explicitly.
  Refresh must never launch a game.
- **Recovery** uses mint and the drive illustration to identify the active
  version. Show the previous and pending slots separately. Confirm the
  exact previous version before rollback. A pending update blocks rollback.
- **Privacy** puts permitted reports and exclusions side by side on wide
  displays. Stack them when space is limited. Describe who decides gameplay
  and what happens offline separately.

## Launch

At 760 × 480 logical pixels and above, give the game its own left column.
Keep the signed icon and game name legible on an opaque strip, separate
from the decorative crop. Use the bundled controller if artwork is absent.
On smaller displays, omit the cover and put the identity above the status.
Never fetch remote branding or present unsigned publisher assets.

The right column leads with the current milestone or recovery instructions.
Only offer repair and offline play when permitted by the signed registration.
Leave the window size alone when a launch fails. Keep actions above the
history and support scrolling at high zoom.

The vertical checklist always reads Checks, Launching protected mode,
Protected session. Use a green check for completed steps, an indigo dot
inside a ring for the current step, an open circle for pending steps and
a red cross with plain-language guidance for failure. Never simulate
progress. Only complete Protected session after server admission, verification
of the signed launch bundle and build, and ready health.

## Interaction and assets

Keep controls native and focusable, with a minimum 48 px height and a
visible 2 px focus outline. Use 120 ms hover feedback and no looping motion.
Keep text contrast at least 4.5 to 1. Check keyboard input, long names,
all eight languages and 200% text scale. Avoid progress percentages, risk
scores and flashing alerts.

The source illustrations live in `crates/certael-agent/src/ui/art`.
Render with `rsvg-convert -w 1800 gamepad.svg -o gamepad.png` and
`rsvg-convert -w 780 NAME.svg -o NAME.png` for drives and privacy.
Ship the PNGs and both Manrope weights inside the executable. The static
fonts come from [Manrope](https://github.com/google/fonts/tree/main/ofl/manrope)
at weights 500 and 800. Keep `ui/fonts/OFL.txt` in release packages.
The system uses egui fallback fonts for missing glyphs.

## Upgrade checks

For 0.5.0-alpha.1 distinguish an update waiting for relaunch from an active
installation. Check the active slot before and after a rollback. Verify
recovery with and without a previous version and without a resolved install.
